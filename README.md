# containerization-framework

Rust bindings for Apple's [Containerization] framework, which runs each
Linux container in its own lightweight VM.

The Rust API mirrors the Swift API. Modules, types and methods keep their Swift
names, with modules and methods in snake case. A nested Swift type, such as
`LinuxContainer.Configuration`, is in a module named after its parent:
`containerization::container::linux_container::Configuration`.

```rust,no_run
use containerization_framework as cfw;
use cfw::containerization as cz;
use cfw::containerization_extras as cz_extras;
use cfw::task::BlockOn;

let store = cz::image::ImageStore::new("/Users/me/.cache/containers".as_ref())?;
let kernel = cz::vm::Kernel::new("/Users/me/.cache/vmlinux", cz::vm::SystemPlatform::LINUX_ARM);
let mut manager = cz::container::ContainerManager::with_initfs_reference(
    &kernel,
    cfw::versions::INIT_IMAGE,
    &store,
    Default::default(),
)
.block_on()?;

let image = store.get("docker.io/library/alpine:3", true).block_on()?;
let address = cz_extras::address::CIDRv4::parse("192.168.64.7/24")?;
let gateway = cz_extras::address::IPv4Address::parse("192.168.64.1")?;
let options = cz::container::container_manager::CreateOptions { networking: false, ..Default::default() };
let container = manager
    .create("example", &image, options, move |config| {
        config.process.arguments = vec!["/bin/sleep".into(), "infinity".into()];
        config.interfaces = vec![cz::network::Interface::Nat(cz::network::NATInterface::new(address, Some(gateway)))];
        config.dns = Some(cz::network::DNS { nameservers: vec!["192.168.64.1".into()], ..Default::default() });
        Ok(())
    })
    .block_on()?;
container.create().block_on()?;
container.start().block_on()?;

let process = container
    .exec("hello", cz::process::LinuxProcessConfiguration::new(&["/bin/echo", "hello"]))
    .block_on()?;
process.start().block_on()?;
let status = process.wait(None).block_on()?;
process.delete().block_on()?;

container.stop().block_on()?;
manager.delete("example")?;
println!("{status:?}");
Ok::<(), cfw::Error>(())
```

Fallible calls return `cfw::Error`. An error thrown by Swift is
`Error::Swift`, which contains a `cfw::error::SwiftError` with a variant for
each bound Swift error type:

```rust,no_run
use containerization_framework as cfw;
use cfw::containerization_oci::client::registry_client;
use cfw::error::SwiftError;

fn is_unauthorized(error: &cfw::Error) -> bool {
    matches!(
        error,
        cfw::Error::Swift {
            error: SwiftError::RegistryClient(registry_client::Error::InvalidStatus { status, .. }),
            ..
        } if status.code == 401
    )
}
```

A container belongs to the process that created it, and stops when that
process exits.

## Async

Swift's `async` methods are bound as `async fn`s. Swift runs each call on its
own threads and wakes the future on completion, so the futures work with any
executor. To wait synchronously, use `cfw::task::block_on`, or the `block_on`
method that `cfw::task::BlockOn` adds to every future, as in the example above.

```rust,no_run
use containerization_framework as cfw;

async fn run(container: &cfw::containerization::container::LinuxContainer) -> Result<i32, cfw::Error> {
    container.create().await?;
    container.start().await?;
    let status = container.wait(None).await?;
    Ok(status.exit_code)
}
```

Futures are lazy: the Swift call starts on the first poll. A future borrows its
arguments, and is `Send` if the borrowed values are `Sync`. Swift duplicates
the file descriptors in a process configuration when the call starts, so keep
them open until the first poll.

Dropping a future after its first poll cancels the Swift call. Cancellation in
Swift is cooperative, so the call may continue running after the drop, and the
crate doesn't undo a partially completed operation. For some methods the drop
also blocks until the Swift call returns, because the call needs exclusive
access to a value it borrows. These are `ContainerManager::create` and its
variants, which are `mutating` in Swift, and `ext4::Formatter::unpack` and
`unpack_reader`, whose Swift types aren't `Sendable`.

`block_on` blocks the calling thread, including an async runtime's worker
thread. Swift runs some closures on its cooperative thread pool, and calling
`block_on` in one of them can deadlock by exhausting the pool. Each method that
takes a closure documents whether the closure may block.

`DataStream` (returned by `ReadStream::data_stream`) and `VsockListener`
implement `futures_core::Stream`, matching Swift's async sequences. Each stream
has at most one Swift `next` call in flight. Dropping a pending
`StreamExt::next` future, for example in `select!`, doesn't lose an item: the
call stays in flight, and the next poll returns its result. For blocking use,
`blocking_iter()` returns an `Iterator`. The streams don't implement `Iterator`
themselves, because `.next()` would be ambiguous when `StreamExt` is in scope.

## Requirements

