//! `Vminitd`, and its nested `Vminitd.CopyMetadata`.

use crate::containerization::container;
use crate::containerization::network;
use crate::containerization::process;
use crate::containerization::strings;
use crate::containerization_extras;
use crate::containerization_oci::runtime;
use crate::containerization_os;
use crate::containerization_os::linux::binfmt;
use crate::error::Error;
use crate::platform;
use crate::platform::ffi;
use std::collections::BTreeMap;
use std::fmt;

/// `Vminitd.copy(direction:...)`'s defaulted arguments. [`Default`] uses
/// Swift's defaults: mode 0, no parents created, not an archive, and an
/// `onMetadata` that does nothing.
///
/// `mode`, `create_parents` and `is_archive` apply to
/// [`super::copy_request::Direction::CopyIn`], and `on_metadata` to
/// [`super::copy_request::Direction::CopyOut`].
#[derive(Default)]
pub struct CopyOptions {
  /// The mode of a file that the guest creates. The guest reads 0 as `0o644`.
  pub mode: u32,
  /// Whether the guest creates a file's missing parent directories. It always
  /// creates the directory that it extracts an archive into.
  pub create_parents: bool,
  /// Whether the data is a tar archive compressed with gzip, which the guest
  /// extracts into the directory at the path.
  pub is_archive: bool,
  /// Receives what the guest sends before it connects.
  ///
  /// The closure runs on one of Swift's pool threads, so it must not block on
  /// a future, for the reason
  /// [`crate::containerization::container::ContainerManager::create`] gives.
  /// Swift may hold it for a while after the future is dropped. If it panics,
  /// it is dropped, and the panic resumes on the thread that polls the future
  /// once the copy finishes.
  pub on_metadata: Option<Box<dyn FnMut(CopyMetadata) + Send>>,
}

/// Leaves out `on_metadata`, which is a closure.
impl fmt::Debug for CopyOptions {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("CopyOptions")
      .field("mode", &self.mode)
      .field("create_parents", &self.create_parents)
      .field("is_archive", &self.is_archive)
      .finish_non_exhaustive()
  }
}

/// `Vminitd.CopyMetadata`, which the guest sends when [`Vminitd::copy`] copies
/// out of it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CopyMetadata {
  /// Whether the data is a tar archive compressed with gzip, which is how the
  /// guest sends a directory.
  pub is_archive: bool,
  /// The data's size in bytes, or 0 if the guest doesn't know it, as for an
  /// archive.
  pub total_size: u64,
}

/// `Vminitd`, the client of the agent running in the guest.
/// [`super::VZVirtualMachineInstance::dial_agent`] makes one.
///
/// Like Swift's, it keeps its connection until [`Vminitd::close`] closes it.
/// `init(connection:group:)` takes a NIO event loop group and isn't bound;
/// nor is `grpcClient`, whose type comes from gRPC. Nor is
/// `writeFile(path:data:flags:mode:)`: `WriteFileFlags` has no public
/// initializer, so only Containerization itself can make the flags it takes.
pub struct Vminitd {
  pub(crate) handle: ffi::CzVminitd,
}

opaque_debug!(Vminitd);

// Swift's `Vminitd` is `Sendable`.
unsafe impl Send for Vminitd {}
unsafe impl Sync for Vminitd {}

impl Vminitd {
  /// `Vminitd.port`, the vsock port the agent listens on.
  pub const PORT: u32 = 1024;

  /// `Vminitd.standardSetup()`.
  pub async fn standard_setup(&self) -> Result<(), Error> {
    platform::awaiting(|completion| self.handle.standard_setup(completion), "set up the guest")
      .map(drop)
      .await
  }

  /// `Vminitd.close()`, which cancels the connection to the guest agent rather
  /// than shutting it down gracefully, so any calls still in flight are
  /// cancelled too.
  pub async fn close(&self) -> Result<(), Error> {
    platform::awaiting(
      |completion| self.handle.close(completion),
      "close the guest agent's connection",
    )
    .map(drop)
    .await
  }

  /// `Vminitd.filesystemOperation(operation:path:containerID:)`. Swift's
  /// `containerID` defaults to `nil`.
  ///
  /// With a container ID, `path` is inside that container. Without one,
  /// `path` must be an absolute path in the guest itself.
  pub async fn filesystem_operation(
    &self,
    operation: super::FilesystemOperation,
    path: &str,
    container_id: Option<&str>,
  ) -> Result<(), Error> {
    platform::awaiting(
      |completion| {
        self
          .handle
          .filesystem_operation(operation.into(), path, container_id.map(str::to_string), completion)
      },
      format!("{operation:?} {path} in the guest"),
    )
    .map(drop)
    .await
  }

