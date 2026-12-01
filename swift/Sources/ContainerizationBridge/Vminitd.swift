//===----------------------------------------------------------------------===//
// `Vminitd`, from Containerization: the client of the agent running in the
// guest, which `VZVirtualMachineInstance.dialAgent()` returns.
//===----------------------------------------------------------------------===//

import Containerization
import ContainerizationExtras
import ContainerizationOCI
import ContainerizationOS
import Foundation

final class CzVminitd: Sendable {
  let agent: Vminitd

  init(_ agent: Vminitd) {
    self.agent = agent
  }

  /// Another handle on the same agent connection, as a copy of Swift's
  /// struct.
  func duplicate() -> CzVminitd {
    CzVminitd(agent)
  }

  func standardSetup(completion: RustCompletion) -> CzTask {
    .awaiting(completion) { try await self.agent.standardSetup() }
  }

  func close(completion: RustCompletion) -> CzTask {
    .awaiting(completion) { try await self.agent.close() }
  }

  func filesystemOperation(
    operation: FilesystemOperationKind,
    path: RustStr,
    containerID: RustString?,
    completion: RustCompletion
  ) -> CzTask {
    let path = path.toString()
    let containerID = containerID?.toString()
    let operation = FilesystemOperation(operation)

    return .awaiting(completion) {
      try await self.agent.filesystemOperation(operation: operation, path: path, containerID: containerID)
    }
  }

  func getenv(key: RustStr, completion: RustCompletion) -> CzTask {
    let key = key.toString()

    return .awaiting(completion) { try await self.agent.getenv(key: key) }
  }

  func setenv(key: RustStr, value: RustStr, completion: RustCompletion) -> CzTask {
    let key = key.toString()
    let value = value.toString()

    return .awaiting(completion) { try await self.agent.setenv(key: key, value: value) }
  }

  func mount(mount: RustOciMount, completion: RustCompletion) -> CzTask {
    let mount = ContainerizationOCI.Mount(mount)

    return .awaiting(completion) { try await self.agent.mount(mount) }
  }

  func umount(path: RustStr, flags: Int32, completion: RustCompletion) -> CzTask {
    let path = path.toString()

    return .awaiting(completion) { try await self.agent.umount(path: path, flags: flags) }
  }

  func mkdir(path: RustStr, all: Bool, perms: UInt32, completion: RustCompletion) -> CzTask {
    let path = path.toString()

    return .awaiting(completion) { try await self.agent.mkdir(path: path, all: all, perms: perms) }
  }

  func kill(pid: Int32, signal: Int32, completion: RustCompletion) -> CzTask {
    .awaiting(completion) { try await self.agent.kill(pid: pid, signal: signal) }
  }

  func sync(completion: RustCompletion) -> CzTask {
    .awaiting(completion) { try await self.agent.sync() }
  }

  /// `options` stands for `nil` when `hasOptions` is false.
  func createProcess(
    id: RustStr,
    containerID: RustString?,
    stdinPort: UInt32?,
    stdoutPort: UInt32?,
    stderrPort: UInt32?,
    ociRuntimePath: RustString?,
    configuration: RustSpec,
    hasOptions: Bool,
    options: RustVec<UInt8>,
    completion: RustCompletion
  ) -> CzTask {
    let id = id.toString()
    let containerID = containerID?.toString()
    let ociRuntimePath = ociRuntimePath?.toString()
    let configuration = ContainerizationOCI.Spec(configuration)
    let options = hasOptions ? Data(options) : nil

    return .awaiting(completion) {
      try await self.agent.createProcess(
        id: id,
        containerID: containerID,
        stdinPort: stdinPort,
        stdoutPort: stdoutPort,
        stderrPort: stderrPort,
        ociRuntimePath: ociRuntimePath,
        configuration: configuration,
        options: options
      )
    }
  }

  func startProcess(id: RustStr, containerID: RustString?, completion: RustCompletion) -> CzTask {
    let id = id.toString()
    let containerID = containerID?.toString()

    return .awaiting(completion) { try await self.agent.startProcess(id: id, containerID: containerID) }
  }

  func signalProcess(id: RustStr, containerID: RustString?, signal: Int32, completion: RustCompletion) -> CzTask {
    let id = id.toString()
    let containerID = containerID?.toString()

    return .awaiting(completion) {
      try await self.agent.signalProcess(id: id, containerID: containerID, signal: signal)
    }
  }

  func resizeProcess(
    id: RustStr,
    containerID: RustString?,
    columns: UInt32,
    rows: UInt32,
    completion: RustCompletion
  ) -> CzTask {
    let id = id.toString()
    let containerID = containerID?.toString()

    return .awaiting(completion) {
      try await self.agent.resizeProcess(id: id, containerID: containerID, columns: columns, rows: rows)
    }
  }

  func waitProcess(
    id: RustStr,
    containerID: RustString?,
    timeoutInSeconds: Int64?,
    completion: RustCompletion
  ) -> CzTask {
    let id = id.toString()
    let containerID = containerID?.toString()

    return .awaiting(completion) {
      try await self.agent.waitProcess(id: id, containerID: containerID, timeoutInSeconds: timeoutInSeconds)
    }
  }

  func deleteProcess(id: RustStr, containerID: RustString?, completion: RustCompletion) -> CzTask {
    let id = id.toString()
    let containerID = containerID?.toString()

    return .awaiting(completion) { try await self.agent.deleteProcess(id: id, containerID: containerID) }
  }

  func closeProcessStdin(id: RustStr, containerID: RustString?, completion: RustCompletion) -> CzTask {
    let id = id.toString()
    let containerID = containerID?.toString()

    return .awaiting(completion) { try await self.agent.closeProcessStdin(id: id, containerID: containerID) }
  }