- macOS 26 on Apple silicon, and Xcode 26 to build. On macOS, the build script
  rejects any host or target other than `aarch64-apple-darwin`.
- Network access on the first build. The build script compiles the bundled
  Swift package, and SwiftPM fetches Containerization and its dependencies at
  the versions pinned in the bundled `Package.resolved`.

The crate compiles on other platforms, where every call into Swift returns
`Error::Unavailable`. Constructors implemented in Rust, such as
`IPv4Address::new` and `Descriptor::new`, work on every platform.

## Codesigning

**A binary that uses this crate must have the
`com.apple.security.virtualization` entitlement.** Without it,
Virtualization.framework refuses to start a VM and `LinuxContainer::create`
fails.

Rebuilding a binary discards its signature, so sign it after every build. Use
the `containerization.entitlements` file that ships with this crate, or a copy
of it:

```sh
cargo build --release
codesign --force --sign - --entitlements containerization.entitlements \
  target/release/your-binary
```

An ad hoc signature (`--sign -`) grants the entitlement, but its code identity
changes on every rebuild. macOS then repeats any prompt tied to that identity,
such as the one for Keychain access. Sign with a development identity to keep
it stable.

## Linking

This crate links the Swift runtime dynamically as
`@rpath/libswift_Concurrency.dylib`. Every binary that links the crate,
including your test binaries, needs `/usr/lib/swift` in its rpath. Without it,
the binary builds, but dyld fails to load the library at launch.

A build script's linker arguments apply only to its own package, so set the
rpath in your `.cargo/config.toml`, where it applies to every target:

```toml
[target.'cfg(target_os = "macos")']
rustflags = ["-C", "link-arg=-Wl,-rpath,/usr/lib/swift"]
```

## Modules

- `containerization`
  - `image`: `ImageStore`, `Image`, `image::Description`, `InitImage`,
    `KernelImage`, `EXT4Unpacker`.
  - `vm`: `Kernel`, `SystemPlatform`, `VMConfiguration`, `VMResources`,
    `BootLog`, `VZVirtualMachineManager`, `VZVirtualMachineInstance`,
    `Vminitd`, `VsockListener`.
  - `network`: `VmnetNetwork`, `NATInterface`, `Interface`, `DNS`, `Hosts`.
  - `container`: `ContainerManager`, `LinuxContainer`, `LinuxPod`, `Mount`,
    and their configuration types, such as `linux_container::Configuration`.
  - `process`: `LinuxProcess`, `LinuxProcessConfiguration`, `Signal`,
    `LinuxCapabilities`, `ExitStatus`.
- `containerization_oci`
  - `content`: `LocalContentStore`, `Content`, `ContentWriter`.
  - `image`: `Descriptor`, `Platform`, `Reference`, `Manifest`.
  - `client`: `RegistryClient`, `Authentication`, `KeychainHelper`.
  - `runtime`: `Spec` and its nested types, `Bundle`, `State`, `User`.
- `containerization_archive`: `ArchiveReader`, `ArchiveWriter`, `WriteEntry`,
  and the archive formats and filters.
- `containerization_error`: `ContainerizationError` and its `Code`, which
  `Error::is_code` checks.
- `containerization_ext4`: `ext4::Formatter`, `ext4::EXT4Reader`,
  `ext4::SuperBlock`, `ext4::Inode`, `ext4::JournalConfig`,
  `FileTimestamps`.
- `containerization_extras`: `InterfaceAddress`, `LinkRoute`, `DefaultRoute`,
  `ProgressEvent`, `ProgressHandler` and `proxy_utils`.
  - `address`: `IPv4Address`, `IPv6Address`, `IPAddress`, `Prefix`, `CIDRv4`,
    `CIDRv6`, `CIDR`, `MACAddress`.
- `containerization_io`: `ReadStream`.
- `containerization_os`: `Terminal`, `sysctl`, `file`, `file_descriptor_ops`
  and `keychain::KeychainQuery`.
  - `linux`: `CapabilityName`, `CapabilitySet`, `ProcNetSnmp`, `binfmt`.
- `cloud_hypervisor`
  - `device`: `DiskConfig` and `ImageType`, which describe the disk returned by
    `Mount::ch_disk_config`.
- `containerization_test_support`: `NBDServer`, a network block device server
  for tests.

## Differences from Swift

- **Default arguments.** A function with two or more defaulted arguments takes
  an options struct whose `Default` matches Swift's defaults, such as
  `container::container_manager::CreateOptions` for `ContainerManager.create`.
  The struct is named after the type for an initializer
  (`ContainerManagerOptions`), and after the Rust method otherwise
  (`CreateWithRootfsOptions`). A single defaulted argument is a plain
  parameter, and the method's docs state Swift's default.
- **Overloads.** One overload keeps the Swift name. The others are named after
  the argument label that distinguishes them:
  `ContainerManager.create(_:image:rootfs:...)` is `create_with_rootfs`, and
  `ImageStore(path:contentStore:)` is `ImageStore::with_content_store`. An
  overload that differs only in taking a closure ends in `_with`, such as
  `LinuxContainer::exec_with`.
