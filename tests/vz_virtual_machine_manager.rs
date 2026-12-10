#![cfg(feature = "integration")]

//! VMs made by a VM manager of the test's own, without a container manager,
//! and the containers made on them.

mod support;

use cfw::task::BlockOn;
use containerization_framework as cfw;
use std::io::Read;
use std::io::Write;
use std::path::Path;

/// Runs `/bin/true` in `container`, returning its exit code.
fn run_true(container: &cfw::containerization::container::LinuxContainer, id: &str) -> i32 {
  let process = container
    .exec(
      id,
      cfw::containerization::process::LinuxProcessConfiguration::new(&["/bin/true"]),
    )
    .block_on()
    .expect("/bin/true should exec");

  support::container::finish(&process, "/bin/true")
}

#[test]
fn boots_a_virtual_machine_of_its_own() {
  let shared = tempfile::tempdir().expect("a temporary directory");
  let vmm = support::store::vmm();
  let config = cfw::containerization::vm::VMConfiguration {
    mounts_by_id: [(
      "shared".to_string(),
      vec![cfw::containerization::container::Mount::share(
        shared.path().display().to_string(),
        "/mnt/shared",
        Default::default(),
      )],
    )]
    .into(),
    ..support::vm_configuration()
  };

  let instance = vmm.create(&config).expect("a VM should be created");

  assert_eq!(
    instance.state(),
    cfw::containerization::vm::VirtualMachineInstanceState::Stopped
  );
  assert_eq!(
    instance.virtiofs_layout(),
    cfw::containerization::vm::VirtiofsLayout::Unified
  );

  let mounts = instance.mounts();
  let [share] = mounts["shared"].as_slice() else {
    panic!("the VM should attach the one share, not {mounts:?}");
  };
  assert_eq!(share.r#type, "virtiofs");
  assert_eq!(share.destination, "/mnt/shared");

  instance.start().block_on().expect("the VM should start");
  assert_eq!(
    instance.state(),
    cfw::containerization::vm::VirtualMachineInstanceState::Running
  );

  let listener = instance.listen(0x2000).expect("the VM should listen");
  assert_eq!(listener.port(), 0x2000);

  std::thread::scope(|scope| {
    let waiting = scope.spawn(|| listener.blocking_iter().next());

    // The pause gives the other thread time to start waiting, so finishing
    // most likely ends a wait already in progress. Nothing guarantees that the
    // thread is waiting yet, though. If it starts late it finds the listener
    // already finished, and it gets `None` all the same, so what this proves
    // is that a wait does not outlast `finish`.
    std::thread::sleep(std::time::Duration::from_millis(100));
    listener.finish().expect("the listener should finish");

    assert!(
      waiting.join().expect("the waiting thread").is_none(),
      "finishing ends a wait for a connection"
    );
  });
  listener.finish().expect("finishing again does nothing");
  assert!(
    futures::executor::block_on(futures::StreamExt::next(&mut &listener)).is_none(),
    "a finished listener has no connections"
  );

  let block = cfw::containerization::container::Mount::block("ext4", "/nonexistent.ext4", "/data", Default::default());
  assert!(
    instance.hotplug(block, "hotplugged").block_on().is_err(),
    "a VM without a hotplug provider can't hotplug"
  );
  instance
    .release_hotplug("hotplugged")
    .block_on()
    .expect("without a hotplug provider, releasing does nothing");

  instance.stop().block_on().expect("the VM should stop");
  assert_eq!(
    instance.state(),
    cfw::containerization::vm::VirtualMachineInstanceState::Stopped
  );
}

#[test]
fn talks_to_the_guest_agent() {
  let vmm = support::store::vmm();
  let instance = vmm
    .create(&support::vm_configuration())
    .expect("a VM should be created");
  instance.start().block_on().expect("the VM should start");

  let agent = instance
    .dial_agent()
    .block_on()
    .expect("the guest agent should answer");
  agent
    .standard_setup()
    .block_on()
    .expect("the guest should set up");

  agent
    .setenv("CFW_AGENT", "here")
    .block_on()
    .expect("the agent should set a variable");
  assert_eq!(
    agent
      .getenv("CFW_AGENT")
      .block_on()
      .expect("the agent should read it"),
    "here"
  );

  agent
    .mkdir("/tmp/cfw-agent/nested", true, 0o755)
    .block_on()
    .expect("the agent should make a directory");
  let stat = agent
    .stat("/", "/tmp/cfw-agent/nested")
    .block_on()
    .expect("the agent should stat the directory");
  assert_eq!(stat.mode & 0o170000, 0o040000, "{stat:?} should be a directory");
  assert_ne!(stat.ino, 0);

  let missing = agent
    .stat("/", "/tmp/cfw-agent/missing")
    .block_on()
    .expect_err("a missing path has no metadata");
  assert!(
    missing.is_code(cfw::containerization_error::Code::NotFound),
    "{missing}"
  );

  agent
    .up("lo", None)
    .block_on()
    .expect("the agent should bring the loopback up");
  agent.sync().block_on().expect("the agent should sync");
  agent
    .kill(1, 0)
    .block_on()
    .expect("the agent should signal its own process");

  agent
    .close()
    .block_on()
    .expect("the agent's connection should close");
  instance.stop().block_on().expect("the VM should stop");
}

/// The directory in the guest that [`copy`] copies into and out of.
const COPY_ROOT: &str = "/tmp/cfw-copy";

/// What a copy returned, all the metadata the guest sent, and what `transfer`
/// returned if the guest connected.
type Copied<T> = (
  Result<(), cfw::error::Error>,
  Vec<cfw::containerization::vm::vminitd::CopyMetadata>,
  Option<T>,
);

/// Copies `path` under [`COPY_ROOT`], running `transfer` on the connection the
/// guest makes.
fn copy<T: Send>(
  instance: &cfw::containerization::vm::VZVirtualMachineInstance,
  agent: &cfw::containerization::vm::Vminitd,
  direction: cfw::containerization::vm::copy_request::Direction,
  path: &str,
  options: cfw::containerization::vm::vminitd::CopyOptions,
  transfer: impl FnOnce(std::fs::File) -> T + Send,
) -> Copied<T> {
  let listener = instance.listen(0x4000).expect("the VM should listen");
  let (sender, received) = std::sync::mpsc::channel();
  let options = cfw::containerization::vm::vminitd::CopyOptions {
    on_metadata: Some(Box::new(move |metadata| {
      sender.send(metadata).expect("the test should be receiving")
    })),
    ..options
  };

  std::thread::scope(|scope| {
    let transferring = scope.spawn(|| {
      let connection = listener.blocking_iter().next();
      connection.map(|connection| transfer(connection.into()))
    });

    let copied = agent
      .copy(direction, COPY_ROOT, path, listener.port(), options)
      .block_on();

    // If the copy fails before the guest connects, finishing the listener
    // stops the thread from waiting for a connection. If the guest did
    // connect, its connection is already queued and is still transferred.
    listener.finish().expect("the listener should finish");
    let transferred = transferring.join().expect("the transferring thread");

    (copied, received.try_iter().collect(), transferred)
  })
}

/// Copies `data` in to `path`.
fn copy_in(
  instance: &cfw::containerization::vm::VZVirtualMachineInstance,
  agent: &cfw::containerization::vm::Vminitd,
  path: &str,
  options: cfw::containerization::vm::vminitd::CopyOptions,
  data: &[u8],
) {
  let direction = cfw::containerization::vm::copy_request::Direction::CopyIn;
  let (copied, metadata, written) = copy(instance, agent, direction, path, options, |mut connection| {
    connection.write_all(data)
  });

  copied.expect("the agent should copy in");
  written
    .expect("the guest should connect")
    .expect("the data should write");
  assert!(metadata.is_empty(), "copying in has no metadata, not {metadata:?}");
}

/// Copies `path` out, returning its metadata and its data.
fn copy_out(
  instance: &cfw::containerization::vm::VZVirtualMachineInstance,
  agent: &cfw::containerization::vm::Vminitd,
  path: &str,
) -> (cfw::containerization::vm::vminitd::CopyMetadata, Vec<u8>) {
  let direction = cfw::containerization::vm::copy_request::Direction::CopyOut;
  let (copied, metadata, data) = copy(
    instance,
    agent,
    direction,
    path,
    Default::default(),
    |mut connection| {
      let mut data = Vec::new();
      connection.read_to_end(&mut data).map(|_| data)
    },
  );

  copied.expect("the agent should copy out");
  let data = data
    .expect("the guest should connect")
    .expect("the data should read");
  let [metadata] = metadata.as_slice() else {
    panic!("the guest should send its metadata once, not {metadata:?}");
  };

  (*metadata, data)
}

#[test]
fn copies_through_the_guest_agent() {
  let vmm = support::store::vmm();
  let instance = vmm
    .create(&support::vm_configuration())
    .expect("a VM should be created");
  instance.start().block_on().expect("the VM should start");

  let agent = instance
    .dial_agent()
    .block_on()
    .expect("the guest agent should answer");
  agent
    .standard_setup()
    .block_on()
    .expect("the guest should set up");

  agent
    .mkdir(COPY_ROOT, true, 0o755)
    .block_on()
    .expect("the agent should make the root");

  // This is more than a vsock connection buffers, so the copy can finish only
  // if the data is transferred while it runs.
  let contents: Vec<u8> = (0..4 * 1024 * 1024u32)
    .map(|index| (index % 251) as u8)
    .collect();
  copy_in(
    &instance,
    &agent,
    "/made/file",
    cfw::containerization::vm::vminitd::CopyOptions {
      mode: 0o600,
      create_parents: true,
      ..Default::default()
    },
    &contents,
  );
  let stat = agent
    .stat(COPY_ROOT, "/made/file")
    .block_on()
    .expect("the agent should stat the copied file");
  assert_eq!(stat.mode & 0o777, 0o600, "{stat:?}");

  let (metadata, data) = copy_out(&instance, &agent, "/made/file");
  assert_eq!(
    metadata,
    cfw::containerization::vm::vminitd::CopyMetadata {
      is_archive: false,
      total_size: contents.len() as u64,
    }
  );
  assert!(data == contents, "the file should come back as it went in");

  let (metadata, archive) = copy_out(&instance, &agent, "/made");
  assert_eq!(
    metadata,
    cfw::containerization::vm::vminitd::CopyMetadata {
      is_archive: true,
      total_size: 0,
    }
  );

  copy_in(
    &instance,
    &agent,
    "/extracted",
    cfw::containerization::vm::vminitd::CopyOptions {
      is_archive: true,
      ..Default::default()
    },
    &archive,
  );
  let (_, data) = copy_out(&instance, &agent, "/extracted/file");
  assert!(data == contents, "the archive should extract the file it was made from");

  let (copied, metadata, _) = copy(
    &instance,
    &agent,
    cfw::containerization::vm::copy_request::Direction::CopyOut,
    "/missing",
    Default::default(),
    drop,
  );
  let missing = copied.expect_err("a missing path can't be copied out");
  assert!(matches!(missing, cfw::error::Error::Swift { .. }), "{missing}");
  assert!(metadata.is_empty(), "{metadata:?}");

  let (copied, _, _) = copy(
    &instance,
    &agent,
    cfw::containerization::vm::copy_request::Direction::CopyIn,
    "/missing/file",
    Default::default(),
    drop,
  );
  let orphan = copied.expect_err("a file can't be copied into a missing directory");
  assert!(matches!(orphan, cfw::error::Error::Swift { .. }), "{orphan}");

  agent
    .close()
    .block_on()
    .expect("the agent's connection should close");
  instance.stop().block_on().expect("the VM should stop");
}

#[test]
fn stops_a_socket_relay_by_the_configuration_that_started_it() {
  let host = tempfile::tempdir().expect("a temporary directory");
  let vmm = support::store::vmm();
  let instance = vmm
    .create(&support::vm_configuration())
    .expect("a VM should be created");
  instance.start().block_on().expect("the VM should start");

  let agent = instance
    .dial_agent()
    .block_on()
    .expect("the guest agent should answer");
  agent
    .standard_setup()
    .block_on()
    .expect("the guest should set up");

  let socket = cfw::containerization::container::UnixSocketConfiguration::new(
    &host.path().join("relayed.sock"),
    Path::new("/tmp/cfw-relay/relayed.sock"),
    Default::default(),
  )
  .expect("a socket configuration");
  assert_eq!(
    socket.direction(),
    cfw::containerization::container::unix_socket_configuration::Direction::Into
  );
  assert_eq!(socket.clone().id(), socket.id(), "a copy keeps the id");
  assert_eq!(socket.clone(), socket);

  agent
    .relay_socket(0x3000, &socket)
    .block_on()
    .expect("the agent should relay the socket");
  let stat = agent
    .stat("/", "/tmp/cfw-relay/relayed.sock")
    .block_on()
    .expect("the guest should have the relayed socket");
  assert_eq!(stat.mode & 0o170000, 0o140000, "{stat:?} should be a socket");

  agent
    .stop_socket_relay(&socket)
    .block_on()
    .expect("the agent should stop the relay it started");
  assert!(
    agent.stop_socket_relay(&socket).block_on().is_err(),
    "a stopped relay can't be stopped again"
  );

  agent
    .close()
    .block_on()
    .expect("the agent's connection should close");
  instance.stop().block_on().expect("the VM should stop");
}

#[test]
fn pauses_and_resumes_a_container_on_its_own_manager() {
  let name = "cfw-test-vmm-container";
  let directory = tempfile::tempdir().expect("a temporary directory");
  let rootfs = support::store::unpack(&directory.path().join("rootfs.ext4"));
  let vmm = support::store::vmm();

  let container = cfw::containerization::container::LinuxContainer::new_with(
    name,
    rootfs,
    &vmm,
    cfw::containerization::container::linux_container::LinuxContainerOptions {
      vm: support::vm(),
      ..Default::default()
    },
    support::container::keep_alive,
  )
  .expect("a container should be made on the VM manager");

  container
    .create()
    .block_on()
    .expect("the container should create");
  container
    .start()
    .block_on()
    .expect("the container should start");
  assert_eq!(run_true(&container, "before"), 0);

  container
    .with_virtual_machine_instance(|instance| {
      assert_eq!(
        instance.state(),
        cfw::containerization::vm::VirtualMachineInstanceState::Running
      );
      assert!(
        instance.mounts().contains_key(name),
        "the container's mounts are attached under its ID"
      );

      instance.pause().block_on()?;
      assert_eq!(
        instance.state(),
        cfw::containerization::vm::VirtualMachineInstanceState::Unknown,
        "Swift has no paused state"
      );
      instance.resume().block_on()
    })
    .block_on()
    .expect("the container's VM should pause and resume");

  assert_eq!(run_true(&container, "after"), 0, "an exec after resuming works");
  container
    .stop()
    .block_on()
    .expect("the container should stop");
}

#[test]
fn makes_a_container_from_a_configuration() {
  let vmm = support::store::vmm();
  let rootfs = cfw::containerization::container::Mount::block("ext4", "/rootfs.ext4", "/", Default::default());
  let configuration = cfw::containerization::container::linux_container::Configuration {
    hostname: Some("configured".to_string()),
    ..Default::default()
  };

  let container = cfw::containerization::container::LinuxContainer::new(
    "cfw-test-vmm-configured",
    rootfs.clone(),
    &vmm,
    cfw::containerization::container::linux_container::LinuxContainerOptions {
      vm: support::vm(),
      ..Default::default()
    },
    configuration,
  )
  .expect("a container should be made from a configuration");

  assert_eq!(container.config().hostname.as_deref(), Some("configured"));
  assert_eq!(container.vm(), support::vm());
  assert!(
    container
      .with_virtual_machine_instance(|_| Ok(()))
      .block_on()
      .is_err(),
    "a container has no VM before it's created"
  );

  let not_a_block = cfw::containerization::container::Mount::any("tmpfs", "tmpfs", "/", Default::default());
  assert!(
    cfw::containerization::container::LinuxContainer::new(
      "cfw-test-vmm-not-a-block",
      rootfs,
      &vmm,
      cfw::containerization::container::linux_container::LinuxContainerOptions {
        writable_layer: Some(not_a_block),
        vm: support::vm(),
      },
      Default::default(),
    )
    .is_err(),
    "a writable layer must be a block"
  );
}
