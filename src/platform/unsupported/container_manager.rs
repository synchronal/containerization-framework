//! Stand-ins for `ContainerManager.swift`.

use super::CzImage;
use super::CzImageStore;
use super::CzNetwork;
use super::CzResult;
use super::CzSnapshots;
use super::CzTask;
use super::CzVirtualMachineManager;
use crate::containerization::container;
use crate::containerization::vm;
use crate::platform;
use crate::task::Completion;
use std::convert::Infallible;

taken!(container_manager -> CzContainerManager);

handles!(CzContainerManager);

failing!(
  cz_container_manager_at_root(vm::Kernel, container::Mount, Option<String>, CzNetwork, bool, bool, CzSnapshots),
  cz_container_manager_at_root_with_vmm(CzVirtualMachineManager, Option<String>, CzNetwork, CzSnapshots),
);

failing_tasks!(
  cz_container_manager_at_root_with_initfs_reference(
    vm::Kernel,
    &str,
    Option<String>,
    CzNetwork,
    bool,
    bool,
    CzSnapshots,
  )
);

// `ContainerManager`'s inits that take an image store.
uninhabited!(CzImageStore {
  fn container_manager(vm::Kernel, container::Mount, CzNetwork, bool, bool, CzSnapshots) -> CzResult;
  fn container_manager_with_initfs_reference(
    vm::Kernel,
    &str,
    CzNetwork,
    bool,
    bool,
    CzSnapshots,
    Completion,
  ) -> CzTask;
  fn container_manager_with_vmm(CzVirtualMachineManager, CzNetwork, CzSnapshots) -> CzResult;
});

uninhabited!(CzContainerManager {
  fn image_store() -> CzImageStore;
  fn snapshots() -> CzResult;
  fn create_from_reference(
    &str,
    &str,
    container::container_manager::CreateOptions,
    platform::Progress,
    container::linux_container::Configuration,
    platform::ConfigureContainer,
    Completion,
  ) -> CzTask;
  fn create(
    &str,
    CzImage,
    container::container_manager::CreateOptions,
    platform::Progress,
    container::linux_container::Configuration,
    platform::ConfigureContainer,
    Completion,
  ) -> CzTask;
  fn create_with_rootfs(
    &str,
    CzImage,
    container::Mount,
    container::container_manager::CreateWithRootfsOptions,
    container::linux_container::Configuration,
    platform::ConfigureContainer,
    Completion,
  ) -> CzTask;
  fn create_with_rootfs_and_writable_layer_size(
    &str,
    CzImage,
    container::Mount,
    u64,
    bool,
    u32,
    u64,
    container::linux_container::Configuration,
    platform::ConfigureContainer,
    Completion,
  ) -> CzTask;
  fn release_network(&str) -> CzResult;
  fn delete(&str) -> CzResult;
});
