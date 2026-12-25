//! The crate's error type, and the Swift errors it wraps.

use crate::containerization::process;
use crate::containerization_archive;
use crate::containerization_error;
use crate::containerization_ext4;
use crate::containerization_ext4::ext4;
use crate::containerization_extras;
use crate::containerization_extras::address;
use crate::containerization_io;
use crate::containerization_oci::client;
use crate::containerization_oci::client::registry_client;
use crate::containerization_os;
use crate::containerization_os::file_descriptor_ops;
use crate::containerization_os::volume_subpath;
use std::fmt;
use std::io;

/// The error returned by every fallible call in this crate.
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Error {
  /// Swift threw an error.
  Swift {
    /// The attempted operation, such as `pull docker.io/library/alpine:3`.
    action: String,
    /// The thrown error.
    error: SwiftError,
  },
  /// The call failed without a Swift error. Either a Rust closure returned this
  /// error, a value couldn't be converted between Rust and Swift, a string
  /// didn't match any case of a Swift enum, or Swift ended the call without a
  /// result.
  Failed {
    /// The attempted operation, such as `pass the path /tmp/x to Swift`.
    action: String,
    /// The reason for the failure.
    message: String,
  },
  /// The call was not attempted, because Containerization runs only on
  /// macOS.
  Unavailable {
    /// The requested operation.
    action: String,
    /// The reason it is unavailable.
    message: String,
  },
}

impl Error {
  /// Creates an [`Error::Failed`]. Return it from a closure passed to Swift to
  /// fail the call.
  pub fn failed(action: impl Into<String>, message: impl fmt::Display) -> Self {
    Self::Failed {
      action: action.into(),
      message: message.to_string(),
    }
  }

  /// Creates an [`Error::Unavailable`].
  #[cfg_attr(target_os = "macos", allow(dead_code))]
  pub(crate) fn unavailable(action: impl Into<String>, message: impl fmt::Display) -> Self {
    Self::Unavailable {
      action: action.into(),
      message: message.to_string(),
    }
  }

  /// The attempted operation, for callers that format their own message.
  pub fn action(&self) -> &str {
    match self {
      Self::Swift { action, .. } | Self::Failed { action, .. } | Self::Unavailable { action, .. } => action,
    }
  }

  /// `ContainerizationError.isCode(_:)`. Returns `false` for any error other
  /// than a `ContainerizationError`.
  pub fn is_code(&self, code: containerization_error::Code) -> bool {
    matches!(
      self,
      Self::Swift { error: SwiftError::Containerization(error), .. } if error.is_code(code)
    )
  }
}

impl fmt::Display for Error {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::Swift { action, error } => write!(formatter, "could not {action}: {error}"),
      Self::Failed { action, message } => write!(formatter, "could not {action}: {message}"),
      Self::Unavailable { action, message } => write!(formatter, "cannot {action}: {message}"),
    }
  }
}

impl std::error::Error for Error {}

/// An error thrown by Swift, with a variant for each bound error type. Its
/// [`fmt::Display`] is Swift's `description`.
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum SwiftError {
  /// A `ContainerizationError`.
  Containerization(containerization_error::ContainerizationError),
  /// A `FileDescriptorOps.Error`.
  FileDescriptorOps(file_descriptor_ops::Error),
  /// A `VolumeSubpath.Error`.
  VolumeSubpath(volume_subpath::Error),
  /// A `RegistryClient.Error`.
  RegistryClient(registry_client::Error),
  /// An `ArchiveError`.
  Archive(containerization_archive::ArchiveError),
  /// A `LibArchiveError`.
  LibArchive(containerization_archive::LibArchiveError),
  /// An `EXT4.Error`.
  EXT4(ext4::Error),
  /// An `EXT4.PathIOError`.
  PathIO(ext4::PathIOError),
  /// An `EXT4.Formatter.Error`.
  Formatter(ext4::formatter::Error),
  /// An `EXT4.FileXattrsState.Error`.
  FileXattrsState(ext4::file_xattrs_state::Error),
  /// An `UnpackError`.
  Unpack(containerization_ext4::UnpackError),
  /// An `AddressError`.
  Address(address::AddressError),
  /// A `CIDR.Error`.
  CIDR(address::cidr::Error),
  /// A `BasicAuthentication.Error`.
  BasicAuthentication(client::authentication::Error),
  /// A `KeychainHelper.Error`.
  KeychainHelper(client::keychain_helper::Error),
  /// A `KeychainQuery.Error`.
  KeychainQuery(containerization_os::keychain::keychain_query::Error),
  /// A `ReadStream.Error`.
  ReadStream(containerization_io::read_stream::Error),
  /// A `File.Error`.
  File(containerization_os::file::Error),
  /// A `Terminal.Error`.
  Terminal(containerization_os::terminal::Error),
  /// A `SignalError`.
  Signal(process::SignalError),
  /// A `CapabilityParsingError`.
  CapabilityParsing(containerization_os::linux::CapabilityParsingError),
  /// An `AllocatorError`.
  Allocator(containerization_extras::AllocatorError),
  /// A `UnixType.Error`.
  UnixType(containerization_os::unix_type::Error),
  /// A `SocketError`.
  Socket(containerization_os::SocketError),
  /// Foundation's `POSIXError`.
  POSIX(POSIXError),
  /// The description of an error whose type isn't bound, such as one from
  /// Foundation or SwiftNIO.
  Other(String),
}

