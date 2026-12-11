//! `LinuxPod`, its nested `LinuxPod.Configuration`,
//! `LinuxPod.ContainerConfiguration` and `LinuxPod.PodVolume`, the volume's
//! `Source` in [`pod_volume`], and the [`StatisticsOptions`] that
//! `statistics` takes.

use super::ContainerStatistics;
use super::LinuxContainer;
use super::Mount;
use super::StatCategory;
use super::UnixSocketConfiguration;
use super::linux_container;
use crate::containerization::GIB;
use crate::containerization::network;
use crate::containerization::process;
use crate::containerization::strings;
use crate::containerization::vm;
use crate::containerization_os::terminal;
use crate::error::Error;
use crate::platform;
use crate::platform::ffi;
use std::collections::BTreeMap;
use std::os::fd::OwnedFd;

/// `LinuxPod.statistics(containerIDs:categories:)`'s defaulted arguments.
/// [`Default`] uses Swift's defaults: every container, and
/// [`StatCategory::ALL`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StatisticsOptions<'a> {
  /// The containers to report on. `None` asks for every container's
  /// statistics.
  pub container_ids: Option<&'a [&'a str]>,
  pub categories: StatCategory,
}

impl Default for StatisticsOptions<'_> {
  fn default() -> Self {
    Self {
      container_ids: None,
      categories: StatCategory::ALL,
    }
  }
}

/// `LinuxPod.Configuration`, without `extensions`.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Configuration {
  pub interfaces: Vec<network::Interface>,
  pub virtualization: bool,
  pub boot_log: Option<vm::BootLog>,
  pub share_process_namespace: bool,
  pub hostname: Option<String>,
  pub dns: Option<network::DNS>,
  pub hosts: Option<network::Hosts>,
  pub volumes: Vec<PodVolume>,
  pub oci_runtime_path: Option<String>,
  pub seccomp_profile: linux_container::configuration::SeccompProfile,
}

/// `LinuxPod.ContainerConfiguration`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContainerConfiguration {
  pub process: process::LinuxProcessConfiguration,
  pub cpus: u32,
  pub memory_in_bytes: u64,
  pub hostname: Option<String>,
  pub sysctl: BTreeMap<String, String>,
  pub mounts: Vec<Mount>,
  pub masked_paths: Vec<String>,
  pub readonly_paths: Vec<String>,
  pub sockets: Vec<UnixSocketConfiguration>,
  pub dns: Option<network::DNS>,
  pub hosts: Option<network::Hosts>,
  /// `None` uses the pod's profile.
  pub seccomp_profile: Option<linux_container::configuration::SeccompProfile>,
  pub use_init: bool,
  /// The cgroup v2 files to write, as in
  /// [`linux_container::Configuration::unified`].
  pub unified: BTreeMap<String, String>,
}

/// `LinuxPod.ContainerConfiguration()`. Off macOS, where
/// [`LinuxContainer::default_mounts`] is unavailable, `mounts` is empty.
impl Default for ContainerConfiguration {
  fn default() -> Self {
    Self {
      process: process::LinuxProcessConfiguration::default(),
      cpus: 4,
      memory_in_bytes: GIB,
      hostname: None,
      sysctl: BTreeMap::new(),
      mounts: LinuxContainer::default_mounts().unwrap_or_default(),
      masked_paths: LinuxContainer::default_masked_paths(),
      readonly_paths: LinuxContainer::default_readonly_paths(),
      sockets: Vec::new(),
      dns: None,
      hosts: None,
      seccomp_profile: None,
      use_init: false,
      unified: BTreeMap::new(),
    }
  }
}

/// `LinuxPod.PodVolume`, storage attached to the pod that its containers
/// mount by name with [`Mount::shared_mount`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PodVolume {
  pub name: String,
  pub source: pod_volume::Source,
  pub format: String,
}

pub mod pod_volume {
  //! `LinuxPod.PodVolume.Source`.

  use std::path::PathBuf;
  use std::time::Duration;

