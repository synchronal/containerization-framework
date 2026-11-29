use std::fmt;

/// `SignalError`. Its [`fmt::Display`] is Swift's `description`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SignalError {
  /// The signal's name.
  InvalidSignal(String),
}

impl fmt::Display for SignalError {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::InvalidSignal(signal) => write!(formatter, "invalid signal: {signal}"),
    }
  }
}

impl std::error::Error for SignalError {}
