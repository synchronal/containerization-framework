//! `LinuxContainer`, its nested `LinuxContainer.Configuration`, the
//! configuration's `SeccompProfile` in [`configuration`], and the options
//! its initializers and copies take: [`LinuxContainerOptions`],
//! [`CopyInOptions`] and [`CopyOutOptions`].

use super::ContainerStatistics;
use super::Mount;
use super::StatCategory;
use super::UnixSocketConfiguration;
use super::mount;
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
use std::path::Path;

/// `LinuxContainer.Configuration`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Configuration {
  pub process: process::LinuxProcessConfiguration,
  pub cpus: u32,
  pub memory_in_bytes: u64,
  pub hostname: Option<String>,
  pub sysctl: BTreeMap<String, String>,
  pub interfaces: Vec<network::Interface>,
  pub sockets: Vec<UnixSocketConfiguration>,
  pub mounts: Vec<Mount>,
  pub masked_paths: Vec<String>,
  pub readonly_paths: Vec<String>,
  pub dns: Option<network::DNS>,
  pub hosts: Option<network::Hosts>,
  pub virtualization: bool,
  pub boot_log: Option<vm::BootLog>,
  pub oci_runtime_path: Option<String>,
  pub seccomp_profile: configuration::SeccompProfile,
  pub use_init: bool,
  /// cgroup v2 files to write in the container's cgroup, as OCI's
  /// `linux.resources.unified`. Each key is a file name and each value what
  /// to write to it, for example `memory.oom.group` and `1`. The guest writes
  /// them after the limits above, so a key here overrides them, as in runc.
  pub unified: BTreeMap<String, String>,
}

/// `LinuxContainer.Configuration()`.
impl Default for Configuration {
  fn default() -> Self {
    Self {
      process: process::LinuxProcessConfiguration::default(),
      cpus: 4,
      memory_in_bytes: GIB,
      hostname: None,
      sysctl: BTreeMap::new(),
      interfaces: Vec::new(),
      sockets: Vec::new(),
      mounts: LinuxContainer::default_mounts(),
      masked_paths: LinuxContainer::default_masked_paths(),
      readonly_paths: LinuxContainer::default_readonly_paths(),
      dns: None,
      hosts: None,
      virtualization: false,
      boot_log: None,
      oci_runtime_path: None,
      seccomp_profile: configuration::SeccompProfile::Unconfined,
      use_init: false,
      unified: BTreeMap::new(),
    }
  }
}

pub mod configuration {
  //! `LinuxContainer.Configuration.SeccompProfile`.

  use crate::containerization_oci;

  /// `LinuxContainer.Configuration.SeccompProfile`.
  #[derive(Clone, Debug, Default, Eq, PartialEq)]
  pub enum SeccompProfile {
    #[default]
    Unconfined,
    Default,
    /// A profile of its own. [`containerization_oci::runtime::LinuxSeccomp::decode`]
    /// reads one from JSON.
    Profile(containerization_oci::runtime::LinuxSeccomp),
  }
}

/// The defaulted arguments `writableLayer` and `vm` of `LinuxContainer`'s
/// initializers. [`Default`] uses Swift's defaults: no writable layer, and
/// `VMResources.default`. Swift's `logger` is swift-log's, and is left at
/// `nil`.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct LinuxContainerOptions {
  pub writable_layer: Option<Mount>,
  pub vm: vm::VMResources,
}

/// The defaulted arguments of
/// `LinuxContainer.copyIn(from:to:mode:createParents:chunkSize:)`.
/// [`Default`] uses Swift's defaults: mode `0o644`, parents are created, and
/// chunks are [`LinuxContainer::DEFAULT_COPY_CHUNK_SIZE`] bytes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CopyInOptions {
  pub mode: u32,
  pub create_parents: bool,
  pub chunk_size: usize,
}

impl Default for CopyInOptions {
  fn default() -> Self {
    Self {
      mode: 0o644,
      create_parents: true,
      chunk_size: LinuxContainer::DEFAULT_COPY_CHUNK_SIZE,
    }
  }
}

