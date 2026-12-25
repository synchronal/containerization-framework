//===----------------------------------------------------------------------===//
// ContainerizationOS' `VolumeSubpath`.
//
// `open(beneath:subpath:)` exists only on Linux, so it isn't bound.
//===----------------------------------------------------------------------===//

import ContainerizationOS

func volumeSubpathIsSubpathMount(options: RustVec<RustString>) -> CzResult {
  let options = strings(options)

  return CzResult { try VolumeSubpath.isSubpathMount(options: options) }
}

func volumeSubpathExtract(options: RustVec<RustString>) -> CzResult {
  let options = strings(options)

  return CzResult { try VolumeSubpath.extract(from: options) }
}

func volumeSubpathToMountOption(subpath: RustStr) -> CzResult {
  let subpath = subpath.toString()

  return CzResult { VolumeSubpath.toMountOption(subpath) }
}

extension CzResult {
  // The tuple that `extract(from:)` returns, field by field.

  func volumeSubpathExtractedSubpath() -> String {
    (taken() as (subpath: String, options: [String])).subpath
  }

  func volumeSubpathExtractedOptions() -> RustVec<RustString> {
    rustStrings((taken() as (subpath: String, options: [String])).options)
  }

  // `VolumeSubpath.Error`: the case and its associated values.

  func volumeSubpathErrorKind() -> VolumeSubpathErrorKind {
    switch taken() as VolumeSubpath.Error {
    case .invalid: .Invalid
    case .missing: .Missing
    case .notBind: .NotBind
    case .resolve: .Resolve
    }
  }

  /// The subpath of an `invalid` or `resolve` error.
  func volumeSubpathErrorSubpath() -> String {
    switch taken() as VolumeSubpath.Error {
    case .invalid(let subpath, _), .resolve(let subpath, _): subpath
    default: preconditionFailure("Rust asks for the subpath only of an invalid or unresolved subpath")
    }
  }

  /// The reason of an `invalid` error.
  func volumeSubpathErrorReason() -> String {
    guard case .invalid(_, let reason) = taken() as VolumeSubpath.Error else {
      preconditionFailure("Rust asks for the reason only of an invalid subpath")
    }
    return reason
  }

  /// The options of a `missing` error.
  func volumeSubpathErrorOptions() -> RustVec<RustString> {
    guard case .missing(let options) = taken() as VolumeSubpath.Error else {
      preconditionFailure("Rust asks for the options only of a missing subpath")
    }
    return rustStrings(options)
  }

  /// The `errno` of a `resolve` error.
  func volumeSubpathErrorNumber() -> Int32 {
    guard case .resolve(_, let number) = taken() as VolumeSubpath.Error else {
      preconditionFailure("Rust asks for the number only of an unresolved subpath")
    }
    return number
  }
}
