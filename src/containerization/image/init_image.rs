use super::Image;
use super::ImageStore;
use crate::containerization::container;
use crate::containerization::vm;
use crate::containerization_oci;
use crate::error::Error;
use crate::platform;
use crate::platform::ffi;
use std::collections::BTreeMap;
use std::path::Path;

/// `InitImage`.
pub struct InitImage {
  pub(crate) handle: ffi::CzInitImage,
}

opaque_debug!(InitImage);

// Swift's `InitImage` is `Sendable`.
unsafe impl Send for InitImage {}
unsafe impl Sync for InitImage {}

impl InitImage {
  /// `InitImage(image:)`.
  pub fn new(image: &Image) -> Self {
    Self {
      handle: image.handle.init_image(),
    }
  }

  /// `InitImage.create(reference:rootfs:platform:labels:imageStore:contentStore:)`.
  /// `rootfs` is a `.tar.gz` file. Swift's `labels` defaults to `[:]`.
  pub async fn create(
    reference: &str,
    rootfs: &Path,
    platform: &containerization_oci::image::Platform,
    labels: &BTreeMap<String, String>,
    image_store: &ImageStore,
    content_store: &containerization_oci::content::LocalContentStore,
  ) -> Result<Self, Error> {
    let rootfs = platform::path(rootfs)?;

    platform::awaiting(
      |completion| {
        image_store.handle.create_init_image(
          reference,
          rootfs,
          platform.clone(),
          labels.keys().cloned().collect(),
          labels.values().cloned().collect(),
          content_store.handle.duplicate(),
          completion,
        )
      },
      format!("create init image {reference}"),
    )
    .map(|outcome| Self {
      handle: outcome.init_image(),
    })
    .await
  }

  /// `InitImage.name`.
  pub fn name(&self) -> String {
    self.handle.name()
  }

  /// `InitImage.initBlock(at:for:)`.
  pub async fn init_block(&self, at: &Path, platform: vm::SystemPlatform) -> Result<container::Mount, Error> {
    let path = platform::path(at)?;

    platform::awaiting(
      |completion| self.handle.init_block(path, platform, completion),
      format!("unpack {} to {}", self.name(), at.display()),
    )
    .map(|outcome| outcome.mount())
    .await
  }
}

/// Swift's `InitImage` is a struct, so a copy names the same image.
impl Clone for InitImage {
  fn clone(&self) -> Self {
    Self {
      handle: self.handle.duplicate(),
    }
  }
}
