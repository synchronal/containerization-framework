//===----------------------------------------------------------------------===//
// Getters for the errors that Containerization throws.
//
// Rust reads the error's Swift type with `errorType`, and then that type's
// fields. The getters for each type are in the file that binds its module,
// except `ContainerizationError`'s, which are here. An error of any other type
// is passed as its description.
//===----------------------------------------------------------------------===//

import Containerization
import ContainerizationArchive
import ContainerizationEXT4
import ContainerizationError
import ContainerizationExtras
import ContainerizationIO
import ContainerizationOCI
import ContainerizationOS
import Foundation

extension CzResult {
  func errorType() -> ErrorType {
    switch value {
    case is ContainerizationError: .Containerization
    case is FileDescriptorOps.Error: .FileDescriptorOps
    case is VolumeSubpath.Error: .VolumeSubpath
    case is RegistryClient.Error: .RegistryClient
    case is ArchiveError: .Archive
    case is LibArchiveError: .LibArchive
    case is EXT4.Error: .EXT4
    case is EXT4.PathIOError: .PathIO
    case is EXT4.Formatter.Error: .Formatter
    case is EXT4.FileXattrsState.Error: .FileXattrsState
    case is UnpackError: .Unpack
    case is AddressError: .Address
    case is CIDR.Error: .CIDR
    case is BasicAuthentication.Error: .BasicAuthentication
    case is KeychainHelper.Error: .KeychainHelper
    case is KeychainQuery.Error: .KeychainQuery
    case is ReadStream.Error: .ReadStream
    case is File.Error: .File
    case is Terminal.Error: .Terminal
    case is SignalError: .Signal
    case is CapabilityParsingError: .CapabilityParsing
    case is AllocatorError: .Allocator
    case is UnixType.Error: .UnixType
    case is SocketError: .Socket
    case is POSIXError: .POSIX
    default: .Other
    }
  }

  func errorDescription() -> String {
    "\(cast(value) as any Error)"
  }

  func posixErrorCode() -> Int32 {
    (taken() as POSIXError).code.rawValue
  }

  // `ContainerizationError`, field by field.

  func containerizationErrorCode() -> ContainerizationErrorCode {
    let code = (taken() as ContainerizationError).code

    switch code {
    case .unknown: return .Unknown
    case .invalidArgument: return .InvalidArgument
    case .internalError: return .InternalError
    case .exists: return .Exists
    case .notFound: return .NotFound
    case .cancelled: return .Cancelled
    case .invalidState: return .InvalidState
    case .empty: return .Empty
    case .timeout: return .Timeout
    case .unsupported: return .Unsupported
    case .interrupted: return .Interrupted
    default: preconditionFailure("Swift's ContainerizationError.Code has a code Rust lacks: \(code)")
    }
  }

  func containerizationErrorMessage() -> String {
    (taken() as ContainerizationError).message
  }

  /// Returns the `cause`, or `Absent` for `nil`.
  func containerizationErrorCause() -> CzResult {
    CzResult.holding((taken() as ContainerizationError).cause)
  }
}