  /// `LinuxPod.PodVolume.Source`.
  #[derive(Clone, Debug, Eq, PartialEq)]
  pub enum Source {
    /// `.nbd(url:timeout:readOnly:)`, a network block device.
    Nbd {
      url: String,
      timeout: Option<Duration>,
      read_only: bool,
    },
    /// `.diskImage(path:readOnly:)`, a disk image on the host.
    DiskImage { path: PathBuf, read_only: bool },
    /// `.tmpfs(sizeBytes:)`, a volume in the guest's memory.
    Tmpfs { size_bytes: Option<u64> },
    /// `.virtiofs(path:readOnly:)`, a host directory shared over virtio-fs.
    /// Swift's `readOnly` defaults to `true`.
    Virtiofs { path: PathBuf, read_only: bool },
  }
}

/// `LinuxPod`, which runs several containers in one VM. Swift marks it
/// experimental.
pub struct LinuxPod {
  pub(crate) handle: ffi::CzLinuxPod,
}

opaque_debug!(LinuxPod);

// Swift's `LinuxPod` is `Sendable`.
unsafe impl Send for LinuxPod {}
unsafe impl Sync for LinuxPod {}

impl LinuxPod {
  /// `LinuxPod(_:vmm:vm:logger:configuration:)`, whose closure changes a
  /// `LinuxPod.Configuration()`. It runs here, before Swift is called, and
  /// Swift's closure takes what it made. Unlike Swift's, it runs even when
  /// Swift then rejects the id as too long. Swift's `vm` defaults to
  /// `VMResources.default`.
  pub fn new(
    id: &str,
    vmm: &vm::VZVirtualMachineManager,
    vm: vm::VMResources,
    configuration: impl FnOnce(&mut Configuration) -> Result<(), Error>,
  ) -> Result<Self, Error> {
    let mut config = Configuration::default();
    configuration(&mut config)?;

    platform::get(
      ffi::cz_linux_pod_new(id, vmm.handle.duplicate(), vm.cpus, vm.memory_in_bytes, config),
      format!("make pod {id}"),
    )
    .map(|result| Self {
      handle: result.linux_pod(),
    })
  }

  /// `LinuxPod.id`.
  pub fn id(&self) -> String {
    self.handle.id()
  }

  /// `LinuxPod.config`.
  pub fn config(&self) -> Configuration {
    let ((), config) = platform::filled(|receive| self.handle.config(Configuration::default(), receive));

    config.expect("Swift hands back the configuration it fills")
  }

  /// `LinuxPod.vm`.
  pub fn vm(&self) -> vm::VMResources {
    vm::VMResources {
      cpus: self.handle.vm_cpus(),
      memory_in_bytes: self.handle.vm_memory_in_bytes(),
    }
  }

  /// `LinuxPod.cpus`, which Swift reads from the VM's resources.
  pub fn cpus(&self) -> u32 {
    self.vm().cpus
  }

  /// `LinuxPod.memoryInBytes`, which Swift reads from the VM's resources.
  pub fn memory_in_bytes(&self) -> u64 {
    self.vm().memory_in_bytes
  }

  /// `LinuxPod.interfaces`, which Swift reads from the configuration.
  pub fn interfaces(&self) -> Vec<network::Interface> {
    self.config().interfaces
  }

  /// `LinuxPod.addContainer(_:rootfs:configuration:)`, whose closure changes a
  /// `LinuxPod.ContainerConfiguration()`. Swift calls it once, on its own
  /// thread. If it returns an error, the method returns that error.
  ///
  /// The closure must not block on a future, for the reason
  /// [`super::ContainerManager::create`] gives. It must not call this pod at
  /// all, because Swift holds the pod's lock while the closure runs, so the
  /// call would never return.
  pub async fn add_container(
    &self,
    id: &str,
    rootfs: Mount,
    configuration: impl FnOnce(&mut ContainerConfiguration) -> Result<(), Error> + Send + 'static,
  ) -> Result<(), Error> {
    platform::configured(
      configuration,
      |configure, completion| {
        self
          .handle
          .add_container(id, rootfs, ContainerConfiguration::default(), configure, completion)
      },
      format!("add {id} to pod {}", self.id()),
    )
    .map(drop)
    .await
  }

  /// `LinuxPod.create()`.
  pub async fn create(&self) -> Result<(), Error> {
    platform::awaiting(
      |completion| self.handle.create(completion),
      format!("create pod {}", self.id()),
    )
    .map(drop)
    .await
  }

