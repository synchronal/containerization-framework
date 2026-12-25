//===----------------------------------------------------------------------===//
// `ContainerManager`, from Containerization.
//===----------------------------------------------------------------------===//

import Containerization
import ContainerizationExtras
import Foundation

// The initializers that take an image store are methods on the store, because
// swift-bridge can't pass a borrowed Swift type as an argument.
extension CzImageStore {
  func containerManager(
    kernel: RustKernel,
    initfs: RustMount,
    network: CzNetwork,
    rosetta: Bool,
    nestedVirtualization: Bool,
    snapshots: CzSnapshots
  ) -> CzResult {
    let initfs = Containerization.Mount(initfs)
    let network = network.network
    let snapshots = snapshots.snapshots
    let store = store

    return CzResult {
      CzContainerManager(
        try ContainerManager(
          kernel: try Kernel(kernel),
          initfs: initfs,
          imageStore: store,
          network: network,
          rosetta: rosetta,
          nestedVirtualization: nestedVirtualization,
          snapshots: snapshots
        )
      )
    }
  }

  func containerManager(
    kernel: RustKernel,
    initfsReference: RustStr,
    network: CzNetwork,
    rosetta: Bool,
    nestedVirtualization: Bool,
    snapshots: CzSnapshots,
    completion: RustCompletion
  ) -> CzTask {
    let reference = initfsReference.toString()
    let network = network.network
    let snapshots = snapshots.snapshots
    let store = store

    return .preparing(completion) {
      let kernel = try Kernel(kernel)

      return {
        CzContainerManager(
          try await ContainerManager(
            kernel: kernel,
            initfsReference: reference,
            imageStore: store,
            network: network,
            rosetta: rosetta,
            nestedVirtualization: nestedVirtualization,
            snapshots: snapshots
          )
        )
      }
    }
  }

  func containerManager(vmm: CzVirtualMachineManager, network: CzNetwork, snapshots: CzSnapshots) -> CzResult {
    let vmm = vmm.manager
    let network = network.network
    let snapshots = snapshots.snapshots
    let store = store

    return CzResult {
      CzContainerManager(
        try ContainerManager(vmm: vmm, imageStore: store, network: network, snapshots: snapshots)
      )
    }
  }
}

/// If `root` is `nil`, the manager uses `ImageStore.default`.
func containerManagerAtRoot(
  kernel: RustKernel,
  initfs: RustMount,
  root: RustString?,
  network: CzNetwork,
  rosetta: Bool,
  nestedVirtualization: Bool,
  snapshots: CzSnapshots
) -> CzResult {
  let initfs = Containerization.Mount(initfs)
  let root = root.map { URL(filePath: $0.toString()) }
  let network = network.network
  let snapshots = snapshots.snapshots

  return CzResult {
    CzContainerManager(
      try ContainerManager(
        kernel: try Kernel(kernel),
        initfs: initfs,
        root: root,
        network: network,
        rosetta: rosetta,
        nestedVirtualization: nestedVirtualization,
        snapshots: snapshots
      )
    )
  }
}

func containerManagerAtRoot(
  kernel: RustKernel,
  initfsReference: RustStr,
  root: RustString?,
  network: CzNetwork,
  rosetta: Bool,
  nestedVirtualization: Bool,
  snapshots: CzSnapshots,
  completion: RustCompletion
) -> CzTask {
  let reference = initfsReference.toString()
  let root = root.map { URL(filePath: $0.toString()) }
  let network = network.network
  let snapshots = snapshots.snapshots

  return .preparing(completion) {
    let kernel = try Kernel(kernel)

    return {
      CzContainerManager(
        try await ContainerManager(
          kernel: kernel,
          initfsReference: reference,
          root: root,
          network: network,
          rosetta: rosetta,
          nestedVirtualization: nestedVirtualization,
          snapshots: snapshots
        )
      )
    }
  }
}

func containerManagerAtRoot(
  vmm: CzVirtualMachineManager,
  root: RustString?,
  network: CzNetwork,
  snapshots: CzSnapshots
) -> CzResult {
  let vmm = vmm.manager
  let root = root.map { URL(filePath: $0.toString()) }
  let network = network.network
  let snapshots = snapshots.snapshots

  return CzResult {
    CzContainerManager(try ContainerManager(vmm: vmm, root: root, network: network, snapshots: snapshots))
  }
}

/// The configuration closure for `ContainerManager.create`.
private func configuredContainer(
  _ seed: RustLinuxContainerConfiguration,
  by configuration: RustConfigureContainer
) -> @Sendable (inout LinuxContainer.Configuration) throws -> Void {
  configuring(
    seed,
    fill: { fill($0, from: $1) },
    call: { configuration.call($0) },
    make: { try LinuxContainer.Configuration($0) }
  )
}

/// The arguments that `create` and `createFromReference` read from Rust before
/// they await the manager.
private struct Creation: Sendable {
  let rootfsSizeInBytes: UInt64
  let writableLayerSizeInBytes: UInt64?
  let readOnly: Bool
  let networking: Bool
  let vm: VMResources
  let progress: ProgressHandler?
  let configure: @Sendable (inout LinuxContainer.Configuration) throws -> Void

  init(
    _ options: RustCreateOptions,
    _ progress: RustProgressHandler,
    _ seed: RustLinuxContainerConfiguration,
    _ configuration: RustConfigureContainer
  ) {
    rootfsSizeInBytes = options.rootfsSizeInBytes()
    writableLayerSizeInBytes = options.writableLayerSizeInBytes()
    readOnly = options.readOnly()
    networking = options.networking()
    vm = VMResources(options.vmCpus(), options.vmMemoryInBytes())
    self.progress = progressHandler(progress)
    configure = configuredContainer(seed, by: configuration)
  }
}

