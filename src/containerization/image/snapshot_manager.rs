//! `SnapshotManager`, and the [`UnpackOptions`] for its `unpack` method.

use super::Image;
use crate::containerization::container;
use crate::containerization_extras;
use crate::containerization_oci;
use crate::error::Error;
use crate::platform;
use crate::platform::ffi;
use std::fmt;
use std::path::Path;
use std::path::PathBuf;

/// The defaulted arguments of `SnapshotManager.unpack(_:for:progress:)`.
/// [`Default`] uses Swift's defaults: `Platform.current` and no progress
/// handler.
#[derive(Default)]
pub struct UnpackOptions {
  pub platform: Option<containerization_oci::image::Platform>,
  pub progress: Option<containerization_extras::ProgressHandler>,
}

/// Omits the progress handler, which isn't `Debug`.
impl fmt::Debug for UnpackOptions {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("UnpackOptions")
      .field("platform", &self.platform)
      .finish_non_exhaustive()
  }
}

/// `SnapshotManager`, which unpacks each image's root filesystem once, as an
/// ext4 snapshot. Containers start from copy-on-write clones of the snapshot.
///
/// On macOS, cloning uses `clonefile(2)`, so the snapshots' directory must be
/// on the same APFS volume as the clones, for example in a `snapshots`
/// directory under the image store's path.
pub struct SnapshotManager {
  pub(crate) handle: ffi::CzSnapshotManager,
}

opaque_debug!(SnapshotManager);

// Swift's `SnapshotManager` is `Sendable`.
unsafe impl Send for SnapshotManager {}
unsafe impl Sync for SnapshotManager {}

impl SnapshotManager {
  /// `SnapshotManager(path:capacityInBytes:logger:)`, which creates the
  /// directory if it is missing. `capacity_in_bytes` is the minimum capacity
  /// of each new snapshot's sparse filesystem. It defaults to 512 GiB in
  /// Swift.
  pub fn new(path: &Path, capacity_in_bytes: u64) -> Result<Self, Error> {
    platform::get(
      ffi::cz_snapshot_manager_new(platform::path(path)?, capacity_in_bytes),
      format!("make a snapshot manager in {}", path.display()),
    )
    .map(|result| Self {
      handle: result.snapshot_manager(),
    })
  }

  /// `SnapshotManager.path`, the snapshots' directory.
  pub fn path(&self) -> PathBuf {
    PathBuf::from(self.handle.path())
  }

  /// `SnapshotManager.unpack(_:for:progress:)`, which returns the path of the
  /// image's snapshot, creating the snapshot if it doesn't exist.
  pub async fn unpack(&self, image: &Image, options: UnpackOptions) -> Result<PathBuf, Error> {
    let (has_platform, platform) = containerization_oci::image::Platform::crossing(options.platform.as_ref());

    platform::progressing(options.progress, |progress| {
      platform::awaiting(
        |completion| {
          self
            .handle
            .unpack(image.handle.duplicate(), has_platform, platform, progress, completion)
        },
        format!("unpack a snapshot of {}", image.reference()),
      )
    })
    .map(|result| PathBuf::from(result.text()))
    .await
  }

  /// `SnapshotManager.get(_:for:)`, which returns the path of the image's
  /// snapshot, or `None` if it doesn't exist. A `None` platform uses Swift's
  /// default, `Platform.current`.
  pub async fn get(
    &self,
    image: &Image,
    platform: Option<&containerization_oci::image::Platform>,
  ) -> Result<Option<PathBuf>, Error> {
    let (has_platform, platform) = containerization_oci::image::Platform::crossing(platform);

    platform::awaiting(
      |completion| {
        self
          .handle
          .get(image.handle.duplicate(), has_platform, platform, completion)
      },
      format!("find the snapshot of {}", image.reference()),
    )
    .map(|result| result.is_some().then(|| PathBuf::from(result.text())))
    .await
  }

  /// `SnapshotManager.key(of:for:)`, which returns the key of the image's
  /// snapshot, whether or not the snapshot exists. A `None` platform uses
  /// Swift's default, `Platform.current`.
  pub async fn key(
    image: &Image,
    platform: Option<&containerization_oci::image::Platform>,
  ) -> Result<containerization_oci::content::ParsedDigest, Error> {
    let (has_platform, platform) = containerization_oci::image::Platform::crossing(platform);

    platform::awaiting(
      |completion| ffi::cz_snapshot_manager_key(image.handle.duplicate(), has_platform, platform, completion),
      format!("key the snapshot of {}", image.reference()),
    )
    .map(|result| containerization_oci::content::ParsedDigest {
      encoded: result.parsed_digest_encoded(),
    })
    .await
  }

  /// `SnapshotManager.clone(_:for:to:)`, which clones the image's snapshot
  /// to `to` and returns the clone's mount. A `None` platform uses Swift's
  /// default, `Platform.current`. The suffix avoids shadowing
  /// [`Clone::clone`].
  pub async fn clone_to(
    &self,
    image: &Image,
    platform: Option<&containerization_oci::image::Platform>,
    to: &Path,
  ) -> Result<container::Mount, Error> {
    let (has_platform, platform) = containerization_oci::image::Platform::crossing(platform);
    let path = platform::path(to)?;

    platform::awaiting(
      |completion| {
        self
          .handle
          .clone_to(image.handle.duplicate(), has_platform, platform, path, completion)
      },
      format!("clone the snapshot of {} to {}", image.reference(), to.display()),
    )
    .map(|result| result.mount())
    .await
  }

  /// `SnapshotManager.delete(keeping:)`, which deletes every snapshot that no
  /// image in `keeping` references. It returns the keys of the deleted
  /// snapshots and the number of bytes freed, labeled `deleted` and `freed` in
  /// Swift.
  pub async fn delete(&self, keeping: &[Image]) -> Result<(Vec<String>, u64), Error> {
    let images = ffi::cz_image_list_new();
    for image in keeping {
      images.push(image.handle.duplicate());
    }

    platform::awaiting(|completion| self.handle.delete(images, completion), "delete snapshots")
      .map(|result| (result.strings(), result.uint64()))
      .await
  }
}

/// Clones manage the same directory, like copies of the Swift struct.
impl Clone for SnapshotManager {
  fn clone(&self) -> Self {
    Self {
      handle: self.handle.duplicate(),
    }
  }
}