- **Process I/O.** `stdin`, `stdout` and `stderr` are file descriptors instead
  of `ReaderStream`s and `Writer`s. Swift duplicates them on the future's first
  poll. The caller keeps ownership of the originals and closes them.
- **Closures.** Swift calls closures on its own threads, so configuration
  closures, the body of `LocalContentStore::ingest` and `ProgressHandler`s must
  be `Send + 'static`, and `ProgressHandler`s must also be `Sync`. Swift awaits
  `ingest` bodies and progress handlers, which run outside its cooperative
  thread pool and may block on a future. Configuration closures run on the pool
  and must not. Each method documents whether its closure may call back into
  this crate.
- **Throwing closures.** Configuration closures return `Result<(), Error>`,
  because Swift's can throw. The method returns the closure's error. Create one
  with `Error::failed(...)`.
- **Decoding content.** `Content.decode()` isn't bound, because it is generic
  over Swift's `Decodable`. Decode the bytes returned by `Content::data`
  instead.
- **Addresses and platforms.** Swift parses, formats and classifies addresses,
  so methods such as `description` and `is_loopback` return a `Result`, and the
  types don't implement `Display`. `PartialOrd` for addresses and `PartialEq`
  for `Platform` also call Swift, and panic off macOS.
- **Validated types.** Swift's initializers validate or normalize `Prefix`,
  `CIDRv4`, `CIDRv6` and `MACAddress`, so their fields are private and have
  getters.

## OCI runtimes

A container can run under an OCI runtime, optionally with a seccomp profile.
Swift rejects a seccomp profile without an OCI runtime path, and the runtime
must be in the init image. Apple's published init image doesn't include `runc`,
so to use it, build an init image that does. Otherwise the container fails to
start.

## Versioning

The init image's `vminitd` must match the Containerization release that this
crate builds against (0.61.0, pinned in `swift/Package.swift`). They share a
protocol, and a mismatch fails at runtime, not at build time. As in
Containerization, the caller chooses the kernel and the init image.

The `versions` module identifies the releases to use. `INIT_IMAGE` is the init
image that Apple publishes for the pinned release. `KERNEL_ARCHIVE_URL` is the
Kata Containers archive that Containerization's Makefile downloads its kernel
from, `KERNEL_ARCHIVE_SHA256` is the archive's SHA256 digest, and
`KERNEL_IN_ARCHIVE` is the kernel's path in the archive.

## Development

Development requires Xcode 26 and a few other tools. The `Brewfile` installs
[medic], and `medic doctor` checks for the rest: the Rust toolchain pinned in
`rust-toolchain.toml`, `cargo-nextest`, `cargo-audit`, `cargo-outdated`, and
the `aarch64-unknown-linux-gnu` target, which is used to verify that the crate
compiles off macOS. `bin/dev/test-integration` also requires `python3`, and the
Swift scripts require the `swift-format` that ships with Xcode.

`medic audit` runs the checks, lints and formatters. `medic test` runs the unit
tests with nextest, and the doctests with `cargo test --doc`, because nextest
doesn't support them.

If `DEVELOPMENT_TEAM` is set to an Apple developer team ID, `bin/dev/sign`
signs test binaries with that team's identity instead of ad hoc. An ad hoc
signature changes on every build, so the keychain prompts for access again
after each one.

## Testing

`cargo nextest run` runs the unit tests, including those that compare Rust's
constants, defaults and struct layouts with Swift's.

The suites in `tests/` call the real framework. They require the `integration`
feature and run through `bin/dev/test-integration`. Some only read values from
Swift, while others boot VMs. The script signs each test binary with
`containerization.entitlements`, because macOS checks the entitlement of the
calling process. Always run the suites through the script: if cargo rebuilds a
test binary afterwards, the binary loses its entitlement and can't start a VM.

The suites share an image store at `~/.cache/containerization-framework-tests`.
It persists between runs and can be deleted at any time. Before the tests that
boot a VM, nextest runs `bin/dev/prepare-integration` as a setup script, which
downloads the kernel into the store. The tests pull the init image and
`alpine:3` themselves, so the first run needs network access. The registry
tests always connect to Docker Hub.

Two tests open Containerization's default image store, which creates
`~/Library/Application Support/com.apple.containerization` if it is missing.
The keychain and registry tests add items to the login keychain and then remove
them, so macOS may prompt for keychain access. With `DEVELOPMENT_TEAM` set, the
granted access persists across builds. If the process lacks the vmnet
entitlement, the tests that need a vmnet network print a message and pass
without checking anything.

## License

MIT. Containerization is licensed under Apache-2.0. It is fetched at build time
rather than vendored.

[Containerization]: https://github.com/apple/containerization
[medic]: https://github.com/synchronal/medic-rs
