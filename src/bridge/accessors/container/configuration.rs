//! Getters and setters for a container's configuration: its mounts, sockets,
//! boot log and seccomp profile.

use crate::bridge::ffi;
use crate::containerization::container;
use crate::containerization::container::linux_container;
use crate::containerization::container::mount;
use crate::containerization::network;
use crate::containerization::process;
use crate::containerization::vm;
use crate::containerization_oci::runtime;

impl From<&mount::RuntimeOptions> for ffi::RuntimeOptionsKind {
  fn from(options: &mount::RuntimeOptions) -> Self {
    match options {
      mount::RuntimeOptions::Virtioblk(_) => Self::Virtioblk,
      mount::RuntimeOptions::Virtiofs(_) => Self::Virtiofs,
      mount::RuntimeOptions::Shared(_) => Self::Shared,
      mount::RuntimeOptions::Any(_) => Self::Generic,
    }
  }
}

/// The `RuntimeOptions` of a kind, carrying `options`. A `Shared` mount's
/// subpath, if any, is its only option. Unlike the other direction this isn't
/// a `From`, since the kind alone doesn't hold the options.
fn runtime_options_of(kind: ffi::RuntimeOptionsKind, options: Vec<String>) -> mount::RuntimeOptions {
  match kind {
    ffi::RuntimeOptionsKind::Virtioblk => mount::RuntimeOptions::Virtioblk(options),
    ffi::RuntimeOptionsKind::Virtiofs => mount::RuntimeOptions::Virtiofs(options),
    ffi::RuntimeOptionsKind::Shared => mount::RuntimeOptions::Shared(options.into_iter().next()),
    ffi::RuntimeOptionsKind::Generic => mount::RuntimeOptions::Any(options),
  }
}

impl ffi::CzResult {
  /// The `Mount` a result holds, read field by field.
  pub(crate) fn mount(&self) -> container::Mount {
    container::Mount {
      r#type: self.mount_type(),
      source: self.mount_source(),
      destination: self.mount_destination(),
      options: self.mount_options(),
      runtime_options: runtime_options_of(self.mount_runtime_options_kind(), self.mount_runtime_options()),
    }
  }

  /// The `Mount?` a result holds.
  pub(crate) fn optional_mount(&self) -> Option<container::Mount> {
    self.optional(Self::mount)
  }

  /// The `[Mount]` a result holds.
  pub(crate) fn mounts(&self) -> Vec<container::Mount> {
    self.list(Self::mount)
  }
}

impl container::Mount {
  getters! {
    str r#type => mount_type;
    str source;
    str destination;
    list options: str => options_len, options_at;
  }

  pub(crate) fn runtime_options_kind(&self) -> ffi::RuntimeOptionsKind {
    (&self.runtime_options).into()
  }

  pub(crate) fn runtime_options_len(&self) -> usize {
    self.runtime_option_values().len()
  }

  pub(crate) fn runtime_options_at(&self, index: usize) -> &str {
    &self.runtime_option_values()[index]
  }

  /// What the runtime options carry, whatever their kind. A `Shared` mount's
  /// subpath is its only option.
  fn runtime_option_values(&self) -> &[String] {
    match &self.runtime_options {
      mount::RuntimeOptions::Virtioblk(options)
      | mount::RuntimeOptions::Virtiofs(options)
      | mount::RuntimeOptions::Any(options) => options,
      mount::RuntimeOptions::Shared(subpath) => subpath.as_slice(),
    }
  }
}

impl linux_container::Configuration {
  pub(crate) fn process_mut(&mut self) -> &mut process::LinuxProcessConfiguration {
    &mut self.process
  }

  pub(crate) fn set_cpus(&mut self, cpus: u32) {
    self.cpus = cpus;
  }

  pub(crate) fn set_memory_in_bytes(&mut self, memory_in_bytes: u64) {
    self.memory_in_bytes = memory_in_bytes;
  }

