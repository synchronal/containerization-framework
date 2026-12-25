//===----------------------------------------------------------------------===//
// Adapts file descriptors to Containerization's input and output streams.
//
// `LinuxProcessConfiguration` takes a `ReaderStream` and `Writer`s, but Rust
// passes descriptors. Each descriptor is duplicated, so the stream owns the
// copy and the caller keeps the original.
//===----------------------------------------------------------------------===//

import Containerization
import ContainerizationOS
import Foundation
import Synchronization

/// Duplicates `descriptor`. The handle closes the duplicate when it is freed.
func duplicate(_ descriptor: Int32) throws -> FileHandle {
  let copy = dup(descriptor)

  guard copy >= 0 else {
    throw POSIXError.fromErrno()
  }

  return FileHandle(fileDescriptor: copy, closeOnDealloc: true)
}

/// Streams a descriptor to the guest until end of file.
///
/// Unchecked: `FileHandle` isn't `Sendable`, but only the readability handler
/// reads from it, one call at a time, and the termination handler only clears
/// the readability handler.
final class FileReader: ReaderStream, @unchecked Sendable {
  private let handle: FileHandle

  init(_ handle: FileHandle) {
    self.handle = handle
  }

  /// The stream ends at end of file, or when Containerization cancels its relay
  /// because stdin was closed or the process was deleted. Ending the stream
  /// clears the readability handler, which would otherwise keep consuming the
  /// caller's input until Swift frees the handle.
  ///
  /// A failed read also ends the stream. The handler calls `read(2)` instead of
  /// `availableData`, which raises an Objective-C exception when a read fails,
  /// for example on a pty whose terminal has closed (EIO) or on a reset socket.
  /// Swift can't catch that exception, so it would abort the host process along
  /// with its VMs.
  func stream() -> AsyncStream<Data> {
    let descriptor = handle.fileDescriptor
    let buffer = ReadBuffer()

    return .init { continuation in
      continuation.onTermination = { [weak self] _ in
        self?.handle.readabilityHandler = nil
      }

      handle.readabilityHandler = { handle in
        let count = buffer.bytes.withUnsafeMutableBytes { read(descriptor, $0.baseAddress, $0.count) }
        let error = errno

        // The handler is called again while the descriptor is readable.
        if count < 0, error == EAGAIN || error == EINTR {
          return
        }

        // Zero is end of file, and a negative count is a failed read. In both
        // cases Containerization closes the guest's stdin when the stream
        // finishes.
        guard count > 0 else {
          handle.readabilityHandler = nil
          continuation.finish()
          return
        }

        continuation.yield(Data(buffer.bytes[..<count]))
      }
    }
  }
}

/// The buffer that a `FileReader` stream reuses for every read.
///
/// Unchecked: only the readability handler uses it, one call at a time, and the
/// handler yields a copy of the bytes.
private final class ReadBuffer: @unchecked Sendable {
  var bytes = [UInt8](repeating: 0, count: 64 * 1024)
}

/// Writes the guest's output to a descriptor. If stdout and stderr use the same
/// descriptor, they share a writer, whose lock prevents interleaved writes.
final class FileWriter: Writer, Sendable {
  private let handle: Mutex<FileHandle?>

  init(_ handle: FileHandle) {
    self.handle = Mutex(handle)
  }

  func write(_ data: Data) throws {
    try handle.withLock { handle in
      guard let handle else { throw BridgeError.closed }
      try handle.write(contentsOf: data)
    }
  }

  /// Idempotent.
  func close() throws {
    try handle.withLock { handle in
      defer { handle = nil }
      try handle?.close()
    }
  }
}

/// The writers that the bridge created for the stdout and stderr of an `exec`ed
/// process. Containerization never closes a `Writer`, and the caller can't
/// close the bridge's duplicates, so the bridge closes them after
/// Containerization deletes the process.
///
/// The writers of an init process stay open for the lifetime of its container
/// or pod, because a stopped one can be created again with the same
/// configuration.
final class Output: Sendable {
  private let writers = Mutex<[FileWriter]>([])

  init() {}

  init(_ process: LinuxProcessConfiguration) {
    keep(process)
  }

  func keep(_ process: LinuxProcessConfiguration) {
    let made = [process.stdout, process.stderr].compactMap { $0 as? FileWriter }
    writers.withLock { $0.append(contentsOf: made) }
  }

  func close() {
    for writer in writers.withLock({ $0 }) {
      try? writer.close()
    }
  }
}

/// Adapts a Rust closure to the `(inout Value) throws -> Void` closure that a
/// Swift API takes. The returned closure copies Swift's initial value into
/// `seed` with `fill`, runs the Rust closure on `seed` with `call`, and assigns
/// the value that `make` builds from `seed`. Omit `fill` if Rust has already
/// filled `seed`.
func configuring<Seed, Value>(
  _ seed: Seed,
  fill: @escaping (Seed, Value) -> Void = { _, _ in },
  call: @escaping (Seed) -> Bool,
  make: @escaping (Seed) throws -> Value
) -> @Sendable (inout Value) throws -> Void {
  // These aren't `Sendable`, but only the closure below uses them, and every
  // Swift API that takes the closure calls it once.
  nonisolated(unsafe) let seed = seed
  nonisolated(unsafe) let fill = fill
  nonisolated(unsafe) let call = call
  nonisolated(unsafe) let make = make

  return { value in
    fill(seed, value)
    if call(seed) { throw BridgeError.bodyFailed }
    value = try make(seed)
  }
}

/// The configuration closure for a container's or a pod's `exec`. It also
/// stores the writers of the resulting configuration in `output`.
func configured(
  _ seed: RustLinuxProcessConfiguration,
  by configuration: RustConfigureProcess,
  keeping output: Output
) -> @Sendable (inout LinuxProcessConfiguration) throws -> Void {
  let configure = configuring(
    seed,
    fill: { fill($0, from: $1) },
    call: { configuration.call($0) },
    make: { try LinuxProcessConfiguration($0) }
  )

  return { config in
    try configure(&config)
    output.keep(config)
  }
}

/// Duplicates a boot log descriptor and records the caller's descriptor number
/// on the handle, so that a configuration read back from Swift reports the
/// descriptor that the caller set.
func duplicate(bootLog descriptor: Int32) throws -> FileHandle {
  let handle = try duplicate(descriptor)

  objc_setAssociatedObject(handle, &lentDescriptorKey, NSNumber(value: descriptor), .OBJC_ASSOCIATION_RETAIN)
  return handle
}

/// The caller's descriptor number for a boot log handle.
func lentDescriptor(_ handle: FileHandle) -> Int32 {
  (objc_getAssociatedObject(handle, &lentDescriptorKey) as? NSNumber)?.int32Value ?? handle.fileDescriptor
}

// Only the address is used, as the associated object's key.
nonisolated(unsafe) private var lentDescriptorKey: UInt8 = 0
