//===----------------------------------------------------------------------===//
// ContainerizationIO's `ReadStream` and its `dataStream`.
//===----------------------------------------------------------------------===//

import ContainerizationIO
import Foundation

func newReadStream() -> CzResult {
  CzResult { CzReadStream(ReadStream()) }
}

func readStreamWithURL(url: RustStr, bufferSize: UInt) -> CzResult {
  let url = URL(filePath: url.toString())

  return CzResult { CzReadStream(try ReadStream(url: url, bufferSize: try int(bufferSize, "buffer size"))) }
}

func readStreamWithData(data: RustVec<UInt8>, bufferSize: UInt) -> CzResult {
  let data = Data(data)

  return CzResult { CzReadStream(ReadStream(data: data, bufferSize: try int(bufferSize, "buffer size"))) }
}

/// Test only: compared with Rust's copy.
func readStreamBufferSize() -> Int {
  ReadStream.bufferSize
}

/// Unchecked: Rust's `ReadStream` isn't `Sync`, so calls never overlap.
final class CzReadStream: @unchecked Sendable {
  let stream: ReadStream

  init(_ stream: ReadStream) {
    self.stream = stream
  }

  func reset() -> CzResult {
    CzResult { try stream.reset() }
  }

  func dataStream() -> CzDataStream {
    CzDataStream(stream.dataStream)
  }
}

extension CzResult {
  func readStream() -> CzReadStream { taken() }
}

/// Unchecked: Rust's stream has at most one `next` call in flight, so only one
/// task uses `iterator` at a time.
final class CzDataStream: @unchecked Sendable {
  private var iterator: AsyncStream<Data>.Iterator

  init(_ stream: AsyncStream<Data>) {
    iterator = stream.makeAsyncIterator()
  }

  /// Returns the next chunk, or `Absent` at the end of the stream. The task
  /// stores the advanced iterator before it completes, so the following `next`
  /// call continues from there.
  func next(completion: RustCompletion) -> CzTask {
    .awaiting(completion) {
      var iterator = self.iterator
      defer { self.iterator = iterator }

      return absent(await iterator.next())
    }
  }
}

extension CzResult {
  // `ReadStream.Error`: the case, and the path of a `noSuchFileOrDirectory`.

  func readStreamErrorKind() -> ReadStreamErrorKind {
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
