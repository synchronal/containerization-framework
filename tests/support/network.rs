//! Static addresses on Virtualization.framework's built-in NAT network.

use containerization_framework as cfw;

/// The gateway is `.1`, and the broadcast address is `.255`.
pub const GATEWAY: &str = "192.168.64.1";
const PREFIX: u32 = 24;
const FIRST_HOST: u32 = 2;
const LAST_HOST: u32 = 250;

/// DNS through the NAT network's gateway.
pub fn gateway_dns() -> cfw::containerization::network::DNS {
  cfw::containerization::network::DNS {
    nameservers: vec![GATEWAY.to_string()],
    ..Default::default()
  }
}

/// The interface of the container `name` on the NAT network.
///
/// No allocator assigns addresses on this network, so the host address is a
/// hash of the name. It is stable for each container, and concurrent containers
/// are unlikely to share one.
pub fn interface(name: &str) -> cfw::containerization::network::NATInterface {
  // FNV-1a is short to write and spreads names well.
  let mut hash: u64 = 0xcbf2_9ce4_8422_2325;

  for byte in name.as_bytes() {
    hash ^= u64::from(*byte);
    hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
  }

  let host = FIRST_HOST + (hash % u64::from(LAST_HOST - FIRST_HOST + 1)) as u32;
  let (subnet, _) = GATEWAY
    .rsplit_once('.')
    .expect("the gateway is a dotted quad");

  let address = cfw::containerization_extras::address::CIDRv4::parse(&format!("{subnet}.{host}/{PREFIX}"))
    .expect("Swift parses the container's address");
  let gateway = cfw::containerization_extras::address::IPv4Address::parse(GATEWAY).expect("Swift parses the gateway");

  cfw::containerization::network::NATInterface::new(address, Some(gateway))
}
