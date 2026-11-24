//===----------------------------------------------------------------------===//
// `VZVirtualMachineManager`, `VZVirtualMachineInstance` and `VsockListener`,
// from Containerization.
//===----------------------------------------------------------------------===//

import Containerization
import Foundation

final class CzVirtualMachineManager: Sendable {
  let manager: VZVirtualMachineManager

  init(_ manager: VZVirtualMachineManager) {
    self.manager = manager
  }

  func duplicate() -> CzVirtualMachineManager {
    CzVirtualMachineManager(manager)
  }

  func create(config: RustVmConfiguration) -> CzOutcome {
    let manager = manager

    return CzOutcome {
      CzVirtualMachineInstance(
        try manager.create(config: StandardVMConfig(configuration: try VMConfiguration(config)))
      )
    }
  }
}

func virtualMachineManager(
  kernel: RustKernel,
  initialFilesystem: RustMount,
  rosetta: Bool,
  nestedVirtualization: Bool
) -> CzOutcome {
  let initialFilesystem = Containerization.Mount(initialFilesystem)

  return CzOutcome {
    CzVirtualMachineManager(
      VZVirtualMachineManager(
        kernel: try Kernel(kernel),
        initialFilesystem: initialFilesystem,
        rosetta: rosetta,
        nestedVirtualization: nestedVirtualization
      )
    )
  }
}

final class CzVirtualMachineInstance: Sendable {
  let instance: VZVirtualMachineInstance

  /// On macOS every instance is a `VZVirtualMachineInstance`.
  init(_ instance: any VirtualMachineInstance) {
    guard let instance = instance as? VZVirtualMachineInstance else {
      preconditionFailure("a \(type(of: instance)) isn't a VZVirtualMachineInstance")
    }
    self.instance = instance
  }

  func state() -> InstanceState {
    switch instance.state {
    case .starting: .Starting
    case .running: .Running
    case .stopped: .Stopped
    case .stopping: .Stopping
    case .unknown: .Unknown
    }
  }

  func mounts() -> CzOutcome {
    CzOutcome.holding(instance.mounts)
  }

  func virtiofsLayout() -> VirtiofsLayoutKind {
    switch instance.virtiofsLayout {
    case .unified: .Unified
    case .perTag: .PerTag
    }
  }

  func start(completion: RustCompletion) -> CzTask {
    .awaiting(completion) { try await self.instance.start() }
  }

  func stop(completion: RustCompletion) -> CzTask {
    .awaiting(completion) { try await self.instance.stop() }
  }

  func pause(completion: RustCompletion) -> CzTask {
    .awaiting(completion) { try await self.instance.pause() }
  }

  func resume(completion: RustCompletion) -> CzTask {
    .awaiting(completion) { try await self.instance.resume() }
  }

  /// The dialed handle doesn't close its descriptor, so Rust takes it.
  func dial(port: UInt32, completion: RustCompletion) -> CzTask {
    .awaiting(completion) { try await self.instance.dial(port).fileDescriptor }
  }

  func listen(port: UInt32) -> CzOutcome {
    CzOutcome { CzVsockListener(try instance.listen(port)) }
  }

  func hotplug(block: RustMount, id: RustStr, completion: RustCompletion) -> CzTask {
    let block = Containerization.Mount(block)
    let id = id.toString()

    return .awaiting(completion) { try await self.instance.hotplug(block, id: id) }
  }

  func registerMounts(id: RustStr, rootfs: RustAttachedFilesystem, additionalMounts: RustVec<RustMount>) -> CzOutcome {
    let id = id.toString()
    let rootfs = AttachedFilesystem(rootfs)
    let additionalMounts = additionalMounts.map { Containerization.Mount($0) }

    return CzOutcome { try instance.registerMounts(id: id, rootfs: rootfs, additionalMounts: additionalMounts) }
  }

  func releaseHotplug(id: RustStr, completion: RustCompletion) -> CzTask {
    let id = id.toString()

    return .awaiting(completion) { try await self.instance.releaseHotplug(id: id) }
  }

  func hotplugVirtioFS(mounts: RustVec<RustMount>, id: RustStr, completion: RustCompletion) -> CzTask {
    let mounts = mounts.map { Containerization.Mount($0) }
    let id = id.toString()

    return .awaiting(completion) { try await self.instance.hotplugVirtioFS(mounts, id: id) }
  }

  func releaseVirtioFS(id: RustStr, completion: RustCompletion) -> CzTask {
    let id = id.toString()

    return .awaiting(completion) { try await self.instance.releaseVirtioFS(id: id) }
  }
}

func installRosetta(completion: RustCompletion) -> CzTask {
  .awaiting(completion) { try await VZVirtualMachineInstance.Configuration.installRosetta() }
}

/// Unchecked: Rust's stream keeps at most one `next` in flight, so only one
/// task uses `iterator` at a time. `finish` doesn't touch it, so it ends a
/// `next` that is waiting.
final class CzVsockListener: @unchecked Sendable {
  let listener: VsockListener
  private var iterator: AsyncStream<FileHandle>.AsyncIterator

  init(_ listener: VsockListener) {
    self.listener = listener
    self.iterator = listener.makeAsyncIterator()
  }

  func port() -> UInt32 {
    listener.port
  }

  /// The outcome holds the connection's descriptor, or `Absent` once the
  /// listener is finished. Rust takes the descriptor, because the handle
  /// doesn't close it. The task puts the iterator back before it completes, so
  /// the following `next` call starts where this one left off.
  func next(completion: RustCompletion) -> CzTask {
    .awaiting(completion) {
      var iterator = self.iterator
      defer { self.iterator = iterator }

      return absent(await iterator.next()?.fileDescriptor)
    }
  }

  func finish() -> CzOutcome {
    CzOutcome { try listener.finish() }
  }
}

extension CzOutcome {
  func virtualMachineManager() -> CzVirtualMachineManager { taken() }
  func virtualMachineInstance() -> CzVirtualMachineInstance { taken() }
  func vsockListener() -> CzVsockListener { taken() }
}
