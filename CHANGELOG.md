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
- When `BootLog::FileHandle`'s descriptor can't be duplicated, the error is
  now a Swift `POSIXError` with its errno, usually `EBADF`, rather than an
  `Error::Failed` that called the descriptor malformed.

### Breaking changes

- `ContainerManager::with_vmm` now takes an image store, because
  Containerization 0.60.0 removed the initializer that always used the
  default store. To keep using the default store, call the new
  `ContainerManager::with_vmm_at_root` with a root of `None`.
- `Bundle::config_path` and `Bundle::rootfs_path` return a `PathBuf` rather
  than a `Result`, since they can't fail.
- `FileTimestamps`' `*_lo` and `*_hi` methods ask Swift rather than
  reimplementing it, so they return a `Result`, which is
  `Error::Unavailable` off macOS.
- `volume_subpath::to_mount_option` asks Swift rather than reimplementing it,
  so it returns a `Result`, which is `Error::Unavailable` off macOS.
- `binfmt::Entry::amd64` asks Swift rather than reimplementing it, so it
  returns a `Result`, which is `Error::Unavailable` off macOS.
- `LinuxContainer::default_mounts` and `LinuxContainer::default_oci_mounts`
  ask Swift rather than reimplementing them, so they return a `Result`,
  which is `Error::Unavailable` off macOS. `linux_container::Configuration`
  and `linux_pod::ContainerConfiguration` still implement `Default`, and
  their `mounts` are empty off macOS.
- Renamed `ImageStore::push_all` to `push_references` and `PushAllOptions` to
  `PushReferencesOptions`, `Content::data_range` to `data_offset_length`, and
  `ArchiveWriter::open_with_file_descriptor` to `open_file_descriptor`, after
  the Swift argument labels that tell each overload apart.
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
  so you can set the permissions and direction when you make one. Pass
  `Default::default()` to keep the old behavior.
- `unix_socket_configuration::Direction` no longer implements `Default`,
  since Swift's `Direction` has no default of its own. Use `Direction::Into`.

## v0.17.0

- Update Containerization to 0.59.0. Use the matching init image,
  `ghcr.io/apple/containerization/vminit:0.59.0`, which `versions::INIT_IMAGE`
  now pins.
  - `ContainerManager::create_with_rootfs_and_writable_layer_size` binds
    `ContainerManager.create(_:image:rootfs:writableLayerSizeInBytes:...)`.
    It makes the container's directory with an empty writable layer of the
    given size, and uses the root filesystem as the read-only layer beneath
    it, so the root filesystem can live outside that directory.
    `CreateWithRootfsAndWritableLayerSizeOptions` holds Swift's two defaulted
    arguments, `networking` and `vm`.
  - `ImageStore::load_as` binds `ImageStore.load(from:as:platform:progress:)`,
    which loads the one image in an OCI layout under a reference the caller
    chooses. It ignores the names in the layout and takes every blob from the
    layout rather than the content store, so an untrusted layout can't
    replace another image or use another image's layers.
    `image_store::LoadAsOptions` holds Swift's two defaulted arguments,
    `platform` and `progress`.
  - `LocalContentStore::copy` binds `LocalContentStore.copy(digest:to:)`,
    which copies a blob out of the store while holding the lock that
    deletions take.
  - The new `containerization_test_support` module binds Containerization's
    `ContainerizationTestSupport` library. Its `NBDServer` serves a file as a
    network block device over a Unix socket or TCP, for use as a block mount
    or an NBD pod volume in tests.
  - `LinuxPod::stop` now does nothing for a pod with nothing running. It used
    to fail for a pod that was never created or was already stopped.

### Breaking changes

- `Vminitd::close` now cancels its connection rather than shutting it down
  gracefully. A call still in flight used to finish before `close` returned,
  and now it fails as cancelled. Clones of a `Vminitd` share one connection,
  so closing one clone cancels calls made through the others too. Await those
  calls before calling `close`.

