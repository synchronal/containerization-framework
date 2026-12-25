use std::os::fd::RawFd;
use std::path::PathBuf;

/// `BootLog`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BootLog {
  /// `BootLog.file(path:append:)`.
  File { path: PathBuf, append: bool },
  /// `BootLog.fileHandle(_:)`. Swift writes to a duplicate, so the caller still
  /// owns this descriptor. Reading a configuration back returns this
  /// descriptor, not the duplicate.
  FileHandle(RawFd),
}

impl BootLog {
  /// `BootLog.file(path:)`, with Swift's default of appending to the file.
  pub fn file(path: impl Into<PathBuf>) -> Self {
    Self::File {
      path: path.into(),
      append: true,
    }
  }
}
