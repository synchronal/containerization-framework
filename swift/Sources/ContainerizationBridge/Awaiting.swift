//===----------------------------------------------------------------------===//
// How Rust awaits an async Swift call.
//
// An async method takes Rust's completion and returns a `CzTask`. The call runs
// in a detached task on Swift's cooperative pool, which passes the result to
// the completion and so wakes Rust. If the Rust future is dropped before the
// task finishes, Rust cancels the task through the `CzTask`.
//===----------------------------------------------------------------------===//

/// A task that Rust awaits.
final class CzTask: Sendable {
  private let task: Task<Void, Never>?

  /// `task` is `nil` if the call failed before starting one.
  init(_ task: Task<Void, Never>?) {
    self.task = task
  }

  func cancel() {
    task?.cancel()
  }

  /// Runs `body` in a detached task and passes its result to `completion`. A
  /// wrapper's `body` may capture `self`, because every wrapper is a `Sendable`
  /// final class.
  static func awaiting<T>(_ completion: RustCompletion, _ body: @escaping @Sendable () async throws -> T) -> CzTask {
    // `RustCompletion` isn't `Sendable`, but Rust allows the completion to be
    // called from any thread, and only the task uses it, once.
    nonisolated(unsafe) let completion = completion

    return CzTask(
      Task.detached {
        completion.call(await CzResult.awaited(body))
      }
    )
  }

  /// Like `awaiting`, for a call that first converts or checks its arguments.
  /// `prepare` runs synchronously, while anything borrowed from Rust, such as a
  /// descriptor, is still valid, and returns the body to await. If `prepare`
  /// throws, the error is passed to `completion` immediately and no task
  /// starts.
  static func preparing<T>(
    _ completion: RustCompletion,
    _ prepare: () throws -> @Sendable () async throws -> T
  ) -> CzTask {
    let body: @Sendable () async throws -> T
    do {
      body = try prepare()
    } catch {
      completion.call(CzResult(thrown: error))
      return CzTask(nil)
    }

    return awaiting(completion, body)
  }
}
