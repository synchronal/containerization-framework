//! `UnixType`'s [`Error`], thrown when the path of a Unix socket relay is too
//! long. `UnixType` itself isn't bound.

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