  func up(name: RustStr, mtu: UInt32?, completion: RustCompletion) -> CzTask {
    let name = name.toString()

    return .awaiting(completion) { try await self.agent.up(name: name, mtu: mtu) }
  }

  func down(name: RustStr, completion: RustCompletion) -> CzTask {
    let name = name.toString()

    return .awaiting(completion) { try await self.agent.down(name: name) }
  }

  func addressAdd(name: RustStr, address: RustInterfaceAddress, completion: RustCompletion) -> CzTask {
    let agent = agent
    let name = name.toString()

    return .preparing(completion) {
      let address = try InterfaceAddress(address)

      return { try await agent.addressAdd(name: name, address: address) }
    }
  }

  func routeAddLink(name: RustStr, route: RustLinkRoute, completion: RustCompletion) -> CzTask {
    let name = name.toString()
    let route = LinkRoute(route)

    return .awaiting(completion) { try await self.agent.routeAddLink(name: name, route: route) }
  }

  func routeAddDefault(name: RustStr, route: RustDefaultRoute, completion: RustCompletion) -> CzTask {
    let name = name.toString()
    let route = DefaultRoute(route)

    return .awaiting(completion) { try await self.agent.routeAddDefault(name: name, route: route) }
  }

  func configureDNS(config: RustDns, location: RustStr, completion: RustCompletion) -> CzTask {
    let config = DNS(config)
    let location = location.toString()

    return .awaiting(completion) { try await self.agent.configureDNS(config: config, location: location) }
  }

  func configureHosts(config: RustHosts, location: RustStr, completion: RustCompletion) -> CzTask {
    let config = Hosts(config)
    let location = location.toString()

    return .awaiting(completion) { try await self.agent.configureHosts(config: config, location: location) }
  }

  func containerStatistics(
    containerIDs: RustVec<RustString>,
    categories: Int64,
    completion: RustCompletion
  ) -> CzTask {
    let containerIDs = strings(containerIDs)
    let categories = StatCategory(rawValue: Int(categories))

    return .awaiting(completion) {
      try await self.agent.containerStatistics(containerIDs: containerIDs, categories: categories)
    }
  }

  func setupEmulator(binaryPath: RustStr, configuration: RustBinfmtEntry, completion: RustCompletion) -> CzTask {
    let binaryPath = binaryPath.toString()
    // `Binfmt.Entry` isn't `Sendable`, though it holds only `String`s.
    nonisolated(unsafe) let configuration = Binfmt.Entry(configuration)

    return .awaiting(completion) {
      try await self.agent.setupEmulator(binaryPath: binaryPath, configuration: configuration)
    }
  }

  func setTime(sec: Int64, usec: Int32, completion: RustCompletion) -> CzTask {
    .awaiting(completion) { try await self.agent.setTime(sec: sec, usec: usec) }
  }

  func sysctl(keys: RustVec<RustString>, values: RustVec<RustString>, completion: RustCompletion) -> CzTask {
    let settings = dictionary(keys, values)

    return .awaiting(completion) { try await self.agent.sysctl(settings: settings) }
  }

  func stat(root: RustStr, path: RustStr, completion: RustCompletion) -> CzTask {
    let root = root.toString()
    let path = path.toString()

    return .awaiting(completion) { try await self.agent.stat(root: root, path: path) }
  }

  func copy(
    direction: CopyDirection,
    root: RustStr,
    path: RustStr,
    vsockPort: UInt32,
    mode: UInt32,
    createParents: Bool,
    isArchive: Bool,
    onMetadata: RustOnMetadata,
    completion: RustCompletion
  ) -> CzTask {
    let direction = Com_Apple_Containerization_Sandbox_V3_CopyRequest.Direction(direction)
    let root = root.toString()
    let path = path.toString()
    // This isn't `Sendable`, but Rust locks the closure, so any thread may
    // call it.
    nonisolated(unsafe) let onMetadata = onMetadata

    return .awaiting(completion) {
      try await self.agent.copy(
        direction: direction,
        root: root,
        path: path,
        vsockPort: vsockPort,
        mode: mode,
        createParents: createParents,
        isArchive: isArchive,
        onMetadata: { metadata in onMetadata.call(metadata.isArchive, metadata.totalSize) }
      )
    }
  }

  func enableRosetta(completion: RustCompletion) -> CzTask {
    .awaiting(completion) { try await self.agent.enableRosetta() }
  }

  func relaySocket(port: UInt32, configuration: CzUnixSocketConfiguration, completion: RustCompletion) -> CzTask {
    let configuration = configuration.configuration

    return .awaiting(completion) { try await self.agent.relaySocket(port: port, configuration: configuration) }
  }

  func stopSocketRelay(configuration: CzUnixSocketConfiguration, completion: RustCompletion) -> CzTask {
    let configuration = configuration.configuration

    return .awaiting(completion) { try await self.agent.stopSocketRelay(configuration: configuration) }
  }
}

extension Com_Apple_Containerization_Sandbox_V3_CopyRequest.Direction {
  /// The direction the bridge's `CopyDirection` names.
  fileprivate init(_ direction: CopyDirection) {
    self =
      switch direction {
      case .CopyIn: .copyIn
      case .CopyOut: .copyOut
      }
  }
}

extension CzVirtualMachineInstance {
  func dialAgent(completion: RustCompletion) -> CzTask {
    .awaiting(completion) { CzVminitd(try await self.instance.dialAgent()) }
  }
}

extension CzResult {
  func vminitd() -> CzVminitd { taken() }
}