/// The defaulted arguments of
/// `LinuxContainer.copyOut(from:to:createParents:chunkSize:)`. [`Default`]
/// uses Swift's defaults: parents are created, and chunks are
/// [`LinuxContainer::DEFAULT_COPY_CHUNK_SIZE`] bytes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CopyOutOptions {
  pub create_parents: bool,
  pub chunk_size: usize,
}

impl Default for CopyOutOptions {
  fn default() -> Self {
    Self {
      create_parents: true,
      chunk_size: LinuxContainer::DEFAULT_COPY_CHUNK_SIZE,
    }
  }
}

/// `LinuxContainer`. [`super::ContainerManager::create`] makes one, and so
/// does [`Self::new`] with a VM manager the caller supplies.
pub struct LinuxContainer {
  pub(crate) handle: ffi::CzLinuxContainer,
}

opaque_debug!(LinuxContainer);

// Swift's `LinuxContainer` is `Sendable`.
unsafe impl Send for LinuxContainer {}
unsafe impl Sync for LinuxContainer {}

impl LinuxContainer {
  /// `LinuxContainer.maxIDLength`.
  pub const MAX_ID_LENGTH: usize = 64;

  /// `LinuxContainer.defaultCopyChunkSize`.
  pub const DEFAULT_COPY_CHUNK_SIZE: usize = 1024 * 1024;

  /// `LinuxContainer(_:rootfs:writableLayer:vmm:vm:configuration:logger:)`.
  pub fn new(
    id: &str,
    rootfs: Mount,
    vmm: &vm::VZVirtualMachineManager,
    options: LinuxContainerOptions,
    configuration: Configuration,
  ) -> Result<Self, Error> {
    let vm = options.vm;
    let (has_writable_layer, writable_layer) = writable_layer_crossing(options.writable_layer);

    platform::get(
      ffi::cz_linux_container_new(
        id,
        rootfs,
        has_writable_layer,
        writable_layer,
        vmm.handle.duplicate(),
        vm.cpus,
        vm.memory_in_bytes,
        configuration,
      ),
      format!("make {id}"),
    )
    .map(|result| Self {
      handle: result.linux_container(),
    })
  }

  /// `LinuxContainer(_:rootfs:writableLayer:vmm:vm:logger:configuration:)`,
  /// whose closure changes a `LinuxContainer.Configuration()` before
  /// [`Self::new`] takes it, as Swift's convenience init does.
  pub fn new_with(
    id: &str,
    rootfs: Mount,
    vmm: &vm::VZVirtualMachineManager,
    options: LinuxContainerOptions,
    configuration: impl FnOnce(&mut Configuration) -> Result<(), Error>,
  ) -> Result<Self, Error> {
    let mut config = Configuration::default();
    configuration(&mut config)?;

    Self::new(id, rootfs, vmm, options, config)
  }

  /// `LinuxContainer.id`.
  pub fn id(&self) -> String {
    self.handle.id()
  }

  /// `LinuxContainer.rootfs`.
  pub fn rootfs(&self) -> Mount {
    self.handle.rootfs().mount()
  }

  /// `LinuxContainer.writableLayer`.
  pub fn writable_layer(&self) -> Option<Mount> {
    self.handle.writable_layer().optional_mount()
  }

  /// `LinuxContainer.config`. Its process's `stdin`, `stdout` and `stderr`
  /// are `None`, since Swift's streams don't cross back.
  pub fn config(&self) -> Configuration {
    let ((), config) = platform::filled(|receive| self.handle.config(Configuration::default(), receive));

    config.expect("Swift hands back the configuration it fills")
  }

  /// `LinuxContainer.vm`.
  pub fn vm(&self) -> vm::VMResources {
    vm::VMResources {
      cpus: self.handle.vm_cpus(),
      memory_in_bytes: self.handle.vm_memory_in_bytes(),
    }
  }

