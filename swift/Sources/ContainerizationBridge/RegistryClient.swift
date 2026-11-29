//===----------------------------------------------------------------------===//
// `RegistryClient`, from ContainerizationOCI.
//===----------------------------------------------------------------------===//

import ContainerizationOCI
import Foundation

func newRegistryClient(reference: RustStr, insecure: Bool, auth: CzAuthentication) -> CzOutcome {
  let reference = reference.toString()
  let auth = auth.authentication

  return CzOutcome { CzRegistryClient(try RegistryClient(reference: reference, insecure: insecure, auth: auth)) }
}

func registryClientWithHost(
  host: RustStr,
  scheme: RustString?,
  port: UInt16?,
  authentication: CzAuthentication,
  clientID: RustString?,
  hasRetryOptions: Bool,
  maxRetries: Int,
  retryInterval: UInt64,
  bufferSize: UInt
) -> CzOutcome {
  let host = host.toString()
  let scheme = scheme?.toString()
  let authentication = authentication.authentication
  let clientID = clientID?.toString()
  let retryOptions = hasRetryOptions ? RetryOptions(maxRetries: maxRetries, retryInterval: retryInterval) : nil

  return CzOutcome {
    CzRegistryClient(
      RegistryClient(
        host: host,
        scheme: scheme,
        port: port.map { Int($0) },
        authentication: authentication,
        clientID: clientID,
        retryOptions: retryOptions,
        bufferSize: try int(bufferSize, "buffer size")
      ))
  }
}

func registryClientDefaultMaxListEntries() -> Int {
  RegistryClient.defaultMaxListEntries
}

final class CzRegistryClient: Sendable {
  let client: RegistryClient

  init(_ client: RegistryClient) {
    self.client = client
  }

  func ping(completion: RustCompletion) -> CzTask {
    .awaiting(completion) { try await self.client.ping() }
  }

  func resolve(name: RustStr, tag: RustStr, completion: RustCompletion) -> CzTask {
    let name = name.toString()
    let tag = tag.toString()

    return .awaiting(completion) { try await self.client.resolve(name: name, tag: tag) }
  }

  func fetchData(name: RustStr, descriptor: RustDescriptor, completion: RustCompletion) -> CzTask {
    let name = name.toString()
    let descriptor = Descriptor(descriptor)

    return .awaiting(completion) { try await self.client.fetchData(name: name, descriptor: descriptor) }
  }

  func fetchBlob(
    name: RustStr,
    descriptor: RustDescriptor,
    into: RustStr,
    progress: RustProgressHandler,
    completion: RustCompletion
  ) -> CzTask {
    let name = name.toString()
    let descriptor = Descriptor(descriptor)
    let file = URL(filePath: into.toString())
    let progress = progressHandler(progress)

    return .awaiting(completion) {
      Written(try await self.client.fetchBlob(name: name, descriptor: descriptor, into: file, progress: progress))
    }
  }

  func catalog(prefix: RustString?, maxEntries: Int, completion: RustCompletion) -> CzTask {
    let prefix = prefix?.toString()

    return .awaiting(completion) { try await self.client.catalog(prefix: prefix, maxEntries: maxEntries) }
  }

  func tags(name: RustStr, maxEntries: Int, completion: RustCompletion) -> CzTask {
    let name = name.toString()

    return .awaiting(completion) { try await self.client.tags(name: name, maxEntries: maxEntries) }
  }

  func referrers(name: RustStr, digest: RustStr, artifactType: RustString?, completion: RustCompletion) -> CzTask {
    let name = name.toString()
    let digest = digest.toString()
    let artifactType = artifactType?.toString()

    return .awaiting(completion) {
      try await self.client.referrers(name: name, digest: digest, artifactType: artifactType)
    }
  }
}

extension CzOutcome {
  func registryClient() -> CzRegistryClient { taken() }

  // A `RegistryClient.Error`: its case, and a list of what the case carries.

  func registryClientErrorCase() -> RegistryClientErrorCase {
    switch taken() as RegistryClient.Error {
    case .invalidStatus: .InvalidStatus
    case .insecureCredentialExchange: .InsecureCredentialExchange
    }
  }

  /// An `invalidStatus`'s URL, status code, reason phrase and reason, or an
  /// `insecureCredentialExchange`'s message.
  func registryClientErrorPayload() -> CzOutcome {
    switch taken() as RegistryClient.Error {
    case .invalidStatus(let url, let status, let reason):
      .holding([url, UInt64(status.code), status.reasonPhrase, absent(reason)] as [Any])
    case .insecureCredentialExchange(let message):
      .holding([message] as [Any])
    }
  }
}
