//! `ImageStore`, and the options for its `pull`, `platforms`, `push`es,
//! `getInitImage` and `load(from:as:...)`: [`PullOptions`],
//! [`PlatformsOptions`], [`PushOptions`], [`PushReferencesOptions`],
//! [`GetInitImageOptions`] and [`LoadAsOptions`].

use super::Description;
use super::Image;
use super::InitImage;
use crate::containerization::strings;
use crate::containerization_extras;
use crate::containerization_oci;
use crate::error::Error;
use crate::platform;
use crate::platform::ffi;
use std::fmt;
use std::path::Path;
use std::path::PathBuf;

/// `ImageStore.pull(reference:...)`'s defaulted arguments. [`Default`] uses
/// Swift's defaults: three concurrent downloads, not insecure, and every
/// other argument `nil`.
pub struct PullOptions {
  pub platform: Option<containerization_oci::image::Platform>,
  pub insecure: bool,
  pub auth: Option<containerization_oci::client::Authentication>,
  pub progress: Option<containerization_extras::ProgressHandler>,
  pub max_concurrent_downloads: usize,
}

impl Default for PullOptions {
  fn default() -> Self {
    Self {
      platform: None,
      insecure: false,
      auth: None,
      progress: None,
      max_concurrent_downloads: 3,
    }
  }
}

/// Leaves out the progress handler, which is a closure.
impl fmt::Debug for PullOptions {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("PullOptions")
      .field("platform", &self.platform)
      .field("insecure", &self.insecure)
      .field("auth", &self.auth)
      .field("max_concurrent_downloads", &self.max_concurrent_downloads)
      .finish_non_exhaustive()
  }
}

/// `ImageStore.platforms(reference:...)`'s defaulted arguments. [`Default`]
/// uses Swift's defaults: not insecure, and no `auth`.
#[derive(Debug, Default)]
pub struct PlatformsOptions {
  pub insecure: bool,
  pub auth: Option<containerization_oci::client::Authentication>,
}

/// `ImageStore.push(reference:...)`'s defaulted arguments. [`Default`] uses
/// Swift's defaults: not insecure, and every other argument `nil`.
#[derive(Default)]
pub struct PushOptions {
  pub platform: Option<containerization_oci::image::Platform>,
  pub insecure: bool,
  pub auth: Option<containerization_oci::client::Authentication>,
  pub progress: Option<containerization_extras::ProgressHandler>,
}

/// Leaves out the progress handler, which is a closure.
impl fmt::Debug for PushOptions {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("PushOptions")
      .field("platform", &self.platform)
      .field("insecure", &self.insecure)
      .field("auth", &self.auth)
      .finish_non_exhaustive()
  }
}

/// `ImageStore.push(references:...)`'s defaulted arguments. [`Default`] uses
/// Swift's defaults: three concurrent uploads, not insecure, and every other
/// argument `nil`.
pub struct PushReferencesOptions {
  pub platform: Option<containerization_oci::image::Platform>,
  pub insecure: bool,
  pub auth: Option<containerization_oci::client::Authentication>,
  pub max_concurrent_uploads: usize,
  pub progress: Option<containerization_extras::ProgressHandler>,
}

impl Default for PushReferencesOptions {
  fn default() -> Self {
    Self {
      platform: None,
      insecure: false,
      auth: None,
      max_concurrent_uploads: 3,
      progress: None,
    }
  }
}

/// Leaves out the progress handler, which is a closure.
impl fmt::Debug for PushReferencesOptions {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("PushReferencesOptions")
      .field("platform", &self.platform)
      .field("insecure", &self.insecure)
      .field("auth", &self.auth)
      .field("max_concurrent_uploads", &self.max_concurrent_uploads)
      .finish_non_exhaustive()
  }
}

