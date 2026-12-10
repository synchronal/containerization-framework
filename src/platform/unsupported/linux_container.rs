//! Stand-ins for `LinuxContainer.swift`: `LinuxContainer`, `LinuxProcess` and
//! `ContainerStatistics`.

use super::CzResult;
use super::CzTask;
use super::CzVirtualMachineManager;
use super::FilesystemOperationKind;
use crate::containerization::container;
use crate::containerization::process;
use crate::platform;
use crate::task::Completion;
use std::convert::Infallible;

taken!(
  linux_container -> CzLinuxContainer,
  linux_process -> CzLinuxProcess,
  container_statistics -> container::ContainerStatistics,
  container_statistics_list -> Vec<container::ContainerStatistics>,
);

handles!(CzLinuxContainer, CzLinuxProcess);

failing!(
  cz_linux_container_new(
    &str,
    container::Mount,
    bool,
    container::Mount,
    CzVirtualMachineManager,
    u32,
    u64,
    container::linux_container::Configuration,
  ),
  cz_linux_container_default_mounts(),
  cz_linux_container_default_oci_mounts(),
);

uninhabited!(CzLinuxContainer {
  fn id() -> String;
  fn virtual_machine_instance(Completion) -> CzTask;
  fn rootfs() -> CzResult;
  fn writable_layer() -> CzResult;
  fn config(container::linux_container::Configuration, platform::ConfigureContainer);
  fn vm_cpus() -> u32;
  fn vm_memory_in_bytes() -> u64;
  fn exec_with(&str, process::LinuxProcessConfiguration, platform::ConfigureProcess, Completion) -> CzTask;
  fn dial_vsock(u32, Completion) -> CzTask;
  fn statistics(i64, Completion) -> CzTask;
  fn filesystem_operation(FilesystemOperationKind, &str, Completion) -> CzTask;
  fn copy_in(&str, &str, u32, bool, usize, Completion) -> CzTask;
  fn copy_out(&str, &str, bool, usize, Completion) -> CzTask;
  fn create(Completion) -> CzTask;
  fn start(Completion) -> CzTask;
  fn stop(Completion) -> CzTask;
  fn kill(i32, Completion) -> CzTask;
  fn wait(Option<i64>, Completion) -> CzTask;
  fn resize(u16, u16, Completion) -> CzTask;
  fn exec(&str, process::LinuxProcessConfiguration, Completion) -> CzTask;
  fn close_stdin(Completion) -> CzTask;
});

uninhabited!(CzLinuxProcess {
  fn id() -> String;
  fn owning_container() -> Option<String>;
  fn pid() -> i32;
  fn start(Completion) -> CzTask;
  fn kill(i32, Completion) -> CzTask;
  fn resize(u16, u16, Completion) -> CzTask;
  fn close_stdin(Completion) -> CzTask;
  fn wait(Option<i64>, Completion) -> CzTask;
  fn delete(Completion) -> CzTask;
});
