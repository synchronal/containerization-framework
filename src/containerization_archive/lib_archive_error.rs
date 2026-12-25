use super::ArchiveError;
use crate::error::SwiftQuoted;
use std::fmt;

/// `LibArchiveError`, an [`ArchiveError`] with libarchive's error description.
/// The Swift type isn't `CustomStringConvertible`, so [`fmt::Display`] matches
/// the default string that Swift prints for the struct.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LibArchiveError {
  pub source: ArchiveError,
  pub description: String,
}

impl fmt::Display for LibArchiveError {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(
      formatter,
      "LibArchiveError(source: {}, description: {})",
      self.source,
      SwiftQuoted(&self.description)
    )
  }
}

impl std::error::Error for LibArchiveError {}
