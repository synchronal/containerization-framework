//! A container created from the suite's image, and helpers that run processes
//! in it.

use super::network;
use super::store;
use cfw::task::BlockOn;
use containerization_framework as cfw;
use std::io::Read;
use std::os::fd::AsRawFd;

/// Keeps a container running. The image's `Cmd` would exit immediately.
pub const KEEPALIVE: [&str; 3] = ["/bin/sh", "-c", "while :; do sleep 86400; done"];

/// A started container, and the manager that created it.
///
/// Dropping it stops the container and deletes its directory from the store.
/// The VM exits with this process in any case, but the directory would remain.
pub struct Container {
  manager: cfw::containerization::container::ContainerManager,
  container: cfw::containerization::container::LinuxContainer,
}

impl Container {
  /// Creates and starts a container from [`store::IMAGE`] that runs
  /// [`KEEPALIVE`]. `name` must be unique across the suite, because it also
  /// names the container's directory in the shared store.
  pub fn boot(name: &str) -> Self {
    Self::boot_with(name, |_| {})
  }

  /// Like [`Self::boot`], but applies `configure` after the suite's own
  /// configuration.
  pub fn boot_with(
    name: &str,
    configure: impl FnOnce(&mut cfw::containerization::container::linux_container::Configuration) + Send + 'static,
  ) -> Self {
    Self::try_boot_with(name, configure).unwrap_or_else(|error| panic!("{name} should boot: {error}"))
  }

  /// Like [`Self::boot_with`], but returns an error instead of panicking if the
  /// container fails to create or start.
  pub fn try_boot_with(
    name: &str,
    configure: impl FnOnce(&mut cfw::containerization::container::linux_container::Configuration) + Send + 'static,
  ) -> Result<Self, cfw::Error> {
    let (image, mut manager) = prepare(name, store::manager);
    let container = manager
      .create(
        name,
        &image,
        create_options(false),
        suite_configuration(name, configure),
      )
      .block_on()?;

    Self::start(manager, container)
  }

  /// Creates and starts a container from [`store::IMAGE`] on `network`, which
  /// provides its interface and DNS instead of the suite's NAT configuration.
  pub fn boot_on(name: &str, network: cfw::containerization::network::VmnetNetwork) -> Self {
    let (image, mut manager) = prepare(name, |image_store| {
      store::manager_with(
        image_store,
        cfw::containerization::container::container_manager::ContainerManagerOptions {
          network: Some(network),
          ..Default::default()
        },
      )
    });

    let created = manager
      .create(name, &image, create_options(true), keep_alive)
      .block_on();

    created
      .and_then(|container| Self::start(manager, container))
      .unwrap_or_else(|error| panic!("{name} should boot: {error}"))
  }

  /// Creates and starts a container from [`store::IMAGE`] on `rootfs`, a block
  /// that the test unpacked, instead of one that the manager unpacks.
  ///
  /// The boot log is written beside the rootfs, not to the container's
  /// directory.
  pub fn boot_from_rootfs(name: &str, rootfs: cfw::containerization::container::Mount) -> Self {
    let boot_log = std::path::Path::new(&rootfs.source).with_extension("log");
    let (image, mut manager) = prepare(name, store::manager);
    let options = cfw::containerization::container::container_manager::CreateWithRootfsOptions {
      networking: false,
      vm: super::vm(),
      ..Default::default()
    };

    let created = manager
      .create_with_rootfs(
        name,
        &image,
        rootfs,
        options,
        suite_configuration(name, move |configuration| {
          configuration.boot_log = Some(cfw::containerization::vm::BootLog::file(boot_log));
        }),
      )
      .block_on();

    created
      .and_then(|container| Self::start(manager, container))
      .unwrap_or_else(|error| panic!("{name} should boot: {error}"))
  }