  /// `LinuxPod.startContainer(_:)`.
  pub async fn start_container(&self, container_id: &str) -> Result<(), Error> {
    platform::awaiting(
      |completion| self.handle.start_container(container_id, completion),
      format!("start {container_id} in pod {}", self.id()),
    )
    .map(drop)
    .await
  }

  /// `LinuxPod.stopContainer(_:)`.
  pub async fn stop_container(&self, container_id: &str) -> Result<(), Error> {
    platform::awaiting(
      |completion| self.handle.stop_container(container_id, completion),
      format!("stop {container_id} in pod {}", self.id()),
    )
    .map(drop)
    .await
  }

  /// `LinuxPod.attachVolume(_:)`, which mounts a volume in the running pod
  /// as [`Self::create`] mounts those in its configuration. Containers mount
  /// it with [`Mount::shared_mount`], and [`Self::stop`] unmounts it. Swift
  /// attaches only tmpfs and disk image volumes this way, and refuses a name
  /// the pod already has.
  pub async fn attach_volume(&self, volume: PodVolume) -> Result<(), Error> {
    let action = format!("attach volume {} to pod {}", volume.name, self.id());

    platform::awaiting(|completion| self.handle.attach_volume(volume, completion), action)
      .map(drop)
      .await
  }

  /// `LinuxPod.stop()`, which stops the pod's VM and all its containers.
  /// Stopping a pod with nothing running, because it is already stopped or
  /// was never created, does nothing. A pod in the errored state returns its
  /// error.
  pub async fn stop(&self) -> Result<(), Error> {
    platform::awaiting(
      |completion| self.handle.stop(completion),
      format!("stop pod {}", self.id()),
    )
    .map(drop)
    .await
  }

  /// `LinuxPod.killContainer(_:signal:)`.
  pub async fn kill_container(&self, container_id: &str, signal: process::Signal) -> Result<(), Error> {
    platform::awaiting(
      |completion| {
        self
          .handle
          .kill_container(container_id, signal.raw_value, completion)
      },
      format!("signal {container_id} in pod {}", self.id()),
    )
    .map(drop)
    .await
  }

  /// `LinuxPod.waitContainer(_:timeoutInSeconds:)`. Swift's
  /// `timeoutInSeconds` defaults to `nil`.
  pub async fn wait_container(
    &self,
    container_id: &str,
    timeout_in_seconds: Option<i64>,
  ) -> Result<process::ExitStatus, Error> {
    platform::awaiting(
      |completion| {
        self
          .handle
          .wait_container(container_id, timeout_in_seconds, completion)
      },
      format!("wait for {container_id} in pod {}", self.id()),
    )
    .and_then(|result| process::ExitStatus::from_result(&result))
    .await
  }

  /// `LinuxPod.resizeContainer(_:to:)`.
  pub async fn resize_container(&self, container_id: &str, to: terminal::Size) -> Result<(), Error> {
    platform::awaiting(
      |completion| {
        self
          .handle
          .resize_container(container_id, to.width, to.height, completion)
      },
      format!("resize {container_id} in pod {}", self.id()),
    )
    .map(drop)
    .await
  }

  /// `LinuxPod.execInContainer(_:processID:configuration:)`. The closure
  /// changes a copy of the container's process configuration, with the
  /// arguments, terminal and stdio reset. Swift calls it once, on its own
  /// thread. If it returns an error, the method returns that error.
  ///
  /// The closure must not block on a future, for the reason
  /// [`super::ContainerManager::create`] gives. It must not call this pod at
  /// all, because Swift holds the pod's lock while the closure runs, so the
  /// call would never return.
  pub async fn exec_in_container(
    &self,
    container_id: &str,
    process_id: &str,
    configuration: impl FnOnce(&mut process::LinuxProcessConfiguration) -> Result<(), Error> + Send + 'static,
  ) -> Result<process::LinuxProcess, Error> {
    platform::configured(
      configuration,
      |configure, completion| {
        self.handle.exec_in_container(
          container_id,
          process_id,
          process::LinuxProcessConfiguration::default(),
          configure,
          completion,
        )
      },
      format!("exec {process_id} in {container_id} in pod {}", self.id()),
    )
    .map(|result| process::LinuxProcess {
      handle: result.linux_process(),
    })
    .await
  }

