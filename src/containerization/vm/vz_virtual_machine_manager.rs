//! `VZVirtualMachineManager`, and the [`VZVirtualMachineManagerOptions`] for
//! its initializer.

use super::Kernel;
use super::VMConfiguration;
use super::VZVirtualMachineInstance;
use crate::containerization::container;
use crate::error::Error;
use crate::platform;
use crate::platform::ffi;

/// The defaulted arguments of `VZVirtualMachineManager`'s initializer.
/// [`Default`] uses Swift's defaults: no Rosetta and no nested virtualization.
/// `group`, a SwiftNIO type, and `logger`, a swift-log type, aren't bound and
/// are `nil`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct VZVirtualMachineManagerOptions {
  pub rosetta: bool,
  pub nested_virtualization: bool,
}

/// `VZVirtualMachineManager`, which boots VMs with Virtualization.framework.
pub struct VZVirtualMachineManager {
  pub(crate) handle: ffi::CzVirtualMachineManager,
}

opaque_debug!(
  /// Omits the fields, which are private in Swift.
  VZVirtualMachineManager
);

// Swift's `VZVirtualMachineManager` is `Sendable`.
unsafe impl Send for VZVirtualMachineManager {}
unsafe impl Sync for VZVirtualMachineManager {}

impl VZVirtualMachineManager {
  /// `VZVirtualMachineManager(kernel:initialFilesystem:rosetta:nestedVirtualization:group:logger:)`.
  pub fn new(
    kernel: &Kernel,
    initial_filesystem: &container::Mount,
    options: VZVirtualMachineManagerOptions,
  ) -> Result<Self, Error> {
    platform::get(
      ffi::cz_virtual_machine_manager_new(
        kernel.clone(),
        initial_filesystem.clone(),
        options.rosetta,
        options.nested_virtualization,
      ),
      "make a virtual machine manager",
    )
    .map(|result| Self {
      handle: result.virtual_machine_manager(),
    })
  }

  /// `VZVirtualMachineManager.create(config:)`, with `config` wrapped in a
  /// `StandardVMConfig`. Swift's return type is `any VirtualMachineInstance`,
  /// but on macOS the instance is always a `VZVirtualMachineInstance`.
  pub fn create(&self, config: &VMConfiguration) -> Result<VZVirtualMachineInstance, Error> {
    platform::get(self.handle.create(config.clone()), "create a virtual machine").map(|result| {
      VZVirtualMachineInstance {
        handle: result.virtual_machine_instance(),
      }
    })
  }
}

/// Clones boot the same kernel and initial filesystem, like copies of the
/// Swift struct.
impl Clone for VZVirtualMachineManager {
  fn clone(&self) -> Self {
    Self {
      handle: self.handle.duplicate(),
    }
  }
}
