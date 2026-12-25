//===----------------------------------------------------------------------===//
// `LinuxPod`, from Containerization.
//===----------------------------------------------------------------------===//

import Containerization
import ContainerizationOS
import Foundation

/// Rust has already applied its closure to `configuration`, so the Swift
/// closure only assigns it.
func linuxPod(
  id: RustStr,
  vmm: CzVirtualMachineManager,
  vmCpus: UInt32,
  vmMemoryInBytes: UInt64,
  configuration: RustPodConfiguration
) -> CzResult {
  let id = id.toString()

  return CzResult {
    let configuration = try LinuxPod.Configuration(configuration)

    return CzLinuxPod(
      try LinuxPod(id, vmm: vmm.manager, vm: VMResources(vmCpus, vmMemoryInBytes)) {
        $0 = configuration
      }
    )
  }
}

final class CzLinuxPod: Sendable {
  let pod: LinuxPod

  init(_ pod: LinuxPod) {
    self.pod = pod
  }

  func id() -> String {
    pod.id
  }

  func config(seed: RustPodConfiguration, receive: RustConfigurePod) {
    fill(seed, from: pod.config)
    // `receive` comes from `platform::filled`, which only stores the value, so
    // it never fails.
    _ = receive.call(seed)
  }

  func vmCpus() -> UInt32 {
    UInt32(pod.vm.cpus)
  }

  func vmMemoryInBytes() -> UInt64 {
    pod.vm.memoryInBytes
  }

  /// `seed` is Rust's default `ContainerConfiguration`, which `configuration`
  /// modifies. The bridge doesn't fill it, because the pod's initial value is
  /// Swift's default, and Rust's default matches it.
  func addContainer(
    id: RustStr,
    rootfs: RustMount,
    seed: RustPodContainerConfiguration,
    configuration: RustConfigurePodContainer,
    completion: RustCompletion
  ) -> CzTask {
    let id = id.toString()
    let rootfs = Containerization.Mount(rootfs)
    let configure = configuring(
      seed,
      call: { configuration.call($0) },
      make: { try LinuxPod.ContainerConfiguration($0) }
    )

    return .awaiting(completion) { try await self.pod.addContainer(id, rootfs: rootfs, configuration: configure) }
  }

  func create(completion: RustCompletion) -> CzTask {
    .awaiting(completion) { try await self.pod.create() }
  }

  func startContainer(id: RustStr, completion: RustCompletion) -> CzTask {
    let id = id.toString()

    return .awaiting(completion) { try await self.pod.startContainer(id) }
  }

  func stopContainer(id: RustStr, completion: RustCompletion) -> CzTask {
    let id = id.toString()

    return .awaiting(completion) { try await self.pod.stopContainer(id) }
  }

  func stop(completion: RustCompletion) -> CzTask {
    .awaiting(completion) { try await self.pod.stop() }
  }

  func killContainer(id: RustStr, signal: Int32, completion: RustCompletion) -> CzTask {
    let id = id.toString()

    return .awaiting(completion) { try await self.pod.killContainer(id, signal: Signal(rawValue: signal)) }
  }

  func waitContainer(id: RustStr, timeoutInSeconds: Int64?, completion: RustCompletion) -> CzTask {
    let id = id.toString()

    return .awaiting(completion) { try await self.pod.waitContainer(id, timeoutInSeconds: timeoutInSeconds) }
  }

  func resizeContainer(id: RustStr, width: UInt16, height: UInt16, completion: RustCompletion) -> CzTask {
    let id = id.toString()

    return .awaiting(completion) {
      try await self.pod.resizeContainer(id, to: Terminal.Size(width: width, height: height))
    }
  }

  /// See `CzContainerManager.create` for `seed` and `configuration`.
  func execInContainer(
    id: RustStr,
    processID: RustStr,
    seed: RustLinuxProcessConfiguration,
    configuration: RustConfigureProcess,
    completion: RustCompletion
  ) -> CzTask {
    let id = id.toString()
    let processID = processID.toString()
    let output = Output()
    let configure = configured(seed, by: configuration, keeping: output)

    return .awaiting(completion) {
      CzLinuxProcess(
        try await self.pod.execInContainer(id, processID: processID, configuration: configure),
        output: output
      )
    }
  }

  /// Returns a `[String]`.
  func listContainers(completion: RustCompletion) -> CzTask {
    .awaiting(completion) { await self.pod.listContainers() }
  }

  func statistics(
    hasContainerIDs: Bool,
    containerIDs: RustVec<RustString>,
    categories: Int64,
    completion: RustCompletion
  ) -> CzTask {
    let containerIDs = hasContainerIDs ? strings(containerIDs) : nil
    let categories = StatCategory(rawValue: Int(categories))

    return .awaiting(completion) {
      try await self.pod.statistics(containerIDs: containerIDs, categories: categories)
    }
  }

  /// Rust takes ownership of the descriptor, because the `FileHandle` doesn't
  /// close it.
  func dialVsock(port: UInt32, completion: RustCompletion) -> CzTask {
    .awaiting(completion) { try await self.pod.dialVsock(port: port).fileDescriptor }
  }

  /// Returns the instance that `withVirtualMachineInstance` passes to its
  /// closure. Rust then calls its own closure with the instance.
  func virtualMachineInstance(completion: RustCompletion) -> CzTask {
    .awaiting(completion) { CzVirtualMachineInstance(try await self.pod.withVirtualMachineInstance { $0 }) }
  }

  func filesystemOperation(
    id: RustStr,
    operation: FilesystemOperationKind,
    path: RustStr,
    completion: RustCompletion
  ) -> CzTask {
    let id = id.toString()
    let path = path.toString()
    let operation = FilesystemOperation(operation)

    return .awaiting(completion) { try await self.pod.filesystemOperation(id, operation: operation, path: path) }
  }

  func filesystemOperation(
    volume: RustStr,
    operation: FilesystemOperationKind,
    completion: RustCompletion
  ) -> CzTask {
    let volume = volume.toString()
    let operation = FilesystemOperation(operation)

    return .awaiting(completion) { try await self.pod.filesystemOperation(volume: volume, operation: operation) }
  }

  func closeContainerStdin(id: RustStr, completion: RustCompletion) -> CzTask {
    let id = id.toString()

    return .awaiting(completion) { try await self.pod.closeContainerStdin(id) }
  }

  func relayUnixSocket(id: RustStr, socket: CzUnixSocketConfiguration, completion: RustCompletion) -> CzTask {
    let id = id.toString()
    let socket = socket.configuration

    return .awaiting(completion) { try await self.pod.relayUnixSocket(id, socket: socket) }
  }

  func attachVolume(volume: RustPodVolume, completion: RustCompletion) -> CzTask {
    .preparing(completion) {
      let volume = try LinuxPod.PodVolume(volume)

      return { try await self.pod.attachVolume(volume) }
    }
  }
}

extension CzResult {
  func linuxPod() -> CzLinuxPod { taken() }
}
