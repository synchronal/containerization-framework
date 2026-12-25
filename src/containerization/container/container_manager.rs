//! `ContainerManager`, the options for its initializers
//! ([`ContainerManagerOptions`] and [`WithVmmOptions`]), and the options for
//! its `create` methods ([`CreateOptions`], [`CreateWithRootfsOptions`] and
//! [`CreateWithRootfsAndWritableLayerSizeOptions`]).

use super::LinuxContainer;
use super::Mount;
use super::linux_container;
use crate::containerization::GIB;
use crate::containerization::image;
use crate::containerization::network;
use crate::containerization::vm;
use crate::containerization_extras;
use crate::error::Error;
use crate::platform;
use crate::platform::ffi;
use std::fmt;
use std::path::Path;

/// The defaulted arguments of the `ContainerManager` initializers that take a
/// kernel. [`Default`] uses Swift's defaults: no network, no Rosetta, no nested
/// virtualization, and no snapshots.
#[derive(Debug, Default)]
pub struct ContainerManagerOptions {
  /// Swift's `Network?`. On macOS, the conforming type is `VmnetNetwork`.
  pub network: Option<network::VmnetNetwork>,
  pub rosetta: bool,
  pub nested_virtualization: bool,
  /// The snapshots that [`ContainerManager::create`] and
  /// [`ContainerManager::create_with_reference`] clone root filesystems from.
  pub snapshots: Option<image::SnapshotManager>,
}

/// The defaulted arguments of [`ContainerManager::with_vmm`] and
/// [`ContainerManager::with_vmm_at_root`]. [`Default`] uses Swift's defaults:
/// no network and no snapshots.
#[derive(Debug, Default)]
pub struct WithVmmOptions {
  /// Swift's `Network?`, as in [`ContainerManagerOptions::network`].
  pub network: Option<network::VmnetNetwork>,
  /// As in [`ContainerManagerOptions::snapshots`].
  pub snapshots: Option<image::SnapshotManager>,
}

/// The defaulted arguments of `ContainerManager.create(_:image:...)` and
/// `create(_:reference:...)`. [`Default`] uses Swift's defaults: an 8 GiB
/// writable root filesystem, no writable layer, networking enabled,
/// `VMResources.default`, and no progress handler.
pub struct CreateOptions {
  /// Ignored when the manager has snapshots, because a clone keeps the
  /// snapshot's capacity.
  pub rootfs_size_in_bytes: u64,
  pub writable_layer_size_in_bytes: Option<u64>,
  pub read_only: bool,
  pub networking: bool,
  pub vm: vm::VMResources,
  pub progress: Option<containerization_extras::ProgressHandler>,
}

impl Default for CreateOptions {
  fn default() -> Self {
    Self {
      rootfs_size_in_bytes: 8 * GIB,
      writable_layer_size_in_bytes: None,
      read_only: false,
      networking: true,
      vm: vm::VMResources::default(),
      progress: None,
    }
  }
}

/// Omits the progress handler, which isn't `Debug`.
impl fmt::Debug for CreateOptions {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("CreateOptions")
      .field("rootfs_size_in_bytes", &self.rootfs_size_in_bytes)
      .field("writable_layer_size_in_bytes", &self.writable_layer_size_in_bytes)
      .field("read_only", &self.read_only)
      .field("networking", &self.networking)
      .field("vm", &self.vm)
      .finish_non_exhaustive()
  }
}

/// The defaulted arguments of `ContainerManager.create(_:image:rootfs:...)`.
/// [`Default`] uses Swift's defaults: no writable layer, networking enabled,
/// and `VMResources.default`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CreateWithRootfsOptions {
  pub writable_layer: Option<Mount>,
  pub networking: bool,
  pub vm: vm::VMResources,
}

impl Default for CreateWithRootfsOptions {
  fn default() -> Self {
    Self {
      writable_layer: None,
      networking: true,
      vm: vm::VMResources::default(),
    }
  }
}

/// The defaulted arguments of
/// `ContainerManager.create(_:image:rootfs:writableLayerSizeInBytes:...)`.
/// [`Default`] uses Swift's defaults: networking enabled, and
/// `VMResources.default`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CreateWithRootfsAndWritableLayerSizeOptions {
  pub networking: bool,
  pub vm: vm::VMResources,
}

