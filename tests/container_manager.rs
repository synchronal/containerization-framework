#![cfg(feature = "integration")]

//! `ContainerManager`'s image store, snapshots and network, and
//! `VmnetNetwork`'s interface allocation.
//!
//! vmnet can reject a process that lacks its entitlement. The tests that need
//! a network then print the reason and pass.

mod support;

use cfw::task::BlockOn;
use containerization_framework as cfw;
use support::container::Container;

/// Creates a shared network, or prints the reason and returns `None` if vmnet
/// rejects it.
fn vmnet_network(test: &str) -> Option<cfw::containerization::network::VmnetNetwork> {
  cfw::containerization::network::VmnetNetwork::new(Default::default())
    .inspect_err(|error| eprintln!("skipping {test}: vmnet made no network: {error}"))
    .ok()
}

#[test]
fn allocate_interfaces() {
  let Some(mut network) = vmnet_network("allocate_interfaces") else {
    return;
  };
  let subnet = network.subnet();
  let gateway = network.ipv4_gateway();

  assert_eq!(subnet.gateway().expect("Swift finds the subnet's gateway"), gateway);

  let interface = network
    .create_interface("first")
    .expect("an interface should be created")
    .expect("a vmnet network always makes an interface");

  assert!(
    subnet
      .contains(interface.ipv4_address().address())
      .expect("Swift checks the subnet")
  );
  assert_eq!(interface.ipv4_address().prefix(), subnet.prefix());
  assert_eq!(interface.ipv4_gateway(), Some(gateway));
  assert_eq!(interface.ipv6_gateway(), network.ipv6_gateway());
  assert_eq!(network.ipv6_gateway().is_some(), network.prefix_v6().is_some());
  assert_eq!(
    interface.ipv6_address().is_some(),
    network.prefix_v6().is_some(),
    "an interface has an IPv6 address when its network has a prefix"
  );
  assert_eq!(interface.mac_address(), None, "the guest picks its own");
  assert_eq!(interface.mtu(), 1500);
  assert_eq!(interface.clone(), interface);
  assert!(
    network.create_interface("first").is_err(),
    "an id holds one allocation at a time"
  );

  let without_gateway = network
    .create_interface_without_gateway("second")
    .expect("an interface should be created")
    .expect("a vmnet network always makes an interface");

  assert_eq!(without_gateway.ipv4_gateway(), None);
  assert_ne!(without_gateway.ipv4_address(), interface.ipv4_address());

  let with_mtu = network
    .create_interface_with_mtu("third", 1400)
    .expect("an interface should be created")
    .expect("a vmnet network always makes an interface");

  assert_eq!(with_mtu.mtu(), 1400);

  network
    .release_interface("first")
    .expect("the interface should release");
  assert!(
    network.create_interface("first").is_ok(),
    "a released id can be allocated again"
  );
}

#[test]
fn route_through_gateway() {
  let Some(network) = vmnet_network("route_through_gateway") else {
    return;
  };
  let gateway = network.ipv4_gateway();
  let gateway_address = gateway.description().expect("Swift describes the gateway");
  let booted = Container::boot_on("cfw-test-manager-vmnet", network);
  let interfaces = booted.container().interfaces();

  let [cfw::containerization::network::Interface::Vmnet(interface)] = interfaces.as_slice() else {
    panic!("the manager should give the container one vmnet interface, not {interfaces:?}");
  };
  assert_eq!(interface.ipv4_gateway(), Some(gateway));
  assert_eq!(
    booted.container().config().dns.map(|dns| dns.nameservers),
    Some(vec![gateway_address.clone()]),
    "the manager resolves through the gateway"
  );

  let routes = booted.sh("routes", "ip route");

  assert!(
    routes.contains(&format!("default via {gateway_address}")),
    "the guest should route through the gateway: {routes}"
  );
}

#[test]
fn create_from_reference() {
  let store = support::store::image_store();
  let _ = support::store::image(&store);
  let mut manager = support::store::manager(&store);
  let name = "cfw-test-manager-reference";

  assert_eq!(manager.image_store().path(), store.path());

  // An earlier run may have exited before deleting its container.
  let _ = manager.delete(name);

  let (events, handler) = support::recorded();
  let options = cfw::containerization::container::container_manager::CreateOptions {
    rootfs_size_in_bytes: support::TEST_ROOTFS_SIZE_IN_BYTES,
    networking: false,
    progress: Some(handler),
    ..Default::default()
  };

  let container = manager
    .create_with_reference(name, support::store::IMAGE, options, |_| Ok(()))
    .block_on()
    .expect("the manager should create from a reference it has");

  assert_eq!(container.id(), name);
  assert!(
    !events.lock().expect("the recording").is_empty(),
    "unpacking the rootfs reports progress"
  );
  manager
    .release_network(name)
    .expect("a manager with no network has nothing to release");
  manager.delete(name).expect("the container should delete");
}