## v0.16.0

- Add `Vminitd::copy`, which binds `Vminitd.copy(direction:...)`. It copies a
  file or directory into or out of the guest, as its
  `vm::copy_request::Direction` says. The caller accepts a vsock connection
  from the guest, and writes or reads the data on it while the copy runs.
  `vm::vminitd::CopyOptions` holds the defaulted arguments. When copying out,
  its `on_metadata` closure receives a `vm::vminitd::CopyMetadata`, which says
  whether the data is an archive and how large it is.

## v0.15.1

- Add `swift-bridge-build` as a build dependency on all platforms.

## v0.15.0

- Swift errors now reach Rust as typed values. `Error::Swift { action, error }`
  carries an `error::SwiftError`, which has a case for each Swift error type
  that can be thrown. An error of any other type, such as one from Foundation
  or SwiftNIO, arrives as `SwiftError::Other`, with a description.
  - `ContainerizationError` keeps its `code`, `message` and `cause` as
    separate fields of `containerization_error::ContainerizationError`, with
    its `cause` as a `SwiftError`.
  - These Swift error types are now bound: `RegistryClient.Error` (with
    swift-nio's `HTTPResponseStatus`), `BasicAuthentication.Error`,
    `KeychainHelper.Error`, `KeychainQuery.Error`, `ArchiveError`,
    `LibArchiveError`, `EXT4.Error`, `EXT4.PathIOError`,
    `EXT4.Formatter.Error`, `EXT4.FileXattrsState.Error`, `UnpackError`,
    `AddressError`, `CIDR.Error`, `AllocatorError`, `SignalError`,
    `ReadStream.Error`, `File.Error`, `Terminal.Error`,
    `CapabilityParsingError`, `UnixType.Error`, `SocketError` and
    Foundation's `POSIXError`. Each one's `Display` matches Swift's
    description.

### Breaking changes

- `Error::Failed` no longer carries a Swift error, and its `code` field has
  been removed. Swift's errors arrive as `Error::Swift` instead;
  `Error::is_code` checks `ContainerizationError`. `Error::Failed` now means
  that a Rust closure failed or that a value could not cross the ffi bridge.
- `Error::FileDescriptorOps` and `Error::VolumeSubpath` are removed. Their
  errors arrive as `SwiftError::FileDescriptorOps` and
  `SwiftError::VolumeSubpath` inside `Error::Swift`.

## v0.14.0

- Every method that binds a Swift `async` method is an `async fn`. Swift runs
  the call on its own threads and wakes the future when it finishes, so the
  crate can work with any async runtime. `task::block_on`, or the `block_on`
  added to every future, waits on the calling thread, as these methods used to.
  - Futures returned by this crate wait to call Swift until the first poll.
    Swift duplicates a process configuration's descriptors at that point.
  - Dropping a future after its first poll and before it finishes cancels
    Swift's call.
  - The futures of `ContainerManager::create`, `create_with_reference` and
    `create_with_rootfs`, and of `ext4::Formatter::unpack` and
    `unpack_reader`, borrow what Swift's call uses, so dropping one after its
    first poll also blocks until that call returns.
- `DataStream` (returned by `ReadStream::data_stream`) and `VsockListener` now
  implement `futures_core::Stream`, matching Swift's async sequences. Each
  stream keeps at most one Swift `next` call in flight, so dropping a pending
  `StreamExt::next` future doesn't lose an item. `blocking_iter()` returns a
  blocking `Iterator`. Dropping a `VsockListener` closes the connection that a
  pending `next` call already received.

### Breaking changes

- Every method that binds a Swift `async` method is an `async fn`. Await it,
  or import `task::BlockOn` and call `.block_on()` on it to keep the old
  behavior. `LinuxPod::list_containers`, whose Swift method is async but
  doesn't throw, is now an `async fn` that returns a `Result`.
- A future that is never polled never calls Swift, and `let _ = ...` drops a
  future without polling it or producing a compiler warning. So
  `let _ = container.stop();` no longer stops the container, and the same
  goes for best-effort cleanup like `let _ = process.delete();` or
  `let _ = container.filesystem_operation(..);`. Add `.block_on()` or
  `.await` to every async call whose result you discard. Clippy's
  `let_underscore_future` lint flags these.
- `DataStream`, `VsockListener` and `&VsockListener` no longer implement
  `Iterator`. Use `blocking_iter()` for the old blocking behavior, or consume
  them as streams.

## v0.13.0

- Update Containerization to 0.57.0. Use the matching init image,
  `ghcr.io/apple/containerization/vminit:0.57.0`, which `versions::INIT_IMAGE`
  now pins.
  - `image::SnapshotManager` binds `SnapshotManager`, which keeps each
    image's root filesystem unpacked once, as an ext4 snapshot, and clones
    it for each container. On macOS a clone is copy-on-write, so the
    snapshots must be on the same APFS volume as the clones. Its `clone`
    is bound as `clone_to`, because `SnapshotManager` implements `Clone`.
    `unpack` takes `snapshot_manager::UnpackOptions`, which holds Swift's
    two defaulted arguments, `platform` and `progress`.
  - A `ContainerManager` made with snapshots creates each container's root
    filesystem as a clone of the image's snapshot. `ContainerManagerOptions`
    has a new `snapshots` field, and `ContainerManager::snapshots` binds
    `ContainerManager.snapshots`.
  - `LinuxPod::attach_volume` binds `LinuxPod.attachVolume(_:)`, which
    mounts a tmpfs or disk image volume in a running pod.
  - `vminitd` now truncates a file that `writeFile` replaces rather than
    appends to, and sets a container's hostname by its length in bytes, so a
    multi-byte hostname is no longer cut short.

### Breaking changes

- `ContainerManager::with_vmm` takes a `WithVmmOptions` in place of its
  `network` argument. `WithVmmOptions` holds Swift's two defaulted
  arguments, `network` and `snapshots`.
- `ContainerManagerOptions` has a new public field, so a struct literal
  without `..Default::default()` needs to name it.

## v0.12.0

- Update Containerization to 0.55.0. Use the matching init image,
  `ghcr.io/apple/containerization/vminit:0.55.0`, which `versions::INIT_IMAGE`
  now pins.
  - A pod volume can share a host directory over virtio-fs.
    `pod_volume::Source::Virtiofs` binds `.virtiofs(path:readOnly:)`, whose
    `readOnly` defaults to `true` in Swift.
  - `RegistryClient::tags` binds `RegistryClient.tags(name:maxEntries:)`,
    which lists a repository's tags.
  - `RegistryClient::catalog` takes Swift's new `maxEntries` argument, and
    both calls fail when the registry returns more entries than that.
    `RegistryClient::DEFAULT_MAX_LIST_ENTRIES` binds
    `RegistryClient.defaultMaxListEntries`, the default limit.
  - A pod's DNS configuration now also applies to processes that run in the
    VM's root rather than in a container. Swift made this change, and it
    needs no new binding.

### Breaking changes

- `RegistryClient::catalog` takes a `CatalogOptions` in place of its `prefix`
  argument. `CatalogOptions` holds Swift's two defaulted arguments, `prefix`
  and `max_entries`.
- `pod_volume::Source` has a new `Virtiofs` variant, so an exhaustive match
  on it needs a new arm.

## v0.11.0

- `Image`, `InitImage`, `KernelImage` and `Vminitd` implement `Clone`, as
  Swift's types are structs. A cloned `Vminitd` shares its connection, so
  closing either closes both. `ContainerManager` still doesn't implement
  `Clone`, because a Swift copy keeps its own record of the network's
  allocations while sharing the allocators.
- Every struct's `Default` documents each of its values, and every defaulted
  Swift argument can be passed and is documented.
- Update Containerization to 0.54.0. Use the matching init image,
  `ghcr.io/apple/containerization/vminit:0.54.0`, which `versions::INIT_IMAGE`
  now pins.
  - A pod container can mount a path within a shared pod volume rather than
    the whole volume. `SharedMountOptions::subpath` names the path, and the
    guest resolves it without leaving the volume.
  - `containerization_os::volume_subpath` binds `VolumeSubpath`, which
    carries that path to the guest as a mount option. `to_mount_option`
    makes the option, `is_subpath_mount` says whether a mount's options
    carry one, and `extract` takes it out of them. A failure in Swift
    becomes `Error::VolumeSubpath`, which holds what Swift threw.
  - The connection to the guest agent sends an `:authority`, which newer
    gRPC-Go servers require.

### Breaking changes

- `mount::RuntimeOptions::Shared` is now `Shared(Option<String>)`, holding
  the volume's subpath, since Swift's `shared` case now carries one.
- `Mount::shared_mount` takes a `SharedMountOptions` in place of its
  `options` argument, as Swift added a second defaulted argument, `subpath`.
- A Swift function with two or more defaulted arguments is bound with an
  options struct whose `Default` matches Swift's defaults.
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

- A process's stdin stops at a failed read as it does at end of file. Reading
  with `FileHandle.availableData` raised an Objective-C exception when the
  read failed, as on a pty whose terminal has closed (EIO) or a reset socket,
  and that aborted the process holding the VM.
- Reading a process's stdin reuses one 64 KiB buffer for the life of the
  stream, rather than allocating a new one for every read.

## v0.10.0

- Every enum backed by a Swift raw value, such as `SystemPlatform`'s `OS`
  and `Architecture`, implements `AsRef<str>`, which returns its raw value,
  and `FromStr`, which parses one. `"linux".parse()` gives `OS::Linux`, and
  a raw value Swift lacks fails with `Error::Failed`.
- The crate compiles again on platforms other than macOS, which v0.9.0
  broke.
- `containerization_archive::Options` is also at `options::Options`, beside
  the `Compression` and `XattrFormat` types nested in it.
- Update Containerization to 0.53.0. Use the matching init image,
  `ghcr.io/apple/containerization/vminit:0.53.0`, which `versions::INIT_IMAGE`
  now names.
  - `NetworkProtocolStatistics` has `udp6`, `icmp6` and `ip6` fields for the
    container's IPv6 UDP, ICMP and IP traffic. Each is `None` when the guest
    has no IPv6 statistics. The `udp`, `icmp` and `ip` counters are IPv4
    only, while `tcp` covers both families, because the kernel shares its TCP
    counters between them.
  - `ImageStore::get_or_nil` returns the image a reference names, or `None`
    when the store doesn't hold it.
  - `ImageStore::platforms` returns the platforms an image runs on without
    pulling its layers. It reads the store's index when the store holds the
    image, and asks the registry otherwise. `PlatformsOptions` holds its
    `insecure` and `auth` arguments.
  - `Index::runnable_platforms` returns the platforms of an index's image
    manifests, leaving out attestations and `unknown/unknown` entries.
  - The registry client now checks what a registry sends. Resolving a
    digest-pinned reference fails if the registry answers with another
    digest, and fetching a manifest or blob fails if its content doesn't
    hash to the digest it was fetched by. This applies to pulls and to
    `RegistryClient`'s `resolve`, `fetch_data` and `fetch_blob`.
- Bind `ProcNetSnmp` as `containerization_os::linux::ProcNetSnmp`.
  `ProcNetSnmp::new` parses the contents of a Linux network namespace's
  `/proc/net/snmp`, `/proc/net/netstat` and `/proc/net/snmp6` into
  per-protocol traffic counters, and `ProcNetSnmp::read` reads those files.
  Only Linux has them, so `read` fails on macOS.
- Bind `Mount.chDiskConfig(id:)` as `Mount::ch_disk_config`, which describes
  a block mount as a cloud-hypervisor virtio-blk disk. It returns a
  `DiskConfig` from the new `cloud_hypervisor::device` module, with its
  `ImageType`. A mount whose runtime options hold `directio` gets a disk
  that cloud-hypervisor opens with `O_DIRECT`.

### Breaking changes

- `ContainerStatistics::protocols` is now `network_protocols`, as Swift
  renamed it.
- `NetworkStatistics`'s `received_errors` and `transmitted_errors` are now
  `Option<u64>`.
- `NetworkProtocolCounters`'s byte, drop and error counters are now
  `Option<u64>`. A protocol that has no such counter reports `None` instead
  of zero, so zero always means none happened. ICMP, for example, has no
  drop counters. `NetworkProtocolCounters::default()` leaves them `None`.
- `NetworkProtocolStatistics` has new public fields, so code that builds one
  with a struct literal must set them.
- `SystemPlatform`'s `OS::as_str` and `Architecture::as_str` are now
  `raw_value`, like every other enum backed by a Swift raw value.
- `FilesystemOperation` has moved from `containerization::container` to
  `containerization::vm`. Swift declares it beside the guest agent, and
  `Vminitd` takes it as well as the containers.
- `SeccompProfile` has moved from `container::linux_container` to
  `container::linux_container::configuration`, since Swift nests it in
  `LinuxContainer.Configuration`.
- The `error` module is private. `Error` is still at the crate root, as
  `containerization_framework::Error`.
- Several types were reachable by two paths and now have only one.
  `ArchiveWriterTransaction` is only at `containerization_archive`, not also
  at `containerization_archive::archive_writer`. `RetryOptions` is only at
  `containerization_oci::client`, not also at
  `containerization_oci::client::registry_client`. `FileInfo` is only at
  `containerization_os`, not also at `containerization_os::file`.

## v0.9.0

- Add the `versions` module, which names the releases a caller downloads to
  run this crate. `INIT_IMAGE` is the init image Apple publishes for the
  Containerization release this crate builds against. `KERNEL_ARCHIVE_URL`
  is the Kata Containers archive holding the kernel that Containerization's
  Makefile uses, and `KERNEL_IN_ARCHIVE` is the kernel's path inside it.

## v0.8.0

- Update Containerization to 0.51.0. Use the matching init image,
  `ghcr.io/apple/containerization/vminit:0.51.0`.
  - `ContainerStatistics` has a `protocols` field. When the network category
    is asked for, it holds the TCP, UDP, ICMP and IP traffic of the
    container's network namespace as `NetworkProtocolStatistics`.
  - `NetworkStatistics` has `received_dropped` and `transmitted_dropped`
    fields, which count the packets each interface dropped.
  - The configurations of a `LinuxContainer` and of a container in a
    `LinuxPod` have a `unified` field. It holds the cgroup v2 files to write
    in the container's cgroup, as OCI's `linux.resources.unified`, and its
    values override the CPU and memory limits.
  - `ImageStore::load` now loads an archive whose index lists platforms the
    archive doesn't contain, keeping the platforms it does contain. It fails
    only when none of them are present.
  - `ArchiveReader::extract_contents` now extracts members with absolute
    names beneath the target directory, as `bsdtar` does, instead of
    rejecting them. It reports a rejected member by its name in the archive.
- Bind `FileDescriptorOps` as `containerization_os::file_descriptor_ops`. Its
  functions create, open, inspect, enumerate and remove entries relative to a
  directory descriptor without following symlinks, unless `SymlinkPolicy`
  allows them beneath the starting directory. They borrow the descriptors
  they are given, and return each descriptor they open as an `OwnedFd`.
- A thrown `FileDescriptorOps.Error` now fails with the new
  `Error::FileDescriptorOps` variant, which carries it as
  `file_descriptor_ops::Error`. This includes the errors that
  `ArchiveReader::extract_contents` rethrows, which used to fail as
  `Error::Failed`.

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
  instead of aborting. Swift sees a panicking configuration closure as one
  that threw.
- A progress handler or `ingest` body that calls back into the crate no
  longer hangs when Swift's thread pool is busy. Closures passed to
  `exec_with`, `add_container`, `exec_in_container` and `ContainerManager`'s
  `create` methods still run on that pool, so they shouldn't call a method
  that wraps an `async` Swift method. Their docs now say so, and say that
  synchronous calls, such as parsing an address, are fine.
- Values that Rust allows and Swift doesn't no longer kill the process. A
  `usize` too large for Swift's `Int` returns an error, the last of several
  string keys Swift considers equal wins, and an NBD timeout of
  `Duration::MAX` reads back unchanged.
- Deleting a process stops it reading `stdin`, and closes an `exec`ed
  process's `stdout` and `stderr` so the caller's pipe reaches end of file.
  When `stdout` and `stderr` are the same descriptor, their writes no longer
  interleave. `config().boot_log` reports the caller's descriptor rather
  than Swift's duplicate.
- `FileTimestamps`' getters now match Swift for fractional dates before
  about 1984.
- Building for an unsupported target now fails early with a clear message
  instead of at link time. The build also finds Swift's libraries in the
  Command Line Tools.

### Breaking changes

- `WriteEntry`'s date getters return `Result<Option<SystemTime>, Error>`, and
  a wait's exit status and keychain dates fail the same way. Each used to
  panic on a date that `SystemTime` can't hold.
- `WriteEntry` and `ArchiveWriterTransaction` borrow their writer, so they
  take a lifetime and are no longer `Send`. Entries from `WriteEntry::new`
  or an `ArchiveReader` are `WriteEntry<'static>`.
  `ArchiveWriter::finish_encoding` takes `&mut self`, so it can't free the
  archive while either is still in use.
- `Content` is no longer `Sync`, because two threads reading one could get
  the wrong bytes.

## v0.6.0

- Update Containerization to 0.49.0. Use the matching init image,
  `ghcr.io/apple/containerization/vminit:0.49.0`. Swift's public API is
  unchanged, but this release changes some behavior:
  - Registries whose bearer challenge leaves out `service` no longer fail to
    log in.
  - Every registry request now sends a `User-Agent` header, set to the
    client's `client_id`.
  - `ext4::Formatter` now rounds an image up to a whole block, not a whole
    block group, so images are smaller and closer to `min_disk_size`.
  - A journal is no longer written out as zeros, so it takes far less space
    on disk. A journal too large to address is now an error.
  - Importing an image no longer lists a supported platform twice.

## v0.5.0

This release lets you talk to `vminitd`, the init process that runs in every
VM, and renames types so they more closely match Swift.

- `VZVirtualMachineInstance::dial_agent` returns a
  `containerization::vm::Vminitd`, a client for the agent running in the
  guest. It can set up the guest, run processes, mount filesystems, configure
  networking, DNS and hosts, stat paths, relay sockets and report container
  statistics. Its `writeFile` and `copy` aren't bound yet, because Swift
  offers no public way to build their arguments.
- Types that `Vminitd` takes are new as well: `InterfaceAddress`, `LinkRoute`
  and `DefaultRoute` in `containerization_extras`, and `binfmt::Entry` in
  `containerization_os::linux`.
- `ext4::FileXattrsState::read` is bound. Nothing else on `FileXattrsState`
  is, because Swift gives no public way to create one.
- Every public type implements `Debug`.
- The docs for iterating a `VsockListener` now explain that its panic marks
  a broken bridge invariant, not a failure callers should handle.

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
  fields, so it keeps the `id` Swift gives it. Read and change its fields
  with methods such as `source` and `set_source`. `new`, `set_source` and
  `set_destination` return a `Result`, and permissions are a `u16`. Two
  configurations are equal only if their `id`s match, so a configuration
  equals itself or an unchanged clone, never a separately created one.
- `EXT4Reader::exists` returns a `Result`, because it fails on paths that
  aren't valid UTF-8.
- Off macOS, comparing two `Platform`s or ordering two addresses panics,
  because only Swift can answer.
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
- If the bridge fails, `VsockListener`'s iterator now panics instead of
  quietly ending as if there were no more connections.
- Builds no longer recompile the Swift bridge when nothing has changed, and
  a change to `swift/Package.resolved` now triggers a rebuild.

## v0.4.0

This release binds most of the rest of Containerization's Swift API. Each
module's types are now grouped into submodules by what they work on, such as
`containerization::image` and `containerization::container`, and the entries
below name each new type's group. Where a Swift method has defaulted
arguments, the Rust method takes them in an options struct whose `Default`
matches Swift's, such as `image::image_store::PullOptions`.

### Images and content

- `ImageStore` can push images to a registry and save them to disk. `Image`
  exposes its descriptor, index, manifest and config, and `Image`,
  `InitImage` and the new `KernelImage` can be created directly.
- `LocalContentStore` supports ingest sessions.
- The new `containerization_oci::client` module has `RegistryClient`,
  `Authentication` and `KeychainHelper`. `RegistryClient` can't take Swift's
  TLS configuration or logger.

### Containers and processes

- `LinuxContainer` exposes what it was made with, such as its `config`,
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
- A `LinuxContainer` can be made directly on a VM manager, and its VM can be
  reached with `with_virtual_machine_instance`. `ContainerManager::with_vmm`
  makes a container manager on one.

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
- `Error::Failed` carries the code of a thrown `ContainerizationError`, which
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
- `linux_container::Configuration::interfaces` holds `Interface`s, so wrap a
  `NatInterface` in `Interface::Nat`. `NatInterface` holds parsed address
  types instead of strings, so a malformed address fails when you parse it
  rather than when the container is created. `NatInterface::new` takes its
  IPv4 gateway as an `Option`, as Swift does.
- `SeccompProfile::Profile` holds a `LinuxSeccomp` instead of JSON. Read the
  JSON with `LinuxSeccomp::decode`.
- `Error::Failed` has a new `code` field, so a pattern that names its fields
  needs `..`.
- `LinuxCapabilities`' sets hold `CapabilityName`s instead of strings, so a
  misspelled capability is a compile error.
- `ContainerManager::new` and `ContainerManager::with_initfs_reference` take
  a `ManagerOptions` in place of `rosetta` and `nested_virtualization`. Pass
  `Default::default()` to keep the old behavior. `CreateOptions` holds an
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

- Off macOS, errors name what was attempted (`cannot boot session-one:
  Containerization.framework is macOS only`) rather than a generic action.
- Lend FFI accessors instead of returning owned clones.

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
- The model crosses to Swift as swift-bridge opaque types, not JSON.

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
- **Missing images are pulled.** Booting an image the store doesn't hold used to
  fail; now it downloads it.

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

`BootSpec::new` now takes only an id and an image; everything else is set on
its fields, which start with Containerization's defaults.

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

- `user` is now a `User` rather than a string; `User::named("app")` does what
  `Some("app".into())` did.
- `term` is gone. A process on a terminal gets `TERM=xterm` unless you set
  `TERM` in its environment.

#### Building an image

`BuildPlan::new(name, base, tag, interface, base_key)` no longer takes
resources. Set `cpus`, `memory_in_bytes` and `vm` on the plan as for a
container. `network` is now `interface`, `rootfs_capacity_in_bytes` is
`rootfs_size_in_bytes`, and `mounts` holds `Mount`s (`BuildMount` is gone).

#### Moved types

`Mount`, `Direction` and the new configuration types live in `model`, not at the
crate root. `ExecRequest`, `Network`, `Resources`, `SocketRelay` and
`BuildMount` are gone; the table above shows their replacements.

## v0.1.0

- Initial release