  /// `LinuxContainer.cpus`, which Swift reads from the configuration.
  pub fn cpus(&self) -> u32 {
    self.config().cpus
  }

  /// `LinuxContainer.memoryInBytes`, which Swift reads from the configuration.
  pub fn memory_in_bytes(&self) -> u64 {
    self.config().memory_in_bytes
  }

  /// `LinuxContainer.interfaces`, which Swift reads from the configuration.
  pub fn interfaces(&self) -> Vec<network::Interface> {
    self.config().interfaces
  }

  /// `LinuxContainer.create()`.
  pub async fn create(&self) -> Result<(), Error> {
    platform::awaiting(
      |completion| self.handle.create(completion),
      format!("create {}", self.id()),
    )
    .map(drop)
    .await
  }

  /// `LinuxContainer.start()`.
  pub async fn start(&self) -> Result<(), Error> {
    platform::awaiting(
      |completion| self.handle.start(completion),
      format!("start {}", self.id()),
    )
    .map(drop)
    .await
  }

  /// `LinuxContainer.stop()`.
  pub async fn stop(&self) -> Result<(), Error> {
    platform::awaiting(|completion| self.handle.stop(completion), format!("stop {}", self.id()))
      .map(drop)
      .await
  }

  /// `LinuxContainer.kill(_:)`.
  pub async fn kill(&self, signal: process::Signal) -> Result<(), Error> {
    platform::awaiting(
      |completion| self.handle.kill(signal.raw_value, completion),
      format!("signal {}", self.id()),
    )
    .map(drop)
    .await
  }

  /// `LinuxContainer.wait(timeoutInSeconds:)`. Swift's `timeoutInSeconds`
  /// defaults to `nil`.
  pub async fn wait(&self, timeout_in_seconds: Option<i64>) -> Result<process::ExitStatus, Error> {
    platform::awaiting(
      |completion| self.handle.wait(timeout_in_seconds, completion),
      format!("wait for {}", self.id()),
    )
    .and_then(|result| process::ExitStatus::from_result(&result))
    .await
  }

  /// `LinuxContainer.resize(to:)`.
  pub async fn resize(&self, to: terminal::Size) -> Result<(), Error> {
    platform::awaiting(
      |completion| self.handle.resize(to.width, to.height, completion),
      format!("resize {}", self.id()),
    )
    .map(drop)
    .await
  }

  /// `LinuxContainer.exec(_:configuration:)`. Swift duplicates the
  /// configuration's descriptors when the call starts, on the future's first
  /// poll, so the caller keeps them open until then.
  pub async fn exec(
    &self,
    id: &str,
    configuration: process::LinuxProcessConfiguration,
  ) -> Result<process::LinuxProcess, Error> {
    platform::awaiting(
      |completion| self.handle.exec(id, configuration, completion),
      format!("exec {id} in {}", self.id()),
    )
    .map(|result| process::LinuxProcess {
      handle: result.linux_process(),
    })
    .await
  }

  /// `LinuxContainer.exec(_:configuration:)` with a closure, which changes a
  /// `LinuxProcessConfiguration()`. Swift calls it once, on its own thread.
  /// If it returns an error, the method returns that error.
  ///
  /// The closure must not block on a future, for the reason
  /// [`super::ContainerManager::create`] gives. It must not call this
  /// container at all, because Swift holds the container's lock while the
  /// closure runs, so the call would never return.
  pub async fn exec_with(
    &self,
    id: &str,
    configuration: impl FnOnce(&mut process::LinuxProcessConfiguration) -> Result<(), Error> + Send + 'static,
  ) -> Result<process::LinuxProcess, Error> {
    platform::configured(
      configuration,
      |configure, completion| {
        self
          .handle
          .exec_with(id, process::LinuxProcessConfiguration::default(), configure, completion)
      },
      format!("exec {id} in {}", self.id()),
    )
    .map(|result| process::LinuxProcess {
      handle: result.linux_process(),
    })
    .await
  }

