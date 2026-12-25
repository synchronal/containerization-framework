# Changelog

## Unreleased

## v0.19.0

- Update Containerization to 0.61.0. Use the matching init image,
  `ghcr.io/apple/containerization/vminit:0.61.0`.
  - Add `containerization_oci::runtime::Process::DEFAULT_PATH`.
  - A container with a writable layer attaches its rootfs to the VM
    read-only, so a rootfs shared between containers stays unmodified.
  - A `Direction::OutOf` Unix socket relay applies
    `UnixSocketConfiguration::permissions` to the socket it creates on the
    host.
  - A `ContainerizationError` decodes an unrecognized code as `unknown`
    instead of trapping.
- Add `versions::KERNEL_ARCHIVE_SHA256`, the SHA256 digest of the kernel
  archive, which Containerization's Makefile pins. `bin/dev/prepare-integration`
  verifies the download against it before extraction.

### Breaking changes

- `system_platform::OS` and `system_platform::Architecture` are now structs
  that preserve an unrecognized raw value, as in Containerization 0.61.0.
  `new` accepts any raw value, the known values are the constants
  `OS::LINUX`, `OS::DARWIN`, `Architecture::ARM64` and `Architecture::AMD64`,
  and `ALL_CASES` lists them. Neither type implements `Copy` or `FromStr`,
  and `from_raw_value` is removed. `SystemPlatform` no longer implements
  `Copy`.

## v0.18.0

- Update Containerization to 0.60.0. Use the matching init image,
  `ghcr.io/apple/containerization/vminit:0.60.0`.
  - Add `LinuxPod::filesystem_operation_with_volume`, which freezes, thaws, or
    trims a pod volume by name. It works on disk image and NBD volumes, and
    returns an error for tmpfs and virtiofs volumes.
  - Add `SystemPlatform::linux_host`, which returns `LINUX_ARM` on Apple
    silicon and `LINUX_AMD` on Intel.
  - `Vminitd::filesystem_operation` no longer requires a container ID.
    Without one, the path must be absolute and refers to the guest's root
    filesystem rather than a container's.
  - `ContainerManager::create_with_rootfs` creates the container's directory
    if it is missing, and deletes it again if the create fails. Previously
    the container failed to boot unless you created the directory or moved
    the boot log elsewhere.
  - The new Linux-only `ContainerManager` initializers, which start
    cloud-hypervisor, are not bound, because the bridge only builds on macOS.
- Document that `Terminal::enable_echo`, like Swift's, turns echo off.
- Return a Swift `POSIXError` with the errno, usually `EBADF`, when
  `BootLog::FileHandle`'s descriptor can't be duplicated. Previously the error
  was an `Error::Failed` that described the descriptor as malformed.

### Breaking changes

- `ContainerManager::with_vmm` now takes an image store, because
  Containerization 0.60.0 removed the initializer that always used the
  default store. To keep using the default store, call the new
  `ContainerManager::with_vmm_at_root` with a root of `None`.
- `Bundle::config_path` and `Bundle::rootfs_path` return a `PathBuf` instead of
  a `Result`, because they can't fail.
- These functions now call Swift, so they return a `Result`, which is
  `Error::Unavailable` off macOS:
  - `FileTimestamps`' `*_lo` and `*_hi` methods
  - `volume_subpath::to_mount_option`
  - `binfmt::Entry::amd64`
  - `LinuxContainer::default_mounts` and `LinuxContainer::default_oci_mounts`.
    `linux_container::Configuration` and `linux_pod::ContainerConfiguration`
    still implement `Default`, and their `mounts` are empty off macOS.
- Renamed `ImageStore::push_all` to `push_references` and `PushAllOptions` to
  `PushReferencesOptions`, `Content::data_range` to `data_offset_length`, and
  `ArchiveWriter::open_with_file_descriptor` to `open_file_descriptor`. The
  new names use the Swift argument labels that distinguish each overload.
- Renamed `RegistryClientOptions` to `WithHostOptions` and
  `RegistryClientReferenceOptions` to `RegistryClientOptions`, matching
  `ContainerManager`'s `ContainerManagerOptions` for `new` and
  `WithVmmOptions` for `with_vmm`.
- Merged `Signal::parse_from` into `Signal::parse`, which now takes an
  optional signal map. Use `Signal::parse(name, None)` to parse with Linux's
  signals, as before.
- `Mount::share`, `Mount::block` and `Mount::any` take their options and
  runtime options in a `MountOptions`. Pass `Default::default()` where you
  passed `&[], &[]`.
- `UnixSocketConfiguration::new` takes a `UnixSocketConfigurationOptions`,
  which sets the permissions and direction. Pass `Default::default()` to keep
  the old behavior.
- `unix_socket_configuration::Direction` no longer implements `Default`,
  because Swift's `Direction` has no default value. Use `Direction::Into`.

## v0.17.0

- Update Containerization to 0.59.0. Use the matching init image,
  `ghcr.io/apple/containerization/vminit:0.59.0`, which `versions::INIT_IMAGE`
  now pins.
  - Add `ContainerManager::create_with_rootfs_and_writable_layer_size`, which
    creates the container's directory with an empty writable layer of the
    given size. The root filesystem is the read-only lower layer, so it can be
    outside that directory. `CreateWithRootfsAndWritableLayerSizeOptions` sets
    `networking` and `vm`.
  - Add `ImageStore::load_as`, which loads the only image in an OCI layout
    under a reference chosen by the caller. It ignores the names in the
    layout, and reads every blob from the layout instead of the content store,
    so an untrusted layout can't replace another image or use another image's
    layers. `image_store::LoadAsOptions` sets `platform` and `progress`.
  - Add `LocalContentStore::copy`, which copies a blob out of the store. It
    holds the store's lock, so the blob can't be deleted during the copy.
  - Add the `containerization_test_support` module. Its `NBDServer` serves a
    file as a network block device over a Unix socket or TCP, for use in tests
    as a block mount or an NBD pod volume.
  - `LinuxPod::stop` does nothing if the pod was never created or is already
    stopped. Previously it failed.

