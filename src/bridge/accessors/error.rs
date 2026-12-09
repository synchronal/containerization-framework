//! What a throwing call threw, as a `SwiftError`.

use crate::bridge::ffi;
use crate::containerization::process;
use crate::containerization_error;
use crate::containerization_oci::client;
use crate::containerization_os;
use crate::error::POSIXError;
use crate::error::SwiftError;

impl ffi::CzResult {
  /// The error a result holds.
  pub(crate) fn swift_error(&self) -> SwiftError {
    match self.error_type() {
      ffi::ErrorType::Containerization => SwiftError::Containerization(self.containerization_error()),
      ffi::ErrorType::FileDescriptorOps => SwiftError::FileDescriptorOps(self.file_descriptor_ops_error()),
      ffi::ErrorType::VolumeSubpath => SwiftError::VolumeSubpath(self.volume_subpath_error()),
      ffi::ErrorType::RegistryClient => SwiftError::RegistryClient(self.registry_client_error()),
      ffi::ErrorType::Archive => SwiftError::Archive(self.archive_error()),
      ffi::ErrorType::LibArchive => SwiftError::LibArchive(self.lib_archive_error()),
      ffi::ErrorType::EXT4 => SwiftError::EXT4(self.ext4_error()),
      ffi::ErrorType::PathIO => SwiftError::PathIO(self.path_io_error()),
      ffi::ErrorType::Formatter => SwiftError::Formatter(self.formatter_error()),
      ffi::ErrorType::FileXattrsState => SwiftError::FileXattrsState(self.file_xattrs_state_error()),
      ffi::ErrorType::Unpack => SwiftError::Unpack(self.unpack_error()),
      ffi::ErrorType::Address => SwiftError::Address(self.address_error()),
      ffi::ErrorType::CIDR => SwiftError::CIDR(self.cidr_error()),
      ffi::ErrorType::BasicAuthentication => {
        SwiftError::BasicAuthentication(client::authentication::Error::InvalidCredentials)
      }
      ffi::ErrorType::KeychainHelper => SwiftError::KeychainHelper(self.keychain_helper_error()),
      ffi::ErrorType::KeychainQuery => SwiftError::KeychainQuery(self.keychain_query_error()),
      ffi::ErrorType::ReadStream => SwiftError::ReadStream(self.read_stream_error()),
      ffi::ErrorType::File => SwiftError::File(containerization_os::file::Error::Errno(self.file_error_number())),
      ffi::ErrorType::Terminal => SwiftError::Terminal(containerization_os::terminal::Error::NotAPty),
      ffi::ErrorType::Signal => SwiftError::Signal(process::SignalError::InvalidSignal(self.signal_error_signal())),
      ffi::ErrorType::CapabilityParsing => SwiftError::CapabilityParsing(self.capability_parsing_error()),
      ffi::ErrorType::Allocator => SwiftError::Allocator(self.allocator_error()),
      ffi::ErrorType::UnixType => SwiftError::UnixType(containerization_os::unix_type::Error::NameTooLong(
        self.unix_type_error_name(),
      )),
      ffi::ErrorType::Socket => SwiftError::Socket(self.socket_error()),
      ffi::ErrorType::POSIX => SwiftError::POSIX(POSIXError {
        code: self.posix_error_code(),
      }),
      ffi::ErrorType::Other => SwiftError::Other(self.error_description()),
    }
  }

  fn containerization_error(&self) -> containerization_error::ContainerizationError {
    containerization_error::ContainerizationError {
      code: self.containerization_error_code().into(),
      message: self.containerization_error_message(),
      cause: self
        .containerization_error_cause()
        .optional(|cause| Box::new(cause.swift_error())),
    }
  }
}

#[cfg(test)]
mod tests {
  use crate::bridge::ffi;
  use crate::error::SwiftError;

  #[test]
  fn display_matches_swift() {
    let thrown = [
      ffi::cz_platform_parse("plan9/amd64"),
      ffi::cz_ipv4_address_parse("not an address"),
      ffi::cz_cidr_v4_parse("10.0.0.0/33"),
      ffi::cz_cidr_parse("not a cidr"),
      ffi::cz_capability_name_parse("CAP_NOTHING"),
      ffi::cz_capability_set_parse("nothing"),
      ffi::cz_signal_parse("SIGNOTHING"),
      ffi::cz_file_info("/nowhere/at/all"),
      ffi::cz_sysctl_by_name("no.such.sysctl"),
    ];

    for result in thrown {
      let message = result.error().expect("a thrown error");
      let error = result.thrown().swift_error();

      assert!(!matches!(error, SwiftError::Other(_)), "{error:?}");
      assert_eq!(error.to_string(), message);
    }
  }
}
