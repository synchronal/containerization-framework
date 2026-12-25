use super::IPAddress;
use super::IPv4Address;
use super::IPv6Address;
use super::Prefix;
use super::boolean;
use super::description;
use crate::error;
use crate::error::SwiftQuoted;
use crate::platform;
use crate::platform::ffi;
use std::fmt;

/// `CIDR.Error`. The Swift type isn't `CustomStringConvertible`, so
/// [`fmt::Display`] matches the default string that Swift prints for the case.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Error {
  InvalidCIDR { cidr: String },
  InvalidAddressRange { lower: String, upper: String },
}

impl fmt::Display for Error {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::InvalidCIDR { cidr } => write!(formatter, "invalidCIDR(cidr: {})", SwiftQuoted(cidr)),
      Self::InvalidAddressRange { lower, upper } => write!(
        formatter,
        "invalidAddressRange(lower: {}, upper: {})",
        SwiftQuoted(lower),
        SwiftQuoted(upper)
      ),
    }
  }
}

impl std::error::Error for Error {}

/// `CIDR`. As in Swift, only the initializers validate the prefix against the
/// address family. A variant constructed directly accepts any prefix.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum CIDR {
  V4(IPv4Address, Prefix),
  V6(IPv6Address, Prefix),
}

impl CIDR {
  /// `CIDR(_ cidr: String)`.
  pub fn parse(cidr: &str) -> Result<Self, error::Error> {
    platform::get(ffi::cz_cidr_parse(cidr), format!("parse {cidr:?} as a CIDR block")).map(|result| result.cidr())
  }

  /// `CIDR(_ address:prefix:)`.
  pub fn new(address: &IPAddress, prefix: Prefix) -> Result<Self, error::Error> {
    platform::get(ffi::cz_cidr_new(address.clone(), prefix.length), "make a CIDR block").map(|result| result.cidr())
  }

  /// `CIDR(lower:upper:)`.
  pub fn from_range(lower: &IPAddress, upper: &IPAddress) -> Result<Self, error::Error> {
    platform::get(
      ffi::cz_cidr_from_range(lower.clone(), upper.clone()),
      "make a CIDR block from a range",
    )
    .map(|result| result.cidr())
  }

  /// `CIDR.address`.
  pub fn address(&self) -> Result<IPAddress, error::Error> {
    let (address, length) = self.parts();
    self.address_of(
      ffi::cz_cidr_address(address, length),
      "read the address of a CIDR block",
    )
  }

  /// `CIDR.prefix`.
  pub fn prefix(&self) -> Result<Prefix, error::Error> {
    let (address, length) = self.parts();
    platform::get(ffi::cz_cidr_prefix(address, length), "read the prefix of a CIDR block").map(|result| result.prefix())
  }

  /// `CIDR.lower`.
  pub fn lower(&self) -> Result<IPAddress, error::Error> {
    let (address, length) = self.parts();
    self.address_of(
      ffi::cz_cidr_lower(address, length),
      "read the lowest address of a CIDR block",
    )
  }

  /// `CIDR.upper`.
  pub fn upper(&self) -> Result<IPAddress, error::Error> {
    let (address, length) = self.parts();
    self.address_of(
      ffi::cz_cidr_upper(address, length),
      "read the highest address of a CIDR block",
    )
  }

  fn address_of(&self, result: ffi::CzResult, action: &str) -> Result<IPAddress, error::Error> {
    platform::get(result, action).map(|result| result.ip_address())
  }

  /// `CIDR.contains(_:)`.
  pub fn contains(&self, ip: &IPAddress) -> Result<bool, error::Error> {
    let (address, length) = self.parts();
    boolean(
      ffi::cz_cidr_contains(address, length, ip.clone()),
      "check whether a CIDR block contains an address",
    )
  }

  /// `CIDR.description`.
  pub fn description(&self) -> Result<String, error::Error> {
    let (address, length) = self.parts();
    description(ffi::cz_cidr_description(address, length), "describe a CIDR block")
  }

  /// The address and prefix length, in the form that the bridge accepts.
  fn parts(&self) -> (IPAddress, u8) {
    match self {
      Self::V4(address, prefix) => (IPAddress::V4(*address), prefix.length),
      Self::V6(address, prefix) => (IPAddress::V6(address.clone()), prefix.length),
    }
  }
}