  /// `LinuxContainer.dialVsock(port:)`. The caller owns the connection's
  /// descriptor.
  pub async fn dial_vsock(&self, port: u32) -> Result<OwnedFd, Error> {
    platform::awaiting_fd(
      |completion| self.handle.dial_vsock(port, completion),
      format!("dial vsock port {port} in {}", self.id()),
    )
    .await
  }

  /// `LinuxContainer.withVirtualMachineInstance(_:)`. Like Swift's, it fails
  /// unless the container is created, started or paused, and otherwise runs
  /// `body` with the instance once Swift has handed it over.
  pub async fn with_virtual_machine_instance<T>(
    &self,
    body: impl FnOnce(&vm::VZVirtualMachineInstance) -> Result<T, Error>,
  ) -> Result<T, Error> {
    let instance = platform::awaiting(
      |completion| self.handle.virtual_machine_instance(completion),
      format!("reach {}'s virtual machine", self.id()),
    )
    .await?;

    body(&vm::VZVirtualMachineInstance {
      handle: instance.virtual_machine_instance(),
    })
  }

  /// `LinuxContainer.closeStdin()`.
  pub async fn close_stdin(&self) -> Result<(), Error> {
    platform::awaiting(
      |completion| self.handle.close_stdin(completion),
      format!("close {}'s stdin", self.id()),
    )
    .map(drop)
    .await
  }

  /// `LinuxContainer.statistics(categories:)`. Swift's `categories` defaults
  /// to [`StatCategory::ALL`].
  pub async fn statistics(&self, categories: StatCategory) -> Result<ContainerStatistics, Error> {
    platform::awaiting(
      |completion| self.handle.statistics(categories.raw_value, completion),
      format!("read {}'s statistics", self.id()),
    )
    .map(|result| result.container_statistics())
    .await
  }

  /// `LinuxContainer.filesystemOperation(operation:path:)`.
  pub async fn filesystem_operation(&self, operation: vm::FilesystemOperation, path: &str) -> Result<(), Error> {
    platform::awaiting(
      |completion| {
        self
          .handle
          .filesystem_operation(operation.into(), path, completion)
      },
      format!("{operation:?} {path} in {}", self.id()),
    )
    .map(drop)
    .await
  }

  /// `LinuxContainer.copyIn(from:to:mode:createParents:chunkSize:)`, from a
  /// host path to a guest path.
  pub async fn copy_in(&self, source: &Path, destination: &Path, options: CopyInOptions) -> Result<(), Error> {
    let source_path = platform::path(source)?;
    let destination_path = platform::path(destination)?;

    platform::awaiting(
      |completion| {
        self.handle.copy_in(
          source_path,
          destination_path,
          options.mode,
          options.create_parents,
          options.chunk_size,
          completion,
        )
      },
      format!("copy {} into {}", source.display(), self.id()),
    )
    .map(drop)
    .await
  }

  /// `LinuxContainer.copyOut(from:to:createParents:chunkSize:)`, from a guest
  /// path to a host path.
  pub async fn copy_out(&self, source: &Path, destination: &Path, options: CopyOutOptions) -> Result<(), Error> {
    let source_path = platform::path(source)?;
    let destination_path = platform::path(destination)?;

    platform::awaiting(
      |completion| {
        self.handle.copy_out(
          source_path,
          destination_path,
          options.create_parents,
          options.chunk_size,
          completion,
        )
      },
      format!("copy {} out of {}", source.display(), self.id()),
    )
    .map(drop)
    .await
  }

