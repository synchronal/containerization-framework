//! Containerization's `Containerization` module.
//!
//! Each type binds the Swift type of the same name, with its methods in snake
//! case. Types are grouped into modules for images, VMs, networks, containers
//! and processes. A nested Swift type is in a module named after its parent:
//! `LinuxContainer.Configuration` is
//! `container::linux_container::Configuration`.

pub mod container;
pub mod image;
pub mod network;
pub mod process;
pub mod vm;

const MIB: u64 = 1024 * 1024;
const GIB: u64 = 1024 * MIB;

pub(crate) fn strings(values: &[&str]) -> Vec<String> {
  values.iter().map(|value| value.to_string()).collect()
}
