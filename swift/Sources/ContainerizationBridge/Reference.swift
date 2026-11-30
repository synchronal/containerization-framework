//===----------------------------------------------------------------------===//
// ContainerizationOCI's `Reference` and `ParsedDigest`.
//
// `Reference` is a class, so Rust holds a handle on it. A `ParsedDigest`
// crosses as its validated `encoded` string.
//===----------------------------------------------------------------------===//

import ContainerizationOCI
import Foundation

// MARK: Reference

extension CzResult {
  func reference() -> CzReference { taken() }
}

final class CzReference {
  let reference: Reference

  init(_ reference: Reference) {
    self.reference = reference
  }

  func domain() -> String? {
    reference.domain
  }

  func resolvedDomain() -> String? {
    reference.resolvedDomain
  }

  func path() -> String {
    reference.path
  }

  func tag() -> String? {
    reference.tag
  }

  func digest() -> String? {
    reference.digest
  }

  func name() -> String {
    reference.name
  }

  func description() -> String {
    reference.description
  }

  func withTag(tag: RustStr) -> CzResult {
    let tag = tag.toString()

    return CzResult { CzReference(try reference.withTag(tag)) }
  }

  func withDigest(digest: RustStr) -> CzResult {
    let digest = digest.toString()

    return CzResult { CzReference(try reference.withDigest(digest)) }
  }

  func normalize() {
    reference.normalize()
  }
}

func newReference(path: RustStr, domain: RustString?, tag: RustString?, digest: RustString?) -> CzResult {
  let path = path.toString()
  let domain = domain?.toString()
  let tag = tag?.toString()
  let digest = digest?.toString()

  return CzResult { CzReference(try Reference(path: path, domain: domain, tag: tag, digest: digest)) }
}

func parseReference(string: RustStr) -> CzResult {
  let string = string.toString()

  return CzResult { CzReference(try Reference.parse(string)) }
}

func referenceWithName(name: RustStr) -> CzResult {
  let name = name.toString()

  return CzResult { CzReference(try Reference.withName(name)) }
}

func referenceResolveDomain(domain: RustStr) -> CzResult {
  let domain = domain.toString()

  return CzResult { Reference.resolveDomain(domain: domain) }
}

// MARK: ParsedDigest

extension ParsedDigest {
  /// The `encoded` Rust holds. Swift validated it when Rust made it, and
  /// validates it again here, since `ParsedDigest` has no init that trusts a
  /// string.
  init(bridged encoded: String) throws {
    try self.init(parsingPathComponent: encoded)
  }
}

extension CzResult {
  func parsedDigestEncoded() -> String {
    (taken() as ParsedDigest).encoded
  }
}

func parseDigest(digest: RustStr) -> CzResult {
  let digest = digest.toString()

  return CzResult { try ParsedDigest(parsing: digest) }
}

func parseDigestPathComponent(component: RustStr) -> CzResult {
  let component = component.toString()

  return CzResult { try ParsedDigest(parsingPathComponent: component) }
}

func digestIsValid(digest: RustStr) -> CzResult {
  let digest = digest.toString()

  return CzResult { ParsedDigest.isValid(digest) }
}

func digestDescription(encoded: RustStr) -> CzResult {
  let encoded = encoded.toString()

  return CzResult { try ParsedDigest(bridged: encoded).description }
}

func digestPath(encoded: RustStr, root: RustStr) -> CzResult {
  let encoded = encoded.toString()
  let root = URL(filePath: root.toString())

  return CzResult { try ParsedDigest(bridged: encoded).path(in: root).path(percentEncoded: false) }
}

func digestAlgorithm() -> String {
  ParsedDigest.algorithm
}
