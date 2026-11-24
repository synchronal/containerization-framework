//===----------------------------------------------------------------------===//
// What the bridge itself fails with. Containerization's own errors pass through
// unchanged; `bridged` hands either to Rust as a message.
//===----------------------------------------------------------------------===//

enum BridgeError: Error, CustomStringConvertible {
  /// A value the bridge could not parse: a malformed wire string, or a
  /// setting that never made sense.
  case malformed(String, String)
  /// A Rust `usize` too large for Swift's `Int`.
  case tooLarge(String, UInt)
  /// A Rust closure returned an error, which Rust keeps.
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
