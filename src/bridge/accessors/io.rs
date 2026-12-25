//! The reader for ContainerizationIO's `ReadStream.Error`.

use crate::bridge::ffi;
use crate::containerization_io::read_stream;
use std::path::PathBuf;

impl ffi::CzResult {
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
  fn buffer_size_matches_swift() {
    assert_eq!(
      ffi::cz_read_stream_buffer_size() as usize,
      containerization_io::ReadStream::BUFFER_SIZE
    );
  }
}