impl Default for CreateWithRootfsAndWritableLayerSizeOptions {
  fn default() -> Self {
    Self {
      networking: true,
      vm: vm::VMResources::default(),
    }
  }
}

/// `ContainerManager`.
///
/// It isn't [`Clone`], although the Swift type is a struct. Copies share the
/// network's address allocators but record allocations separately, so neither
/// copy could release an address that the other allocated.
pub struct ContainerManager {
  handle: ffi::CzContainerManager,
}

opaque_debug!(ContainerManager);

// `ContainerManager` is `Sendable` in Swift. `create`, `release_network` and
// `delete` take `&mut self` because the Swift methods are `mutating`.
unsafe impl Send for ContainerManager {}
unsafe impl Sync for ContainerManager {}

impl ContainerManager {
  /// `ContainerManager(kernel:initfs:imageStore:network:rosetta:nestedVirtualization:snapshots:logger:)`.
  pub fn new(
    kernel: &vm::Kernel,
    initfs: &Mount,
    image_store: &image::ImageStore,
    options: ContainerManagerOptions,
  ) -> Result<Self, Error> {
    Self::made(
      image_store.handle.container_manager(
        kernel.clone(),
        initfs.clone(),
        network_crossing(options.network),
        options.rosetta,
        options.nested_virtualization,
        snapshots_crossing(options.snapshots),
      ),
      "make a container manager",
    )
  }

  /// `ContainerManager(kernel:initfsReference:imageStore:network:rosetta:nestedVirtualization:snapshots:logger:)`.
  pub async fn with_initfs_reference(
    kernel: &vm::Kernel,
    initfs_reference: &str,
    image_store: &image::ImageStore,
    options: ContainerManagerOptions,
  ) -> Result<Self, Error> {
    platform::awaiting(
      |completion| {
        image_store.handle.container_manager_with_initfs_reference(
          kernel.clone(),
          initfs_reference,
          network_crossing(options.network),
          options.rosetta,
          options.nested_virtualization,
          snapshots_crossing(options.snapshots),
          completion,
        )
      },
      format!("make a container manager booting {initfs_reference}"),
    )
    .map(Self::from_result)
    .await
  }

  /// `ContainerManager(kernel:initfs:root:network:rosetta:nestedVirtualization:snapshots:logger:)`.
  /// A `None` root uses [`image::ImageStore::default_store`].
  pub fn at_root(
    kernel: &vm::Kernel,
    initfs: &Mount,
    root: Option<&Path>,
    options: ContainerManagerOptions,
  ) -> Result<Self, Error> {
    Self::made(
      ffi::cz_container_manager_at_root(
        kernel.clone(),
        initfs.clone(),
        root.map(platform::path).transpose()?.map(str::to_string),
        network_crossing(options.network),
        options.rosetta,
        options.nested_virtualization,
        snapshots_crossing(options.snapshots),
      ),
      "make a container manager",
    )
  }

  /// `ContainerManager(kernel:initfsReference:root:network:rosetta:nestedVirtualization:snapshots:logger:)`.
  /// A `None` root uses [`image::ImageStore::default_store`].
  pub async fn at_root_with_initfs_reference(
    kernel: &vm::Kernel,
    initfs_reference: &str,
    root: Option<&Path>,
    options: ContainerManagerOptions,
  ) -> Result<Self, Error> {
    let root = root.map(platform::path).transpose()?.map(str::to_string);

    platform::awaiting(
      |completion| {
        ffi::cz_container_manager_at_root_with_initfs_reference(
          kernel.clone(),
          initfs_reference,
          root,
          network_crossing(options.network),
          options.rosetta,
          options.nested_virtualization,
          snapshots_crossing(options.snapshots),
          completion,
        )
      },
      format!("make a container manager booting {initfs_reference}"),
    )
    .map(Self::from_result)
    .await
  }

  /// `ContainerManager(vmm:imageStore:network:snapshots:logger:)`.
  pub fn with_vmm(
    vmm: &vm::VZVirtualMachineManager,
    image_store: &image::ImageStore,
    options: WithVmmOptions,
  ) -> Result<Self, Error> {
    Self::made(
      image_store.handle.container_manager_with_vmm(
        vmm.handle.duplicate(),
        network_crossing(options.network),
        snapshots_crossing(options.snapshots),
      ),
      "make a container manager",
    )
  }

