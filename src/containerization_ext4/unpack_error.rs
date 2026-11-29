use std::fmt;

/// `UnpackError`. Its [`fmt::Display`] is Swift's `description`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum UnpackError {
  /// The name.
  InvalidName(String),
  CircularLinks,
  /// The path.
  PathTraversal(String),
}

impl fmt::Display for UnpackError {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::InvalidName(name) => write!(formatter, "'{name}' is an invalid name"),
      Self::CircularLinks => formatter.write_str("circular links found"),
      Self::PathTraversal(path) => write!(formatter, "'{path}' attempts to traverse above the image root"),
    }
  }
}

impl std::error::Error for UnpackError {}
