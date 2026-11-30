//===----------------------------------------------------------------------===//
// `Authentication` and `KeychainHelper`, from ContainerizationOCI, and the
// `RegistryInfo` its `list` returns, from ContainerizationOS.
//===----------------------------------------------------------------------===//

import ContainerizationOCI
import ContainerizationOS
import Foundation

/// An `Authentication?`.
final class CzAuthentication: Sendable {
  let authentication: (any Authentication)?

  init(_ authentication: (any Authentication)?) {
    self.authentication = authentication
  }

  func duplicate() -> CzAuthentication {
    CzAuthentication(authentication)
  }

  func token(completion: RustCompletion) -> CzTask {
    .awaiting(completion) { try await self.authentication?.token() ?? "" }
  }
}

func basicAuthentication(username: RustStr, password: RustStr) -> CzResult {
  let authentication = BasicAuthentication(username: username.toString(), password: password.toString())

  return CzResult { CzAuthentication(authentication) }
}

func noAuthentication() -> CzResult {
  CzResult { CzAuthentication(nil) }
}

/// The `KeychainHelper` each of Rust's keychain calls makes for itself.
private func keychainHelper(_ securityDomain: RustStr, _ accessGroup: RustString?) -> KeychainHelper {
  KeychainHelper(securityDomain: securityDomain.toString(), accessGroup: accessGroup?.toString())
}

func keychainHelperLookup(securityDomain: RustStr, accessGroup: RustString?, hostname: RustStr) -> CzResult {
  let helper = keychainHelper(securityDomain, accessGroup)
  let hostname = hostname.toString()

  return CzResult { CzAuthentication(try helper.lookup(hostname: hostname)) }
}

func keychainHelperList(securityDomain: RustStr, accessGroup: RustString?) -> CzResult {
  let helper = keychainHelper(securityDomain, accessGroup)

  return CzResult { try helper.list() }
}

func keychainHelperDelete(securityDomain: RustStr, accessGroup: RustString?, hostname: RustStr) -> CzResult {
  let helper = keychainHelper(securityDomain, accessGroup)
  let hostname = hostname.toString()

  return CzResult { try helper.delete(hostname: hostname) }
}

func keychainHelperSave(
  securityDomain: RustStr,
  accessGroup: RustString?,
  hostname: RustStr,
  username: RustStr,
  password: RustStr
) -> CzResult {
  let helper = keychainHelper(securityDomain, accessGroup)
  let hostname = hostname.toString()
  let username = username.toString()
  let password = password.toString()

  return CzResult { try helper.save(hostname: hostname, username: username, password: password) }
}

extension CzResult {
  func authentication() -> CzAuthentication { taken() }

  // A `RegistryInfo`, field by field: Rust builds its own.

  func registryInfoHostname() -> String {
    (taken() as RegistryInfo).hostname
  }

  func registryInfoUsername() -> String {
    (taken() as RegistryInfo).username
  }

  func registryInfoModifiedDate() -> Double {
    (taken() as RegistryInfo).modifiedDate.timeIntervalSince1970
  }

  func registryInfoCreatedDate() -> Double {
    (taken() as RegistryInfo).createdDate.timeIntervalSince1970
  }

  // A `KeychainHelper.Error`: its case, and a `queryError`'s message.

  func keychainHelperErrorKind() -> KeychainHelperErrorKind {
    switch taken() as KeychainHelper.Error {
    case .keyNotFound: .KeyNotFound
    case .invalidInput: .InvalidInput
    case .queryError: .QueryError
    }
  }

  func keychainHelperErrorMessage() -> String {
    guard case .queryError(let message) = taken() as KeychainHelper.Error else {
      preconditionFailure("Rust asks for the message only of a query error")
    }
    return message
  }
}
