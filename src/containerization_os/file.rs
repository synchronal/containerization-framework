//! `File`, and the [`Error`] it throws.

use super::FileInfo;
use crate::error;
use crate::platform;
use crate::platform::ffi;
use std::fmt;
use std::path::Path;

/// `File.Error`. Its [`fmt::Display`] is Swift's `description`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Error {
  Errno(i32),
}

impl fmt::Display for Error {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::Errno(code) => write!(formatter, "errno {code}"),
    }
  }
}

impl std::error::Error for Error {}

/// `File.info(_:)`, which doesn't follow a symlink at `path`.
pub fn info(path: &Path) -> Result<FileInfo, error::Error> {
  platform::outcome(
    ffi::cz_file_info(platform::path(path)?),
    format!("read {}'s file info", path.display()),
  )
  .map(|outcome| FileInfo {
    handle: outcome.file_info(),
  })
}