  /// `Vminitd.getenv(key:)`.
  pub async fn getenv(&self, key: &str) -> Result<String, Error> {
    platform::awaiting(
      |completion| self.handle.getenv(key, completion),
      format!("read {key} in the guest"),
    )
    .map(|result| result.text())
    .await
  }

  /// `Vminitd.setenv(key:value:)`.
  pub async fn setenv(&self, key: &str, value: &str) -> Result<(), Error> {
    platform::awaiting(
      |completion| self.handle.setenv(key, value, completion),
      format!("set {key} in the guest"),
    )
    .map(drop)
    .await
  }

  /// `Vminitd.mount(_:)`.
  pub async fn mount(&self, mount: &runtime::Mount) -> Result<(), Error> {
    platform::awaiting(
      |completion| self.handle.mount(mount.clone(), completion),
      format!("mount {} in the guest", mount.destination),
    )
    .map(drop)
    .await
  }

  /// `Vminitd.umount(path:flags:)`.
  pub async fn umount(&self, path: &str, flags: i32) -> Result<(), Error> {
    platform::awaiting(
      |completion| self.handle.umount(path, flags, completion),
      format!("unmount {path} in the guest"),
    )
    .map(drop)
    .await
  }

  /// `Vminitd.mkdir(path:all:perms:)`.
  pub async fn mkdir(&self, path: &str, all: bool, perms: u32) -> Result<(), Error> {
    platform::awaiting(
      |completion| self.handle.mkdir(path, all, perms, completion),
      format!("make {path} in the guest"),
    )
    .map(drop)
    .await
  }

  /// `Vminitd.kill(pid:signal:)`, which returns the guest's result.
  pub async fn kill(&self, pid: i32, signal: i32) -> Result<i32, Error> {
    platform::awaiting(
      |completion| self.handle.kill(pid, signal, completion),
      format!("signal process {pid} in the guest"),
    )
    .map(|result| result.int32())
    .await
  }

  /// `Vminitd.sync()`.
  pub async fn sync(&self) -> Result<(), Error> {
    platform::awaiting(
      |completion| self.handle.sync(completion),
      "sync the guest's filesystems",
    )
    .map(drop)
    .await
  }

  /// `Vminitd.createProcess(id:containerID:stdinPort:stdoutPort:stderrPort:ociRuntimePath:configuration:options:)`.
  #[allow(clippy::too_many_arguments)]
  pub async fn create_process(
    &self,
    id: &str,
    container_id: Option<&str>,
    stdin_port: Option<u32>,
    stdout_port: Option<u32>,
    stderr_port: Option<u32>,
    oci_runtime_path: Option<&str>,
    configuration: &runtime::Spec,
    options: Option<&[u8]>,
  ) -> Result<(), Error> {
    platform::awaiting(
      |completion| {
        self.handle.create_process(
          id,
          container_id.map(str::to_string),
          stdin_port,
          stdout_port,
          stderr_port,
          oci_runtime_path.map(str::to_string),
          configuration.clone(),
          options.is_some(),
          options.unwrap_or_default().to_vec(),
          completion,
        )
      },
      format!("create process {id} in the guest"),
    )
    .map(drop)
    .await
  }

  /// `Vminitd.startProcess(id:containerID:)`, which returns the process's
  /// pid.
  pub async fn start_process(&self, id: &str, container_id: Option<&str>) -> Result<i32, Error> {
    platform::awaiting(
      |completion| {
        self
          .handle
          .start_process(id, container_id.map(str::to_string), completion)
      },
      format!("start process {id} in the guest"),
    )
    .map(|result| result.int32())
    .await
  }

  /// `Vminitd.signalProcess(id:containerID:signal:)`.
  pub async fn signal_process(&self, id: &str, container_id: Option<&str>, signal: i32) -> Result<(), Error> {
    platform::awaiting(
      |completion| {
        self
          .handle
          .signal_process(id, container_id.map(str::to_string), signal, completion)
      },
      format!("signal process {id} in the guest"),
    )
    .map(drop)
    .await
  }

  /// `Vminitd.resizeProcess(id:containerID:columns:rows:)`.
  pub async fn resize_process(
    &self,
    id: &str,
    container_id: Option<&str>,
    columns: u32,
    rows: u32,
  ) -> Result<(), Error> {
    platform::awaiting(
      |completion| {
        self
          .handle
          .resize_process(id, container_id.map(str::to_string), columns, rows, completion)
      },
      format!("resize process {id} in the guest"),
    )
    .map(drop)
    .await
  }

