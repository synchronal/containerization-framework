//! Images, the store they are kept in, and unpacking them into a root
//! filesystem, once per container or once per image as a snapshot. `Image` is
//! here, with its nested `Image.Description`.

mod ext4_unpacker;
pub mod image_store;
mod init_image;
mod kernel_image;
pub mod snapshot_manager;

pub use self::ext4_unpacker::EXT4Unpacker;
pub use self::image_store::ImageStore;
pub use self::init_image::InitImage;
pub use self::kernel_image::KernelImage;
pub use self::snapshot_manager::SnapshotManager;

use crate::containerization_oci;
use crate::error::Error;
use crate::platform;
use crate::platform::ffi;

/// `Image.Description`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Description {
  pub reference: String,
  pub descriptor: containerization_oci::image::Descriptor,
}

impl Description {
  /// `Image.Description(reference:descriptor:)`.
  pub fn new(reference: impl Into<String>, descriptor: containerization_oci::image::Descriptor) -> Self {
    Self {
      reference: reference.into(),
      descriptor,
    }
  }

  /// `Image.Description.digest`, the descriptor's digest.
  pub fn digest(&self) -> &str {
    &self.descriptor.digest
  }

  /// `Image.Description.mediaType`, the descriptor's media type.
  pub fn media_type(&self) -> &str {
    &self.descriptor.media_type
  }
}

/// Names a platform in an error's action without asking Swift for its
/// description.
fn platform_name(platform: &containerization_oci::image::Platform) -> String {
  format!("{}/{}", platform.os, platform.architecture)
}

/// `Image`.
pub struct Image {
  pub(crate) handle: ffi::CzImage,
}

opaque_debug!(Image);

// Swift's `Image` is `Sendable`.
unsafe impl Send for Image {}
unsafe impl Sync for Image {}

impl Image {
  /// `Image(description:contentStore:)`.
  pub fn new(description: &Description, content_store: &containerization_oci::content::LocalContentStore) -> Self {
    Self {
      handle: content_store.handle.image(description.clone()),
    }
  }

  /// `Image.reference`.
  pub fn reference(&self) -> String {
    self.handle.reference()
  }

  /// `Image.digest`.
  pub fn digest(&self) -> String {
    self.handle.digest()
  }

  /// `Image.mediaType`.
  pub fn media_type(&self) -> String {
    self.handle.media_type()
  }

  /// `Image.description`.
  pub fn description(&self) -> Description {
    Description::new(self.reference(), self.descriptor())
  }

  /// `Image.descriptor`.
  pub fn descriptor(&self) -> containerization_oci::image::Descriptor {
    self.handle.descriptor().descriptor()
  }

  /// `Image.index()`.
  pub async fn index(&self) -> Result<containerization_oci::image::Index, Error> {
    platform::awaiting(
      |completion| self.handle.index(completion),
      format!("read the index of {}", self.reference()),
    )
    .map(|result| result.index())
    .await
  }

  /// `Image.manifest(for:)`.
  pub async fn manifest(
    &self,
    for_platform: &containerization_oci::image::Platform,
  ) -> Result<containerization_oci::image::Manifest, Error> {
    platform::awaiting(
      |completion| self.handle.manifest(for_platform.clone(), completion),
      format!(
        "read the manifest of {} for {}",
        self.reference(),
        platform_name(for_platform)
      ),
    )
    .map(|result| result.manifest())
    .await
  }

  /// `Image.descriptor(for:)`. Rust has no overloading, so the suffix names
  /// the argument label that tells it apart from [`Self::descriptor`].
  pub async fn descriptor_for(
    &self,
    for_platform: &containerization_oci::image::Platform,
  ) -> Result<containerization_oci::image::Descriptor, Error> {
    platform::awaiting(
      |completion| self.handle.descriptor_for(for_platform.clone(), completion),
      format!(
        "find the manifest of {} for {}",
        self.reference(),
        platform_name(for_platform)
      ),
    )
    .map(|result| result.descriptor())
    .await
  }

  /// `Image.config(for:)`.
  pub async fn config(
    &self,
    for_platform: &containerization_oci::image::Platform,
  ) -> Result<containerization_oci::image::Image, Error> {
    platform::awaiting(
      |completion| self.handle.config(for_platform.clone(), completion),
      format!(
        "read the config of {} for {}",
        self.reference(),
        platform_name(for_platform)
      ),
    )
    .map(|result| result.oci_image())
    .await
  }

  /// `Image.referencedDigests()`.
  pub async fn referenced_digests(&self) -> Result<Vec<String>, Error> {
    platform::awaiting(
      |completion| self.handle.referenced_digests(completion),
      format!("list what {} is made of", self.reference()),
    )
    .map(|result| result.strings())
    .await
  }

  /// `Image.getContent(digest:)`.
  pub async fn get_content(&self, digest: &str) -> Result<containerization_oci::content::Content, Error> {
    platform::awaiting(
      |completion| self.handle.get_content(digest, completion),
      format!("get {digest} from {}", self.reference()),
    )
    .map(|result| containerization_oci::content::Content {
      handle: result.content(),
    })
    .await
  }
}

/// Swift's `Image` is a struct, so a copy names the same image in the same
/// content store.
impl Clone for Image {
  fn clone(&self) -> Self {
    Self {
      handle: self.handle.duplicate(),
    }
  }
}