  /// `ContainerManager(vmm:root:network:snapshots:logger:)`. A `None` root
  /// uses [`image::ImageStore::default_store`].
  pub fn with_vmm_at_root(
    vmm: &vm::VZVirtualMachineManager,
    root: Option<&Path>,
    options: WithVmmOptions,
  ) -> Result<Self, Error> {
    Self::made(
      ffi::cz_container_manager_at_root_with_vmm(
        vmm.handle.duplicate(),
        root.map(platform::path).transpose()?.map(str::to_string),
        network_crossing(options.network),
        snapshots_crossing(options.snapshots),
      ),
      "make a container manager",
    )
  }

  fn made(result: ffi::CzResult, action: impl Into<String>) -> Result<Self, Error> {
    platform::get(result, action).map(Self::from_result)
  }

  fn from_result(result: ffi::CzResult) -> Self {
    Self {
      handle: result.container_manager(),
    }
  }

  /// `ContainerManager.imageStore`.
  pub fn image_store(&self) -> image::ImageStore {
    image::ImageStore {
      handle: self.handle.image_store(),
    }
  }

  /// `ContainerManager.snapshots`.
  pub fn snapshots(&self) -> Option<image::SnapshotManager> {
    let result = self.handle.snapshots();

    result.is_some().then(|| image::SnapshotManager {
      handle: result.snapshot_manager(),
    })
  }

  /// `ContainerManager.create(_:reference:rootfsSizeInBytes:writableLayerSizeInBytes:readOnly:networking:vm:progress:configuration:)`.
  /// Pulls the image if the manager's store doesn't contain it.
  ///
  /// The snapshots, `configuration` and the future's borrow of the manager
  /// work as documented on [`Self::create`].
  pub async fn create_with_reference(
    &mut self,
    id: &str,
    reference: &str,
    mut options: CreateOptions,
    configuration: impl FnOnce(&mut linux_container::Configuration) -> Result<(), Error> + Send + 'static,
  ) -> Result<LinuxContainer, Error> {
    platform::progressing(options.progress.take(), |progress| {
      platform::configured(
        configuration,
        |configure, completion| {
          self.handle.create_from_reference(
            id,
            reference,
            options,
            progress,
            linux_container::Configuration::default(),
            configure,
            completion,
          )
        },
        format!("create {id} from {reference}"),
      )
    })
    .map(|result| LinuxContainer {
      handle: result.linux_container(),
    })
    .borrowing()
    .await
  }

  /// `ContainerManager.create(_:image:rootfsSizeInBytes:writableLayerSizeInBytes:readOnly:networking:vm:progress:configuration:)`.
  ///
  /// If the manager has snapshots, the root filesystem is a clone of the
  /// image's snapshot, which Swift first creates if it doesn't exist. The
  /// snapshots' directory must then be on the same APFS volume as the image
  /// store.
  ///
  /// `configuration` modifies the configuration that the manager prepared. If
  /// it returns an error, this method returns that error.
  ///
  /// `configuration` runs on a thread of Swift's cooperative pool, so it must
  /// not block on a future. Swift needs a pool thread to finish the future's
  /// call, and deadlocks if every pool thread is blocked. Synchronous calls,
  /// such as parsing an address, are safe.
  ///
  /// The future borrows the manager until it finishes, because Swift's
  /// `create` is `mutating`. Dropping the future after its first poll and
  /// before it finishes cancels Swift's call and blocks until it returns.
  ///
  /// ```compile_fail,E0499
  /// # use containerization_framework as cfw;
  /// # fn create(
  /// #   manager: &mut cfw::containerization::container::ContainerManager,
  /// #   image: &cfw::containerization::image::Image,
  /// # ) {
  /// let future = manager.create("one", image, Default::default(), |_| Ok(()));
  /// let _ = manager.delete("two");
  /// drop(future);
  /// # }
  /// ```
  pub async fn create(
    &mut self,
    id: &str,
    image: &image::Image,
    mut options: CreateOptions,
    configuration: impl FnOnce(&mut linux_container::Configuration) -> Result<(), Error> + Send + 'static,
  ) -> Result<LinuxContainer, Error> {
    platform::progressing(options.progress.take(), |progress| {
      platform::configured(
        configuration,
        |configure, completion| {
          self.handle.create(
            id,
            image.handle.duplicate(),
            options,
            progress,
            linux_container::Configuration::default(),
            configure,
            completion,
          )
        },
        format!("create {id}"),
      )
    })
    .map(|result| LinuxContainer {
      handle: result.linux_container(),
    })
    .borrowing()
    .await
  }