  /// `Vminitd.waitProcess(id:containerID:timeoutInSeconds:)`. A `None`
  /// timeout, which is Swift's default, waits for as long as it takes.
  pub async fn wait_process(
    &self,
    id: &str,
    container_id: Option<&str>,
    timeout_in_seconds: Option<i64>,
  ) -> Result<process::ExitStatus, Error> {
    platform::awaiting(
      |completion| {
        self
          .handle
          .wait_process(id, container_id.map(str::to_string), timeout_in_seconds, completion)
      },
      format!("wait for process {id} in the guest"),
    )
    .and_then(|result| process::ExitStatus::from_result(&result))
    .await
  }

  /// `Vminitd.deleteProcess(id:containerID:)`.
  pub async fn delete_process(&self, id: &str, container_id: Option<&str>) -> Result<(), Error> {
    platform::awaiting(
      |completion| {
        self
          .handle
          .delete_process(id, container_id.map(str::to_string), completion)
      },
      format!("delete process {id} in the guest"),
    )
    .map(drop)
    .await
  }

  /// `Vminitd.closeProcessStdin(id:containerID:)`.
  pub async fn close_process_stdin(&self, id: &str, container_id: Option<&str>) -> Result<(), Error> {
    platform::awaiting(
      |completion| {
        self
          .handle
          .close_process_stdin(id, container_id.map(str::to_string), completion)
      },
      format!("close process {id}'s stdin in the guest"),
    )
    .map(drop)
    .await
  }

  /// `Vminitd.up(name:mtu:)`. Swift's `mtu` defaults to `nil`.
  pub async fn up(&self, name: &str, mtu: Option<u32>) -> Result<(), Error> {
    platform::awaiting(
      |completion| self.handle.up(name, mtu, completion),
      format!("bring {name} up in the guest"),
    )
    .map(drop)
    .await
  }

  /// `Vminitd.down(name:)`.
  pub async fn down(&self, name: &str) -> Result<(), Error> {
    platform::awaiting(
      |completion| self.handle.down(name, completion),
      format!("bring {name} down in the guest"),
    )
    .map(drop)
    .await
  }

  /// `Vminitd.addressAdd(name:address:)`.
  pub async fn address_add(
    &self,
    name: &str,
    address: &containerization_extras::InterfaceAddress,
  ) -> Result<(), Error> {
    platform::awaiting(
      |completion| self.handle.address_add(name, address.clone(), completion),
      format!("add an address to {name} in the guest"),
    )
    .map(drop)
    .await
  }

  /// `Vminitd.routeAddLink(name:route:)`.
  pub async fn route_add_link(&self, name: &str, route: &containerization_extras::LinkRoute) -> Result<(), Error> {
    platform::awaiting(
      |completion| self.handle.route_add_link(name, route.clone(), completion),
      format!("add a link route to {name} in the guest"),
    )
    .map(drop)
    .await
  }

  /// `Vminitd.routeAddDefault(name:route:)`.
  pub async fn route_add_default(
    &self,
    name: &str,
    route: &containerization_extras::DefaultRoute,
  ) -> Result<(), Error> {
    platform::awaiting(
      |completion| {
        self
          .handle
          .route_add_default(name, route.clone(), completion)
      },
      format!("add a default route to {name} in the guest"),
    )
    .map(drop)
    .await
  }

  /// `Vminitd.configureDNS(config:location:)`.
  pub async fn configure_dns(&self, config: &network::DNS, location: &str) -> Result<(), Error> {
    platform::awaiting(
      |completion| {
        self
          .handle
          .configure_dns(config.clone(), location, completion)
      },
      format!("configure DNS at {location} in the guest"),
    )
    .map(drop)
    .await
  }

  /// `Vminitd.configureHosts(config:location:)`.
  pub async fn configure_hosts(&self, config: &network::Hosts, location: &str) -> Result<(), Error> {
    platform::awaiting(
      |completion| {
        self
          .handle
          .configure_hosts(config.clone(), location, completion)
      },
      format!("configure hosts at {location} in the guest"),
    )
    .map(drop)
    .await
  }

  /// `Vminitd.containerStatistics(containerIDs:categories:)`.
  pub async fn container_statistics(
    &self,
    container_ids: &[&str],
    categories: container::StatCategory,
  ) -> Result<Vec<container::ContainerStatistics>, Error> {
    platform::awaiting(
      |completion| {
        self
          .handle
          .container_statistics(strings(container_ids), categories.raw_value, completion)
      },
      "read container statistics in the guest",
    )
    .map(|result| result.container_statistics_list())
    .await
  }

