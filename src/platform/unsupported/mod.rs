//! Stubs for the bridge on platforms other than macOS. They declare the same
//! types and functions, so the wrappers need no platform-specific code and a
//! cross-platform workspace compiles.
//!
//! No Swift object can exist here. Every constructor fails, and every handle is
//! uninhabited, so its methods never run.

const MACOS_ONLY: &str = "Containerization.framework is macOS only";

/// `ProgressEvent`, without its value.
pub(crate) enum ProgressEventKind {
  Items,
  TotalItems,
  Size,
  TotalSize,
}

/// swift-log's `Logger.Level`.
pub(crate) enum LogLevel {
  Trace,
  Debug,
  Info,
  Notice,
  Warning,
  Error,
  Critical,
}

/// `Hosts.Entry`'s static constructors.
pub(crate) enum HostsEntryName {
  LocalHostIpv4,
  LocalHostIpv6,
  Ipv6LocalNet,
  Ipv6MulticastPrefix,
  Ipv6AllNodes,
  Ipv6AllRouters,
}

/// `FileDescriptorOps.EntryType`. Constructed only by Swift.
#[allow(dead_code)]
pub(crate) enum FileDescriptorOpsEntryType {
  Regular,
  Directory,
  Symlink,
  Other,
}

/// `FileDescriptorOps.SymlinkPolicy`.
pub(crate) enum FileDescriptorOpsSymlinkPolicy {
  Refuse,
  FollowBeneath,
}

/// `CopyRequest.Direction`, without its `UNRECOGNIZED` case.
pub(crate) enum CopyDirection {
  CopyIn,
  CopyOut,
}

/// `FilesystemOperation`.
pub(crate) enum FilesystemOperationKind {
  Freeze,
  Thaw,
  Trim,
}

/// vmnet's `operating_modes_t`.
pub(crate) enum VmnetMode {
  Shared,
  Host,
  Bridged,
}

/// `UnixSocketConfiguration.Direction`.
pub(crate) enum SocketDirection {
  Into,
  OutOf,
}

/// `VirtualMachineInstanceState`. Constructed only by Swift.
#[allow(dead_code)]
pub(crate) enum InstanceState {
  Starting,
  Running,
  Stopped,
  Stopping,
  Unknown,
}

/// `VirtiofsLayout`. Constructed only by Swift.
#[allow(dead_code)]
pub(crate) enum VirtiofsLayoutKind {
  Unified,
  PerTag,
}

/// `ContainerizationError.Code`. Constructed only by Swift.
#[allow(dead_code)]
pub(crate) enum ContainerizationErrorCode {
  Unknown,
  InvalidArgument,
  InternalError,
  Exists,
  NotFound,
  Cancelled,
  InvalidState,
  Empty,
  Timeout,
  Unsupported,
  Interrupted,
}

macro_rules! taken {
  ($($name:ident -> $type:ty),* $(,)?) => {
    impl CzResult {
      $(pub(crate) fn $name(&self) -> $type {
        unreachable!("a failed result holds nothing")
      })*
    }
  };
}

/// Declares uninhabited handles. The field is visible to every stub file,
/// because a method can be declared in a different file from its type, like
/// `CzVirtualMachineInstance::dial_agent`.
macro_rules! handles {
  ($($name:ident),* $(,)?) => {
    $(pub(crate) struct $name(pub(super) Infallible);)*
  };
}

/// Declares free functions that always fail, by their argument types.
macro_rules! failing {
  ($($name:ident($($type:ty),* $(,)?)),* $(,)?) => {
    $(pub(crate) fn $name($(_: $type),*) -> CzResult {
      CzResult
    })*
  };
}

/// Declares async free functions whose tasks fail immediately, by the types of
/// the arguments that precede the completion.
macro_rules! failing_tasks {
  ($($name:ident($($type:ty),* $(,)?)),* $(,)?) => {
    $(pub(crate) fn $name($(_: $type,)* completion: $crate::task::Completion) -> CzTask {
      completion.call(CzResult);
      CzTask
    })*
  };
}

/// Declares a handle's methods, by their argument types after `&self`. The
/// handle is uninhabited, so they never run.
macro_rules! uninhabited {
  ($handle:ident { $(fn $name:ident($($type:ty),* $(,)?) $(-> $output:ty)?;)* }) => {
    impl $handle {
      $(pub(crate) fn $name(&self, $(_: $type),*) $(-> $output)? {
        match self.0 {}
      })*
    }
  };
}

// One file per Swift file, matching the `extern "Swift"` blocks of
// `bridge::ffi`. A reader declared with `taken!` is in the file of the Swift
// model whose getters it calls. Files that contain only readers declare no
// items, so they aren't re-exported.
mod address_model;
mod addresses;
mod archive;
mod authentication;
mod bridged;
mod cloud_hypervisor_model;
mod container_manager;
mod container_model;
mod content_writer;
mod ext4;
mod extras;
mod file_descriptor_ops;
mod image_model;
mod image_store;
mod io;
mod linux_container;
mod linux_pod;
mod local_content_store;
mod nbd_server;
mod os;
mod reference;
mod registry_client;
mod snapshot_manager;
mod spec;
mod spec_model;
mod unix_socket_configuration;
mod values;
mod virtual_machine;
mod vm_model;
mod vminitd;
mod vmnet_network;
mod volume_subpath;

pub(crate) use self::addresses::*;
pub(crate) use self::archive::*;
pub(crate) use self::authentication::*;
pub(crate) use self::bridged::*;
pub(crate) use self::container_manager::*;
pub(crate) use self::content_writer::*;
pub(crate) use self::ext4::*;
pub(crate) use self::extras::*;
pub(crate) use self::file_descriptor_ops::*;
pub(crate) use self::image_model::*;
pub(crate) use self::image_store::*;
pub(crate) use self::io::*;
pub(crate) use self::linux_container::*;
pub(crate) use self::linux_pod::*;
pub(crate) use self::local_content_store::*;
pub(crate) use self::nbd_server::*;
pub(crate) use self::os::*;
pub(crate) use self::reference::*;
pub(crate) use self::registry_client::*;
pub(crate) use self::snapshot_manager::*;
pub(crate) use self::spec::*;
pub(crate) use self::unix_socket_configuration::*;
pub(crate) use self::values::*;
pub(crate) use self::virtual_machine::*;
pub(crate) use self::vminitd::*;
pub(crate) use self::vmnet_network::*;
pub(crate) use self::volume_subpath::*;
