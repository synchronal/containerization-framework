//===----------------------------------------------------------------------===//
// ContainerizationExtras' `ProgressEvent`, `ProgressHandler` and `ProxyUtils`.
//===----------------------------------------------------------------------===//

import ContainerizationExtras
import Foundation

extension ProgressEvent {
  init(_ kind: ProgressEventKind, _ value: Int64) {
    self =
      switch kind {
      case .Items: .addItems(Int(value))
      case .TotalItems: .addTotalItems(Int(value))
      case .Size: .addSize(value)
      case .TotalSize: .addTotalSize(value)
      }
  }
}

/// Adapts an optional Rust progress handler. Swift may call the handler from
/// several threads at once, which is safe because the Rust closure is `Sync`.
/// The closure runs outside the cooperative pool, so it may block on a call
/// back into Swift.
func progressHandler(_ handler: RustProgressHandler) -> ProgressHandler? {
  guard handler.isSome() else {
    return nil
  }
  nonisolated(unsafe) let handler = handler

  return { events in
    await offPool { call(handler, with: events) }
  }
}

private func call(_ handler: RustProgressHandler, with events: [ProgressEvent]) {
  let kinds = RustVec<ProgressEventKind>()
  let values = RustVec<Int64>()
  for event in events {
    switch event {
    case .addItems(let value):
      kinds.push(value: .Items)
      values.push(value: Int64(value))
    case .addTotalItems(let value):
      kinds.push(value: .TotalItems)
      values.push(value: Int64(value))
    case .addSize(let value):
      kinds.push(value: .Size)
      values.push(value: value)
    case .addTotalSize(let value):
      kinds.push(value: .TotalSize)
      values.push(value: value)
    }
  }
  handler.call(kinds, values)
}

func progressEventEvent(kind: ProgressEventKind, value: Int64) -> CzResult {
  let event = ProgressEvent(kind, value)

  return CzResult { event.event }
}

/// Returns the URL's `absoluteString`, or `Absent` for `nil`. The environment
/// arguments are ignored unless `hasEnv` is true.
func proxyFromEnvironment(
  scheme: RustString?,
  host: RustStr,
  hasEnv: Bool,
  envKeys: RustVec<RustString>,
  envValues: RustVec<RustString>
) -> CzResult {
  let scheme = scheme?.toString()
  let host = host.toString()
  let env = hasEnv ? dictionary(envKeys, envValues) : nil

  return CzResult {
    let proxy =
      if let env {
        ProxyUtils.proxyFromEnvironment(scheme: scheme, host: host, env: env)
      } else {
        ProxyUtils.proxyFromEnvironment(scheme: scheme, host: host)
      }

    return absent(proxy?.absoluteString)
  }
}

extension CzResult {
  // `AllocatorError`: the case and its associated values.

  func allocatorErrorKind() -> AllocatorErrorKind {
    switch taken() as AllocatorError {
    case .allocatorDisabled: .AllocatorDisabled
    case .allocatorFull: .AllocatorFull
    case .alreadyAllocated: .AlreadyAllocated
    case .invalidAddress: .InvalidAddress
    case .invalidArgument: .InvalidArgument
    case .invalidIndex: .InvalidIndex
    case .notAllocated: .NotAllocated
    case .rangeExceeded: .RangeExceeded
    }
  }

  func allocatorErrorPayload() -> CzResult {
    switch taken() as AllocatorError {
    case .alreadyAllocated(let text), .invalidAddress(let text), .invalidArgument(let text), .notAllocated(let text):
      .holding([text] as [Any])
    case .invalidIndex(let index): .holding([Int64(index)] as [Any])
    case .allocatorDisabled, .allocatorFull, .rangeExceeded: .holding([] as [Any])
    }
  }
}