/// `ImageStore.getInitImage(reference:...)`'s defaulted arguments.
/// [`Default`] uses Swift's defaults: no `auth` and no `progress`.
#[derive(Default)]
pub struct GetInitImageOptions {
  pub auth: Option<containerization_oci::client::Authentication>,
  pub progress: Option<containerization_extras::ProgressHandler>,
}

/// Leaves out the progress handler, which is a closure.
impl fmt::Debug for GetInitImageOptions {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("GetInitImageOptions")
      .field("auth", &self.auth)
      .finish_non_exhaustive()
  }
}

/// `ImageStore.load(from:as:...)`'s defaulted arguments. [`Default`] uses
/// Swift's defaults: no `platform`, which imports every platform in the
/// layout, and no `progress`.
#[derive(Default)]
pub struct LoadAsOptions {
  pub platform: Option<containerization_oci::image::Platform>,
  pub progress: Option<containerization_extras::ProgressHandler>,
}

/// Leaves out the progress handler, which is a closure.
impl fmt::Debug for LoadAsOptions {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("LoadAsOptions")
      .field("platform", &self.platform)
      .finish_non_exhaustive()
  }
}

/// `ImageStore`.
pub struct ImageStore {
  pub(crate) handle: ffi::CzImageStore,
}

opaque_debug!(ImageStore);

// Swift's `ImageStore` is an actor.
unsafe impl Send for ImageStore {}
unsafe impl Sync for ImageStore {}

impl ImageStore {
  /// `ImageStore(path:)`, with Swift's default `contentStore` of `nil`, which
  /// makes a content store in `path`'s `content` directory.
  pub fn new(path: &Path) -> Result<Self, Error> {
    let result = platform::get(
      ffi::cz_image_store_new(platform::path(path)?),
      format!("open the image store at {}", path.display()),
    )?;

    Ok(Self {
      handle: result.image_store(),
    })
  }

  /// `ImageStore.default`, which lives in the user's Application Support
  /// directory. If Swift can't make it, Swift crashes the process instead of
  /// throwing.
  pub fn default_store() -> Result<Self, Error> {
    platform::get(ffi::cz_image_store_default(), "open the default image store").map(|result| Self {
      handle: result.image_store(),
    })
  }

  /// `ImageStore(path:contentStore:)`.
  pub fn with_content_store(
    path: &Path,
    content_store: &containerization_oci::content::LocalContentStore,
  ) -> Result<Self, Error> {
    let result = platform::get(
      content_store.handle.image_store(platform::path(path)?),
      format!("open the image store at {}", path.display()),
    )?;

    Ok(Self {
      handle: result.image_store(),
    })
  }

  /// `ImageStore.path`.
  pub fn path(&self) -> PathBuf {
    PathBuf::from(self.handle.path())
  }

  /// `ImageStore.get(reference:pull:)`. Swift's `pull` defaults to `false`.
  pub async fn get(&self, reference: &str, pull: bool) -> Result<Image, Error> {
    platform::awaiting(
      |completion| self.handle.get(reference, pull, completion),
      format!("get {reference}"),
    )
    .map(|result| Image { handle: result.image() })
    .await
  }

  /// `ImageStore.getOrNil(reference:)`: the image, or `None` if the store
  /// has no image by that reference.
  pub async fn get_or_nil(&self, reference: &str) -> Result<Option<Image>, Error> {
    platform::awaiting(
      |completion| self.handle.get_or_nil(reference, completion),
      format!("get {reference}"),
    )
    .map(|result| result.is_some().then(|| Image { handle: result.image() }))
    .await
  }

  /// `ImageStore.list()`.
  pub async fn list(&self) -> Result<Vec<Image>, Error> {
    platform::awaiting(|completion| self.handle.list(completion), "list images")
      .map(|result| images(&result))
      .await
  }

  /// `ImageStore.delete(reference:performCleanup:)`. Swift's
  /// `performCleanup` defaults to `false`.
  pub async fn delete(&self, reference: &str, perform_cleanup: bool) -> Result<(), Error> {
    platform::awaiting(
      |completion| self.handle.delete(reference, perform_cleanup, completion),
      format!("delete {reference}"),
    )
    .map(drop)
    .await
  }