/// Unchecked: `create`, `releaseNetwork` and `delete` mutate `manager`, but
/// they take `&mut self` in Rust, so calls never overlap. A `create` future
/// keeps the borrow until Swift returns, even if Rust drops the future early.
final class CzContainerManager: @unchecked Sendable {
  var manager: ContainerManager

  init(_ manager: ContainerManager) {
    self.manager = manager
  }

  func imageStore() -> CzImageStore {
    CzImageStore(manager.imageStore)
  }

  /// Returns a `CzSnapshotManager`, or `Absent` for `nil`.
  func snapshots() -> CzResult {
    CzResult.holding(manager.snapshots.map(CzSnapshotManager.init))
  }

  /// `create(_:reference:...)`. See `create` for `seed` and `configuration`.
  func createFromReference(
    id: RustStr,
    reference: RustStr,
    options: RustCreateOptions,
    progress: RustProgressHandler,
    seed: RustLinuxContainerConfiguration,
    configuration: RustConfigureContainer,
    completion: RustCompletion
  ) -> CzTask {
    let id = id.toString()
    let reference = reference.toString()
    let creation = Creation(options, progress, seed, configuration)

    return .awaiting(completion) {
      CzLinuxContainer(
        try await self.manager.create(
          id,
          reference: reference,
          rootfsSizeInBytes: creation.rootfsSizeInBytes,
          writableLayerSizeInBytes: creation.writableLayerSizeInBytes,
          readOnly: creation.readOnly,
          networking: creation.networking,
          vm: creation.vm,
          progress: creation.progress,
          configuration: creation.configure
        )
      )
    }
  }

  /// `configuration` is a Rust closure. The manager's configuration closure
  /// calls it on a thread of Swift's cooperative pool.
  ///
  /// `seed` is an empty Rust configuration, because Swift can't create a Rust
  /// value. The bridge fills it with the manager's initial configuration, and
  /// then `configuration` modifies it.
  func create(
    id: RustStr,
    image: CzImage,
    options: RustCreateOptions,
    progress: RustProgressHandler,
    seed: RustLinuxContainerConfiguration,
    configuration: RustConfigureContainer,
    completion: RustCompletion
  ) -> CzTask {
    let id = id.toString()
    let image = image.image
    let creation = Creation(options, progress, seed, configuration)

    return .awaiting(completion) {
      CzLinuxContainer(
        try await self.manager.create(
          id,
          image: image,
          rootfsSizeInBytes: creation.rootfsSizeInBytes,
          writableLayerSizeInBytes: creation.writableLayerSizeInBytes,
          readOnly: creation.readOnly,
          networking: creation.networking,
          vm: creation.vm,
          progress: creation.progress,
          configuration: creation.configure
        )
      )
    }
  }

  /// `create(_:image:rootfs:writableLayer:networking:vm:configuration:)`. See
  /// `create` for `seed` and `configuration`.
  func createWithRootfs(
    id: RustStr,
    image: CzImage,
    rootfs: RustMount,
    options: RustRootfsCreateOptions,
    seed: RustLinuxContainerConfiguration,
    configuration: RustConfigureContainer,
    completion: RustCompletion
  ) -> CzTask {
    let id = id.toString()
    let image = image.image
    let rootfs = Containerization.Mount(rootfs)
    let writableLayer = options.hasWritableLayer() ? Containerization.Mount(options.writableLayer()) : nil
    let networking = options.networking()
    let vm = VMResources(options.vmCpus(), options.vmMemoryInBytes())
    let configure = configuredContainer(seed, by: configuration)

    return .awaiting(completion) {
      CzLinuxContainer(
        try await self.manager.create(
          id,
          image: image,
          rootfs: rootfs,
          writableLayer: writableLayer,
          networking: networking,
          vm: vm,
          configuration: configure
        )
      )
    }
  }

  /// `create(_:image:rootfs:writableLayerSizeInBytes:networking:vm:configuration:)`.
  /// See `create` for `seed` and `configuration`.
  func createWithRootfsAndWritableLayerSize(
    id: RustStr,
    image: CzImage,
    rootfs: RustMount,
    writableLayerSizeInBytes: UInt64,
    networking: Bool,
    vmCpus: UInt32,
    vmMemoryInBytes: UInt64,
    seed: RustLinuxContainerConfiguration,
    configuration: RustConfigureContainer,
    completion: RustCompletion
  ) -> CzTask {
    let id = id.toString()
    let image = image.image
    let rootfs = Containerization.Mount(rootfs)
    let vm = VMResources(vmCpus, vmMemoryInBytes)
    let configure = configuredContainer(seed, by: configuration)

    return .awaiting(completion) {
      CzLinuxContainer(
        try await self.manager.create(
          id,
          image: image,
          rootfs: rootfs,
          writableLayerSizeInBytes: writableLayerSizeInBytes,
          networking: networking,
          vm: vm,
          configuration: configure
        )
      )
    }
  }

  func releaseNetwork(id: RustStr) -> CzResult {
    let id = id.toString()

    return CzResult { try self.manager.releaseNetwork(id) }
  }

  func delete(id: RustStr) -> CzResult {
    let id = id.toString()

    return CzResult { try self.manager.delete(id) }
  }
}

extension CzResult {
  func containerManager() -> CzContainerManager { taken() }
}