  pub(crate) fn set_hostname(&mut self, hostname: Option<String>) {
    self.hostname = hostname;
  }

  pub(crate) fn set_masked_paths(&mut self, masked_paths: Vec<String>) {
    self.masked_paths = masked_paths;
  }

  pub(crate) fn set_readonly_paths(&mut self, readonly_paths: Vec<String>) {
    self.readonly_paths = readonly_paths;
  }

  pub(crate) fn set_virtualization(&mut self, virtualization: bool) {
    self.virtualization = virtualization;
  }

  pub(crate) fn set_oci_runtime_path(&mut self, oci_runtime_path: Option<String>) {
    self.oci_runtime_path = oci_runtime_path;
  }

  pub(crate) fn set_use_init(&mut self, use_init: bool) {
    self.use_init = use_init;
  }

  pub(crate) fn clear_sysctl(&mut self) {
    self.sysctl.clear();
  }

  pub(crate) fn clear_unified(&mut self) {
    self.unified.clear();
  }

  network_setters!();
  boot_log_setters!();
  seccomp_accessors!();
  interface_getters!();

  pub(crate) fn clear_sockets(&mut self) {
    self.sockets.clear();
  }

  pub(crate) fn clear_mounts(&mut self) {
    self.mounts.clear();
  }

  pub(crate) fn insert_sysctl(&mut self, key: String, value: String) {
    self.sysctl.insert(key, value);
  }

  pub(crate) fn insert_unified(&mut self, key: String, value: String) {
    self.unified.insert(key, value);
  }

  pub(crate) fn push_socket(&mut self, socket: ffi::CzUnixSocketConfiguration) {
    self
      .sockets
      .push(container::UnixSocketConfiguration { handle: socket });
  }

  pub(crate) fn push_mount(
    &mut self,
    mount_type: String,
    source: String,
    destination: String,
    options: Vec<String>,
    kind: ffi::RuntimeOptionsKind,
    runtime_options: Vec<String>,
  ) {
    self.mounts.push(container::Mount {
      r#type: mount_type,
      source,
      destination,
      options,
      runtime_options: runtime_options_of(kind, runtime_options),
    });
  }

  getters! {
    borrow process: process::LinuxProcessConfiguration;
    copy cpus: u32;
    copy memory_in_bytes: u64;
    optional_str hostname;
    map sysctl => sysctl_len, sysctl_key_at, sysctl_value_at;
    list mounts: container::Mount => mounts_len, mounts_at;
    list masked_paths: str => masked_paths_len, masked_paths_at;
    list readonly_paths: str => readonly_paths_len, readonly_paths_at;
    present dns: network::DNS => has_dns;
    present hosts: network::Hosts => has_hosts;
    copy virtualization: bool;
    present boot_log: vm::BootLog => has_boot_log;
    optional_str oci_runtime_path;
    copy use_init: bool;
    map unified => unified_len, unified_key_at, unified_value_at;
  }

  pub(crate) fn sockets_len(&self) -> usize {
    self.sockets.len()
  }

  pub(crate) fn sockets_at(&self, index: usize) -> ffi::CzUnixSocketConfiguration {
    self.sockets[index].handle.duplicate()
  }
}

/// `profile` holds the `LinuxSeccomp` of a `Profile`, or `Absent`.
pub(super) fn seccomp_profile(
  kind: ffi::SeccompProfileKind,
  profile: ffi::CzResult,
) -> linux_container::configuration::SeccompProfile {
  match kind {
    ffi::SeccompProfileKind::Unconfined => linux_container::configuration::SeccompProfile::Unconfined,
    ffi::SeccompProfileKind::Default => linux_container::configuration::SeccompProfile::Default,
    ffi::SeccompProfileKind::Profile => linux_container::configuration::SeccompProfile::Profile(profile.seccomp()),
  }
}