  /// `ImageStore.tag(existing:new:)`.
  pub async fn tag(&self, existing: &str, new: &str) -> Result<Image, Error> {
    platform::awaiting(
      |completion| self.handle.tag(existing, new, completion),
      format!("tag {existing} as {new}"),
    )
    .map(|result| Image { handle: result.image() })
    .await
  }

  /// `ImageStore.pull(reference:platform:insecure:auth:progress:maxConcurrentDownloads:)`.
  pub async fn pull(&self, reference: &str, options: PullOptions) -> Result<Image, Error> {
    let (has_platform, platform) = containerization_oci::image::Platform::crossing(options.platform.as_ref());
    let auth = containerization_oci::client::Authentication::crossing(options.auth.as_ref())?;

    platform::progressing(options.progress, |progress| {
      platform::awaiting(
        |completion| {
          self.handle.pull(
            reference,
            has_platform,
            platform,
            options.insecure,
            auth,
            progress,
            options.max_concurrent_downloads,
            completion,
          )
        },
        format!("pull {reference}"),
      )
    })
    .map(|result| Image { handle: result.image() })
    .await
  }

  /// `ImageStore.platforms(reference:insecure:auth:)`: the platforms an image
  /// runs on, read from the store's index when it has the image and from the
  /// registry otherwise, without pulling layers.
  pub async fn platforms(
    &self,
    reference: &str,
    options: PlatformsOptions,
  ) -> Result<Vec<containerization_oci::image::Platform>, Error> {
    let auth = containerization_oci::client::Authentication::crossing(options.auth.as_ref())?;

    platform::awaiting(
      |completion| {
        self
          .handle
          .platforms(reference, options.insecure, auth, completion)
      },
      format!("read the platforms of {reference}"),
    )
    .map(|result| result.platforms())
    .await
  }

  /// `ImageStore.push(reference:platform:insecure:auth:progress:)`.
  pub async fn push(&self, reference: &str, options: PushOptions) -> Result<(), Error> {
    let (has_platform, platform) = containerization_oci::image::Platform::crossing(options.platform.as_ref());
    let auth = containerization_oci::client::Authentication::crossing(options.auth.as_ref())?;

    platform::progressing(options.progress, |progress| {
      platform::awaiting(
        |completion| {
          self.handle.push(
            reference,
            has_platform,
            platform,
            options.insecure,
            auth,
            progress,
            completion,
          )
        },
        format!("push {reference}"),
      )
    })
    .map(drop)
    .await
  }

  /// `ImageStore.push(references:platform:insecure:auth:maxConcurrentUploads:progress:)`.
  /// Rust has no overloading, and the suffix tells it apart from
  /// [`Self::push`].
  pub async fn push_references(&self, references: &[&str], options: PushReferencesOptions) -> Result<(), Error> {
    let (has_platform, platform) = containerization_oci::image::Platform::crossing(options.platform.as_ref());
    let auth = containerization_oci::client::Authentication::crossing(options.auth.as_ref())?;

    platform::progressing(options.progress, |progress| {
      platform::awaiting(
        |completion| {
          self.handle.push_references(
            strings(references),
            has_platform,
            platform,
            options.insecure,
            auth,
            options.max_concurrent_uploads,
            progress,
            completion,
          )
        },
        format!("push {}", references.join(", ")),
      )
    })
    .map(drop)
    .await
  }

  /// `ImageStore.getInitImage(reference:auth:progress:)`.
  pub async fn get_init_image(&self, reference: &str, options: GetInitImageOptions) -> Result<InitImage, Error> {
    let auth = containerization_oci::client::Authentication::crossing(options.auth.as_ref())?;

    platform::progressing(options.progress, |progress| {
      platform::awaiting(
        |completion| {
          self
            .handle
            .get_init_image(reference, auth, progress, completion)
        },
        format!("get init image {reference}"),
      )
    })
    .map(|result| InitImage {
      handle: result.init_image(),
    })
    .await
  }

