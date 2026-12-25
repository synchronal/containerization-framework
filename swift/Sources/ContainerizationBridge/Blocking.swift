//===----------------------------------------------------------------------===//
// Runs the Rust closures that Swift awaits outside the cooperative pool,
// because they may block.
//===----------------------------------------------------------------------===//

import Foundation

/// The queue for Rust closures that Swift awaits. It is concurrent because
/// Swift may await several at once. Dispatch adds a thread when one blocks.
private let rustClosures = DispatchQueue(label: "ContainerizationBridge.rustClosures", attributes: .concurrent)

/// Runs a Rust closure outside Swift's cooperative pool, and suspends until it
/// returns.
///
/// The closure may block on a Rust future whose Swift call needs a pool thread.
/// If these closures ran on the pool, each would block a pool thread while its
/// call waited for another, which deadlocks once every thread is blocked. Swift
/// calls Rust's synchronous configuration closures on the pool, so their docs
/// warn against blocking on a future.
func offPool<T: Sendable>(_ body: @escaping @Sendable () -> T) async -> T {
  await withCheckedContinuation { continuation in
    rustClosures.async {
      continuation.resume(returning: body())
    }
  }
}
