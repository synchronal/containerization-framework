//===----------------------------------------------------------------------===//
// Containerization's `VmnetNetwork` and its `Interface`, and the `Network?`
// that `ContainerManager`'s initializers take.
//===----------------------------------------------------------------------===//

import Containerization
import ContainerizationExtras
import vmnet

/// A `Network?`.
final class CzNetwork: Sendable {
  let network: (any Network)?

  init(_ network: (any Network)?) {
    self.network = network
  }
}

func noNetwork() -> CzNetwork {
  CzNetwork(nil)
}

/// Unchecked: the interface methods mutate `network`, but they take `&mut self`
/// in Rust, so calls never overlap.
final class CzVmnetNetwork: @unchecked Sendable {
  var network: VmnetNetwork

  init(_ network: VmnetNetwork) {
    self.network = network
  }

  /// Returns a copy, because `VmnetNetwork` is a struct that Swift passes to
  /// the manager by value.
  func asNetwork() -> CzNetwork {
    CzNetwork(network)
  }

  func subnet() -> CzResult {
    CzResult.holding(network.subnet)
  }

  func prefixV6() -> CzResult {
    CzResult.holding(network.prefixV6)
  }

  func ipv4Gateway() -> CzResult {
    CzResult.holding(network.ipv4Gateway)
  }

  func ipv6Gateway() -> CzResult {
    CzResult.holding(network.ipv6Gateway)
  }

  func createInterface(id: RustStr) -> CzResult {
    let id = id.toString()

    return CzResult { absent(try vmnetInterface(network.createInterface(id))) }
  }

  func createInterface(id: RustStr, mtu: UInt32) -> CzResult {
    let id = id.toString()

    return CzResult { absent(try vmnetInterface(network.createInterface(id, mtu: mtu))) }
  }

  func createInterfaceWithoutGateway(id: RustStr) -> CzResult {
    let id = id.toString()

    return CzResult { absent(try vmnetInterface(network.createInterfaceWithoutGateway(id))) }
  }

  func releaseInterface(id: RustStr) -> CzResult {
    let id = id.toString()

    return CzResult { try network.releaseInterface(id) }
  }
}

/// Wraps the interface that a `VmnetNetwork` `create` method returns, which is
/// always a `VmnetNetwork.Interface`.
private func vmnetInterface(_ interface: (any Interface)?) -> CzVmnetInterface? {
  interface.map { interface in
    guard let interface = interface as? VmnetNetwork.Interface else {
      preconditionFailure("VmnetNetwork made a \(type(of: interface))")
    }
    return CzVmnetInterface(interface)
  }
}

/// Public because swift-bridge generates public glue for the Rust methods that
/// take a `CzVmnetInterface`.
public final class CzVmnetInterface: Sendable {
  let interface: VmnetNetwork.Interface

  init(_ interface: VmnetNetwork.Interface) {
    self.interface = interface
  }

  func duplicate() -> CzVmnetInterface {
    CzVmnetInterface(interface)
  }

  func ipv4Address() -> CzResult {
    CzResult.holding(interface.ipv4Address)
  }

  func ipv4Gateway() -> CzResult {
    CzResult.holding(interface.ipv4Gateway)
  }

  func ipv6Address() -> CzResult {
    CzResult.holding(interface.ipv6Address)
  }

  func ipv6Gateway() -> CzResult {
    CzResult.holding(interface.ipv6Gateway)
  }

  func macAddress() -> CzResult {
    CzResult.holding(interface.macAddress)
  }

  func mtu() -> UInt32 {
    interface.mtu
  }
}

func vmnetNetwork(
  mode: VmnetMode,
  subnetAddress: UInt32?,
  subnetPrefix: UInt8,
  hasPrefixV6: Bool,
  prefixV6Address: RustIPv6Address,
  prefixV6Length: UInt8
) -> CzResult {
  let mode: operating_modes_t =
    switch mode {
    case .Shared: .VMNET_SHARED_MODE
    case .Host: .VMNET_HOST_MODE
    case .Bridged: .VMNET_BRIDGED_MODE
    }

  return CzResult {
    let subnet = try subnetAddress.map { try CIDRv4(bridged: $0, prefix: subnetPrefix) }
    let prefixV6 = hasPrefixV6 ? try CIDRv6(bridged: prefixV6Address, prefix: prefixV6Length) : nil

    return CzVmnetNetwork(try VmnetNetwork(mode: mode, subnet: subnet, prefixV6: prefixV6))
  }
}

extension CzResult {
  func vmnetNetwork() -> CzVmnetNetwork { taken() }
  func vmnetInterface() -> CzVmnetInterface { taken() }
}
