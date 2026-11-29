//! `UnixType`'s [`Error`]. `UnixType` itself isn't bound: Containerization
//! throws its error when a Unix socket relay's path is too long.

use std::fmt;

/// `UnixType.Error`. Its [`fmt::Display`] is Swift's `description`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Error {
  /// The path.
  NameTooLong(String),
}

impl fmt::Display for Error {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::NameTooLong(name) => write!(formatter, "{name} is too long for a Unix Domain Socket path"),
    }
  }
}

impl std::error::Error for Error {}
