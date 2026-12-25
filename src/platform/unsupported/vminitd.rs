//! Stubs for `Vminitd.swift`: the guest agent's client.

use super::CopyDirection;
use super::CzResult;
use super::CzTask;
use super::CzUnixSocketConfiguration;
use super::CzVirtualMachineInstance;
use super::FilesystemOperationKind;
use crate::containerization::network;
use crate::containerization_extras;
use crate::containerization_oci;
use crate::containerization_os;
use crate::platform;
use crate::task::Completion;
use std::convert::Infallible;

taken!(vminitd -> CzVminitd);

handles!(CzVminitd);

uninhabited!(CzVirtualMachineInstance {
  fn dial_agent(Completion) -> CzTask;
});

uninhabited!(CzVminitd {
  fn duplicate() -> CzVminitd;
  fn standard_setup(Completion) -> CzTask;
  fn close(Completion) -> CzTask;
  fn filesystem_operation(FilesystemOperationKind, &str, Option<String>, Completion) -> CzTask;
  fn getenv(&str, Completion) -> CzTask;
  fn setenv(&str, &str, Completion) -> CzTask;
  fn mount(containerization_oci::runtime::Mount, Completion) -> CzTask;
  fn umount(&str, i32, Completion) -> CzTask;
  fn mkdir(&str, bool, u32, Completion) -> CzTask;
  fn kill(i32, i32, Completion) -> CzTask;
  fn sync(Completion) -> CzTask;
  fn create_process(
    &str,
    Option<String>,
    Option<u32>,
    Option<u32>,
    Option<u32>,
    Option<String>,
    containerization_oci::runtime::Spec,
    bool,
    Vec<u8>,
    Completion,
  ) -> CzTask;
  fn start_process(&str, Option<String>, Completion) -> CzTask;
  fn signal_process(&str, Option<String>, i32, Completion) -> CzTask;
  fn resize_process(&str, Option<String>, u32, u32, Completion) -> CzTask;
  fn wait_process(&str, Option<String>, Option<i64>, Completion) -> CzTask;
  fn delete_process(&str, Option<String>, Completion) -> CzTask;
  fn close_process_stdin(&str, Option<String>, Completion) -> CzTask;
  fn up(&str, Option<u32>, Completion) -> CzTask;
  fn down(&str, Completion) -> CzTask;
  fn address_add(&str, containerization_extras::InterfaceAddress, Completion) -> CzTask;
  fn route_add_link(&str, containerization_extras::LinkRoute, Completion) -> CzTask;
  fn route_add_default(&str, containerization_extras::DefaultRoute, Completion) -> CzTask;
  fn configure_dns(network::DNS, &str, Completion) -> CzTask;
  fn configure_hosts(network::Hosts, &str, Completion) -> CzTask;
  fn container_statistics(Vec<String>, i64, Completion) -> CzTask;
  fn setup_emulator(&str, containerization_os::linux::binfmt::Entry, Completion) -> CzTask;
  fn set_time(i64, i32, Completion) -> CzTask;
  fn sysctl(Vec<String>, Vec<String>, Completion) -> CzTask;
  fn stat(&str, &str, Completion) -> CzTask;
  fn copy(CopyDirection, &str, &str, u32, u32, bool, bool, platform::OnMetadata, Completion) -> CzTask;
  fn enable_rosetta(Completion) -> CzTask;
  fn relay_socket(u32, CzUnixSocketConfiguration, Completion) -> CzTask;
  fn stop_socket_relay(CzUnixSocketConfiguration, Completion) -> CzTask;
});