  /// `LinuxPod.listContainers()`.
  pub async fn list_containers(&self) -> Result<Vec<String>, Error> {
    platform::awaiting(
      |completion| self.handle.list_containers(completion),
      format!("list pod {}'s containers", self.id()),
    )
    .map(|result| result.strings())
    .await
  }

  /// `LinuxPod.statistics(containerIDs:categories:)`.
  pub async fn statistics(&self, options: StatisticsOptions<'_>) -> Result<Vec<ContainerStatistics>, Error> {
    platform::awaiting(
      |completion| {
        self.handle.statistics(
          options.container_ids.is_some(),
          strings(options.container_ids.unwrap_or_default()),
          options.categories.raw_value,
          completion,
        )
      },
      format!("read pod {}'s statistics", self.id()),
    )
    .map(|result| result.container_statistics_list())
    .await
  }

  /// `LinuxPod.dialVsock(port:)`. The caller owns the connection's
  /// descriptor.
  pub async fn dial_vsock(&self, port: u32) -> Result<OwnedFd, Error> {
    platform::awaiting_fd(
      |completion| self.handle.dial_vsock(port, completion),
      format!("dial vsock port {port} in pod {}", self.id()),
    )
    .await
  }

  /// `LinuxPod.withVirtualMachineInstance(_:)`. Like Swift's, it fails unless
  /// the pod is created, and otherwise runs `body` with the instance once
  /// Swift has handed it over.
  pub async fn with_virtual_machine_instance<T>(
    &self,
    body: impl FnOnce(&vm::VZVirtualMachineInstance) -> Result<T, Error>,
  ) -> Result<T, Error> {
    let instance = platform::awaiting(
      |completion| self.handle.virtual_machine_instance(completion),
      format!("reach pod {}'s virtual machine", self.id()),
    )
    .await?;

    body(&vm::VZVirtualMachineInstance {
      handle: instance.virtual_machine_instance(),
    })
  }

  /// `LinuxPod.filesystemOperation(_:operation:path:)`.
  pub async fn filesystem_operation(
    &self,
    container_id: &str,
    operation: vm::FilesystemOperation,
    path: &str,
  ) -> Result<(), Error> {
    platform::awaiting(
      |completion| {
        self
          .handle
          .filesystem_operation(container_id, operation.into(), path, completion)
      },
      format!("{operation:?} {path} in {container_id} in pod {}", self.id()),
    )
    .map(drop)
    .await
  }

  /// `LinuxPod.filesystemOperation(volume:operation:)`. Runs the operation on
  /// the volume named `volume`, which can come from the pod's configuration
  /// or from [`Self::attach_volume`]. Tmpfs and virtiofs volumes return an
  /// error.
  pub async fn filesystem_operation_with_volume(
    &self,
    volume: &str,
    operation: vm::FilesystemOperation,
  ) -> Result<(), Error> {
    platform::awaiting(
      |completion| {
        self
          .handle
          .filesystem_operation_with_volume(volume, operation.into(), completion)
      },
      format!("{operation:?} volume {volume} in pod {}", self.id()),
    )
    .map(drop)
    .await
  }

  /// `LinuxPod.closeContainerStdin(_:)`.
  pub async fn close_container_stdin(&self, container_id: &str) -> Result<(), Error> {
    platform::awaiting(
      |completion| self.handle.close_container_stdin(container_id, completion),
      format!("close {container_id}'s stdin in pod {}", self.id()),
    )
    .map(drop)
    .await
  }

  /// `LinuxPod.relayUnixSocket(_:socket:)`.
  pub async fn relay_unix_socket(&self, container_id: &str, socket: UnixSocketConfiguration) -> Result<(), Error> {
    platform::awaiting(
      |completion| {
        self
          .handle
          .relay_unix_socket(container_id, socket.handle, completion)
      },
      format!("relay a socket for {container_id} in pod {}", self.id()),
    )
    .map(drop)
    .await
  }
}
