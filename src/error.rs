//! The error that every fallible call in this crate returns, and the Swift
//! errors it carries.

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

/// An error thrown by Swift, a failure without a Swift error, or a call made
/// off macOS.
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Error {
  /// Swift threw an error.
  Swift {
    /// What was attempted, such as `pull docker.io/library/alpine:3`.
    action: String,
    /// What Swift threw.
    error: SwiftError,
  },
  /// The call failed without a Swift error: a Rust closure returned this
  /// error, a value the call passed or returned could not cross between Rust
  /// and Swift, a string named none of a Swift enum's cases, or Swift ended
  /// the call without a result.
  Failed {
    /// What was attempted, such as `pass the path /tmp/x to Swift`.
    action: String,
    /// Why it failed.
    message: String,
  },
  /// The call was not attempted, because Containerization runs only on
  /// macOS.
  Unavailable {
    /// What would have been attempted.
    action: String,
    /// Why it could not be attempted.
    message: String,
  },
}

impl Error {
  /// A failure of `action`. A closure that Swift calls returns one of these
  /// to throw.
  pub fn failed(action: impl Into<String>, message: impl fmt::Display) -> Self {
    Self::Failed {
      action: action.into(),
      message: message.to_string(),
    }
  }

  /// A call that could not be attempted off macOS.
  #[cfg_attr(target_os = "macos", allow(dead_code))]
  pub(crate) fn unavailable(action: impl Into<String>, message: impl fmt::Display) -> Self {
    Self::Unavailable {
      action: action.into(),
      message: message.to_string(),
    }
  }

  /// What was attempted, for a caller rewording the failure.
  pub fn action(&self) -> &str {
    match self {
      Self::Swift { action, .. } | Self::Failed { action, .. } | Self::Unavailable { action, .. } => action,
    }
  }

  /// `ContainerizationError.isCode(_:)`: whether Swift threw a
  /// `ContainerizationError` with `code`.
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

/// An error that Swift threw, as the Rust value of its Swift type. Its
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
  /// An error of a type this crate doesn't bind, such as one from Foundation
  /// or SwiftNIO, as Swift describes it.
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
/// which is that of the `NSError` it bridges to.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct POSIXError {
  /// The `rawValue` of its `POSIXErrorCode`, which is the `errno`.
  pub code: i32,
}

impl fmt::Display for POSIXError {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    // `io::Error` describes an errno as `strerror` does, then adds its own
    // suffix.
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

/// A string quoted as Swift's `debugDescription` quotes it, as Swift prints
/// a string field of a value that isn't `CustomStringConvertible`.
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