impl fmt::Display for SwiftError {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::Containerization(error) => error.fmt(formatter),
      Self::FileDescriptorOps(error) => error.fmt(formatter),
      Self::VolumeSubpath(error) => error.fmt(formatter),
      Self::RegistryClient(error) => error.fmt(formatter),
      Self::Archive(error) => error.fmt(formatter),
      Self::LibArchive(error) => error.fmt(formatter),
      Self::EXT4(error) => error.fmt(formatter),
      Self::PathIO(error) => error.fmt(formatter),
      Self::Formatter(error) => error.fmt(formatter),
      Self::FileXattrsState(error) => error.fmt(formatter),
      Self::Unpack(error) => error.fmt(formatter),
      Self::Address(error) => error.fmt(formatter),
      Self::CIDR(error) => error.fmt(formatter),
      Self::BasicAuthentication(error) => error.fmt(formatter),
      Self::KeychainHelper(error) => error.fmt(formatter),
      Self::KeychainQuery(error) => error.fmt(formatter),
      Self::ReadStream(error) => error.fmt(formatter),
      Self::File(error) => error.fmt(formatter),
      Self::Terminal(error) => error.fmt(formatter),
      Self::Signal(error) => error.fmt(formatter),
      Self::CapabilityParsing(error) => error.fmt(formatter),
      Self::Allocator(error) => error.fmt(formatter),
      Self::UnixType(error) => error.fmt(formatter),
      Self::Socket(error) => error.fmt(formatter),
      Self::POSIX(error) => error.fmt(formatter),
      Self::Other(description) => formatter.write_str(description),
    }
  }
}

impl std::error::Error for SwiftError {}

/// Foundation's `POSIXError`. Its [`fmt::Display`] is Swift's `description`,
/// which has the format of the bridged `NSError`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct POSIXError {
  /// The `errno`, which is the `rawValue` of the `POSIXErrorCode`.
  pub code: i32,
}

impl fmt::Display for POSIXError {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    // `io::Error` appends a suffix to the `strerror` message.
    let described = io::Error::from_raw_os_error(self.code).to_string();
    let message = described
      .strip_suffix(&format!(" (os error {})", self.code))
      .unwrap_or(&described);

    write!(
      formatter,
      "Error Domain=NSPOSIXErrorDomain Code={} \"{message}\"",
      self.code
    )
  }
}

impl std::error::Error for POSIXError {}

/// Formats a string like Swift's `debugDescription`, which Swift uses for the
/// string fields of a type that isn't `CustomStringConvertible`.
pub(crate) struct SwiftQuoted<'a>(pub(crate) &'a str);

impl fmt::Display for SwiftQuoted<'_> {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter.write_str("\"")?;
    for character in self.0.chars() {
      match character {
        '\0' => formatter.write_str("\\0")?,
        '\t' => formatter.write_str("\\t")?,
        '\n' => formatter.write_str("\\n")?,
        '\r' => formatter.write_str("\\r")?,
        '"' | '\'' | '\\' => write!(formatter, "\\{character}")?,
        control if control.is_control() => write!(formatter, "\\u{{{:x}}}", u32::from(control))?,
        printable => write!(formatter, "{printable}")?,
      }
    }
    formatter.write_str("\"")
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn swift(action: &str, error: SwiftError) -> Error {
    Error::Swift {
      action: action.to_string(),
      error,
    }
  }

  fn other(description: &str) -> SwiftError {
    SwiftError::Other(description.to_string())
  }

  #[test]
  fn display() {
    assert_eq!(
      Error::failed("boot session-one", "no kernel at /nowhere").to_string(),
      "could not boot session-one: no kernel at /nowhere"
    );
    assert_eq!(
      Error::unavailable("read the image store", "it has never been provisioned").to_string(),
      "cannot read the image store: it has never been provisioned"
    );
    assert_eq!(
      swift("get alpine", other("timed out")).to_string(),
      "could not get alpine: timed out"
    );
    assert_eq!(
      swift(
        "open config.json",
        SwiftError::FileDescriptorOps(file_descriptor_ops::Error::Conflict(
          file_descriptor_ops::EntryType::Directory,
        )),
      )
      .to_string(),
      "could not open config.json: a directory entry is in the way of a file descriptor operation"
    );
  }

  #[test]
  fn action() {
    assert_eq!(Error::failed("boot session-one", "nope").action(), "boot session-one");
    assert_eq!(swift("get alpine", other("nope")).action(), "get alpine");
  }

  #[test]
  fn is_code() {
    let not_found = containerization_error::Code::NotFound;
    let error = swift(
      "get alpine",
      SwiftError::Containerization(containerization_error::ContainerizationError {
        code: not_found,
        message: "not found".to_string(),
        cause: None,
      }),
    );

    assert!(error.is_code(not_found));
    assert!(!error.is_code(containerization_error::Code::Exists));
    assert!(!Error::failed("get alpine", "not found").is_code(not_found));
    assert!(!swift("get alpine", other("notFound")).is_code(not_found));
    assert!(!Error::unavailable("get alpine", "not on macOS").is_code(not_found));
  }
}