  /// Creates and starts a container from [`store::IMAGE`] on `rootfs`, which
  /// remains read-only beneath an empty writable layer. The manager creates the
  /// layer, of `writable_layer_size_in_bytes`, in the container's directory.
  pub fn boot_with_writable_layer(
    name: &str,
    rootfs: cfw::containerization::container::Mount,
    writable_layer_size_in_bytes: u64,
  ) -> Self {
    let (image, mut manager) = prepare(name, store::manager);
    let options = cfw::containerization::container::container_manager::CreateWithRootfsAndWritableLayerSizeOptions {
      networking: false,
      vm: super::vm(),
    };

    let created = manager
      .create_with_rootfs_and_writable_layer_size(
        name,
        &image,
        rootfs,
        writable_layer_size_in_bytes,
        options,
        suite_configuration(name, |_| {}),
      )
      .block_on();

    created
      .and_then(|container| Self::start(manager, container))
      .unwrap_or_else(|error| panic!("{name} should boot: {error}"))
  }

  fn start(
    manager: cfw::containerization::container::ContainerManager,
    container: cfw::containerization::container::LinuxContainer,
  ) -> Result<Self, cfw::Error> {
    let booted = Self { manager, container };

    booted.container.create().block_on()?;
    booted.container.start().block_on()?;

    Ok(booted)
  }

  pub fn container(&self) -> &cfw::containerization::container::LinuxContainer {
    &self.container
  }

  /// The container's directory, where the manager stores its rootfs and boot
  /// log by default.
  pub fn directory(&self) -> std::path::PathBuf {
    store::root().join("containers").join(self.container.id())
  }

  /// Runs a process to completion and returns its exit code.
  pub fn run(&self, id: &str, configuration: cfw::containerization::process::LinuxProcessConfiguration) -> i32 {
    let arguments = configuration.arguments.clone();
    let name = self.container.id();
    let process = self
      .container
      .exec(id, configuration)
      .block_on()
      .unwrap_or_else(|error| panic!("{arguments:?} should exec in {name}: {error}"));

    finish(&process, &format!("{arguments:?} in {name}"))
  }

  /// Runs a command without attached descriptors and returns its exit code.
  pub fn exec(&self, id: &str, arguments: &[&str]) -> i32 {
    self.run(
      id,
      cfw::containerization::process::LinuxProcessConfiguration::new(arguments),
    )
  }

  /// Runs a command, which must exit with 0, and returns what it wrote to
  /// stdout.
  ///
  /// Swift streams stdout to a duplicate of a pipe's write end. The pipe is
  /// read only after the process exits, so the output must fit in the pipe's
  /// buffer.
  pub fn capture(&self, id: &str, arguments: &[&str]) -> String {
    self.capture_with(
      id,
      cfw::containerization::process::LinuxProcessConfiguration::new(arguments),
    )
  }

  /// Like [`Self::capture`], but runs the process that `configuration`
  /// describes.
  pub fn capture_with(
    &self,
    id: &str,
    configuration: cfw::containerization::process::LinuxProcessConfiguration,
  ) -> String {
    let arguments = configuration.arguments.clone();
    let name = self.container.id();

    let (code, output) = captured(&format!("{arguments:?} in {name}"), |stdout| {
      self
        .container
        .exec(
          id,
          cfw::containerization::process::LinuxProcessConfiguration {
            stdout: Some(stdout),
            ..configuration
          },
        )
        .block_on()
    });

    assert_eq!(code, 0, "{arguments:?} failed in {name}");
    output
  }

  /// Runs a `/bin/sh` script with [`Self::capture`].
  pub fn sh(&self, id: &str, script: &str) -> String {
    self.capture(id, &["/bin/sh", "-c", script])
  }
}

/// Returns the suite's image, and the manager that `manager` creates on its
/// store. An earlier run may have exited before deleting its container, so any
/// container named `name` is deleted first.
fn prepare(
  name: &str,
  manager: impl FnOnce(&cfw::containerization::image::ImageStore) -> cfw::containerization::container::ContainerManager,
) -> (
  cfw::containerization::image::Image,
  cfw::containerization::container::ContainerManager,
) {
  let image_store = store::image_store();
  let image = store::image(&image_store);
  let mut manager = manager(&image_store);

  let _ = manager.delete(name);

  (image, manager)
}

/// Options for a container with the suite's resource limits. `networking`
/// attaches it to the manager's network.
fn create_options(networking: bool) -> cfw::containerization::container::container_manager::CreateOptions {
  cfw::containerization::container::container_manager::CreateOptions {
    rootfs_size_in_bytes: super::TEST_ROOTFS_SIZE_IN_BYTES,
    networking,
    vm: super::vm(),
    ..Default::default()
  }
}

