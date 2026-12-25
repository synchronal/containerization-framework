//===----------------------------------------------------------------------===//
// Errors thrown by the bridge itself. Rust reads only their messages. Errors
// thrown by Containerization are read with the getters in `Errors.swift`.
//===----------------------------------------------------------------------===//

enum BridgeError: Error, CustomStringConvertible {
  /// An invalid value: what it represents, and the value itself.
  case malformed(String, String)
  /// A Rust `usize` too large for Swift's `Int`.
  case tooLarge(String, UInt)
  /// A Rust closure returned an error, which is stored on the Rust side.
  case bodyFailed
  /// `ArchiveEntryReader.read(_:maxLength:)` returned `-1`.
  case readFailed
  /// A write to stdout or stderr after its process was deleted.
  case closed

  var description: String {
    switch self {
    case .bodyFailed:
      return "the Rust closure failed"
    case .readFailed:
      return "the archive entry's data could not be read"
    case .closed:
      return "the output was closed when its process was deleted"
    case .malformed(let what, let value):
      return "malformed \(what): \(value.debugDescription)"
    case .tooLarge(let what, let value):
      return "the \(what), \(value), is larger than Swift's Int can hold"
    }
  }
}
