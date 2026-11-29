use std::fmt;

/// `CapabilityParsingError`. Its [`fmt::Display`] is Swift's `description`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CapabilityParsingError {
  /// The value.
  InvalidCapabilitySet(String),
  /// The value.
  InvalidCapabilityName(String),
}

impl fmt::Display for CapabilityParsingError {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::InvalidCapabilitySet(value) => write!(formatter, "invalid CapabilitySet value '{value}'"),
      Self::InvalidCapabilityName(value) => write!(formatter, "invalid CapabilityName '{value}'"),
    }
  }
}

impl std::error::Error for CapabilityParsingError {}
