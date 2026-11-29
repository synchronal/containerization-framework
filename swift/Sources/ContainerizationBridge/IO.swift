//===----------------------------------------------------------------------===//
// ContainerizationIO's `ReadStream`, and its `dataStream`, which Rust reads
// as a stream.
//===----------------------------------------------------------------------===//

import ContainerizationIO
import Foundation

func newReadStream() -> CzOutcome {
  CzOutcome { CzReadStream(ReadStream()) }
}

func readStreamWithURL(url: RustStr, bufferSize: UInt) -> CzOutcome {
  let url = URL(filePath: url.toString())

  return CzOutcome { CzReadStream(try ReadStream(url: url, bufferSize: try int(bufferSize, "buffer size"))) }
}

func readStreamWithData(data: RustVec<UInt8>, bufferSize: UInt) -> CzOutcome {
  let data = Data(data)

  return CzOutcome { CzReadStream(ReadStream(data: data, bufferSize: try int(bufferSize, "buffer size"))) }
}

/// For a test that compares Rust's copy with it.
func readStreamBufferSize() -> Int {
  ReadStream.bufferSize
}

/// Unchecked: Rust's `ReadStream` isn't `Sync`, so one call runs at a time.
final class CzReadStream: @unchecked Sendable {
  let stream: ReadStream

  init(_ stream: ReadStream) {
    self.stream = stream
  }

  func reset() -> CzOutcome {
    CzOutcome { try stream.reset() }
  }

  func dataStream() -> CzDataStream {
    CzDataStream(stream.dataStream)
  }
}

extension CzOutcome {
  func readStream() -> CzReadStream { taken() }
}

/// Unchecked: Rust's stream keeps at most one `next` in flight, so only one
/// task uses `iterator` at a time.
final class CzDataStream: @unchecked Sendable {
  private var iterator: AsyncStream<Data>.Iterator

  init(_ stream: AsyncStream<Data>) {
    iterator = stream.makeAsyncIterator()
  }

  /// The outcome holds the next chunk, or `Absent` at the end. The task puts
  /// the iterator back before it completes, so the following `next` call
  /// starts where this one left off.
  func next(completion: RustCompletion) -> CzTask {
    .awaiting(completion) {
      var iterator = self.iterator
      defer { self.iterator = iterator }

      return absent(await iterator.next())
    }
  }
}

extension CzOutcome {
  // A `ReadStream.Error`: its case, and a `noSuchFileOrDirectory`'s path.

  func readStreamErrorCase() -> ReadStreamErrorCase {
    switch taken() as ReadStream.Error {
    case .failedToCreateStream: .FailedToCreateStream
    case .noSuchFileOrDirectory: .NoSuchFileOrDirectory
    }
  }

  func readStreamErrorPath() -> String {
    guard case .noSuchFileOrDirectory(let url) = taken() as ReadStream.Error else {
      preconditionFailure("Rust asks for the path only of a missing file")
    }
    return url.path
  }
}
