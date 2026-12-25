//===----------------------------------------------------------------------===//
// The initializers and members of ContainerizationExtras' address types. Their
// conversions to and from Rust are in `Model/AddressModel.swift`.
//===----------------------------------------------------------------------===//

import Containerization
import ContainerizationExtras
import Foundation

// MARK: IPv4Address

func ipv4AddressFromBytes(bytes: RustVec<UInt8>) -> CzResult {
  let bytes = [UInt8](bytes)

  return CzResult { try IPv4Address(bytes) }
}

func parseIPv4Address(string: RustStr) -> CzResult {
  let string = string.toString()

  return CzResult { try IPv4Address(string) }
}

func ipv4AddressBytes(value: UInt32) -> CzResult {
  CzResult { IPv4Address(value).bytes }
}

func ipv4AddressDescription(value: UInt32) -> CzResult {
  CzResult { IPv4Address(value).description }
}

func ipv4AddressIsUnspecified(value: UInt32) -> CzResult {
  CzResult { IPv4Address(value).isUnspecified }
}

func ipv4AddressIsLoopback(value: UInt32) -> CzResult {
  CzResult { IPv4Address(value).isLoopback }
}

func ipv4AddressIsMulticast(value: UInt32) -> CzResult {
  CzResult { IPv4Address(value).isMulticast }
}

func ipv4AddressIsLinkLocal(value: UInt32) -> CzResult {
  CzResult { IPv4Address(value).isLinkLocal }
}

func ipv4AddressIsBroadcast(value: UInt32) -> CzResult {
  CzResult { IPv4Address(value).isBroadcast }
}

func ipv4AddressLessThan(lhs: UInt32, rhs: UInt32) -> CzResult {
  CzResult { IPv4Address(lhs) < IPv4Address(rhs) }
}

// MARK: IPv6Address

func parseIPv6Address(address: RustStr) -> CzResult {
  let address = address.toString()

  return CzResult { try IPv6Address(address) }
}

func ipv6AddressFromBytes(bytes: RustVec<UInt8>, zone: RustString?) -> CzResult {
  let bytes = [UInt8](bytes)
  let zone = zone?.toString()

  return CzResult { try IPv6Address(bytes, zone: zone) }
}

func ipv6AddressUnspecified() -> CzResult {
  CzResult { IPv6Address.unspecified }
}

func ipv6AddressLoopback() -> CzResult {
  CzResult { IPv6Address.loopback }
}

func ipv6AddressBytes(address: RustIPv6Address) -> CzResult {
  let address = IPv6Address(address)

  return CzResult { address.bytes }
}

func ipv6AddressDescription(address: RustIPv6Address) -> CzResult {
  let address = IPv6Address(address)

  return CzResult { address.description }
}

func ipv6AddressIsUnspecified(address: RustIPv6Address) -> CzResult {
  let address = IPv6Address(address)

  return CzResult { address.isUnspecified }
}

func ipv6AddressIsLoopback(address: RustIPv6Address) -> CzResult {
  let address = IPv6Address(address)

  return CzResult { address.isLoopback }
}

func ipv6AddressIsMulticast(address: RustIPv6Address) -> CzResult {
  let address = IPv6Address(address)

  return CzResult { address.isMulticast }
}

func ipv6AddressIsLinkLocal(address: RustIPv6Address) -> CzResult {
  let address = IPv6Address(address)

  return CzResult { address.isLinkLocal }
}

func ipv6AddressIsUniqueLocal(address: RustIPv6Address) -> CzResult {
  let address = IPv6Address(address)

  return CzResult { address.isUniqueLocal }
}

func ipv6AddressIsGlobalUnicast(address: RustIPv6Address) -> CzResult {
  let address = IPv6Address(address)

  return CzResult { address.isGlobalUnicast }
}

func ipv6AddressIsDocumentation(address: RustIPv6Address) -> CzResult {
  let address = IPv6Address(address)

  return CzResult { address.isDocumentation }
}

func ipv6AddressLessThan(lhs: RustIPv6Address, rhs: RustIPv6Address) -> CzResult {
  let lhs = IPv6Address(lhs)
  let rhs = IPv6Address(rhs)

  return CzResult { lhs < rhs }
}

// MARK: IPAddress

func parseIPAddress(string: RustStr) -> CzResult {
  let string = string.toString()

  return CzResult { try IPAddress(string) }
}

func ipAddressDescription(address: RustIpAddress) -> CzResult {
  let address = IPAddress(address)

  return CzResult { address.description }
}

func ipAddressIsV4(address: RustIpAddress) -> CzResult {
  let address = IPAddress(address)

  return CzResult { address.isV4 }
}

func ipAddressIsV6(address: RustIpAddress) -> CzResult {
  let address = IPAddress(address)

  return CzResult { address.isV6 }
}

