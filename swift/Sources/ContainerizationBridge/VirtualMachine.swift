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

  func create(config: RustVmConfiguration) -> CzResult {
    let manager = manager

    return CzResult {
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
) -> CzResult {
  let initialFilesystem = Containerization.Mount(initialFilesystem)

  return CzResult {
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

  func mounts() -> CzResult {
    CzResult.holding(instance.mounts)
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

  /// Rust takes ownership of the descriptor, because the `FileHandle` doesn't
  /// close it.
  func dial(port: UInt32, completion: RustCompletion) -> CzTask {
    .awaiting(completion) { try await self.instance.dial(port).fileDescriptor }
  }

  func listen(port: UInt32) -> CzResult {
    CzResult { CzVsockListener(try instance.listen(port)) }
  }

  func hotplug(block: RustMount, id: RustStr, completion: RustCompletion) -> CzTask {
    let block = Containerization.Mount(block)
    let id = id.toString()

    return .awaiting(completion) { try await self.instance.hotplug(block, id: id) }
  }

  func registerMounts(id: RustStr, rootfs: RustAttachedFilesystem, additionalMounts: RustVec<RustMount>) -> CzResult {
    let id = id.toString()
    let rootfs = AttachedFilesystem(rootfs)
    let additionalMounts = additionalMounts.map { Containerization.Mount($0) }

    return CzResult { try instance.registerMounts(id: id, rootfs: rootfs, additionalMounts: additionalMounts) }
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

/// Unchecked: Rust's stream has at most one `next` call in flight, so only one
/// task uses `iterator` at a time. `finish` doesn't use `iterator`, so it can
/// be called to end a pending `next`.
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

  /// Returns the connection's descriptor, or `Absent` after the listener has
  /// finished. Rust takes ownership of the descriptor, because the `FileHandle`
  /// doesn't close it. The task stores the advanced iterator before it
  /// completes, so the following `next` call continues from there.
  func next(completion: RustCompletion) -> CzTask {
    .awaiting(completion) {
      var iterator = self.iterator
      defer { self.iterator = iterator }

      return absent(await iterator.next()?.fileDescriptor)
    }
  }

  func finish() -> CzResult {
    CzResult { try listener.finish() }
  }
}

extension CzResult {
  func virtualMachineManager() -> CzVirtualMachineManager { taken() }
  func virtualMachineInstance() -> CzVirtualMachineInstance { taken() }
  func vsockListener() -> CzVsockListener { taken() }
}