  /// `Vminitd.setupEmulator(binaryPath:configuration:)`.
  pub async fn setup_emulator(&self, binary_path: &str, configuration: &binfmt::Entry) -> Result<(), Error> {
    platform::awaiting(
      |completion| {
        self
          .handle
          .setup_emulator(binary_path, configuration.clone(), completion)
      },
      format!("set up {binary_path} as an emulator in the guest"),
    )
    .map(drop)
    .await
  }

  /// `Vminitd.setTime(sec:usec:)`.
  pub async fn set_time(&self, sec: i64, usec: i32) -> Result<(), Error> {
    platform::awaiting(
      |completion| self.handle.set_time(sec, usec, completion),
      "set the guest's time",
    )
    .map(drop)
    .await
  }

  /// `Vminitd.sysctl(settings:)`.
  pub async fn sysctl(&self, settings: &BTreeMap<String, String>) -> Result<(), Error> {
    platform::awaiting(
      |completion| {
        self.handle.sysctl(
          settings.keys().cloned().collect(),
          settings.values().cloned().collect(),
          completion,
        )
      },
      "set sysctls in the guest",
    )
    .map(drop)
    .await
  }

  /// `Vminitd.stat(root:path:)`, which returns `path`'s metadata. The guest
  /// resolves `path` as if `root` were the root directory, and confines it
  /// there.
  pub async fn stat(&self, root: &str, path: &str) -> Result<containerization_os::Stat, Error> {
    platform::awaiting(
      |completion| self.handle.stat(root, path, completion),
      format!("stat {path} in the guest"),
    )
    .map(|result| result.stat())
    .await
  }

  /// `Vminitd.copy(direction:root:path:vsockPort:mode:createParents:isArchive:onMetadata:)`,
  /// which copies a file or directory into or out of the guest. The guest
  /// resolves `path` as if `root` were the root directory, and confines it
  /// there.
  ///
  /// The data crosses on a separate vsock connection. Listen on `vsock_port`
  /// with [`super::VZVirtualMachineInstance::listen`] before the future is
  /// first polled, then accept the guest's connection and transfer the data
  /// while the copy runs. The copy finishes after the transfer, so a caller
  /// who awaits it before transferring may wait forever.
  ///
  /// - To copy in, write the data and close the connection. The guest reads to
  ///   the end of the data, so the copy doesn't finish until the connection is
  ///   closed.
  /// - To copy out, read the connection to its end. The guest sends a regular
  ///   file as it is, and a directory as a tar archive compressed with gzip.
  ///   Before it connects, [`CopyOptions::on_metadata`] receives the
  ///   [`CopyMetadata`] that says which one to expect.
  pub async fn copy(
    &self,
    direction: super::copy_request::Direction,
    root: &str,
    path: &str,
    vsock_port: u32,
    options: CopyOptions,
  ) -> Result<(), Error> {
    platform::copying(
      options.on_metadata,
      |on_metadata, completion| {
        self.handle.copy(
          direction.into(),
          root,
          path,
          vsock_port,
          options.mode,
          options.create_parents,
          options.is_archive,
          on_metadata,
          completion,
        )
      },
      match direction {
        super::copy_request::Direction::CopyIn => format!("copy {path} into the guest"),
        super::copy_request::Direction::CopyOut => format!("copy {path} out of the guest"),
      },
    )
    .map(drop)
    .await
  }

  /// `Vminitd.enableRosetta()`.
  pub async fn enable_rosetta(&self) -> Result<(), Error> {
    platform::awaiting(
      |completion| self.handle.enable_rosetta(completion),
      "enable Rosetta in the guest",
    )
    .map(drop)
    .await
  }

  /// `Vminitd.relaySocket(port:configuration:)`.
  pub async fn relay_socket(&self, port: u32, configuration: &container::UnixSocketConfiguration) -> Result<(), Error> {
    platform::awaiting(
      |completion| {
        self
          .handle
          .relay_socket(port, configuration.handle.duplicate(), completion)
      },
      format!("relay a socket over vsock port {port}"),
    )
    .map(drop)
    .await
  }

  /// `Vminitd.stopSocketRelay(configuration:)`.
  pub async fn stop_socket_relay(&self, configuration: &container::UnixSocketConfiguration) -> Result<(), Error> {
    platform::awaiting(
      |completion| {
        self
          .handle
          .stop_socket_relay(configuration.handle.duplicate(), completion)
      },
      "stop a socket relay",
    )
    .map(drop)
    .await
  }
}

/// Swift's `Vminitd` is a struct, so a copy shares the connection, and
/// [`Vminitd::close`] on either closes it for both.
impl Clone for Vminitd {
  fn clone(&self) -> Self {
    Self {
      handle: self.handle.duplicate(),
    }
  }
}
