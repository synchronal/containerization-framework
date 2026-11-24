//===----------------------------------------------------------------------===//
// How Rust awaits an async Swift call.
//
// An async method takes Rust's completion and returns a `CzTask`. The task
// runs the call detached, on Swift's cooperative pool, and hands the
// completion the call's outcome, which wakes Rust. Rust holds the `CzTask` to
// cancel the task if it stops waiting before the task finishes.
//===----------------------------------------------------------------------===//

/// A task that Rust awaits.
final class CzTask: Sendable {
  private let task: Task<Void, Never>?

  /// The task is `nil` for a call that failed before it started one.
  init(_ task: Task<Void, Never>?) {
    self.task = task
  }

  func cancel() {
    task?.cancel()
  }

  /// Runs an async `body` in a detached task, and hands `completion` what it
  /// returns or throws. A wrapper's `body` may capture `self`, because each
  /// wrapper is a `Sendable` final class.
  static func awaiting<T>(_ completion: RustCompletion, _ body: @escaping @Sendable () async throws -> T) -> CzTask {
    // Not `Sendable`, but only the task uses it, once, and Rust's completion
    // may be called from any thread.
    nonisolated(unsafe) let completion = completion

    return CzTask(
      Task.detached {
        completion.call(await CzOutcome.awaited(body))
      }
    )
  }

  /// `awaiting`, for a call that converts or checks Rust's arguments first.
  /// `prepare` does that before this returns, while what Rust lent, such as a
  /// descriptor, is still open, and returns the body to await. If it throws,
  /// `completion` gets what it threw at once, and no task starts.
  static func preparing<T>(
    _ completion: RustCompletion,
    _ prepare: () throws -> @Sendable () async throws -> T
  ) -> CzTask {
    let body: @Sendable () async throws -> T
    do {
      body = try prepare()
    } catch {
      completion.call(CzOutcome(thrown: error))
      return CzTask(nil)
    }

    return awaiting(completion, body)
  }
}
