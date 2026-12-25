//===----------------------------------------------------------------------===//
// `LocalContentStore` and `Content`, from ContainerizationOCI.
//===----------------------------------------------------------------------===//

import ContainerizationOCI
import Foundation

func openLocalContentStore(path: RustStr) -> CzResult {
  let path = URL(filePath: path.toString())

  return CzResult { CzLocalContentStore(try LocalContentStore(path: path)) }
}

final class CzLocalContentStore: Sendable {
  let store: LocalContentStore

  init(_ store: LocalContentStore) {
    self.store = store
  }

  /// Another handle to the same store. Rust passes it where it would pass a
  /// reference, which swift-bridge doesn't support.
  func duplicate() -> CzLocalContentStore {
    CzLocalContentStore(store)
  }

  func get(digest: RustStr, completion: RustCompletion) -> CzTask {
    let digest = digest.toString()

    return .awaiting(completion) { CzContent(try await self.store.get(digest: digest)) }
  }

  func copy(digest: RustStr, to: RustStr, completion: RustCompletion) -> CzTask {
    let digest = digest.toString()
    let destination = URL(filePath: to.toString())

    return .awaiting(completion) { try await self.store.copy(digest: digest, to: destination) }
  }

  func deleteDigests(digests: RustVec<RustString>, completion: RustCompletion) -> CzTask {
    let digests = strings(digests)

    return .awaiting(completion) { try await self.store.delete(digests: digests) }
  }

  func deleteKeeping(keeping: RustVec<RustString>, completion: RustCompletion) -> CzTask {
    let keeping = strings(keeping)

    return .awaiting(completion) { try await self.store.delete(keeping: keeping) }
  }

  func newIngestSession(completion: RustCompletion) -> CzTask {
    .awaiting(completion) { try await self.store.newIngestSession() }
  }

  func completeIngestSession(id: RustStr, completion: RustCompletion) -> CzTask {
    let id = id.toString()

    return .awaiting(completion) { try await self.store.completeIngestSession(id) }
  }

  func cancelIngestSession(id: RustStr, completion: RustCompletion) -> CzTask {
    let id = id.toString()

    return .awaiting(completion) { try await self.store.cancelIngestSession(id) }
  }

  func totalAllocatedSize(completion: RustCompletion) -> CzTask {
    .awaiting(completion) { try await self.store.totalAllocatedSize() }
  }

  /// `body` is a Rust closure that takes the ingest directory and returns
  /// whether it failed. Rust stores the closure's error and returns it in place
  /// of the `BridgeError` thrown here. `body` runs outside the cooperative
  /// pool, so it may block on a Rust future.
  func ingest(body: RustIngest, completion: RustCompletion) -> CzTask {
    // `RustIngest` isn't `Sendable`, but Swift calls the closure once, and Rust
    // allows `body` to be called from any thread.
    nonisolated(unsafe) let body = body

    return .awaiting(completion) {
      try await self.store.ingest { directory in
        let threw = await offPool {
          body.call(directory.path(percentEncoded: false).intoRustString())
        }
        if threw {
          throw BridgeError.bodyFailed
        }
      }
    }
  }
}

extension CzResult {
  func localContentStore() -> CzLocalContentStore { taken() }
  func content() -> CzContent { taken() }

  // The tuple that `newIngestSession` returns.

  func ingestSessionId() -> String {
    (taken() as (id: String, ingestDir: URL)).id
  }

  func ingestSessionDirectory() -> String {
    (taken() as (id: String, ingestDir: URL)).ingestDir.path(percentEncoded: false)
  }
}

func openLocalContent(path: RustStr) -> CzResult {
  let path = URL(filePath: path.toString())

  return CzResult { CzContent(try LocalContent(path: path)) }
}

func localContentMaxDecodedSize() -> Int {
  LocalContent.maxDecodedSize
}

/// A `Content?`. Rust checks `isSome` before it calls any other method.
final class CzContent: Sendable {
  let content: (any Content)?

  init(_ content: (any Content)?) {
    self.content = content
  }

  func isSome() -> Bool {
    content != nil
  }

  func path() -> String {
    content!.path.path(percentEncoded: false)
  }

  func digest() -> CzResult {
    CzResult { try content!.digest().digestString }
  }

  func size() -> CzResult {
    CzResult { try content!.size() }
  }

  func data() -> CzResult {
    CzResult { try content!.data() }
  }

  func dataOffsetLength(offset: UInt64, length: UInt) -> CzResult {
    CzResult { try content!.data(offset: offset, length: try int(length, "length")) }
  }
}