func ipAddressIPv4(address: RustIpAddress) -> CzResult {
  let address = IPAddress(address)

  return CzResult { absent(address.ipv4) }
}

func ipAddressIPv6(address: RustIpAddress) -> CzResult {
  let address = IPAddress(address)

  return CzResult { absent(address.ipv6) }
}

func ipAddressIsLoopback(address: RustIpAddress) -> CzResult {
  let address = IPAddress(address)

  return CzResult { address.isLoopback }
}

func ipAddressIsMulticast(address: RustIpAddress) -> CzResult {
  let address = IPAddress(address)

  return CzResult { address.isMulticast }
}

func ipAddressIsUnspecified(address: RustIpAddress) -> CzResult {
  let address = IPAddress(address)

  return CzResult { address.isUnspecified }
}

// MARK: Prefix

func prefixWithLength(length: UInt8) -> CzResult {
  CzResult { absent(Prefix(length: length)) }
}

func prefixIPv4(length: UInt8) -> CzResult {
  CzResult { absent(Prefix.ipv4(length)) }
}

func prefixIPv6(length: UInt8) -> CzResult {
  CzResult { absent(Prefix.ipv6(length)) }
}

func prefixDescription(length: UInt8) -> CzResult {
  CzResult { try Prefix(bridged: length).description }
}

/// Widened to `UInt64`, which Rust reads with `uint64`.
func prefixSuffixMask32(length: UInt8) -> CzResult {
  CzResult { UInt64(try Prefix(bridged: length).suffixMask32) }
}

/// Widened to `UInt64`, which Rust reads with `uint64`.
func prefixPrefixMask32(length: UInt8) -> CzResult {
  CzResult { UInt64(try Prefix(bridged: length).prefixMask32) }
}

func prefixSuffixMask128(length: UInt8) -> CzResult {
  CzResult { try Prefix(bridged: length).suffixMask128 }
}

func prefixPrefixMask128(length: UInt8) -> CzResult {
  CzResult { try Prefix(bridged: length).prefixMask128 }
}

// MARK: CIDRv4

func parseCIDRv4(cidr: RustStr) -> CzResult {
  let cidr = cidr.toString()

  return CzResult { try CIDRv4(cidr) }
}

func cidrV4(address: UInt32, prefix: UInt8) -> CzResult {
  CzResult { try CIDRv4(bridged: address, prefix: prefix) }
}

func cidrV4FromRange(lower: UInt32, upper: UInt32) -> CzResult {
  CzResult { try CIDRv4(lower: IPv4Address(lower), upper: IPv4Address(upper)) }
}

func cidrV4Lower(address: UInt32, prefix: UInt8) -> CzResult {
  CzResult { try CIDRv4(bridged: address, prefix: prefix).lower }
}

func cidrV4Upper(address: UInt32, prefix: UInt8) -> CzResult {
  CzResult { try CIDRv4(bridged: address, prefix: prefix).upper }
}

func cidrV4Gateway(address: UInt32, prefix: UInt8) -> CzResult {
  CzResult { try CIDRv4(bridged: address, prefix: prefix).gateway }
}

func cidrV4Contains(address: UInt32, prefix: UInt8, ip: UInt32) -> CzResult {
  CzResult { try CIDRv4(bridged: address, prefix: prefix).contains(IPv4Address(ip)) }
}

func cidrV4Description(address: UInt32, prefix: UInt8) -> CzResult {
  CzResult { try CIDRv4(bridged: address, prefix: prefix).description }
}

// MARK: CIDRv6

func parseCIDRv6(cidr: RustStr) -> CzResult {
  let cidr = cidr.toString()

  return CzResult { try CIDRv6(cidr) }
}

func cidrV6(address: RustIPv6Address, prefix: UInt8) -> CzResult {
  CzResult { try CIDRv6(bridged: address, prefix: prefix) }
}

func cidrV6FromRange(lower: RustIPv6Address, upper: RustIPv6Address) -> CzResult {
  let lower = IPv6Address(lower)
  let upper = IPv6Address(upper)

  return CzResult { try CIDRv6(lower: lower, upper: upper) }
}

func cidrV6Lower(address: RustIPv6Address, prefix: UInt8) -> CzResult {
  CzResult { try CIDRv6(bridged: address, prefix: prefix).lower }
}

func cidrV6Upper(address: RustIPv6Address, prefix: UInt8) -> CzResult {
  CzResult { try CIDRv6(bridged: address, prefix: prefix).upper }
}

/// `gateway` is declared in an extension in Containerization, not in
/// ContainerizationExtras.
func cidrV6Gateway(address: RustIPv6Address, prefix: UInt8) -> CzResult {
  CzResult { try CIDRv6(bridged: address, prefix: prefix).gateway }
}