/// Applies the suite's changes to the manager's default configuration, then
/// `configure`.
fn suite_configuration(
  name: &str,
  configure: impl FnOnce(&mut cfw::containerization::container::linux_container::Configuration) + Send + 'static,
) -> impl FnOnce(&mut cfw::containerization::container::linux_container::Configuration) -> Result<(), cfw::Error>
+ Send
+ 'static {
  let interface = network::interface(name);

  move |configuration| {
    keep_alive(configuration)?;
    configuration.interfaces = vec![cfw::containerization::network::Interface::Nat(interface)];
    configuration.dns = Some(network::gateway_dns());

    configure(configuration);
    Ok(())
  }
}

/// Runs the process that `exec` creates with a new pipe as its stdout, and
/// returns its exit code and output. As with [`Container::capture`], the output
/// must fit in the pipe's buffer.
pub fn captured(
  what: &str,
  exec: impl FnOnce(std::os::fd::RawFd) -> Result<cfw::containerization::process::LinuxProcess, cfw::Error>,
) -> (i32, String) {
  let (mut read, write) = std::io::pipe().expect("a pipe should be creatable");
  let process = exec(write.as_raw_fd()).unwrap_or_else(|error| panic!("{what} should exec: {error}"));
  let code = finish(&process, what);

  drop(write);
  (code, read_to_end(&mut read))
}

/// Starts `process`, waits for it to exit, deletes it, and returns its exit
/// code. `what` names the process in panic messages.
pub fn finish(process: &cfw::containerization::process::LinuxProcess, what: &str) -> i32 {
  process
    .start()
    .block_on()
    .unwrap_or_else(|error| panic!("{what} should start: {error}"));

  let status = process
    .wait(None)
    .block_on()
    .unwrap_or_else(|error| panic!("{what} should finish: {error}"));

  let _ = process.delete().block_on();

  status.exit_code
}

/// Configures the container to run [`KEEPALIVE`] with the suite's resource
/// limits.
pub fn keep_alive(
  configuration: &mut cfw::containerization::container::linux_container::Configuration,
) -> Result<(), cfw::Error> {
  configuration.process.arguments = KEEPALIVE.map(String::from).to_vec();
  configuration.cpus = super::TEST_CPUS;
  configuration.memory_in_bytes = super::TEST_MEMORY_IN_BYTES;
  Ok(())
}

/// Like [`keep_alive`], for a container in a pod.
pub fn keep_alive_in_pod(
  configuration: &mut cfw::containerization::container::linux_pod::ContainerConfiguration,
) -> Result<(), cfw::Error> {
  configuration.process.arguments = KEEPALIVE.map(String::from).to_vec();
  configuration.cpus = super::TEST_CPUS;
  configuration.memory_in_bytes = super::TEST_MEMORY_IN_BYTES;
  Ok(())
}

/// Reads the pipe to end of file, which it reaches once the test has dropped
/// its write end and the process that used the pipe is deleted.
///
/// Panics if the pipe has neither data nor end of file for ten seconds, because
/// a duplicate of the write end is then still open.
pub fn read_to_end(read: &mut std::io::PipeReader) -> String {
  let mut ready = libc::pollfd {
    fd: read.as_raw_fd(),
    events: libc::POLLIN,
    revents: 0,
  };
  let mut written = Vec::new();
  let mut chunk = [0u8; 8192];

  loop {
    // SAFETY: `ready` is one entry, for the read end, which is ours.
    let polled = unsafe { libc::poll(&mut ready, 1, 10_000) };
    assert!(
      polled > 0,
      "the pipe should reach end of file, but a write end is still open"
    );

    match read.read(&mut chunk).expect("the pipe should be readable") {
      0 => return String::from_utf8_lossy(&written).into_owned(),
      count => written.extend_from_slice(&chunk[..count]),
    }
  }
}

impl Drop for Container {
  fn drop(&mut self) {
    let _ = self.container.stop().block_on();
    let _ = self.manager.delete(&self.container.id());
  }
}