#[test]
fn create_from_snapshot() {
  let store = support::store::image_store();
  let image = support::store::image(&store);
  // Cloning requires the snapshots to be on the same volume as the store.
  let path = support::store::root().join("snapshots-test-manager");
  let _ = std::fs::remove_dir_all(&path);
  let snapshots = cfw::containerization::image::SnapshotManager::new(&path, support::TEST_ROOTFS_SIZE_IN_BYTES)
    .expect("a snapshot manager should be made");
  let mut manager = support::store::manager_with(
    &store,
    cfw::containerization::container::container_manager::ContainerManagerOptions {
      snapshots: Some(snapshots.clone()),
      ..Default::default()
    },
  );
  let name = "cfw-test-manager-snapshots";

  assert_eq!(
    manager
      .snapshots()
      .expect("the manager keeps its snapshots")
      .path(),
    path
  );
  assert!(
    support::store::manager(&store).snapshots().is_none(),
    "a manager has no snapshots by default"
  );

  // An earlier run may have exited before deleting its container.
  let _ = manager.delete(name);

  let container = manager
    .create(
      name,
      &image,
      cfw::containerization::container::container_manager::CreateOptions {
        networking: false,
        ..Default::default()
      },
      |_| Ok(()),
    )
    .block_on()
    .expect("the manager should create from a snapshot");

  assert_eq!(container.id(), name);
  assert!(
    snapshots
      .get(&image, None)
      .block_on()
      .expect("Swift looks for the snapshot")
      .is_some(),
    "creating the container unpacked the image into the snapshots"
  );
  manager.delete(name).expect("the container should delete");
  std::fs::remove_dir_all(&path).expect("the snapshots should be removable");
}

#[test]
fn nbd_rootfs_writable_layer() {
  let image = support::store::image(&support::store::image_store());
  let path = support::store::root().join("snapshots-test-manager-served");
  let _ = std::fs::remove_dir_all(&path);
  let snapshot = cfw::containerization::image::SnapshotManager::new(&path, support::TEST_ROOTFS_SIZE_IN_BYTES)
    .expect("a snapshot manager should be made")
    .unpack(&image, Default::default())
    .block_on()
    .expect("the image should unpack into a snapshot");
  // A Unix socket's path must fit in 104 bytes.
  let socket = std::path::PathBuf::from(format!("/tmp/cfw-nbd-manager-{}.sock", std::process::id()));
  let server =
    cfw::containerization_test_support::NBDServer::new(&snapshot, &socket).expect("the snapshot should be served");
  let rootfs = cfw::containerization::container::Mount::block("ext4", server.url(), "/", Default::default());

  let booted = Container::boot_with_writable_layer("cfw-test-manager-served", rootfs, 64 * 1024 * 1024);
  let writable_layer = booted
    .container()
    .writable_layer()
    .expect("the manager should add a writable layer");

  assert_eq!(booted.container().rootfs().source, server.url());
  assert_eq!(
    std::path::PathBuf::from(&writable_layer.source),
    booted.directory().join("writable.ext4")
  );
  assert_eq!(
    booted.sh("write", "echo written > /written && cat /written"),
    "written\n"
  );

  drop(booted);
  server.stop();
  assert!(
    !cfw::containerization_ext4::ext4::EXT4Reader::new(&snapshot)
      .expect("the snapshot should be readable")
      .exists("/written".as_ref(), false)
      .expect("Swift looks for the file"),
    "the guest writes to the writable layer, not the snapshot"
  );
  std::fs::remove_dir_all(&path).expect("the snapshots should be removable");
}

