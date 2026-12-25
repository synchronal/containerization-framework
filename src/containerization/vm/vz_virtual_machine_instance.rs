use super::AttachedFilesystem;
use super::VirtiofsLayout;
use super::VirtualMachineInstanceState;
use super::Vminitd;
use super::VsockListener;
use crate::containerization::container;
use crate::error::Error;
use crate::platform;
use crate::platform::ffi;
use std::collections::BTreeMap;
use std::fmt;
use std::os::fd::OwnedFd;

/// `VZVirtualMachineInstance`, returned by
/// [`super::VZVirtualMachineManager::create`], and passed by reference to the
/// closures of
/// [`crate::containerization::container::LinuxContainer::with_virtual_machine_instance`]
/// and
/// [`crate::containerization::container::LinuxPod::with_virtual_machine_instance`].
///
/// `vzVirtualMachine`, `vmQueue`, `withMountRegistry`, `withInstanceLock`,
/// `hotplugProvider` and the initializer that takes a configuration closure
/// aren't bound.
pub struct VZVirtualMachineInstance {
  pub(crate) handle: ffi::CzVirtualMachineInstance,
}

impl fmt::Debug for VZVirtualMachineInstance {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("VZVirtualMachineInstance")
      .field("state", &self.state())
      .finish_non_exhaustive()
  }
}

// Swift's `VZVirtualMachineInstance` is `Sendable`.
unsafe impl Send for VZVirtualMachineInstance {}
unsafe impl Sync for VZVirtualMachineInstance {}

impl VZVirtualMachineInstance {
  /// `VZVirtualMachineInstance.state`.
  pub fn state(&self) -> VirtualMachineInstanceState {
    self.handle.state().into()
  }

  /// `VZVirtualMachineInstance.mounts`, keyed by workload ID.
  pub fn mounts(&self) -> BTreeMap<String, Vec<AttachedFilesystem>> {
    self.handle.mounts().attached_filesystems_by_id()
  }

  /// `VZVirtualMachineInstance.virtiofsLayout`.
  pub fn virtiofs_layout(&self) -> VirtiofsLayout {
    self.handle.virtiofs_layout().into()
  }

  /// `VZVirtualMachineInstance.start()`.
  pub async fn start(&self) -> Result<(), Error> {
    platform::awaiting(|completion| self.handle.start(completion), "start the virtual machine")
      .map(drop)
      .await
  }

  /// `VZVirtualMachineInstance.stop()`.
  pub async fn stop(&self) -> Result<(), Error> {
    platform::awaiting(|completion| self.handle.stop(completion), "stop the virtual machine")
      .map(drop)
      .await
  }

  /// `VZVirtualMachineInstance.pause()`.
  pub async fn pause(&self) -> Result<(), Error> {
    platform::awaiting(|completion| self.handle.pause(completion), "pause the virtual machine")
      .map(drop)
      .await
  }

  /// `VZVirtualMachineInstance.resume()`.
  pub async fn resume(&self) -> Result<(), Error> {
    platform::awaiting(
      |completion| self.handle.resume(completion),
      "resume the virtual machine",
    )
    .map(drop)
    .await
  }

  /// `VZVirtualMachineInstance.dialAgent()`, which returns a client connected
  /// to the guest agent on [`Vminitd::PORT`].
  pub async fn dial_agent(&self) -> Result<Vminitd, Error> {
    platform::awaiting(|completion| self.handle.dial_agent(completion), "dial the guest agent")
      .map(|result| Vminitd {
        handle: result.vminitd(),
      })
      .await
  }

  /// `VZVirtualMachineInstance.dial(_:)`, which returns the connection's
  /// descriptor.
  pub async fn dial(&self, port: u32) -> Result<OwnedFd, Error> {
    platform::awaiting_fd(
      |completion| self.handle.dial(port, completion),
      format!("dial vsock port {port}"),
    )
    .await
  }

  /// `VZVirtualMachineInstance.listen(_:)`.
  pub fn listen(&self, port: u32) -> Result<VsockListener, Error> {
    platform::get(self.handle.listen(port), format!("listen on vsock port {port}"))
      .map(|result| VsockListener::holding(result.vsock_listener()))
  }

  /// `VZVirtualMachineInstance.hotplug(_:id:)`. It fails if the instance has
  /// no hotplug provider. Swift's hotplug provider types aren't bound.
  pub async fn hotplug(&self, block: container::Mount, id: &str) -> Result<AttachedFilesystem, Error> {
    platform::awaiting(
      |completion| self.handle.hotplug(block, id, completion),
      format!("hotplug a block for {id}"),
    )
    .map(|result| result.attached_filesystem())
    .await
  }

  /// `VZVirtualMachineInstance.registerMounts(id:rootfs:additionalMounts:)`. It
  /// does nothing without a hotplug provider.
  pub fn register_mounts(
    &self,
    id: &str,
    rootfs: AttachedFilesystem,
    additional_mounts: Vec<container::Mount>,
  ) -> Result<(), Error> {
    platform::get(
      self.handle.register_mounts(id, rootfs, additional_mounts),
      format!("register {id}'s mounts"),
    )
    .map(drop)
  }

  /// `VZVirtualMachineInstance.releaseHotplug(id:)`. It does nothing without a
  /// hotplug provider.
  pub async fn release_hotplug(&self, id: &str) -> Result<(), Error> {
    platform::awaiting(
      |completion| self.handle.release_hotplug(id, completion),
      format!("release {id}'s hotplug"),
    )
    .map(drop)
    .await
  }

  /// `VZVirtualMachineInstance.hotplugVirtioFS(_:id:)`. It does nothing without
  /// a hotplug provider.
  pub async fn hotplug_virtio_fs(&self, mounts: Vec<container::Mount>, id: &str) -> Result<(), Error> {
    platform::awaiting(
      |completion| self.handle.hotplug_virtio_fs(mounts, id, completion),
      format!("hotplug {id}'s shares"),
    )
    .map(drop)
    .await
  }

  /// `VZVirtualMachineInstance.releaseVirtioFS(id:)`. It does nothing without a
  /// hotplug provider.
  pub async fn release_virtio_fs(&self, id: &str) -> Result<(), Error> {
    platform::awaiting(
      |completion| self.handle.release_virtio_fs(id, completion),
      format!("release {id}'s shares"),
    )
    .map(drop)
    .await
  }

  /// `VZVirtualMachineInstance.Configuration.installRosetta()`.
  pub async fn install_rosetta() -> Result<(), Error> {
    platform::awaiting(ffi::cz_install_rosetta, "install Rosetta")
      .map(drop)
      .await
  }
}
