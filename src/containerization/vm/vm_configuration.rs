use super::BootLog;
use crate::containerization::GIB;
use crate::containerization::container;
use crate::containerization::network;
use std::collections::BTreeMap;

/// `VMConfiguration`, the configuration for
/// [`super::VZVirtualMachineManager::create`]. `extensions` isn't bound, nor is
/// `StandardVMConfig`, which only wraps a `VMConfiguration`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VMConfiguration {
  pub cpus: u32,
  pub memory_in_bytes: u64,
  pub interfaces: Vec<network::Interface>,
  /// Mounts keyed by workload ID, such as a container's ID.
  pub mounts_by_id: BTreeMap<String, Vec<container::Mount>>,
  pub boot_log: Option<BootLog>,
  pub nested_virtualization: bool,
}

/// `VMConfiguration()`.
impl Default for VMConfiguration {
  fn default() -> Self {
    Self {
      cpus: 4,
      memory_in_bytes: GIB,
      interfaces: Vec::new(),
      mounts_by_id: BTreeMap::new(),
      boot_log: None,
      nested_virtualization: false,
    }
  }
}
