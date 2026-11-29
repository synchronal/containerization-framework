//! Getters for the addresses, interface addresses and routes Swift reads, and
//! the addresses, prefixes and CIDR blocks Rust builds from an outcome.

use super::present;
use crate::bridge::ffi;
use crate::containerization_extras;
use crate::containerization_extras::address;

impl address::IPv6Address {
  /// An address whose `UInt128` value crossed as two halves.
  pub(crate) fn from_halves(high: u64, low: u64, zone: Option<String>) -> Self {
    Self::new(u128::from(high) << 64 | u128::from(low), zone)
  }

  pub(crate) fn value_high(&self) -> u64 {
    (self.value >> 64) as u64
  }

  pub(crate) fn value_low(&self) -> u64 {
    self.value as u64
  }

  getters! {
    optional_str zone;
  }
}

impl address::IPAddress {
  pub(crate) fn holds_v6(&self) -> bool {
    matches!(self, Self::V6(_))
  }

  pub(crate) fn v4_value(&self) -> u32 {
    match self {
      Self::V4(address) => address.value,
      Self::V6(_) => unreachable!("Swift asks for an IPv4 value only after `holds_v6`"),
    }
  }

  pub(crate) fn v6(&self) -> &address::IPv6Address {
    match self {
      Self::V6(address) => address,
      Self::V4(_) => unreachable!("Swift asks for an IPv6 address only after `holds_v6`"),
    }
  }
}

impl containerization_extras::InterfaceAddress {
  pub(crate) fn ipv4_address_value(&self) -> u32 {
    self.ipv4_address.address.value
  }

  pub(crate) fn ipv4_address_prefix(&self) -> u8 {
    self.ipv4_address.prefix.length
  }

  pub(crate) fn has_ipv6_address(&self) -> bool {
    self.ipv6_address.is_some()
  }

  pub(crate) fn ipv6_address_address(&self) -> &address::IPv6Address {
    &self.ipv6().address
  }

  pub(crate) fn ipv6_address_prefix(&self) -> u8 {
    self.ipv6().prefix.length
  }

  fn ipv6(&self) -> &address::CIDRv6 {
    present(&self.ipv6_address)
  }
}

impl containerization_extras::LinkRoute {
  pub(crate) fn ipv4_destination(&self) -> Option<u32> {
    self.ipv4_destination.map(|address| address.value)
  }

  pub(crate) fn ipv4_source(&self) -> Option<u32> {
    self.ipv4_source.map(|address| address.value)
  }

  getters! {
    present ipv6_destination: address::IPv6Address => has_ipv6_destination;
    present ipv6_source: address::IPv6Address => has_ipv6_source;
  }
}

impl containerization_extras::DefaultRoute {
  pub(crate) fn ipv4_gateway(&self) -> Option<u32> {
    self.ipv4_gateway.map(|address| address.value)
  }

  getters! {
    present ipv6_gateway: address::IPv6Address => has_ipv6_gateway;
  }
}

impl ffi::CzOutcome {
  /// The `AddressError` an outcome holds.
  pub(crate) fn address_error(&self) -> address::AddressError {
    type Case = ffi::AddressErrorCase;

    match self.address_error_case() {
      Case::UnableToParse => address::AddressError::UnableToParse,
      Case::InvalidZoneIdentifier => address::AddressError::InvalidZoneIdentifier,
      Case::InvalidIPv4SuffixInIPv6Address => address::AddressError::InvalidIPv4SuffixInIPv6Address,
      Case::MultipleEllipsis => address::AddressError::MultipleEllipsis,
      Case::InvalidHexGroup => address::AddressError::InvalidHexGroup,
      Case::MalformedAddress => address::AddressError::MalformedAddress,
      Case::IncompleteAddress => address::AddressError::IncompleteAddress,
    }
  }