### Breaking changes

- `Vminitd::close` now cancels its connection instead of shutting it down
  gracefully. Calls in flight fail as cancelled, where previously they finished
  before `close` returned. Clones of a `Vminitd` share one connection, so
  closing one clone also cancels calls made through the others. Await those
  calls before calling `close`.

## v0.16.0

- Add `Vminitd::copy`, which copies a file or directory into or out of the
  guest, depending on its `vm::copy_request::Direction`. The caller accepts a
  vsock connection from the guest, and writes or reads the data on it during
  the copy. `vm::vminitd::CopyOptions` sets the optional arguments. When copying
  out, its `on_metadata` closure receives a `vm::vminitd::CopyMetadata` with the
  data's size and whether it is an archive.

## v0.15.1

- Add `swift-bridge-build` as a build dependency on all platforms.

## v0.15.0

- Return Swift errors as typed values. `Error::Swift { action, error }`
  contains an `error::SwiftError`, which has a variant for each bound Swift
  error type. An error of any other type, such as one from Foundation or
  SwiftNIO, is returned as a `SwiftError::Other` with its description.
  - `containerization_error::ContainerizationError` has `code`, `message` and
    `cause` fields. The `cause` is a `SwiftError`.
  - Bind these Swift error types: `RegistryClient.Error` (with
    swift-nio's `HTTPResponseStatus`), `BasicAuthentication.Error`,
    `KeychainHelper.Error`, `KeychainQuery.Error`, `ArchiveError`,
    `LibArchiveError`, `EXT4.Error`, `EXT4.PathIOError`,
    `EXT4.Formatter.Error`, `EXT4.FileXattrsState.Error`, `UnpackError`,
    `AddressError`, `CIDR.Error`, `AllocatorError`, `SignalError`,
    `ReadStream.Error`, `File.Error`, `Terminal.Error`,
    `CapabilityParsingError`, `UnixType.Error`, `SocketError` and
    Foundation's `POSIXError`. The `Display` of each matches Swift's
    description.

### Breaking changes

- `Error::Failed` no longer represents a Swift error, and its `code` field is
  removed. Swift errors are returned as `Error::Swift`, and `Error::is_code`
  checks for a `ContainerizationError`. `Error::Failed` now means that a Rust
  closure failed, or that a value couldn't be converted between Rust and Swift.
- `Error::FileDescriptorOps` and `Error::VolumeSubpath` are removed. Match
  `SwiftError::FileDescriptorOps` and `SwiftError::VolumeSubpath` in
  `Error::Swift` instead.

## v0.14.0

- Bind Swift's `async` methods as `async fn`s. Swift runs each call on its own
  threads and wakes the future on completion, so the futures work with any
  async runtime. `task::block_on`, and the `block_on` method added to every
  future, wait synchronously, as these methods did before.
  - Futures are lazy: the Swift call starts on the first poll. Swift duplicates
    a process configuration's descriptors at that point.
  - Dropping a future after its first poll cancels the Swift call.
  - For `ContainerManager::create`, `create_with_reference` and
    `create_with_rootfs`, and for `ext4::Formatter::unpack` and
    `unpack_reader`, dropping the future after its first poll also blocks until
    the Swift call returns, because the call uses values the future borrows.
- `DataStream` (returned by `ReadStream::data_stream`) and `VsockListener` now
  implement `futures_core::Stream`, matching Swift's async sequences. Each
  stream has at most one Swift `next` call in flight, and dropping a pending
  `StreamExt::next` future doesn't lose an item. `blocking_iter()` returns a
  blocking `Iterator`. Dropping a `VsockListener` closes any connection that a
  pending `next` call has already received.

### Breaking changes

- Methods that bind a Swift `async` method are now `async fn`s. Await them, or
  import `task::BlockOn` and call `.block_on()` to keep the old behavior.
  `LinuxPod::list_containers`, whose Swift method is async but doesn't throw,
  is now an `async fn` that returns a `Result`.
- `let _ = container.stop();` no longer stops the container, because
  `let _ = ...` drops the future without polling it, and without a compiler
  warning. The same applies to best-effort cleanup such as
  `let _ = process.delete();` and
  `let _ = container.filesystem_operation(..);`. Add `.block_on()` or `.await`
  to every async call whose result you discard. Clippy's
  `let_underscore_future` lint flags these.
- `DataStream`, `VsockListener` and `&VsockListener` no longer implement
  `Iterator`. Use `blocking_iter()` for the old blocking behavior, or consume
  them as streams.

## v0.13.0

- Update Containerization to 0.57.0. Use the matching init image,
  `ghcr.io/apple/containerization/vminit:0.57.0`, which `versions::INIT_IMAGE`
  now pins.
  - Add `image::SnapshotManager`, which unpacks each image's root filesystem
    once, as an ext4 snapshot, and clones it for each container. On macOS a
    clone is copy-on-write, so the snapshots must be on the same APFS volume as
    the clones. Swift's `clone` method is `clone_to` in Rust, because
    `SnapshotManager` implements `Clone`. `unpack` takes a
    `snapshot_manager::UnpackOptions`, which sets `platform` and `progress`.
  - Add a `snapshots` field to `ContainerManagerOptions`. If it is set, the
    `ContainerManager` creates each container's root filesystem by cloning the
    image's snapshot. `ContainerManager::snapshots` returns the snapshot
    manager.
  - Add `LinuxPod::attach_volume`, which mounts a tmpfs or disk image volume in
    a running pod.
  - `vminitd` truncates an existing file when `writeFile` overwrites it, and no
    longer truncates a hostname that contains multi-byte characters.

### Breaking changes

- `ContainerManager::with_vmm` takes a `WithVmmOptions`, which sets `network`
  and `snapshots`, in place of its `network` argument.
- `ContainerManagerOptions` has a new public field, so a struct literal
  without `..Default::default()` must set it.

## v0.12.0

- Update Containerization to 0.55.0. Use the matching init image,
  `ghcr.io/apple/containerization/vminit:0.55.0`, which `versions::INIT_IMAGE`
  now pins.
  - Add `pod_volume::Source::Virtiofs`, which shares a host directory with a
    pod over virtio-fs. Set `read_only`, which defaults to `true` in Swift.
  - Add `RegistryClient::tags`, which lists a repository's tags.
  - Add a maximum number of entries to `RegistryClient::catalog`. Both `catalog`
    and `tags` fail if the registry returns more entries than the maximum, which
    defaults to `RegistryClient::DEFAULT_MAX_LIST_ENTRIES`.
  - A pod's DNS configuration also applies to processes that run in the VM's
    root filesystem instead of a container.

### Breaking changes

- `RegistryClient::catalog` takes a `CatalogOptions`, which sets `prefix` and
  `max_entries`, in place of its `prefix` argument.
- `pod_volume::Source` has a new `Virtiofs` variant, so an exhaustive match
  on it needs a new arm.

## v0.11.0

- Implement `Clone` for `Image`, `InitImage`, `KernelImage` and `Vminitd`,
  which are structs in Swift. Clones of a `Vminitd` share a connection, so
  closing one closes them all. `ContainerManager` still doesn't implement
  `Clone`, because a Swift copy tracks network allocations separately while
  sharing the allocators.
- Document the values of every struct's `Default`. Every defaulted Swift
  argument can now be set, and its default is documented.
- Update Containerization to 0.54.0. Use the matching init image,
  `ghcr.io/apple/containerization/vminit:0.54.0`, which `versions::INIT_IMAGE`
  now pins.
  - Add `SharedMountOptions::subpath`, which mounts a path in a shared pod
    volume instead of the whole volume. The guest resolves the path without
    leaving the volume.
  - Add `containerization_os::volume_subpath`, which encodes that path as a
    mount option. `to_mount_option` creates the option, `is_subpath_mount`
    returns whether a mount's options include one, and `extract` removes it from
    them. Errors thrown by Swift are returned as `Error::VolumeSubpath`.
  - The connection to the guest agent sends an `:authority` header, which newer
    gRPC-Go servers require.

### Breaking changes

- `mount::RuntimeOptions::Shared` is now `Shared(Option<String>)`, which
  contains the subpath in the volume.
- `Mount::shared_mount` takes a `SharedMountOptions`, which sets `options` and
  `subpath`, in place of its `options` argument.
- Functions with two or more defaulted arguments in Swift take an options
  struct, whose `Default` matches Swift's defaults.
  - `ImageStore::get_init_image` takes a `GetInitImageOptions` in place of
    its `auth` and `progress` arguments.
  - `RegistryClient::new` takes a `RegistryClientReferenceOptions` in place
    of its `insecure` and `auth` arguments.
  - `LinuxContainer::new` and `LinuxContainer::new_with` take a
    `LinuxContainerOptions` in place of their `writable_layer` and `vm`
    arguments, and it comes after the VM manager.
  - `LinuxPod::statistics` takes a `StatisticsOptions` in place of its
    `container_ids` and `categories` arguments.
  - `VmnetNetwork::new` takes a `VmnetNetworkOptions` in place of its
    `mode`, `subnet` and `prefix_v6` arguments.
  - `ProcNetSnmp::new` takes a `ProcNetSnmpOptions` in place of its
    `netstat` and `snmp6` arguments.
- `LocalContentStore::delete` and `LocalContentStore::delete_keeping` take
  their digests as `&[&str]`, like the crate's other lists of strings, rather
  than as `Vec<String>`.
- `UnixSocketConfiguration::new`, `set_source` and `set_destination` take
  `&Path`, like the crate's other paths, rather than `impl AsRef<Path>`.

## v0.10.1

- Treat a failed read of a process's stdin as end of file. Previously a failed
  read, for example from a pty whose terminal had closed (EIO) or a reset
  socket, raised an Objective-C exception in `FileHandle.availableData` and
  aborted the process that ran the VM.
- Reuse one 64 KiB buffer to read a process's stdin, instead of allocating a
  buffer for every read.

## v0.10.0

- Implement `AsRef<str>` and `FromStr` for every enum with Swift raw values,
  such as `SystemPlatform`'s `OS` and `Architecture`. They convert to and from
  the raw value: `"linux".parse()` returns `OS::Linux`, and an unknown raw
  value returns `Error::Failed`.
- Fix compilation on platforms other than macOS, which v0.9.0 broke.
- Export `containerization_archive::Options` as `options::Options` too, in the
  same module as its nested types `Compression` and `XattrFormat`.
- Update Containerization to 0.53.0. Use the matching init image,
  `ghcr.io/apple/containerization/vminit:0.53.0`, which `versions::INIT_IMAGE`
  now pins.
  - Add `udp6`, `icmp6` and `ip6` to `NetworkProtocolStatistics`, for the
    container's IPv6 UDP, ICMP and IP traffic. Each is `None` if the guest has
    no IPv6 statistics. The `udp`, `icmp` and `ip` counters are IPv4 only, while
    `tcp` covers both families, because the kernel uses the same TCP counters
    for both.
  - Add `ImageStore::get_or_nil`, which returns the image for a reference, or
    `None` if it isn't in the store.
  - Add `ImageStore::platforms`, which returns an image's platforms without
    pulling its layers. It reads the image's index from the store, or from the
    registry if the image isn't in the store. `PlatformsOptions` sets
    `insecure` and `auth`.
  - Add `Index::runnable_platforms`, which returns the platforms of an index's
    image manifests, omitting attestations and `unknown/unknown` entries.
  - The registry client verifies digests. Resolving a digest-pinned reference
    fails if the registry returns a different digest, and fetching a manifest
    or blob fails if its content doesn't match the requested digest. This
    applies to pulls and to `RegistryClient`'s `resolve`, `fetch_data` and
    `fetch_blob`.
- Add `containerization_os::linux::ProcNetSnmp`. `ProcNetSnmp::new` parses the
  contents of `/proc/net/snmp`, `/proc/net/netstat` and `/proc/net/snmp6` into
  per-protocol traffic counters for a network namespace, and
  `ProcNetSnmp::read` reads those files. They exist only on Linux, so `read`
  fails on macOS.
- Add `Mount::ch_disk_config`, which describes a block mount as a
  cloud-hypervisor virtio-blk disk. It returns a `DiskConfig` from the new
  `cloud_hypervisor::device` module. If the mount's runtime options include
  `directio`, cloud-hypervisor opens the disk with `O_DIRECT`.

### Breaking changes

- `ContainerStatistics::protocols` is renamed to `network_protocols`, as in
  Swift.
- `NetworkStatistics`'s `received_errors` and `transmitted_errors` are now
  `Option<u64>`.
- `NetworkProtocolCounters`'s byte, drop and error counters are now
  `Option<u64>`. A counter that a protocol doesn't have, such as ICMP's drop
  counters, is `None` instead of zero. `NetworkProtocolCounters::default()`
  sets them to `None`.
- `NetworkProtocolStatistics` has new public fields, so code that builds one
  with a struct literal must set them.
- `SystemPlatform`'s `OS::as_str` and `Architecture::as_str` are renamed to
  `raw_value`, like that of every other enum with Swift raw values.
- `FilesystemOperation` has moved from `containerization::container` to
  `containerization::vm`, because `Vminitd` also uses it.
- `SeccompProfile` has moved from `container::linux_container` to
  `container::linux_container::configuration`, because it is nested in
  `LinuxContainer.Configuration` in Swift.
- The `error` module is private. Use `containerization_framework::Error`.
- Several types that were exported at two paths now have only one.
  `ArchiveWriterTransaction` is only at `containerization_archive`, not also
  at `containerization_archive::archive_writer`. `RetryOptions` is only at
  `containerization_oci::client`, not also at
  `containerization_oci::client::registry_client`. `FileInfo` is only at
  `containerization_os`, not also at `containerization_os::file`.

## v0.9.0

- Add the `versions` module, which identifies the kernel and init image to use
  with this crate. `INIT_IMAGE` is the init image that Apple publishes for the
  Containerization release this crate builds against. `KERNEL_ARCHIVE_URL` is
  the Kata Containers archive that Containerization's Makefile downloads its
  kernel from, and `KERNEL_IN_ARCHIVE` is the kernel's path in the archive.

## v0.8.0

- Update Containerization to 0.51.0. Use the matching init image,
  `ghcr.io/apple/containerization/vminit:0.51.0`.
  - Add a `protocols` field to `ContainerStatistics`. If the network category is
    requested, it contains the TCP, UDP, ICMP and IP traffic of the container's
    network namespace as `NetworkProtocolStatistics`.
  - Add `received_dropped` and `transmitted_dropped` to `NetworkStatistics`,
    which count the packets dropped by each interface.
  - Add a `unified` field to the configurations of a `LinuxContainer` and of a
    container in a `LinuxPod`. It lists the cgroup v2 files to write in the
    container's cgroup, like OCI's `linux.resources.unified`. Its values
    override the CPU and memory limits.
  - `ImageStore::load` accepts an archive whose index lists platforms that the
    archive doesn't contain, and loads the platforms it does contain. It fails
    only if none of them are present.
  - `ArchiveReader::extract_contents` now extracts members with absolute
    names beneath the target directory, as `bsdtar` does, instead of
    rejecting them. It reports a rejected member by its name in the archive.
- Add `containerization_os::file_descriptor_ops`. Its functions create, open,
  inspect, enumerate and remove entries relative to a directory descriptor.
  They don't follow symlinks, unless `SymlinkPolicy` allows symlinks beneath
  the starting directory. They borrow the descriptors passed to them, and
  return each descriptor they open as an `OwnedFd`.
- Return a thrown `FileDescriptorOps.Error` as the new
  `Error::FileDescriptorOps` variant, which contains a
  `file_descriptor_ops::Error`. This includes errors from
  `ArchiveReader::extract_contents`, which were previously `Error::Failed`.

### Breaking changes

- `ContainerStatistics`, `NetworkStatistics`, and the `LinuxContainer` and
  `LinuxPod` container configurations have new public fields, so code that
  builds one with a struct literal must set them.
- `Error` has a new `FileDescriptorOps` variant. `Error` is
  `#[non_exhaustive]`, so a `match` on it already needs a wildcard arm, but
  code that expected every failure to be `Error::Failed` must handle the new
  variant.

## v0.7.0

- A panic in a closure that Swift calls, such as a configuration closure,
  the `ingest` body or a progress handler, now resumes on the calling thread
  instead of aborting. Swift treats a panic in a configuration closure as a
  thrown error.
- A progress handler or `ingest` body that calls back into the crate no
  longer hangs when Swift's thread pool is busy. Closures passed to
  `exec_with`, `add_container`, `exec_in_container` and `ContainerManager`'s
  `create` methods still run on that pool, so they shouldn't call a method
  that wraps an `async` Swift method. Synchronous calls, such as parsing an
  address, are allowed. The docs of these methods now describe this.
- Values that are valid in Rust but not in Swift no longer crash the process. A
  `usize` too large for Swift's `Int` returns an error. If Swift considers
  several string keys equal, the last one is used. An NBD timeout of
  `Duration::MAX` is returned unchanged.
- Deleting a process stops it reading `stdin`, and closes an `exec`ed
  process's `stdout` and `stderr` so that the caller's pipe reaches end of
  file. If `stdout` and `stderr` are the same descriptor, their writes no
  longer interleave. `config().boot_log` returns the caller's descriptor
  instead of Swift's duplicate.
- `FileTimestamps`' getters now match Swift for fractional dates before
  about 1984.
- Building for an unsupported target now fails early with a clear message
  instead of at link time. The build also finds Swift's libraries in the
  Command Line Tools.

### Breaking changes

- `WriteEntry`'s date getters return `Result<Option<SystemTime>, Error>`.
  Waiting for an exit status and reading a keychain date also return an error
  for a date that `SystemTime` can't represent. Previously these panicked.
- `WriteEntry` and `ArchiveWriterTransaction` borrow their writer, so they
  have a lifetime parameter and are no longer `Send`. Entries from
  `WriteEntry::new` or an `ArchiveReader` are `WriteEntry<'static>`.
  `ArchiveWriter::finish_encoding` takes `&mut self`, so it can't free the
  archive while either is still in use.
- `Content` is no longer `Sync`, because concurrent reads from two threads
  could return the wrong bytes.

## v0.6.0

- Update Containerization to 0.49.0. Use the matching init image,
  `ghcr.io/apple/containerization/vminit:0.49.0`. Swift's public API is
  unchanged, but this release changes some behavior:
  - Login no longer fails if a registry's bearer challenge omits `service`.
  - Every registry request sends a `User-Agent` header, set to the client's
    `client_id`.
  - `ext4::Formatter` rounds an image's size up to a whole block instead of a
    whole block group, so images are smaller and closer to `min_disk_size`.
  - The journal's zeros are no longer written to disk, so it takes far less
    space. A journal that is too large to address is an error.
  - Importing an image no longer lists a supported platform twice.

## v0.5.0

This release adds a client for `vminitd`, the init process that runs in every
VM, and renames types to match Swift more closely.

- `VZVirtualMachineInstance::dial_agent` returns a
  `containerization::vm::Vminitd`, a client for the agent running in the
  guest. It can set up the guest, run processes, mount filesystems, configure
  networking, DNS and hosts, stat paths, relay sockets and report container
  statistics. `writeFile` and `copy` aren't bound yet, because their argument
  types have no public initializers in Swift.
- Add the types that `Vminitd`'s methods take: `InterfaceAddress`, `LinkRoute`
  and `DefaultRoute` in `containerization_extras`, and `binfmt::Entry` in
  `containerization_os::linux`.
- Add `ext4::FileXattrsState::read`. The type's other members aren't bound,
  because it has no public initializer in Swift.
- Implement `Debug` for every public type.
- Document that a panic while iterating a `VsockListener` indicates a bug in
  the bridge, not a failure that callers should handle.

### Breaking changes

- Acronyms in type names are now capitalized as in Swift, so `Dns` is now
  `DNS`. The renamed types are `BlockIoDevice`, `BlockIoStatistics`, `Cidr`,
  `CpuStatistics`, `Dns`, `Ext4Reader`, `Ext4Unpacker`, `IpAddress`,
  `NatInterface`, `VmConfiguration`, `VmResources`,
  `VzVirtualMachineInstance`, `VzVirtualMachineManager` and
  `system_platform::Os`.
- Some other names have changed too:

  | Before | After |
  |---|---|
  | `container_manager::ManagerOptions` | `ContainerManagerOptions` |
  | `vz_virtual_machine_manager::ManagerOptions` | `VZVirtualMachineManagerOptions` |
  | `reference::NewOptions` | `ReferenceOptions` |
  | `registry_client::HostOptions` | `RegistryClientOptions` |
  | `archive_writer::FileOptions` | `ArchiveWriterOptions` |
  | `RootfsCreateOptions` | `CreateWithRootfsOptions` |
  | `ContainerManager::create_from_reference` | `create_with_reference` |
  | `LinuxCapabilities::with` | `with_capabilities` |
  | `containerization_os::CapabilityName` | `containerization_os::linux::CapabilityName` |
  | `containerization_os::CapabilitySet` | `containerization_os::linux::CapabilitySet` |
  | `containerization_os::binfmt` | `containerization_os::linux::binfmt` |

- Configuration closures now return `Result<(), Error>`, because Swift's can
  throw, and an error from the closure is returned by the call. This affects
  `ContainerManager`'s `create` methods, `LinuxContainer::new_with` and
  `exec_with`, and `LinuxPod`'s `new`, `add_container` and
  `exec_in_container`.
- `UnixSocketConfiguration` wraps the Swift value instead of having public
  fields, which preserves the `id` that Swift assigns. Read and change its
  fields with methods such as `source` and `set_source`. `new`, `set_source`
  and `set_destination` return a `Result`, and permissions are a `u16`. Two
  configurations are equal only if their `id`s match, so a configuration
  equals an unchanged clone of itself, but never a separately created one.
- `EXT4Reader::exists` returns a `Result`, because it fails on paths that
  aren't valid UTF-8.
- Off macOS, comparing two `Platform`s or ordering two addresses panics,
  because the comparison is implemented in Swift.
- `Error` is `#[non_exhaustive]`, and `Error::unavailable` is private. `Error`
  now implements `Clone`, `PartialEq` and `Eq`.
- `ExtendedAttribute` no longer implements `PartialEq` or `Eq`. Swift's type
  can't be compared, and the old implementation treated every value as equal.

### Fixes

- A path that isn't valid UTF-8 now fails with `Error::Failed`. Before, its
  invalid bytes were silently replaced, so calls such as `Bundle::delete`
  could act on the wrong file.
- `Vminitd::stop_socket_relay` now finds the relay that `relay_socket`
  started. Socket configurations also keep their `id`s when a container's
  configuration is passed to Swift.
- Dates before 1970, such as a process's `exited_at`, are no longer clamped
  to 1970.
- If the bridge fails, `VsockListener`'s iterator now panics instead of ending
  as if there were no more connections.
- Builds no longer recompile the Swift bridge when nothing has changed, and
  a change to `swift/Package.resolved` now triggers a rebuild.

## v0.4.0

This release binds most of the rest of Containerization's Swift API. Types are
now grouped into submodules by concern, such as `containerization::image` and
`containerization::container`. Where a Swift method has defaulted arguments,
the Rust method takes an options struct whose `Default` matches Swift's, such
as `image::image_store::PullOptions`.

### Images and content

- `ImageStore` can push images to a registry and save them to disk. `Image`
  exposes its descriptor, index, manifest and config, and `Image`,
  `InitImage` and the new `KernelImage` can be created directly.
- `LocalContentStore` supports ingest sessions.
- The new `containerization_oci::client` module has `RegistryClient`,
  `Authentication` and `KeychainHelper`. `RegistryClient` can't take Swift's
  TLS configuration or logger.

### Containers and processes

- `LinuxContainer` exposes the values it was created with, such as its `config`,
  `rootfs` and `vm`. It can run a process configured by a closure with
  `exec_with`, report `ContainerStatistics`, freeze, thaw or trim a
  filesystem, copy files in and out, and dial a vsock port.
- `ContainerManager` can open a store at a root directory, create a container
  from an image reference, report unpacking progress, and release a
  container's network. Given a `VmnetNetwork`, it gives each container it
  creates an interface on that network.
- The new `LinuxPod` runs several containers in one VM, and they can share
  the pod's volumes.
- The configuration types have the rest of their Swift API, such as
  `LinuxProcessConfiguration::from_image_config`, `Mount::tag_hash`,
  `Dns::resolv_conf` and `Hosts::hosts_file`. `LinuxProcess` exposes its
  `owning_container`.
- `Signal` can be parsed from a name or a number, and every Linux and Darwin
  signal is a constant in `signal::linux` and `signal::darwin`.

### Virtual machines

- The new `containerization::vm::VzVirtualMachineManager` boots VMs without a
  container manager. The `VzVirtualMachineInstance` it creates can be
  started, paused, dialed over vsock and listened on.
- A `LinuxContainer` can be created directly from a VM manager, and
  `with_virtual_machine_instance` provides access to its VM.
  `ContainerManager::with_vmm` creates a container manager from a VM manager.

### OCI types

- `containerization_oci::image` has the image format's types, such as
  `Index`, `Manifest` and `Reference`. Its `Image` is an image's config, not
  `containerization::image::Image`.
- `containerization_oci::runtime` has the runtime spec, such as `Spec`,
  `State` and `Bundle`. `LinuxSeccomp::decode` reads a seccomp profile, and
  rejects Docker's profile format rather than turning its conditional rules
  into unconditional allows.
- `containerization_oci::content` has `ParsedDigest`.
- `Platform` can be parsed, printed and matched. Its `==` follows Swift's, so
  an `arm64` platform with no variant equals `arm64/v8`, and the OS version
  and features are ignored. Off macOS, every field must match.

### Other modules

- `containerization_extras` has `proxy_utils::proxy_from_environment`, and
  its `address` module has network address types such as `IPv4Address`,
  `CIDRv4` and `MACAddress`. Swift does the parsing, so these calls return a
  `Result`. `ProgressEvent` exposes its event and value.
- `containerization_os` has `Terminal`, `CapabilityName`, `CapabilitySet`,
  `Stat`, `sysctl::by_name` and `file::info`, and its `keychain` module has
  `KeychainQuery`.
- `ext4::Formatter` builds an ext4 filesystem file by file, or unpacks an
  archive into one. `Ext4Reader` can read the superblock, stat paths, list
  directories and read files.
- The new `containerization_archive` module writes, reads and extracts
  archives, and `Ext4Unpacker::unpack_archive` unpacks an archive into an
  ext4 filesystem.
- The new `containerization_io` module has `ReadStream`, whose `data_stream`
  is an iterator over the chunks it reads.
- `Error::Failed` includes the code of a thrown `ContainerizationError`, which
  `Error::is_code` checks.

### Fixes

- `LocalContentStore::ingest` no longer intermittently crashes after its
  closure returns.

### Breaking changes

- The types that were at the root of `containerization` and
  `containerization_oci` have moved into the new groups, along with the
  modules for their nested types:
  - `containerization::image` has `Image`, `ImageStore`, `InitImage` and
    `Ext4Unpacker`, so `containerization::ImageStore` is now
    `containerization::image::ImageStore`. `image::Description` hasn't moved.
  - `containerization::vm` has `Kernel`, `SystemPlatform`, `BootLog` and
    `VmResources`, and the `kernel` and `system_platform` modules.
  - `containerization::network` has `Dns`, `Hosts`, `NatInterface` and the
    `hosts` module.
  - `containerization::container` has `ContainerManager`, `LinuxContainer`,
    `Mount` and `UnixSocketConfiguration`, and the `container_manager`,
    `linux_container`, `mount` and `unix_socket_configuration` modules. So
    `containerization::linux_container::Configuration` is now
    `containerization::container::linux_container::Configuration`.
  - `containerization::process` has `LinuxProcess`,
    `LinuxProcessConfiguration`, `LinuxCapabilities`, `LinuxRLimit`, `Signal`
    and `ExitStatus`, and the `linux_rlimit` module.
  - In `containerization_oci`, `Descriptor` and `Platform` are in `image`,
    `Content`, `ContentWriter` and `LocalContentStore` are in `content`, and
    `User` is in `runtime`.
- `ImageStore::pull` takes a `PullOptions`, and `ImageStore::get_init_image`
  takes `auth` and `progress` arguments. Pass `Default::default()` or `None`
  to keep the old behavior.
- `Mount::share`, `Mount::block` and `Mount::any` take a `runtime_options`
  argument after `options`. Pass `&[]` to keep the old behavior.
- `linux_container::Configuration::interfaces` is now a list of `Interface`s,
  so wrap a `NatInterface` in `Interface::Nat`. `NatInterface` uses parsed
  address types instead of strings, so a malformed address fails when it is
  parsed instead of when the container is created. `NatInterface::new` takes
  its IPv4 gateway as an `Option`, as in Swift.
- `SeccompProfile::Profile` contains a `LinuxSeccomp` instead of JSON. Parse
  the JSON with `LinuxSeccomp::decode`.
- `Error::Failed` has a new `code` field, so a pattern that lists its fields
  needs `..`.
- `LinuxCapabilities`' sets contain `CapabilityName`s instead of strings, so a
  misspelled capability is a compile error.
- `ContainerManager::new` and `ContainerManager::with_initfs_reference` take
  a `ManagerOptions` in place of `rosetta` and `nested_virtualization`. Pass
  `Default::default()` to keep the old behavior. `CreateOptions` has an
  optional `ProgressHandler`, so it is no longer `Copy`, `Clone`, `Debug` or
  `PartialEq`.

## v0.3.0

- The Rust API now mirrors Containerization's Swift API. Modules are named
  after the Swift modules (`containerization`, `containerization_oci`,
  `containerization_os`), types after the Swift types, and methods after their
  Swift methods. A Swift type nested in another, like
  `LinuxContainer.Configuration`, is found in a module named after its parent:
  `linux_container::Configuration`.
- Added wrappers for `ImageStore`, `Image`, `InitImage`, `Kernel`,
  `SystemPlatform`, `ContainerManager`, `LinuxContainer`, `LinuxProcess`,
  `ExitStatus`, `Signal`, `LocalContentStore` and `Content`.
- Processes can now be given rlimits, capabilities, `noNewPrivileges` and a
  terminal. Mounts can use `Mount.RuntimeOptions.shared`, and a boot log can
  write to a file descriptor.
- `ContainerManager::create` takes Swift's optional arguments in a
  `container_manager::CreateOptions` struct, whose defaults match Swift's. Its
  closure receives the configuration the manager prepared and can change it.
- Unpack an image once with `Ext4Unpacker::unpack`, then boot containers from
  copies of it with `ContainerManager::create_with_rootfs`. `boot_log` must
  point at an existing directory, because Swift doesn't create it.
- Turn an ext4 filesystem back into a tar archive with `Ext4Reader::export`.
- Write your own blobs into a store with `LocalContentStore::ingest` and
  `ContentWriter`. If your closure fails, nothing is added.
- Add images without pulling them: `ImageStore::create` tags blobs already in
  the store, and `ImageStore::load` imports an OCI layout directory.
  `ImageStore::with_content_store` lets an image store share a content store.
- Unpacking and loading accept a `ProgressHandler` to report progress.
- New supporting types: `Platform`, `Descriptor`, `image::Description` and
  `JournalConfig`.

### Breaking changes

The types this crate built on top of Containerization have been removed. Use
the Containerization types they were built from.

- `Session` is removed. Create containers with `ContainerManager::create`,
  then call `create`, `start` and `exec` on the `LinuxContainer` it returns.
  `exec` returns a `LinuxProcess`, which you `start` and `wait` on. There is
  no replacement for `is_running` or `is_unpacked`; keep the `LinuxContainer`
  you created. Each container now unpacks its own copy of the image, as
  Containerization does, instead of cloning one shared copy.
- `Session::version` and the kernel and init image constants (`KERNEL_URL`,
  `KERNEL_IN_ARCHIVE`, `KERNEL_VERSION`, `INITFS_REFERENCE`,
  `INITFS_VERSION`) are removed. Callers choose the kernel and init image
  themselves; the init image must match Containerization 0.48.0.
- `Builder`, `BuildPlan`, `BuildStep`, `Shell` and `CachePolicy` are removed,
  with no replacement. This crate no longer builds images or downloads
  kernels.
- `Store` and `StoreError` are replaced by `ImageStore`.
- `BootSpec` is replaced by the arguments to `ContainerManager::create`.
- `Stdio`, `lend`, `is_tty` and `UNATTACHED` are removed. Pass file
  descriptors in `LinuxProcessConfiguration`'s `stdin`, `stdout` and `stderr`.
- The `model` module is now `containerization`. Some types moved with their
  Swift names: `LinuxContainerConfiguration` is now
  `linux_container::Configuration`, `HostsEntry` is `hosts::Entry`,
  `RuntimeOptions` is `mount::RuntimeOptions`, `Direction` is
  `unix_socket_configuration::Direction`, and `User` is
  `containerization_oci::User`.
- `LinuxProcessConfiguration` now has the same fields and defaults as Swift's.
  `arguments`, `working_directory` and `user` are no longer `Option`s, and the
  environment defaults to just `PATH`. Only the container's first process
  starts from the image's settings, because `ContainerManager` fills them in.
- Processes started with `exec` no longer get `TERM=xterm`, or the image's
  user and environment. Set them in the process's configuration.
- DNS nameservers are no longer checked for hostnames before a container
  starts.
- `BootLog` is now an enum: `File { path, append }` or `FileHandle`.

## v0.2.2

- Update Containerization to 0.48.0

## v0.2.1

- Off macOS, errors include the attempted operation (`cannot boot session-one:
  Containerization.framework is macOS only`) instead of a generic action.
- Return references from FFI accessors instead of owned clones.

## v0.2.0

- Update Containerization to 0.47.0.
- The configuration in `model` matches Containerization's types, names and
  defaults. It adds a hostname, sysctls, full DNS settings, `/etc/hosts`
  entries, masked and read-only paths, an init process, nested
  virtualization, a boot log, an OCI runtime and seccomp. Mounts can be block
  devices or `tmpfs`, a container can have several interfaces with IPv6, MAC
  addresses and MTUs, and a process's user is set as a uid, gid, umask and
  groups.
- The caller chooses where the kernel and unpacked init image live, and which
  init image to boot. The pins (`KERNEL_URL`, `KERNEL_IN_ARCHIVE`,
  `KERNEL_VERSION`, `INITFS_REFERENCE`, `INITFS_VERSION`) are public on every
  platform.
- The model is passed to Swift as swift-bridge opaque types instead of JSON.

### Breaking changes

Container and process settings now use Containerization's types and defaults,
so code that boots containers or runs processes needs updating.

#### Changes with no compile errors

- **Containers no longer get DNS automatically.** Previously every container
  resolved names through the network gateway. Now nothing is written to
  `/etc/resolv.conf` unless you set `configuration.dns`. To keep the old
  behavior, set it to your gateway:
  `Some(Dns { nameservers: vec![gateway.into()], ..Dns::default() })`.
- **VMs are no longer given extra room.** Previously the VM got one more CPU
  and 128 MiB more memory than the container's limits. Now the VM is exactly
  `vm`, which defaults to 4 CPUs and 1 GiB. If you size the VM to match the
  container, add `VmResources::GUEST_MEMORY_OVERHEAD` to its memory so the
  guest kernel has room.
- **Unset process settings come from the image.** A process with no arguments
  now runs the image's entrypoint and command, and one with no working
  directory starts in the image's, not `/`.
- **Relayed sockets are no longer world-writable by default.** Set
  `permissions: Some(0o666)` to keep the old mode.
- **Missing images are pulled.** Previously, booting an image that wasn't in the
  store failed.

#### Creating a store

`Store::at` now also takes the kernel's path, the init image's reference, and
where to unpack it; this crate no longer chooses them. Provisioning fills empty
paths and leaves existing files alone, so name paths for the pinned versions to
pick up upgrades:

```rust
let store = Store::at(
    &root,
    root.join(format!("vmlinux-{KERNEL_VERSION}")),
    INITFS_REFERENCE,
    root.join(format!("vminit-{INITFS_VERSION}.ext4")),
);
```

To reuse an existing store's files, pass `root.join("kernels/default.kernel-arm64")`
and `root.join("initfs.ext4")`.

#### Booting a container

`BootSpec::new` now takes only an id and an image. Set the other options on its
fields, which start with Containerization's defaults.

Before:

```rust
let spec = BootSpec {
    arguments: vec!["/bin/sleep".into(), "infinity".into()],
    ..BootSpec::new("example", "debian", Resources { cpus: 2, memory_in_bytes: 1 << 30 }, network)
};
```

After:

```rust
let mut spec = BootSpec::new("example", "debian");
spec.configuration.cpus = 2;
spec.configuration.memory_in_bytes = 1 << 30;
spec.vm = VmResources { cpus: 2, memory_in_bytes: (1 << 30) + VmResources::GUEST_MEMORY_OVERHEAD };
spec.configuration.process = LinuxProcessConfiguration::new(&["/bin/sleep", "infinity"]);
spec.configuration.interfaces = vec![NatInterface::new("192.168.64.7/24", "192.168.64.1")];
spec.configuration.dns = Some(Dns { nameservers: vec!["192.168.64.1".into()], ..Dns::default() });
```

Where each old field went:

| Before | After |
|---|---|
| `name` | `id` |
| `image` | `reference` |
| `rootfs_capacity_in_bytes` | `rootfs_size_in_bytes` |
| `resources` | `configuration.cpus` and `configuration.memory_in_bytes` for the container, `vm` for the VM |
| `arguments`, `environment`, `workdir` | `configuration.process` |
| `network` | `configuration.interfaces`, a list |
| `mounts` | `configuration.mounts` |
| `sockets` | `configuration.sockets` |

`configuration.mounts` starts with the standard mounts (`/proc`, `/dev`, ...);
add yours with `push`, don't replace the list. A read-only share that was
`Mount { readonly: true, source, target }` is now
`Mount::share(source, target, &["ro"])`.

#### Running a process

`ExecRequest` is gone. `Session::exec` takes the container's name, a process
id, the same `LinuxProcessConfiguration` used for a container's first process,
and the stdio:

```rust
session.exec("example", "hello", &LinuxProcessConfiguration::new(&["/bin/echo", "hello"]), stdio)?;
```

- `user` is now a `User` instead of a string. Replace `Some("app".into())` with
  `User::named("app")`.
- `term` is removed. A process with a terminal gets `TERM=xterm` unless you set
  `TERM` in its environment.

#### Building an image

`BuildPlan::new(name, base, tag, interface, base_key)` no longer takes
resources. Set `cpus`, `memory_in_bytes` and `vm` on the plan as for a
container. `network` is now `interface`, `rootfs_capacity_in_bytes` is
`rootfs_size_in_bytes`, and `mounts` is a list of `Mount`s instead of
`BuildMount`s.

#### Moved types

`Mount`, `Direction` and the new configuration types live in `model`, not at the
crate root. `ExecRequest`, `Network`, `Resources`, `SocketRelay` and
`BuildMount` are gone; the table above shows their replacements.

## v0.1.0

- Initial release