func cidrV6Contains(address: RustIPv6Address, prefix: UInt8, ip: RustIPv6Address) -> CzResult {
  let ip = IPv6Address(ip)

  return CzResult { try CIDRv6(bridged: address, prefix: prefix).contains(ip) }
}

func cidrV6Description(address: RustIPv6Address, prefix: UInt8) -> CzResult {
  CzResult { try CIDRv6(bridged: address, prefix: prefix).description }
}

// MARK: CIDR

func parseCIDR(cidr: RustStr) -> CzResult {
  let cidr = cidr.toString()

  return CzResult { try CIDR(cidr) }
}

func cidr(address: RustIpAddress, prefix: UInt8) -> CzResult {
  let address = IPAddress(address)

  return CzResult { try CIDR(address, prefix: Prefix(bridged: prefix)) }
}

func cidrFromRange(lower: RustIpAddress, upper: RustIpAddress) -> CzResult {
  let lower = IPAddress(lower)
  let upper = IPAddress(upper)

  return CzResult { try CIDR(lower: lower, upper: upper) }
}

func cidrAddress(address: RustIpAddress, prefix: UInt8) -> CzResult {
  CzResult { try CIDR(bridged: address, prefix: prefix).address }
}

func cidrPrefix(address: RustIpAddress, prefix: UInt8) -> CzResult {
  CzResult { try CIDR(bridged: address, prefix: prefix).prefix }
}

func cidrLower(address: RustIpAddress, prefix: UInt8) -> CzResult {
  CzResult { try CIDR(bridged: address, prefix: prefix).lower }
}

func cidrUpper(address: RustIpAddress, prefix: UInt8) -> CzResult {
  CzResult { try CIDR(bridged: address, prefix: prefix).upper }
}

func cidrContains(address: RustIpAddress, prefix: UInt8, ip: RustIpAddress) -> CzResult {
  let ip = IPAddress(ip)

  return CzResult { try CIDR(bridged: address, prefix: prefix).contains(ip) }
}

func cidrDescription(address: RustIpAddress, prefix: UInt8) -> CzResult {
  CzResult { try CIDR(bridged: address, prefix: prefix).description }
}

// MARK: MACAddress

func macAddress(value: UInt64) -> CzResult {
  CzResult { MACAddress(value) }
}

func macAddressFromBytes(bytes: RustVec<UInt8>) -> CzResult {
  let bytes = [UInt8](bytes)

  return CzResult { try MACAddress(bytes) }
}

func parseMACAddress(string: RustStr) -> CzResult {
  let string = string.toString()

  return CzResult { try MACAddress(string) }
}

func macAddressBytes(value: UInt64) -> CzResult {
  CzResult { MACAddress(value).bytes }
}

func macAddressDescription(value: UInt64) -> CzResult {
  CzResult { MACAddress(value).description }
}

func macAddressIsLocallyAdministered(value: UInt64) -> CzResult {
  CzResult { MACAddress(value).isLocallyAdministered }
}

func macAddressIsMulticast(value: UInt64) -> CzResult {
  CzResult { MACAddress(value).isMulticast }
}

func macAddressIPv6Address(value: UInt64, network: RustIPv6Address) -> CzResult {
  let network = IPv6Address(network)

  return CzResult { try MACAddress(value).ipv6Address(network: network) }
}

func macAddressLessThan(lhs: UInt64, rhs: UInt64) -> CzResult {
  CzResult { MACAddress(lhs) < MACAddress(rhs) }
}

extension CzResult {
  /// The static property that the `AddressError` equals.
  func addressErrorKind() -> AddressErrorKind {
    let error = taken() as AddressError

    switch error {
    case .unableToParse: return .UnableToParse
    case .invalidZoneIdentifier: return .InvalidZoneIdentifier
    case .invalidIPv4SuffixInIPv6Address: return .InvalidIPv4SuffixInIPv6Address
    case .multipleEllipsis: return .MultipleEllipsis
    case .invalidHexGroup: return .InvalidHexGroup
    case .malformedAddress: return .MalformedAddress
    case .incompleteAddress: return .IncompleteAddress
    default: preconditionFailure("Swift's AddressError has a value Rust lacks: \(error)")
    }
  }

  // `CIDR.Error`: the case and its associated values.

  func cidrErrorKind() -> CIDRErrorKind {
    switch taken() as CIDR.Error {
    case .invalidCIDR: .InvalidCIDR
    case .invalidAddressRange: .InvalidAddressRange
    }
  }

  func cidrErrorPayload() -> CzResult {
    switch taken() as CIDR.Error {
    case .invalidCIDR(let cidr): .holding([cidr] as [Any])
    case .invalidAddressRange(let lower, let upper): .holding([lower, upper] as [Any])
    }
  }
}
