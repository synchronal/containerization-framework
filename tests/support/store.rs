//! The suite's image store, the kernel and init image its VMs boot, and the
//! image its containers run.
//!
//! Pulling is slow, so the store is populated once and kept between runs.
//! `bin/dev/prepare-integration` downloads the kernel into it before the tests
//! run.

use super::lock::Lock;
use cfw::task::BlockOn;
use containerization_framework as cfw;
use std::path::PathBuf;

/// Separate from any store that a developer's tools use, because the tests
/// create containers in it.
const STORE_IN_HOME: &str = ".cache/containerization-framework-tests";

/// The reference is registry-qualified because short references aren't
/// expanded. The image is Alpine because it is small, every container unpacks
/// it, and the tests need only busybox.
pub const IMAGE: &str = "docker.io/library/alpine:3";

/// The init image for the Containerization release in `swift/Package.swift`.
/// The two share a protocol, and a version mismatch fails only at runtime.
pub const INITFS_REFERENCE: &str = cfw::versions::INIT_IMAGE;

const IMAGE_LOCK: &str = ".image.lock";
const INITFS_LOCK: &str = ".initfs.lock";

pub fn root() -> PathBuf {
  PathBuf::from(std::env::var("HOME").expect("a test runs with a home")).join(STORE_IN_HOME)
}

/// The suite's store, created if missing.
pub fn image_store() -> cfw::containerization::image::ImageStore {
  std::fs::create_dir_all(root()).expect("the store directory should be creatable");

  cfw::containerization::image::ImageStore::new(&root()).expect("the image store should open")
}

/// The content store that contains [`image_store`]'s blobs. `ImageStore(path:)`
/// creates it in the image store's `content` directory.
pub fn content_store() -> cfw::containerization_oci::content::LocalContentStore {
  cfw::containerization_oci::content::LocalContentStore::new(&root().join("content"))
    .expect("the suite's content store should open")
}

/// [`IMAGE`], pulled on the first run. The lock prevents tests from pulling it
/// concurrently.
pub fn image(store: &cfw::containerization::image::ImageStore) -> cfw::containerization::image::Image {
  if let Ok(image) = store.get(IMAGE, false).block_on() {
    return image;
  }

  let _lock = Lock::take(root().join(IMAGE_LOCK));

  store
    .get(IMAGE, true)
    .block_on()
    .unwrap_or_else(|error| panic!("{IMAGE} should pull: {error}"))
}

/// Unpacks [`IMAGE`] into an ext4 file at `at`, without a container manager.
pub fn unpack(at: &std::path::Path) -> cfw::containerization::container::Mount {
  let store = image_store();
  let platform = cfw::containerization_oci::image::Platform::current().expect("the current platform");

  cfw::containerization::image::EXT4Unpacker::new(super::TEST_ROOTFS_SIZE_IN_BYTES, None)
    .unpack(&image(&store), &platform, at, None)
    .block_on()
    .unwrap_or_else(|error| panic!("{IMAGE} should unpack to {}: {error}", at.display()))
}

/// The kernel that `bin/dev/prepare-integration` downloads. Nextest runs that
/// script before the suites that boot a VM.
pub fn kernel() -> cfw::containerization::vm::Kernel {
  let path = PathBuf::from(
    std::env::var("CFW_TEST_KERNEL")
      .expect("CFW_TEST_KERNEL names the kernel; run the suite with bin/dev/test-integration"),
  );
  assert!(path.is_file(), "the kernel at {} should be a file", path.display());

  cfw::containerization::vm::Kernel::new(path, cfw::containerization::vm::SystemPlatform::LINUX_ARM)
}

/// [`INITFS_REFERENCE`]'s init block, unpacked into the store on the first run.
///
/// Swift unpacks a reference into `initfs.ext4` and reuses that file for any
/// reference, so after an update the suite would boot the old guest agent. This
/// function names the file after the reference's tag instead, so each release
/// unpacks a new block. The lock prevents tests from unpacking it concurrently.
pub fn initfs() -> cfw::containerization::container::Mount {
  let tag = INITFS_REFERENCE
    .rsplit_once(':')
    .map_or(INITFS_REFERENCE, |(_, tag)| tag);
  let path = root().join(format!("initfs-{tag}.ext4"));
  let _lock = initfs_lock();

  if !path.is_file() {
    // Unpack to a temporary name and then rename, so an interrupted run leaves
    // no partial block at `path`.
    let partial = path.with_extension("ext4.partial");
    let _ = std::fs::remove_file(&partial);
    image_store()
      .get_init_image(INITFS_REFERENCE, Default::default())
      .block_on()
      .unwrap_or_else(|error| panic!("{INITFS_REFERENCE} should pull: {error}"))
      .init_block(&partial, cfw::containerization::vm::SystemPlatform::LINUX_ARM)
      .block_on()
      .unwrap_or_else(|error| panic!("{INITFS_REFERENCE} should unpack to {}: {error}", partial.display()));
    std::fs::rename(&partial, &path).expect("the unpacked init block should be renamed into place");
  }

  cfw::containerization::container::Mount::block(
    "ext4",
    path.display().to_string(),
    "/",
    cfw::containerization::container::mount::MountOptions {
      options: &["ro"],
      ..Default::default()
    },
  )
}

/// A container manager that boots [`kernel`] and [`initfs`].
pub fn manager(store: &cfw::containerization::image::ImageStore) -> cfw::containerization::container::ContainerManager {
  manager_with(store, Default::default())
}

/// Like [`manager`], created with `options`.
pub fn manager_with(
  store: &cfw::containerization::image::ImageStore,
  options: cfw::containerization::container::container_manager::ContainerManagerOptions,
) -> cfw::containerization::container::ContainerManager {
  cfw::containerization::container::ContainerManager::new(&kernel(), &initfs(), store, options)
    .unwrap_or_else(|error| panic!("a manager booting {INITFS_REFERENCE} should be made: {error}"))
}

/// A VM manager that boots [`kernel`] and [`initfs`].
pub fn vmm() -> cfw::containerization::vm::VZVirtualMachineManager {
  cfw::containerization::vm::VZVirtualMachineManager::new(&kernel(), &initfs(), Default::default())
    .unwrap_or_else(|error| panic!("a VM manager should be made: {error}"))
}

/// The lock that [`initfs`] takes, for a test that unpacks the init image
/// without [`initfs`].
pub fn initfs_lock() -> Lock {
  Lock::take(root().join(INITFS_LOCK))
}