pub(super) fn seccomp_profile_kind(
  profile: &linux_container::configuration::SeccompProfile,
) -> ffi::SeccompProfileKind {
  match profile {
    linux_container::configuration::SeccompProfile::Unconfined => ffi::SeccompProfileKind::Unconfined,
    linux_container::configuration::SeccompProfile::Default => ffi::SeccompProfileKind::Default,
    linux_container::configuration::SeccompProfile::Profile(_) => ffi::SeccompProfileKind::Profile,
  }
}

/// The `LinuxSeccomp` that a `Profile` holds, which Swift reads to rebuild
/// the profile after [`seccomp_profile_kind`] names its case.
pub(super) fn linux_seccomp(profile: &linux_container::configuration::SeccompProfile) -> &runtime::LinuxSeccomp {
  match profile {
    linux_container::configuration::SeccompProfile::Profile(profile) => profile,
    _ => unreachable!("Swift asks for the profile only when the case is `Profile`"),
  }
}

#[cfg(test)]
mod tests {
  use crate::bridge::ffi;
  use crate::containerization::container;
  use crate::containerization::container::linux_container;
  use crate::containerization::container::mount;
  use crate::containerization::process;
  use crate::containerization_oci::runtime;
  use std::path::Path;

  #[test]
  fn reads_swifts_default_mounts() {
    let destinations = |mounts: Vec<container::Mount>| {
      mounts
        .into_iter()
        .map(|mount| mount.destination)
        .collect::<Vec<_>>()
    };

    assert_eq!(
      destinations(container::LinuxContainer::default_mounts().expect("the default mounts")),
      [
        "/proc",
        "/sys",
        "/dev",
        "/dev/mqueue",
        "/dev/shm",
        "/sys/fs/cgroup",
        "/dev/pts"
      ]
    );
    assert_eq!(
      destinations(container::LinuxContainer::default_oci_mounts().expect("the default OCI mounts")),
      [
        "/proc",
        "/dev",
        "/dev/pts",
        "/sys",
        "/dev/mqueue",
        "/dev/shm",
        "/sys/fs/cgroup"
      ]
    );
  }

  #[test]
  fn copies_swifts_default_copy_chunk_size() {
    assert_eq!(
      ffi::cz_linux_container_default_copy_chunk_size(),
      container::LinuxContainer::DEFAULT_COPY_CHUNK_SIZE
    );
  }

  #[test]
  fn reads_an_absent_option_as_absent() {
    let configuration = linux_container::Configuration::default();

    assert!(!configuration.has_dns());
    assert!(!configuration.has_hosts());
    assert!(!configuration.has_boot_log());
    assert_eq!(configuration.process().stdin(), None);
    assert!(matches!(
      configuration.seccomp_profile_kind(),
      ffi::SeccompProfileKind::Unconfined
    ));
  }

  #[test]
  fn reads_a_list_as_its_length_and_each_element() {
    let process = process::LinuxProcessConfiguration::new(&["/bin/echo", "hello"]);

    assert_eq!(process.arguments_len(), 2);
    assert_eq!(process.arguments_at(1), "hello");

    let mount = container::Mount::share(
      "/Users/user/workspace",
      "/workspace",
      mount::MountOptions {
        options: &["ro"],
        runtime_options: &["cache=auto"],
      },
    );

    assert_eq!(mount.options_len(), 1);
    assert_eq!(mount.options_at(0), "ro");
    assert_eq!(mount.runtime_options_len(), 1);
    assert_eq!(mount.runtime_options_at(0), "cache=auto");
  }

  #[test]
  fn reads_a_map_as_its_length_and_each_entry() {
    let configuration = linux_container::Configuration {
      sysctl: [
        ("vm.swappiness".to_string(), "10".to_string()),
        ("net.core.somaxconn".to_string(), "4096".to_string()),
      ]
      .into(),
      ..Default::default()
    };

    assert_eq!(configuration.sysctl_len(), 2);
    assert_eq!(configuration.sysctl_key_at(0), "net.core.somaxconn");
    assert_eq!(configuration.sysctl_value_at(0), "4096");
    assert_eq!(configuration.sysctl_key_at(1), "vm.swappiness");
    assert_eq!(configuration.sysctl_value_at(1), "10");
  }