  /// `LinuxContainer.defaultMounts()`.
  pub fn default_mounts() -> Vec<Mount> {
    let defaults = ["nosuid", "noexec", "nodev"];

    vec![
      any_mount("proc", "proc", "/proc", &[]),
      any_mount("sysfs", "sysfs", "/sys", &defaults),
      any_mount("devtmpfs", "none", "/dev", &["nosuid", "mode=755"]),
      any_mount("mqueue", "mqueue", "/dev/mqueue", &defaults),
      any_mount(
        "tmpfs",
        "tmpfs",
        "/dev/shm",
        &["nosuid", "noexec", "nodev", "mode=1777", "size=65536k"],
      ),
      any_mount("cgroup2", "none", "/sys/fs/cgroup", &defaults),
      any_mount(
        "devpts",
        "devpts",
        "/dev/pts",
        &["nosuid", "noexec", "newinstance", "gid=5", "mode=0620", "ptmxmode=0666"],
      ),
    ]
  }

  /// `LinuxContainer.defaultMaskedPaths()`.
  pub fn default_masked_paths() -> Vec<String> {
    strings(&[
      "/proc/asound",
      "/proc/acpi",
      "/proc/kcore",
      "/proc/keys",
      "/proc/latency_stats",
      "/proc/timer_list",
      "/proc/timer_stats",
      "/proc/sched_debug",
      "/proc/scsi",
      "/sys/firmware",
      "/sys/devices/virtual/powercap",
    ])
  }

  /// `LinuxContainer.defaultReadonlyPaths()`.
  pub fn default_readonly_paths() -> Vec<String> {
    strings(&["/proc/bus", "/proc/fs", "/proc/irq", "/proc/sys", "/proc/sysrq-trigger"])
  }

  /// `LinuxContainer.defaultOCIMounts()`, the mounts that OCI runtimes expect,
  /// with `/dev` as a tmpfs.
  pub fn default_oci_mounts() -> Vec<Mount> {
    let defaults = ["nosuid", "noexec", "nodev"];

    vec![
      any_mount("proc", "proc", "/proc", &[]),
      any_mount("tmpfs", "tmpfs", "/dev", &["nosuid", "mode=755", "size=65536k"]),
      any_mount(
        "devpts",
        "devpts",
        "/dev/pts",
        &["nosuid", "noexec", "newinstance", "gid=5", "mode=0620", "ptmxmode=0666"],
      ),
      any_mount("sysfs", "sysfs", "/sys", &defaults),
      any_mount("mqueue", "mqueue", "/dev/mqueue", &defaults),
      any_mount(
        "tmpfs",
        "tmpfs",
        "/dev/shm",
        &["nosuid", "noexec", "nodev", "mode=1777", "size=65536k"],
      ),
      any_mount("cgroup2", "none", "/sys/fs/cgroup", &defaults),
    ]
  }
}

/// `Mount.any(type:source:destination:options:)`, as the default mounts use
/// it.
fn any_mount(r#type: &str, source: &str, destination: &str, options: &[&str]) -> Mount {
  Mount::any(
    r#type,
    source,
    destination,
    mount::MountOptions {
      options,
      ..Default::default()
    },
  )
}

/// Returns a `Mount?` as it crosses to Swift. The mount stands for `nil` when
/// the flag is false.
fn writable_layer_crossing(writable_layer: Option<Mount>) -> (bool, Mount) {
  match writable_layer {
    Some(writable_layer) => (true, writable_layer),
    None => (false, Mount::any("", "", "", Default::default())),
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn defaults_a_configuration_as_containerization_does() {
    let configuration = Configuration::default();

    assert_eq!(configuration.cpus, 4);
    assert_eq!(configuration.memory_in_bytes, GIB);
    assert_eq!(configuration.mounts.len(), 7);
    assert!(
      configuration
        .masked_paths
        .contains(&"/proc/kcore".to_string())
    );
    assert!(
      configuration
        .readonly_paths
        .contains(&"/proc/sys".to_string())
    );
    assert_eq!(configuration.dns, None);
    assert_eq!(configuration.seccomp_profile, configuration::SeccompProfile::Unconfined);
    assert_eq!(configuration.process.working_directory, "/");
    assert_eq!(
      configuration.process.environment_variables,
      [format!("PATH={}", process::LinuxProcessConfiguration::DEFAULT_PATH)]
    );
  }
}
