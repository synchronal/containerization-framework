//! Containerization's `ContainerizationError` module.
//!
//! A thrown `ContainerizationError` reaches Rust as
//! [`SwiftError::Containerization`](crate::error::SwiftError::Containerization).

use crate::error::SwiftError;
use crate::platform::ffi;
use std::fmt;
use std::hash;

/// `ContainerizationError`. Its [`fmt::Display`] is Swift's `description`.
/// Like Swift's, its equality and hash use only the code and message.
#[derive(Clone, Debug)]
pub struct ContainerizationError {
  pub code: Code,
  pub message: String,
  /// The error that led to this one.
  pub cause: Option<Box<SwiftError>>,
}

impl ContainerizationError {
  /// `isCode(_:)`.
  pub fn is_code(&self, code: Code) -> bool {
    self.code == code
  }
}

impl PartialEq for ContainerizationError {
  fn eq(&self, other: &Self) -> bool {
    self.code == other.code && self.message == other.message
  }
}

impl Eq for ContainerizationError {}

impl hash::Hash for ContainerizationError {
  fn hash<H: hash::Hasher>(&self, hasher: &mut H) {
    self.code.hash(hasher);
    self.message.hash(hasher);
  }
}

impl fmt::Display for ContainerizationError {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match &self.cause {
      None => write!(formatter, "{}: \"{}\"", self.code, self.message),
      Some(cause) => write!(formatter, "{}: \"{}\" (cause: \"{cause}\")", self.code, self.message),
    }
  }
}

impl std::error::Error for ContainerizationError {}

/// `ContainerizationError.Code`. Its [`fmt::Display`] is Swift's
/// `description`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Code {
  Unknown,
  InvalidArgument,
  InternalError,
  Exists,
  NotFound,
  Cancelled,
  InvalidState,
  Empty,
  Timeout,
  Unsupported,
  Interrupted,
}

same_variants!(
  Code,
  ffi::ContainerizationErrorCode {
    Unknown,
    InvalidArgument,
    InternalError,
    Exists,
    NotFound,
    Cancelled,
    InvalidState,
    Empty,
    Timeout,
    Unsupported,
    Interrupted,
  }
);

impl Code {
  fn description(self) -> &'static str {
    match self {
      Self::Unknown => "unknown",
      Self::InvalidArgument => "invalidArgument",
      Self::InternalError => "internalError",
      Self::Exists => "exists",
      Self::NotFound => "notFound",
      Self::Cancelled => "cancelled",
      Self::InvalidState => "invalidState",
      Self::Empty => "empty",
      Self::Timeout => "timeout",
      Self::Unsupported => "unsupported",
      Self::Interrupted => "interrupted",
    }
  }
}

impl fmt::Display for Code {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter.write_str(self.description())
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn error(code: Code, message: &str, cause: Option<SwiftError>) -> ContainerizationError {
    ContainerizationError {
      code,
      message: message.to_string(),
      cause: cause.map(Box::new),
    }
  }

  #[test]
  fn display_matches_swift() {
    assert_eq!(
      error(Code::NotFound, "no image", None).to_string(),
      "notFound: \"no image\""
    );
    assert_eq!(
      error(
        Code::InternalError,
        "pull failed",
        Some(SwiftError::Other("timed out".to_string()))
      )
      .to_string(),
      "internalError: \"pull failed\" (cause: \"timed out\")"
    );
  }

  #[test]
  fn eq_ignores_cause() {
    let cause = Some(SwiftError::Other("timed out".to_string()));

    assert_eq!(error(Code::Timeout, "slow", cause), error(Code::Timeout, "slow", None));
    assert_ne!(error(Code::Timeout, "slow", None), error(Code::Cancelled, "slow", None));
    assert_ne!(error(Code::Timeout, "slow", None), error(Code::Timeout, "slower", None));
  }
}
