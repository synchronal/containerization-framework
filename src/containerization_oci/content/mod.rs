//! Content-addressed blobs: [`Content`], its [`ParsedDigest`], the
//! [`LocalContentStore`], and the [`ContentWriter`].

mod content_writer;
mod local_content_store;
mod parsed_digest;

pub use self::content_writer::ContentWriter;
pub use self::local_content_store::LocalContentStore;
pub use self::parsed_digest::ParsedDigest;

use crate::error::Error;
use crate::platform;
use crate::platform::ffi;
use std::path::Path;
use std::path::PathBuf;

/// `Content`, which in Swift is a protocol that `LocalContent` conforms to.
/// Swift's generic `decode()` isn't bound. Decode [`Content::data`] instead.
///
/// Swift's `Content` is `Sendable`, but `LocalContent` seeks a shared file
/// handle before each read, so concurrent reads could use each other's
/// position. Rust's `Content` is therefore `Send` but not `Sync`.
///
/// ```compile_fail
/// # use containerization_framework as cfw;
/// let content = cfw::containerization_oci::content::Content::open("blob".as_ref())?;
/// std::thread::scope(|scope| {
///   scope.spawn(|| content.size());
/// });
/// # Ok::<(), cfw::Error>(())
/// ```
pub struct Content {
  pub(crate) handle: ffi::CzContent,
}

opaque_debug!(Content);

// Swift's `Content` is `Sendable`. Rust's `Content` isn't `Sync`, so calls
// never overlap.
unsafe impl Send for Content {}

impl Content {
  /// `LocalContent.maxDecodedSize`, the maximum size in bytes of the content
  /// that [`Content::data`] can read.
  pub const MAX_DECODED_SIZE: isize = 4 * 1024 * 1024;

  /// `LocalContent(path:)`, which reads the file at `path` without a store.
  pub fn open(path: &Path) -> Result<Self, Error> {
    platform::get(
      ffi::cz_local_content_open(platform::path(path)?),
      format!("open {} as content", path.display()),
    )
    .map(|result| Self {
      handle: result.content(),
    })
  }

  /// `Content.path`.
  pub fn path(&self) -> PathBuf {
    PathBuf::from(self.handle.path())
  }

  /// `Content.digest()`. Returns the digest's `digestString`, `sha256:<hex>`.
  pub fn digest(&self) -> Result<String, Error> {
    platform::get(self.handle.digest(), format!("digest {}", self.path().display())).map(|result| result.text())
  }

  /// `Content.size()`.
  pub fn size(&self) -> Result<u64, Error> {
    platform::get(self.handle.size(), format!("size {}", self.path().display())).map(|result| result.uint64())
  }

  /// `Content.data()`.
  pub fn data(&self) -> Result<Vec<u8>, Error> {
    platform::get(self.handle.data(), format!("read {}", self.path().display())).map(|result| result.bytes())
  }

  /// `Content.data(offset:length:)`.
  pub fn data_offset_length(&self, offset: u64, length: usize) -> Result<Option<Vec<u8>>, Error> {
    let result = platform::get(
      self.handle.data_offset_length(offset, length),
      format!("read {}", self.path().display()),
    )?;

    Ok(result.has_bytes().then(|| result.bytes()))
  }
}
