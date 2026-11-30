//! What ContainerizationIO's read streams share with Swift: the error they
//! throw, and the test that Rust's constants match Swift's.

use crate::bridge::ffi;
use crate::containerization_io::read_stream;
use std::path::PathBuf;

impl ffi::CzResult {
  /// The `ReadStream.Error` a result holds.
  pub(crate) fn read_stream_error(&self) -> read_stream::Error {
    match self.read_stream_error_kind() {
      ffi::ReadStreamErrorKind::FailedToCreateStream => read_stream::Error::FailedToCreateStream,
      ffi::ReadStreamErrorKind::NoSuchFileOrDirectory => {
        read_stream::Error::NoSuchFileOrDirectory(PathBuf::from(self.read_stream_error_path()))
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use crate::bridge::ffi;
  use crate::containerization_io;

  #[test]
  fn copies_swifts_read_stream_buffer_size() {
    assert_eq!(
      ffi::cz_read_stream_buffer_size() as usize,
      containerization_io::ReadStream::BUFFER_SIZE
    );
  }
}
