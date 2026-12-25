//===----------------------------------------------------------------------===//
// How the result of a throwing Swift call is returned to Rust.
//
// swift-bridge 0.1.59 miscompiles a `Result<_, String>` returned from Swift for
// most argument and value types, so a throwing method returns a `CzResult`
// instead, which contains either the value or the thrown error. Rust calls
// `error` first, and then reads the value once.
//
// This file contains `CzResult` and its generic getters. The getters for each
// type are in an `extension CzResult` in that type's file.
//
// swift-bridge's generated shims call these functions by name and label, so
// both must match the declarations in `src/bridge`: the `swift_name`s and
// `label`s, or the Rust names where those are absent.
//===----------------------------------------------------------------------===//

import Foundation

/// Unchecked: Rust reads a result once, on the thread it was returned to.
///
/// Public because swift-bridge generates public glue for the Rust methods that
/// take a `CzResult`.
public final class CzResult: @unchecked Sendable {
  private let failure: (any Error)?
  /// Internal so that getters in other files can switch on its type.
  let value: Any?

  private init(value: Any?, thrown: (any Error)?) {
    self.value = value
    failure = thrown
  }

  /// Runs `body` and stores its return value or the thrown error.
  convenience init(_ body: () throws -> Any) {
    let value: Any?
    let thrown: (any Error)?
    do {
      value = try body()
      thrown = nil
    } catch {
      value = nil
      thrown = error
    }
    self.init(value: value, thrown: thrown)
  }

  /// A failed result.
  convenience init(thrown: any Error) {
    self.init(value: nil, thrown: thrown)
  }

  /// Awaits `body` and stores its return value or the thrown error.
  static func awaited<T>(_ body: () async throws -> T) async -> CzResult {
    do {
      return CzResult(value: try await body(), thrown: nil)
    } catch {
      return CzResult(value: nil, thrown: error)
    }
  }

  /// Wraps `part`, usually a component of another result's value, so that Rust
  /// can read it with the same getters. A `nil` is stored as `Absent`.
  ///
  /// This isn't an `init`, because a trailing closure could bind to its `Any?`.
  static func holding(_ part: Any?) -> CzResult {
    CzResult { absent(part) }
  }

  /// Swift's description of the thrown error, or `nil` on success.
  func error() -> String? {
    failure.map { "\($0)" }
  }

  /// The error thrown by Containerization, which Rust reads with the getters in
  /// `Errors.swift`, or `Absent` if the error is a `BridgeError`.
  func thrown() -> CzResult {
    CzResult.holding(failure.flatMap { $0 is BridgeError ? nil : $0 })
  }

  func taken<T>() -> T {
    cast(value)
  }

  /// The value if it is a `T`, for getters that accept more than one type.
  func held<T>(_: T.Type) -> T? {
    value as? T
  }

  func cast<T>(_ held: Any?) -> T {
    guard let held = held as? T else {
      preconditionFailure("Rust took a \(T.self) from a result holding \(String(describing: held))")
    }
    return held
  }

  // MARK: Optionals, lists and maps

  /// Whether an optional value is present, meaning not `Absent`.
  func isSome() -> Bool {
    !(value is Absent)
  }

  /// The length of an array.
  func len() -> UInt {
    UInt((taken() as [Any]).count)
  }

  /// The element of an array at `index`, wrapped in a result.
  func at(index: UInt) -> CzResult {
    CzResult.holding((taken() as [Any])[Int(index)])
  }

  // `[String: String]`: its keys, and its values in the same order.

  func mapKeys() -> RustVec<RustString> {
    rustStrings((taken() as [String: String]).keys)
  }

  func mapValues() -> RustVec<RustString> {
    rustStrings((taken() as [String: String]).values)
  }

  /// The keys of a `[String: T]`, sorted.
  func entryKeys() -> RustVec<RustString> {
    rustStrings(sortedEntries().map(\.key))
  }

  /// The values of a `[String: T]`, in the order of `entryKeys`.
  func entryValues() -> CzResult {
    CzResult.holding(sortedEntries().map(\.value))
  }

  private func sortedEntries() -> [(key: String, value: Any)] {
    (taken() as [String: Any]).sorted { $0.key < $1.key }
  }

  // MARK: Primitives

  func boolean() -> Bool { taken() }

  func int32() -> Int32 { taken() }

  func uint32() -> UInt32 { taken() }

  func int64() -> Int64 { taken() }

  /// A `UInt64`, or the number of bytes freed in the `([String], UInt64)` that
  /// a delete returns. The labeled result of `cleanUpOrphanedBlobs` is rebuilt
  /// without its labels to match this type.
  func uint64() -> UInt64 {
    if let deleted = value as? ([String], UInt64) {
      return deleted.1
    }
    return taken()
  }

  func uint128High() -> UInt64 {
    UInt64((taken() as UInt128) >> 64)
  }

  func uint128Low() -> UInt64 {
    UInt64(truncatingIfNeeded: taken() as UInt128)
  }

  func text() -> String { taken() }

  /// A `[String]`, or the deleted digests in the `([String], UInt64)` that a
  /// delete returns. See `uint64`.
  func strings() -> RustVec<RustString> {
    if let deleted = value as? ([String], UInt64) {
      return rustStrings(deleted.0)
    }
    return rustStrings(taken() as [String])
  }

  /// Whether a `Data?` is non-nil.
  func hasBytes() -> Bool {
    (taken() as Data?) != nil
  }

  /// The bytes of a `Data`, `Data?` or `[UInt8]`. A `nil` reads as empty, so
  /// Rust checks `hasBytes` first if the value is optional.
  func bytes() -> RustVec<UInt8> {
    if let bytes = value as? [UInt8] {
      return rustVec(bytes)
    }
    return rustVec((taken() as Data?) ?? Data())
  }
}
