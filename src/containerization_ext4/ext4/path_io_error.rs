use std::fmt;

/// `EXT4.PathIOError`. Each variant contains the path. Its [`fmt::Display`] is
/// Swift's `description`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PathIOError {
  NotFound(String),
  NotAFile(String),
  IsDirectory(String),
  NotADirectory(String),
  SymlinkLoop(String),
  InvalidPath(String),
}

impl fmt::Display for PathIOError {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::NotFound(path) => write!(formatter, "no such file or directory: {path}"),
      Self::NotAFile(path) => write!(formatter, "not a regular file: {path}"),
      Self::IsDirectory(path) => write!(formatter, "is a directory: {path}"),
      Self::NotADirectory(path) => write!(formatter, "not a directory: {path}"),
      Self::SymlinkLoop(path) => write!(formatter, "symlink loop while resolving: {path}"),
      Self::InvalidPath(path) => write!(formatter, "invalid path: {path}"),
    }
  }
}

impl std::error::Error for PathIOError {}
