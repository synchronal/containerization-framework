//===----------------------------------------------------------------------===//
// Running the Rust closures Swift awaits off the cooperative pool, since they
// may block.
//===----------------------------------------------------------------------===//

import Foundation

/// Where Swift runs the Rust closures it awaits. It is concurrent, because
/// Swift may await several at once, and Dispatch adds a thread when one blocks.
private let rustClosures = DispatchQueue(label: "ContainerizationBridge.rustClosures", attributes: .concurrent)

/// Runs a Rust closure that Swift awaits off Swift's cooperative pool, and
/// waits for it without blocking.
///
/// The closure may block on a Rust future, and the Swift call behind it needs
/// a pool thread to run on. If these closures ran on the pool, each would park
/// a pool thread while its call waited for another, and once every thread was
/// parked, nothing could run. Swift calls Rust's synchronous configuration
/// closures on the pool, which is why their docs say not to block on a future.
func offPool<T: Sendable>(_ body: @escaping @Sendable () -> T) async -> T {
  await withCheckedContinuation { continuation in
    rustClosures.async {
      continuation.resume(returning: body())
    }
  }
}
