//! Stand-ins for `VirtualMachine.swift`: `VZVirtualMachineManager`,
//! `VZVirtualMachineInstance` and `VsockListener`.

use super::CzOutcome;
use super::CzTask;
use super::InstanceState;
use super::VirtiofsLayoutKind;
use crate::containerization::container;
use crate::containerization::vm;
use crate::task::Completion;
use std::convert::Infallible;

taken!(
  virtual_machine_manager -> CzVirtualMachineManager,
  virtual_machine_instance -> CzVirtualMachineInstance,
  vsock_listener -> CzVsockListener,
);

handles!(CzVirtualMachineManager, CzVirtualMachineInstance, CzVsockListener);

failing!(cz_virtual_machine_manager_new(vm::Kernel, container::Mount, bool, bool));

failing_tasks!(cz_install_rosetta());

uninhabited!(CzVirtualMachineManager {
  fn duplicate() -> CzVirtualMachineManager;
  fn create(vm::VMConfiguration) -> CzOutcome;
});

uninhabited!(CzVirtualMachineInstance {
  fn state() -> InstanceState;
  fn mounts() -> CzOutcome;
  fn virtiofs_layout() -> VirtiofsLayoutKind;
  fn start(Completion) -> CzTask;
  fn stop(Completion) -> CzTask;
  fn pause(Completion) -> CzTask;
  fn resume(Completion) -> CzTask;
  fn dial(u32, Completion) -> CzTask;
  fn listen(u32) -> CzOutcome;
  fn hotplug(container::Mount, &str, Completion) -> CzTask;
  fn register_mounts(&str, vm::AttachedFilesystem, Vec<container::Mount>) -> CzOutcome;
  fn release_hotplug(&str, Completion) -> CzTask;
  fn hotplug_virtio_fs(Vec<container::Mount>, &str, Completion) -> CzTask;
  fn release_virtio_fs(&str, Completion) -> CzTask;
});

uninhabited!(CzVsockListener {
  fn port() -> u32;
  fn next(Completion) -> CzTask;
  fn finish() -> CzOutcome;
});
