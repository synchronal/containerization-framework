//===----------------------------------------------------------------------===//
// Conversions between Rust and Swift types.
//
// swift-bridge can't return a collection from Rust, so Swift reads one through
// length and index accessors, which are in `bridge::accessors`. Swift returns
// strings and bytes as Rust `Vec`s, and a `nil` result as `Absent`.
//===----------------------------------------------------------------------===//

import Containerization
import Foundation

// MARK: Rust to Swift

/// Reads a Rust list through its `xLen` and `xAt` accessors.
func list<Element>(_ count: UInt, _ element: (UInt) throws -> Element) rethrows -> [Element] {
  try (0..<count).map(element)
}

/// Reads a Rust list of strings through its `xLen` and `xAt` accessors.
func strings(_ count: UInt, _ element: (UInt) -> RustStr) -> [String] {
  list(count) { element($0).toString() }
}

func strings(_ vec: RustVec<RustString>) -> [String] {
  vec.map { $0.as_str().toString() }
}

/// Reads a Rust map through its `xLen`, `xKeyAt` and `xValueAt` accessors.
///
/// Swift compares strings by canonical equivalence, so keys that differ in Rust
/// can be equal in Swift. The last one wins.
func dictionary(_ count: UInt, _ key: (UInt) -> RustStr, _ value: (UInt) -> RustStr) -> [String: String] {
  Dictionary(list(count) { (key($0).toString(), value($0).toString()) }, uniquingKeysWith: { _, last in last })
}

/// Builds a dictionary from a Rust map's keys and its values, which are in the
/// same order.
func dictionary(_ keys: RustVec<RustString>, _ values: RustVec<RustString>) -> [String: String] {
  Dictionary(zip(strings(keys), strings(values)), uniquingKeysWith: { _, last in last })
}

/// Converts a Rust `usize` to an `Int`. Throws if it is larger than `Int.max`.
func int(_ value: UInt, _ what: String) throws -> Int {
  guard let int = Int(exactly: value) else { throw BridgeError.tooLarge(what, value) }
  return int
}

/// Converts the raw value of a Rust enum to the matching Swift case. A unit
/// test checks that the raw values in Rust and Swift match.
func swiftCase<T: RawRepresentable>(_ rawValue: RustStr) -> T where T.RawValue == String {
  let rawValue = rawValue.toString()
  guard let value = T(rawValue: rawValue) else {
    preconditionFailure("Rust gave \(T.self) the raw value \(rawValue)")
  }
  return value
}

/// Converts a raw value from the caller to the matching Swift case. Unlike
/// `swiftCase`, this accepts any string, and throws an error that contains
/// `what` if no case matches.
func parsedCase<T: RawRepresentable>(_ rawValue: String, _ what: String) throws -> T where T.RawValue == String {
  guard let value = T(rawValue: rawValue) else {
    throw BridgeError.malformed(what, rawValue)
  }
  return value
}

/// The file URL of a Rust path. `path` is `nil` if the Rust path isn't UTF-8,
/// because a `String` can't represent it. In that case this throws an error
/// that contains `what` and the lossy conversion of the path.
func lentPath(_ path: String?, _ what: String, _ lossy: () -> RustString) throws -> URL {
  guard let path else { throw BridgeError.malformed("\(what) path", lossy().toString()) }
  return URL(filePath: path)
}

// MARK: Swift to Rust

func rustVec<T: Vectorizable>(_ values: some Sequence<T>) -> RustVec<T> {
  let vec = RustVec<T>()
  for value in values {
    vec.push(value: value)
  }
  return vec
}

/// Represents `nil` in a result. The value of a `CzResult` is an `Any?`, in
/// which a stored `nil` can't be distinguished from a missing value.
struct Absent {}

/// Replaces `nil` with `Absent`.
func absent(_ value: Any?) -> Any {
  value ?? Absent()
}

func rust(_ string: String) -> RustString {
  string.intoRustString()
}

func rust(_ string: String?) -> RustString? {
  string.map(rust)
}

func rustStrings(_ values: some Sequence<String>) -> RustVec<RustString> {
  let vec = RustVec<RustString>()
  for value in values {
    vec.push(value: value.intoRustString())
  }
  return vec
}

/// Splits a mount's `RuntimeOptions` into the bridge's kind and the options.
/// The only option of a `shared` mount is its subpath.
func runtimeOptionsKind(_ options: Containerization.Mount.RuntimeOptions) -> (RuntimeOptionsKind, [String]) {
  switch options {
  case .virtioblk(let options): (.Virtioblk, options)
  case .virtiofs(let options): (.Virtiofs, options)
  case .shared(let subpath): (.Shared, subpath.map { [$0] } ?? [])
  case .any(let options): (.Generic, options)
  }
}
