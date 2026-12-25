//! Network addresses: IP and MAC addresses, prefixes, and CIDR blocks.
//!
//! Parsing, formatting and computed properties such as `isLoopback` call Swift,
//! so they return [`Error::Unavailable`] off macOS.

mod address_error;
pub mod cidr;
mod cidr_v4;
mod cidr_v6;
mod ip_address;
mod ipv4_address;
mod ipv6_address;
mod mac_address;
mod prefix;

pub use self::address_error::AddressError;
pub use self::cidr::CIDR;
pub use self::cidr_v4::CIDRv4;
pub use self::cidr_v6::CIDRv6;
pub use self::ip_address::IPAddress;
pub use self::ipv4_address::IPv4Address;
pub use self::ipv6_address::IPv6Address;
pub use self::mac_address::MACAddress;
pub use self::prefix::Prefix;

use crate::error::Error;
use crate::platform;
use crate::platform::ffi;
use std::cmp::Ordering;

fn boolean(result: ffi::CzResult, action: &str) -> Result<bool, Error> {
  platform::get(result, action).map(|result| result.boolean())
}

fn description(result: ffi::CzResult, action: &str) -> Result<String, Error> {
  platform::get(result, action).map(|result| result.text())
}

/// Derives a partial order by evaluating Swift's `<` in both directions.
/// Returns `None` when neither value is less but the two differ. It panics off
/// macOS, where Swift is unavailable.
fn ordering<T: PartialEq>(lhs: &T, rhs: &T, less: impl Fn(&T, &T) -> Result<bool, Error>) -> Option<Ordering> {
  let less = |lhs, rhs| less(lhs, rhs).unwrap_or_else(|error| panic!("{error}"));

  if less(lhs, rhs) {
    Some(Ordering::Less)
  } else if less(rhs, lhs) {
    Some(Ordering::Greater)
  } else if lhs == rhs {
    Some(Ordering::Equal)
  } else {
    None
  }
}