#[test]
fn writable_layer_failure_cleanup() {
  let store = support::store::image_store();
  let image = support::store::image(&store);
  let mut manager = support::store::manager(&store);
  let name = "cfw-test-manager-writable-layer-failed";
  let writable_layer = support::store::root()
    .join("containers")
    .join(name)
    .join("writable.ext4");
  let seen = writable_layer.clone();
  let (made, configuration_saw) = std::sync::mpsc::channel();

  // An earlier run may have exited before deleting its container.
  let _ = manager.delete(name);

  let error = manager
    .create_with_rootfs_and_writable_layer_size(
      name,
      &image,
      cfw::containerization::container::Mount::block("ext4", "/nowhere/rootfs.ext4", "/", Default::default()),
      16 * 1024 * 1024,
      Default::default(),
      move |_| {
        made.send(seen.is_file()).expect("the test is listening");
        Err(cfw::Error::failed("configure the container", "it gave up"))
      },
    )
    .block_on()
    .expect_err("a configuration that fails");

  assert_eq!(error.action(), "configure the container");
  assert!(
    configuration_saw.recv().expect("the configuration ran"),
    "the writable layer is made before the configuration runs"
  );
  assert!(
    !writable_layer
      .parent()
      .expect("the container's directory")
      .exists(),
    "a failed create removes the container's directory"
  );
}

/// Returns whether the directory of the configured boot log exists.
fn boot_log_directory_exists(config: &cfw::containerization::container::linux_container::Configuration) -> bool {
  match &config.boot_log {
    Some(cfw::containerization::vm::BootLog::File { path, .. }) => {
      path.parent().expect("the boot log's directory").is_dir()
    }
    other => panic!("the manager should seed a boot log file, not {other:?}"),
  }
}

#[test]
fn rootfs_creates_directory() {
  let store = support::store::image_store();
  let image = support::store::image(&store);
  let mut manager = support::store::manager(&store);
  let name = "cfw-test-manager-rootfs";
  let (made, configuration_saw) = std::sync::mpsc::channel();

  // An earlier run may have exited before deleting its container.
  let _ = manager.delete(name);

  let container = manager
    .create_with_rootfs(
      name,
      &image,
      cfw::containerization::container::Mount::block("ext4", "/nowhere/rootfs.ext4", "/", Default::default()),
      Default::default(),
      move |config| {
        made
          .send(boot_log_directory_exists(config))
          .expect("the test is listening");
        Ok(())
      },
    )
    .block_on()
    .expect("the manager should create on a rootfs");

  assert_eq!(container.id(), name);
  assert!(
    configuration_saw.recv().expect("the configuration ran"),
    "the boot log's directory is made before the configuration runs"
  );
  manager.delete(name).expect("the container should delete");
}

#[test]
fn rootfs_failure_cleanup() {
  let store = support::store::image_store();
  let image = support::store::image(&store);
  let mut manager = support::store::manager(&store);
  let name = "cfw-test-manager-rootfs-failed";
  let directory = support::store::root().join("containers").join(name);

  // An earlier run may have exited before deleting its container.
  let _ = manager.delete(name);

  let error = manager
    .create_with_rootfs(
      name,
      &image,
      cfw::containerization::container::Mount::block("ext4", "/nowhere/rootfs.ext4", "/", Default::default()),
      Default::default(),
      |_| Err(cfw::Error::failed("configure the container", "it gave up")),
    )
    .block_on()
    .expect_err("a configuration that fails");

  assert_eq!(error.action(), "configure the container");
  assert!(!directory.exists(), "a failed create removes the directory it made");
}

#[test]
fn open_at_root() {
  let kernel = support::store::kernel();
  let _lock = support::store::initfs_lock();

  let manager = cfw::containerization::container::ContainerManager::at_root_with_initfs_reference(
    &kernel,
    support::store::INITFS_REFERENCE,
    Some(&support::store::root()),
    Default::default(),
  )
  .block_on()
  .expect("a manager should open the suite's store");

  assert_eq!(manager.image_store().path(), support::store::image_store().path());
}

#[test]
fn create_with_vmm() {
  let vmm = support::store::vmm();
  let store = support::store::image_store();
  let manager = cfw::containerization::container::ContainerManager::with_vmm(&vmm, &store, Default::default())
    .expect("a manager should be made on the VM manager");

  assert_eq!(manager.image_store().path(), store.path());

  let manager = cfw::containerization::container::ContainerManager::with_vmm_at_root(
    &vmm,
    Some(&support::store::root()),
    Default::default(),
  )
  .expect("a manager should open the suite's store");

  assert_eq!(manager.image_store().path(), store.path());
}

#[test]
fn vmm_with_default_store() {
  let vmm = support::store::vmm();
  let manager = cfw::containerization::container::ContainerManager::with_vmm_at_root(&vmm, None, Default::default())
    .expect("a manager should be made on the VM manager");

  assert_eq!(
    manager.image_store().path(),
    cfw::containerization::image::ImageStore::default_store()
      .expect("the default store should open")
      .path()
  );
}