  /// The `AllocatorError` an outcome holds.
  pub(crate) fn allocator_error(&self) -> containerization_extras::AllocatorError {
    type AllocatorError = containerization_extras::AllocatorError;
    type Case = ffi::AllocatorErrorCase;
    let payload = self.allocator_error_payload();
    let text = || payload.at(0).text();

    match self.allocator_error_case() {
      Case::AllocatorDisabled => AllocatorError::AllocatorDisabled,
      Case::AllocatorFull => AllocatorError::AllocatorFull,
      Case::AlreadyAllocated => AllocatorError::AlreadyAllocated(text()),
      Case::InvalidAddress => AllocatorError::InvalidAddress(text()),
      Case::InvalidArgument => AllocatorError::InvalidArgument(text()),
      Case::InvalidIndex => AllocatorError::InvalidIndex(payload.at(0).integer() as isize),
      Case::NotAllocated => AllocatorError::NotAllocated(text()),
      Case::RangeExceeded => AllocatorError::RangeExceeded,
    }
  }

  /// The `CIDR.Error` an outcome holds.
  pub(crate) fn cidr_error(&self) -> address::cidr::Error {
    let payload = self.cidr_error_payload();

    match self.cidr_error_case() {
      ffi::CIDRErrorCase::InvalidCIDR => address::cidr::Error::InvalidCIDR {
        cidr: payload.at(0).text(),
      },
      ffi::CIDRErrorCase::InvalidAddressRange => address::cidr::Error::InvalidAddressRange {
        lower: payload.at(0).text(),
        upper: payload.at(1).text(),
      },
    }
  }

  pub(crate) fn ipv4_address(&self) -> address::IPv4Address {
    address::IPv4Address::new(self.ipv4_value())
  }

  pub(crate) fn ipv6_address(&self) -> address::IPv6Address {
    address::IPv6Address::from_halves(self.ipv6_high(), self.ipv6_low(), self.ipv6_zone())
  }

  pub(crate) fn ip_address(&self) -> address::IPAddress {
    if self.is_ipv6() {
      address::IPAddress::V6(self.ipv6_address())
    } else {
      address::IPAddress::V4(self.ipv4_address())
    }
  }

  pub(crate) fn prefix(&self) -> address::Prefix {
    address::Prefix {
      length: self.prefix_length(),
    }
  }

  pub(crate) fn cidr_v4(&self) -> address::CIDRv4 {
    address::CIDRv4 {
      address: self.ipv4_address(),
      prefix: self.prefix(),
    }
  }

  pub(crate) fn cidr_v6(&self) -> address::CIDRv6 {
    address::CIDRv6 {
      address: self.ipv6_address(),
      prefix: self.prefix(),
    }
  }

  pub(crate) fn cidr(&self) -> address::CIDR {
    if self.is_ipv6() {
      address::CIDR::V6(self.ipv6_address(), self.prefix())
    } else {
      address::CIDR::V4(self.ipv4_address(), self.prefix())
    }
  }

  pub(crate) fn mac_address(&self) -> address::MACAddress {
    address::MACAddress {
      value: self.mac_value(),
    }
  }

  /// The `IPv4Address?` an outcome holds.
  pub(crate) fn optional_ipv4_address(&self) -> Option<address::IPv4Address> {
    self.optional(Self::ipv4_address)
  }

  /// The `IPv6Address?` an outcome holds.
  pub(crate) fn optional_ipv6_address(&self) -> Option<address::IPv6Address> {
    self.optional(Self::ipv6_address)
  }

  /// The `CIDRv6?` an outcome holds.
  pub(crate) fn optional_cidr_v6(&self) -> Option<address::CIDRv6> {
    self.optional(Self::cidr_v6)
  }

  /// The `MACAddress?` an outcome holds.
  pub(crate) fn optional_mac_address(&self) -> Option<address::MACAddress> {
    self.optional(Self::mac_address)
  }

  pub(crate) fn uint128(&self) -> u128 {
    u128::from(self.wide_high()) << 64 | u128::from(self.wide_low())
  }
}