  /// `ImageStore.save(references:out:platform:)`. Swift's `platform`
  /// defaults to `nil`.
  pub async fn save(
    &self,
    references: &[&str],
    out: &Path,
    platform: Option<&containerization_oci::image::Platform>,
  ) -> Result<(), Error> {
    let (has_platform, platform) = containerization_oci::image::Platform::crossing(platform);
    let path = platform::path(out)?;

    platform::awaiting(
      |completion| {
        self
          .handle
          .save(strings(references), path, has_platform, platform, completion)
      },
      format!("save {} to {}", references.join(", "), out.display()),
    )
    .map(drop)
    .await
  }

  /// `ImageStore.create(description:)`.
  pub async fn create(&self, description: &Description) -> Result<Image, Error> {
    platform::awaiting(
      |completion| self.handle.create(description.clone(), completion),
      format!("create {}", description.reference),
    )
    .map(|result| Image { handle: result.image() })
    .await
  }

  /// `ImageStore.load(from:progress:)`. Swift's `progress` defaults to
  /// `nil`.
  pub async fn load(
    &self,
    directory: &Path,
    progress: Option<containerization_extras::ProgressHandler>,
  ) -> Result<Vec<Image>, Error> {
    let path = platform::path(directory)?;

    platform::progressing(progress, |progress| {
      platform::awaiting(
        |completion| self.handle.load(path, progress, completion),
        format!("load images from {}", directory.display()),
      )
    })
    .map(|result| images(&result))
    .await
  }

  /// `ImageStore.load(from:as:platform:progress:)`, which imports the one
  /// image in an OCI Image Layout directory and stores it under `reference`,
  /// replacing any image already stored there.
  ///
  /// Unlike [`Self::load`], it ignores the names in the layout and takes
  /// every blob from the layout, never from the content store, so an
  /// untrusted layout can't replace another image or use another image's
  /// layers. Swift throws a `ContainerizationError` with code
  /// `invalidArgument` if the layout doesn't hold exactly one image.
  pub async fn load_as(&self, directory: &Path, reference: &str, options: LoadAsOptions) -> Result<Image, Error> {
    let path = platform::path(directory)?;
    let (has_platform, platform) = containerization_oci::image::Platform::crossing(options.platform.as_ref());

    platform::progressing(options.progress, |progress| {
      platform::awaiting(
        |completion| {
          self
            .handle
            .load_as(path, reference, has_platform, platform, progress, completion)
        },
        format!("load {reference} from {}", directory.display()),
      )
    })
    .map(|result| Image { handle: result.image() })
    .await
  }

  /// `ImageStore.cleanUpOrphanedBlobs()`, which returns the names of the blobs it
  /// deleted and the bytes it freed.
  pub async fn clean_up_orphaned_blobs(&self) -> Result<(Vec<String>, u64), Error> {
    platform::awaiting(
      |completion| self.handle.clean_up_orphaned_blobs(completion),
      "clean up orphaned blobs",
    )
    .map(|result| (result.strings(), result.uint64()))
    .await
  }

  /// `ImageStore.calculateOrphanedBlobsSize()`.
  pub async fn calculate_orphaned_blobs_size(&self) -> Result<u64, Error> {
    platform::awaiting(
      |completion| self.handle.calculate_orphaned_blobs_size(completion),
      "size orphaned blobs",
    )
    .map(|result| result.uint64())
    .await
  }
}

/// Returns the `[Image]` that a result holds.
fn images(result: &ffi::CzResult) -> Vec<Image> {
  let images = result.images();

  (0..images.len())
    .map(|index| Image {
      handle: images.at(index),
    })
    .collect()
}
