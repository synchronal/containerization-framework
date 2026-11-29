use std::fmt;

/// `SocketError`, which Containerization throws from a Unix socket relay. Its
/// [`fmt::Display`] is Swift's `description`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SocketError {
  Closed,
  AcceptStreamExists,
  /// The operation.
  InvalidOperationOnSocket(String),
  MissingBaseAddress,
  WithErrno {
    message: String,
    errno: i32,
  },
  InvalidFileDescriptor,
}

impl fmt::Display for SocketError {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::Closed => formatter.write_str("socket: closed"),
      Self::AcceptStreamExists => formatter.write_str("accept stream already exists"),
      Self::InvalidOperationOnSocket(operation) => {
        write!(formatter, "socket: invalid operation on socket '{operation}'")
      }
      Self::MissingBaseAddress => formatter.write_str("socket: missing base address"),
      Self::WithErrno { message, .. } => write!(formatter, "socket: error {message}"),
      Self::InvalidFileDescriptor => formatter.write_str("socket: invalid file descriptor received"),
    }
  }
}

impl std::error::Error for SocketError {}