  #[test]
  fn reads_an_enum_as_its_case_and_what_it_carries() {
    let profile = runtime::LinuxSeccomp::new(
      runtime::LinuxSeccompAction::ActErrno,
      None,
      Vec::new(),
      Vec::new(),
      "",
      "",
      Vec::new(),
    );
    let configuration = linux_container::Configuration {
      seccomp_profile: linux_container::configuration::SeccompProfile::Profile(profile.clone()),
      ..Default::default()
    };

    assert!(matches!(
      configuration.seccomp_profile_kind(),
      ffi::SeccompProfileKind::Profile
    ));
    assert_eq!(configuration.seccomp_profile(), &profile);

    let mount = container::Mount::block("ext4", "/images/data.ext4", "/data", Default::default());
    assert!(matches!(
      mount.runtime_options_kind(),
      ffi::RuntimeOptionsKind::Virtioblk
    ));
    assert_eq!(mount.mount_type(), "ext4");
  }

  #[test]
  fn fills_what_it_reads() {
    let mut configuration = linux_container::Configuration::default();
    configuration.clear_mounts();
    configuration.push_mount(
      "virtiofs".into(),
      "/host".into(),
      "/guest".into(),
      vec!["ro".into()],
      ffi::RuntimeOptionsKind::Shared,
      Vec::new(),
    );
    configuration.set_hosts(None);
    configuration.push_hosts_entry("127.0.0.1".into(), vec!["localhost".into()], None);
    configuration.push_interface(0xc0a8_4002, 24, Some(0xc0a8_4001), Some(0x0242_ac11_0002), 1500);
    configuration.set_interface_ipv6_address(0xfd00_00cf_0000_0000, 2, Some("eth0".into()), 64);
    configuration.set_interface_ipv6_gateway(0xfd00_00cf_0000_0000, 1, None);
    configuration
      .process_mut()
      .set_arguments(vec!["/bin/true".into()]);
    let socket =
      container::UnixSocketConfiguration::new(Path::new("/host.sock"), Path::new("/guest.sock"), Default::default())
        .expect("a socket configuration");
    configuration.clear_sockets();
    configuration.push_socket(socket.handle.duplicate());

    assert_eq!(configuration.sockets_len(), 1);
    assert_eq!(
      configuration.sockets_at(0).id(),
      socket.id(),
      "a socket keeps its id both ways"
    );
    assert_eq!(configuration.sockets, [socket]);
    assert_eq!(configuration.mounts_len(), 1, "Swift's mounts replace the defaults");
    assert!(matches!(
      configuration.mounts_at(0).runtime_options_kind(),
      ffi::RuntimeOptionsKind::Shared
    ));
    assert!(matches!(configuration.interface_type_at(0), ffi::InterfaceType::Nat));
    let interface = configuration.nat_interface_at(0);
    assert_eq!(interface.ipv4_address_value(), 0xc0a8_4002);
    assert_eq!(interface.ipv4_prefix(), 24);
    assert_eq!(interface.ipv4_gateway(), Some(0xc0a8_4001));
    assert_eq!(interface.mac_address(), Some(0x0242_ac11_0002));
    assert_eq!(interface.ipv6_address().value_high(), 0xfd00_00cf_0000_0000);
    assert_eq!(interface.ipv6_address().value_low(), 2);
    assert_eq!(interface.ipv6_address().zone(), Some("eth0"));
    assert_eq!(interface.ipv6_prefix(), 64);
    assert_eq!(interface.ipv6_gateway().value_low(), 1);
    assert_eq!(configuration.hosts().entries_len(), 1);
    assert_eq!(configuration.process().arguments_at(0), "/bin/true");
  }
}
