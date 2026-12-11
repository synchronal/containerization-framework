//! Stand-ins for `LinuxPod.swift`.

use super::CzResult;
use super::CzTask;
use super::CzUnixSocketConfiguration;
use super::CzVirtualMachineManager;
use super::FilesystemOperationKind;
use crate::containerization::container;
use crate::containerization::process;
use crate::platform;
use crate::task::Completion;
use std::convert::Infallible;

taken!(linux_pod -> CzLinuxPod);

handles!(CzLinuxPod);

failing!(cz_linux_pod_new(
  &str,
  CzVirtualMachineManager,
  u32,
  u64,
  container::linux_pod::Configuration
));

uninhabited!(CzLinuxPod {
  fn id() -> String;
  fn config(container::linux_pod::Configuration, platform::ConfigurePod);
  fn vm_cpus() -> u32;
  fn vm_memory_in_bytes() -> u64;
  fn add_container(
    &str,
    container::Mount,
    container::linux_pod::ContainerConfiguration,
    platform::ConfigurePodContainer,
    Completion,
  ) -> CzTask;
  fn create(Completion) -> CzTask;
  fn start_container(&str, Completion) -> CzTask;
  fn stop_container(&str, Completion) -> CzTask;
  fn stop(Completion) -> CzTask;
  fn kill_container(&str, i32, Completion) -> CzTask;
  fn wait_container(&str, Option<i64>, Completion) -> CzTask;
  fn resize_container(&str, u16, u16, Completion) -> CzTask;
  fn exec_in_container(
    &str,
    &str,
    process::LinuxProcessConfiguration,
    platform::ConfigureProcess,
    Completion,
  ) -> CzTask;
  fn list_containers(Completion) -> CzTask;
  fn statistics(bool, Vec<String>, i64, Completion) -> CzTask;
  fn dial_vsock(u32, Completion) -> CzTask;
  fn virtual_machine_instance(Completion) -> CzTask;
  fn filesystem_operation(&str, FilesystemOperationKind, &str, Completion) -> CzTask;
  fn filesystem_operation_with_volume(&str, FilesystemOperationKind, Completion) -> CzTask;
  fn close_container_stdin(&str, Completion) -> CzTask;
  fn relay_unix_socket(&str, CzUnixSocketConfiguration, Completion) -> CzTask;
  fn attach_volume(container::linux_pod::PodVolume, Completion) -> CzTask;
});
