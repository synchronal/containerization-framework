//===----------------------------------------------------------------------===//
// Containerization's `UnixSocketConfiguration`. It is passed as a handle, not
// field by field, because Swift assigns each one a private `id` at
// initialization and uses the `id` to stop its relay.
//===----------------------------------------------------------------------===//

import Containerization
import Foundation
// For `FilePermissions`.
import SystemPackage

/// Unchecked: the setters mutate `configuration`, but they take `&mut self` in
/// Rust, so calls never overlap.
///
/// Public because swift-bridge generates public glue for the Rust methods that
/// take a `CzUnixSocketConfiguration`.
public final class CzUnixSocketConfiguration: @unchecked Sendable {
  var configuration: UnixSocketConfiguration

  init(_ configuration: UnixSocketConfiguration) {
    self.configuration = configuration
  }

  /// Another handle, with a copy of the struct. The copy has the same `id`.
  func duplicate() -> CzUnixSocketConfiguration {
    CzUnixSocketConfiguration(configuration)
  }

  func id() -> String {
    configuration.id
  }

  func source() -> String {
    configuration.source.path(percentEncoded: false)
  }

  func destination() -> String {
    configuration.destination.path(percentEncoded: false)
  }

  func permissions() -> UInt16? {
    configuration.permissions.map(\.rawValue)
  }

  func direction() -> SocketDirection {
    switch configuration.direction {
    case .into: .Into
    case .outOf: .OutOf
    }
  }

  func setSource(source: RustStr) {
    configuration.source = URL(filePath: source.toString())
  }

  func setDestination(destination: RustStr) {
    configuration.destination = URL(filePath: destination.toString())
  }

  func setPermissions(permissions: UInt16?) {
    configuration.permissions = permissions.map(FilePermissions.init(rawValue:))
  }

  func setDirection(direction: SocketDirection) {
    configuration.direction = direction.direction
  }
}

extension SocketDirection {
  fileprivate var direction: UnixSocketConfiguration.Direction {
    switch self {
    case .Into: .into
    case .OutOf: .outOf
    }
  }
}

/// `UnixSocketConfiguration(source:destination:permissions:direction:)`. This
/// can't fail on macOS. It returns a `CzResult` because the stub on other
/// platforms does fail.
func unixSocketConfiguration(
  source: RustStr,
  destination: RustStr,
  permissions: UInt16?,
  direction: SocketDirection
) -> CzResult {
  let source = URL(filePath: source.toString())
  let destination = URL(filePath: destination.toString())

  return CzResult {
    CzUnixSocketConfiguration(
      UnixSocketConfiguration(
        source: source,
        destination: destination,
        permissions: permissions.map(FilePermissions.init(rawValue:)),
        direction: direction.direction
      )
    )
  }
}

extension CzResult {
  func unixSocketConfiguration() -> CzUnixSocketConfiguration { taken() }
}