  /// `ContainerManager.create(_:image:rootfs:writableLayer:networking:vm:configuration:)`.
  ///
  /// `configuration` modifies the manager's default configuration, which
  /// writes the boot log to the container's directory. Swift creates that
  /// directory if it is missing, and deletes it if the create fails.
  ///
  /// `configuration` must not block on a future, and the returned future
  /// borrows the manager, as documented on [`Self::create`].
  pub async fn create_with_rootfs(
    &mut self,
    id: &str,
    image: &image::Image,
    rootfs: Mount,
    options: CreateWithRootfsOptions,
    configuration: impl FnOnce(&mut linux_container::Configuration) -> Result<(), Error> + Send + 'static,
  ) -> Result<LinuxContainer, Error> {
    platform::configured(
      configuration,
      |configure, completion| {
        self.handle.create_with_rootfs(
          id,
          image.handle.duplicate(),
          rootfs,
          options,
          linux_container::Configuration::default(),
          configure,
          completion,
        )
      },
      format!("create {id}"),
    )
    .map(|result| LinuxContainer {
      handle: result.linux_container(),
    })
    .borrowing()
    .await
  }

  /// `ContainerManager.create(_:image:rootfs:writableLayerSizeInBytes:networking:vm:configuration:)`.
  ///
  /// Swift creates the container's directory, containing an empty ext4
  /// writable layer of `writable_layer_size_in_bytes`, and removes it if the
  /// create fails. `rootfs` is the read-only lower layer of an overlayfs, so
  /// it can be outside that directory, for example an image's snapshot served
  /// over a network block device.
  ///
  /// `configuration` modifies the configuration that the manager prepared,
  /// which writes the boot log to the container's directory. It must not block
  /// on a future, and the returned future borrows the manager, as documented
  /// on [`Self::create`].
  pub async fn create_with_rootfs_and_writable_layer_size(
    &mut self,
    id: &str,
    image: &image::Image,
    rootfs: Mount,
    writable_layer_size_in_bytes: u64,
    options: CreateWithRootfsAndWritableLayerSizeOptions,
    configuration: impl FnOnce(&mut linux_container::Configuration) -> Result<(), Error> + Send + 'static,
  ) -> Result<LinuxContainer, Error> {
    platform::configured(
      configuration,
      |configure, completion| {
        self.handle.create_with_rootfs_and_writable_layer_size(
          id,
          image.handle.duplicate(),
          rootfs,
          writable_layer_size_in_bytes,
          options.networking,
          options.vm.cpus,
          options.vm.memory_in_bytes,
          linux_container::Configuration::default(),
          configure,
          completion,
        )
      },
      format!("create {id}"),
    )
    .map(|result| LinuxContainer {
      handle: result.linux_container(),
    })
    .borrowing()
    .await
  }

  /// `ContainerManager.releaseNetwork(_:)`.
  pub fn release_network(&mut self, id: &str) -> Result<(), Error> {
    platform::get(self.handle.release_network(id), format!("release {id}'s network")).map(drop)
  }

  /// `ContainerManager.delete(_:)`.
  pub fn delete(&mut self, id: &str) -> Result<(), Error> {
    platform::get(self.handle.delete(id), format!("delete {id}")).map(drop)
  }
}

/// Converts a `Network?` to its bridge type.
fn network_crossing(network: Option<network::VmnetNetwork>) -> ffi::CzNetwork {
  match network {
    Some(network) => network.handle.as_network(),
    None => ffi::cz_no_network(),
  }
}

/// Converts a `SnapshotManager?` to its bridge type.
fn snapshots_crossing(snapshots: Option<image::SnapshotManager>) -> ffi::CzSnapshots {
  match snapshots {
    Some(snapshots) => snapshots.handle.as_snapshots(),
    None => ffi::cz_no_snapshots(),
  }
}
