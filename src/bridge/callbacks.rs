//! The closures Rust hands Swift, each in an opaque type with a `call` method.

use crate::containerization::container::linux_container::Configuration as RustLinuxContainerConfiguration;
use crate::containerization::container::linux_pod::Configuration as RustPodConfiguration;
use crate::containerization::container::linux_pod::ContainerConfiguration as RustPodContainerConfiguration;
use crate::containerization::process::LinuxProcessConfiguration as RustLinuxProcessConfiguration;
use crate::platform::ConfigureContainer as RustConfigureContainer;
use crate::platform::ConfigurePod as RustConfigurePod;
use crate::platform::ConfigurePodContainer as RustConfigurePodContainer;
use crate::platform::ConfigureProcess as RustConfigureProcess;
use crate::platform::Enumerate as RustEnumerate;
use crate::platform::Ingest as RustIngest;
use crate::platform::OnMetadata as RustOnMetadata;
use crate::platform::Progress as RustProgressHandler;
use crate::platform::WithDescriptor as RustWithDescriptor;

use super::ffi::FileDescriptorOpsEntryType;
use super::ffi::ProgressEventKind;

#[swift_bridge::bridge]
mod ffi {
  #[swift_bridge(already_declared)]
  enum ProgressEventKind {}
  #[swift_bridge(already_declared)]
  enum FileDescriptorOpsEntryType {}

  extern "Rust" {
    #[swift_bridge(already_declared)]
    type RustLinuxContainerConfiguration;
    #[swift_bridge(already_declared)]
    type RustLinuxProcessConfiguration;
    #[swift_bridge(already_declared)]
    type RustPodConfiguration;
    #[swift_bridge(already_declared)]
    type RustPodContainerConfiguration;

    // Each `call` returns whether Rust's closure threw, and Rust keeps what
    // it threw.

    // A `(inout LinuxContainer.Configuration) throws -> Void`: Swift calls
    // it once, with the configuration it seeded.
    type RustConfigureContainer;
    fn call(self: &RustConfigureContainer, configuration: &mut RustLinuxContainerConfiguration) -> bool;

    // A `(inout LinuxProcessConfiguration) throws -> Void`: Swift calls it
    // once, with the configuration it filled.
    type RustConfigureProcess;
    fn call(self: &RustConfigureProcess, process: &mut RustLinuxProcessConfiguration) -> bool;

    // A `(inout LinuxPod.Configuration) throws -> Void`, which Swift calls
    // with the configuration it filled, and a
    // `(inout LinuxPod.ContainerConfiguration) throws -> Void`, which Swift
    // calls once on Rust's default configuration. Swift doesn't fill that
    // one, because Rust's default matches Swift's.
    type RustConfigurePod;
    fn call(self: &RustConfigurePod, configuration: &mut RustPodConfiguration) -> bool;
    type RustConfigurePodContainer;
    fn call(self: &RustConfigurePodContainer, configuration: &mut RustPodContainerConfiguration) -> bool;

    // A `ProgressHandler?`. Swift asks `is_some` before calling it.
    type RustProgressHandler;
    #[swift_bridge(swift_name = "isSome")]
    fn is_some(self: &RustProgressHandler) -> bool;
    fn call(self: &RustProgressHandler, kinds: Vec<ProgressEventKind>, values: Vec<i64>);

    // `Vminitd.copy`'s `onMetadata`, which Swift calls with a
    // `CopyMetadata`'s fields. It can't throw.
    type RustOnMetadata;
    fn call(self: &RustOnMetadata, is_archive: bool, total_size: u64);

    // A `(FileDescriptor) throws -> Void`, which `FileDescriptorOps.mkdir`
    // calls once with the directory it opened.
    type RustWithDescriptor;
    fn call(self: &RustWithDescriptor, descriptor: i32) -> bool;

    // `FileDescriptorOps.enumerate`'s body, which Swift calls once for each
    // entry with its path, its type and the directory that holds it.
    type RustEnumerate;
    fn call(self: &RustEnumerate, path: String, entry_type: FileDescriptorOpsEntryType, parent: i32) -> bool;

    // `LocalContentStore.ingest(_:)`'s body, which Swift calls once, off its
    // cooperative pool, with the ingest directory.
    type RustIngest;
    fn call(self: &RustIngest, directory: String) -> bool;
  }
}
