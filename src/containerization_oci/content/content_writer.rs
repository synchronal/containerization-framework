use crate::error::Error;
use crate::platform;
use crate::platform::ffi;
use std::path::Path;

/// `ContentWriter`.
pub struct ContentWriter {
  handle: ffi::CzContentWriter,
}

opaque_debug!(ContentWriter);

// Swift's `ContentWriter` holds only its directory and an encoder. Rust's isn't
// `Sync`, so one call runs at a time.
unsafe impl Send for ContentWriter {}

impl ContentWriter {
  /// `ContentWriter(for:)`.
  pub fn new(base: &Path) -> Result<Self, Error> {
    let result = platform::get(
      ffi::cz_content_writer_new(platform::path(base)?),
      format!("write content into {}", base.display()),
    )?;

    Ok(Self {
      handle: result.content_writer(),
    })
  }

  /// `ContentWriter.write(_:)`: the size, and the digest as its
  /// `digestString`, `sha256:<hex>`.
  pub fn write(&self, data: &[u8]) -> Result<(i64, String), Error> {
    platform::get(self.handle.write(data.to_vec()), "write data as content").map(|result| written(&result))
  }

  /// `ContentWriter.create(from:)`: the size, and the digest as its
  /// `digestString`, `sha256:<hex>`. The generic `create(from:)`, which
  /// encodes a value as JSON, isn't bound: serialize it and [`Self::write`]
  /// it instead.
  pub fn create(&self, from: &Path) -> Result<(i64, String), Error> {
    platform::get(
      self.handle.create(platform::path(from)?),
      format!("write {} as content", from.display()),
    )
    .map(|result| written(&result))
  }

  /// `ContentWriter.copy(from:destination:)`: the size, and the digest as its
  /// `digestString`. It fails if `destination` exists.
  pub fn copy(from: &Path, destination: &Path) -> Result<(i64, String), Error> {
    platform::get(
      ffi::cz_content_writer_copy(platform::path(from)?, platform::path(destination)?),
      format!("copy {} to {}", from.display(), destination.display()),
    )
    .map(|result| written(&result))
  }
}

fn written(result: &ffi::CzResult) -> (i64, String) {
  (result.written_size(), result.written_digest())
}
