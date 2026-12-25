//! swift-bridge declarations of the Swift types used from Rust, and of the Rust
//! types that Swift reads and populates.
//!
//! swift-bridge's parser rejects a `cfg` on the bridge module, so `mod bridge`
//! in `lib.rs` is gated instead.
//!
//! Containerization's objects are exposed as opaque Swift classes, prefixed
//! `Cz` to avoid shadowing the types they wrap. A throwing method returns a
//! `CzResult` containing its value or its error, because a `Result<_, String>`
//! returned from Swift miscompiles in swift-bridge 0.1.59 with most argument
//! and value types.
//!
//! Value types are exposed as opaque Rust types, prefixed `Rust` to avoid
//! colliding with Containerization's `Mount`, `User`, etc. Swift reads them
//! through the getters in `accessors`. To return one, it populates a value
//! passed in from Rust, using the setters there. They aren't shared structs
//! because swift-bridge can't put a struct containing a `String` in a `Vec`
//! (declined upstream, swift-bridge#305).
//!
//! Comments inside a bridge module are plain `//`, because swift-bridge can't
//! parse doc comments there.
//!
//! The bridge is split into several `#[swift_bridge::bridge]` modules, each
//! parsed by `build.rs`. This one declares the shared enums, every Swift type,
//! and the Rust types that contain Swift objects. The Swift types must share a
//! module: swift-bridge 0.1.59 ignores `already_declared` on a Swift type, so a
//! second module would emit its Rust struct and Swift release shim again.
//!
//! The other Rust types are declared in sibling modules, and re-declared here
//! as `already_declared` where a Swift function takes them. Siblings re-declare
//! this module's enums the same way, and import each one with `use`, because
//! swift-bridge resolves an `already_declared` type as `super::`.

mod accessors;
mod addresses;
mod archive;
mod callbacks;
mod container;
mod ext4;
mod images;
mod network;
mod spec;
mod vm;

use crate::containerization::container::Mount as RustMount;
use crate::containerization::container::container_manager::CreateOptions as RustCreateOptions;
use crate::containerization::container::container_manager::CreateWithRootfsOptions as RustRootfsCreateOptions;
use crate::containerization::container::linux_container::Configuration as RustLinuxContainerConfiguration;
use crate::containerization::container::linux_pod::Configuration as RustPodConfiguration;
use crate::containerization::container::linux_pod::ContainerConfiguration as RustPodContainerConfiguration;
use crate::containerization::container::linux_pod::PodVolume as RustPodVolume;
use crate::containerization::image::Description as RustImageDescription;
use crate::containerization::image::EXT4Unpacker as RustExt4Unpacker;
use crate::containerization::network::DNS as RustDns;
use crate::containerization::network::Hosts as RustHosts;
use crate::containerization::network::NATInterface as RustNatInterface;
use crate::containerization::network::hosts::Entry as RustHostsEntry;
use crate::containerization::process::LinuxCapabilities as RustLinuxCapabilities;
use crate::containerization::process::LinuxProcessConfiguration as RustLinuxProcessConfiguration;
use crate::containerization::process::LinuxRLimit as RustLinuxRLimit;
use crate::containerization::vm::AttachedFilesystem as RustAttachedFilesystem;
use crate::containerization::vm::BootLog as RustBootLog;
use crate::containerization::vm::Kernel as RustKernel;
use crate::containerization::vm::SystemPlatform as RustSystemPlatform;
use crate::containerization::vm::VMConfiguration as RustVmConfiguration;
use crate::containerization_archive::ArchiveWriterConfiguration as RustArchiveWriterConfiguration;
use crate::containerization_ext4::ext4::formatter::FormatterOptions as RustFormatterOptions;
use crate::containerization_extras::DefaultRoute as RustDefaultRoute;
use crate::containerization_extras::InterfaceAddress as RustInterfaceAddress;
use crate::containerization_extras::LinkRoute as RustLinkRoute;
use crate::containerization_extras::address::IPAddress as RustIpAddress;
use crate::containerization_extras::address::IPv6Address as RustIPv6Address;
use crate::containerization_oci::image::Descriptor as RustDescriptor;
use crate::containerization_oci::image::ImageConfig as RustImageConfig;
use crate::containerization_oci::image::Index as RustIndex;
use crate::containerization_oci::image::Platform as RustPlatform;
use crate::containerization_oci::runtime::Hook as RustHook;
use crate::containerization_oci::runtime::LinuxCapabilities as RustOciLinuxCapabilities;
use crate::containerization_oci::runtime::LinuxSeccomp as RustLinuxSeccomp;
use crate::containerization_oci::runtime::Mount as RustOciMount;
use crate::containerization_oci::runtime::Process as RustProcess;
use crate::containerization_oci::runtime::Spec as RustSpec;
use crate::containerization_os::linux::binfmt::Entry as RustBinfmtEntry;
use crate::platform::ConfigureContainer as RustConfigureContainer;
use crate::platform::ConfigurePod as RustConfigurePod;
use crate::platform::ConfigurePodContainer as RustConfigurePodContainer;
use crate::platform::ConfigureProcess as RustConfigureProcess;
use crate::platform::Enumerate as RustEnumerate;
use crate::platform::Ingest as RustIngest;
use crate::platform::OnMetadata as RustOnMetadata;
use crate::platform::Progress as RustProgressHandler;
use crate::platform::WithDescriptor as RustWithDescriptor;
use crate::task::Completion as RustCompletion;

#[swift_bridge::bridge]
pub(crate) mod ffi {
  // `Mount.RuntimeOptions`, without associated values. Its `any` case is
  // `Generic`, because `Any` is a Swift keyword.
  enum RuntimeOptionsKind {
    Virtioblk,
    Virtiofs,
    Shared,
    Generic,
  }

  // `UnixSocketConfiguration.Direction`.
  enum SocketDirection {
    Into,
    OutOf,
  }

  // `SeccompProfile`, without associated values.
  enum SeccompProfileKind {
    Unconfined,
    Default,
    Profile,
  }

  // The kind of destination a `BootLog` writes to.
  enum BootLogKind {
    File,
    FileHandle,
  }

  // `LinuxRLimit.Kind`.
  enum RlimitKind {
    AddressSpace,
    CoreFileSize,
    CpuTime,
    DataSize,
    FileSize,
    Locks,
    LockedMemory,
    MessageQueue,
    Nice,
    OpenFiles,
    NumberOfProcesses,
    ResidentSetSize,
    RealtimePriority,
    RealtimeTimeout,
    SignalsPending,
    StackSize,
  }

  // The sets of `LinuxCapabilities`.
  enum CapabilitySet {
    Bounding,
    Effective,
    Inheritable,
    Permitted,
    Ambient,
  }

  // `ProgressEvent`, without associated values. The variants omit the `add`
  // prefix of Swift's cases to satisfy Clippy's `enum_variant_names`.
  enum ProgressEventKind {
    Items,
    TotalItems,
    Size,
    TotalSize,
  }

  // `EXT4.JournalConfig.JournalMode`.
  enum JournalModeKind {
    Writeback,
    Ordered,
    Journal,
  }

  // `Options`, without associated values, and with a variant for each kind of
  // `compression`.
  enum ArchiveOptionsKind {
    CompressionLevel,
    CompressionStore,
    CompressionDeflate,
    Xattrformat,
  }

  // The lists of `Hooks`.
  enum HooksProperty {
    Prestart,
    CreateRuntime,
    CreateContainer,
    StartContainer,
    Poststart,
    Poststop,
  }

  // The throttle lists of `LinuxBlockIO`.
  enum ThrottleProperty {
    ReadBps,
    WriteBps,
    ReadIops,
    WriteIops,
  }

  // swift-log's `Logger.Level`.
  enum LogLevel {
    Trace,
    Debug,
    Info,
    Notice,
    Warning,
    Error,
    Critical,
  }

  // `Hosts.Entry`'s static constructors.
  enum HostsEntryName {
    LocalHostIpv4,
    LocalHostIpv6,
    Ipv6LocalNet,
    Ipv6MulticastPrefix,
    Ipv6AllNodes,
    Ipv6AllRouters,
  }

  // `CopyRequest.Direction`, without its `UNRECOGNIZED` case.
  enum CopyDirection {
    CopyIn,
    CopyOut,
  }

  // `FilesystemOperation`.
  enum FilesystemOperationKind {
    Freeze,
    Thaw,
    Trim,
  }

  // `FileDescriptorOps.EntryType`.
  enum FileDescriptorOpsEntryType {
    Regular,
    Directory,
    Symlink,
    Other,
  }

  // `FileDescriptorOps.SymlinkPolicy`.
  enum FileDescriptorOpsSymlinkPolicy {
    Refuse,
    FollowBeneath,
  }

  // `FileDescriptorOps.Error`, without associated values.
  enum FileDescriptorOpsErrorKind {
    InvalidRelativePath,
    InvalidPathComponent,
    CannotFollowSymlink,
    NotFound,
    AlreadyExists,
    Conflict,
    SystemError,
  }

  // `VolumeSubpath.Error`, without associated values.
  enum VolumeSubpathErrorKind {
    Invalid,
    Missing,
    NotBind,
    Resolve,
  }

  // The Swift type of a thrown error, named after the variants of
  // `error::SwiftError`.
  enum ErrorType {
    Containerization,
    FileDescriptorOps,
    VolumeSubpath,
    RegistryClient,
    Archive,
    LibArchive,
    EXT4,
    PathIO,
    Formatter,
    FileXattrsState,
    Unpack,
    Address,
    CIDR,
    BasicAuthentication,
    KeychainHelper,
    KeychainQuery,
    ReadStream,
    File,
    Terminal,
    Signal,
    CapabilityParsing,
    Allocator,
    UnixType,
    Socket,
    POSIX,
    Other,
  }

  // `AllocatorError`, without associated values.
  enum AllocatorErrorKind {
    AllocatorDisabled,
    AllocatorFull,
    AlreadyAllocated,
    InvalidAddress,
    InvalidArgument,
    InvalidIndex,
    NotAllocated,
    RangeExceeded,
  }

  // `SocketError`, without associated values.
  enum SocketErrorKind {
    Closed,
    AcceptStreamExists,
    InvalidOperationOnSocket,
    MissingBaseAddress,
    WithErrno,
    InvalidFileDescriptor,
  }

  // `AddressError`'s static properties.
  enum AddressErrorKind {
    UnableToParse,
    InvalidZoneIdentifier,
    InvalidIPv4SuffixInIPv6Address,
    MultipleEllipsis,
    InvalidHexGroup,
    MalformedAddress,
    IncompleteAddress,
  }

  // `CIDR.Error`, without associated values.
  enum CIDRErrorKind {
    InvalidCIDR,
    InvalidAddressRange,
  }

  // `KeychainHelper.Error`, without associated values.
  enum KeychainHelperErrorKind {
    KeyNotFound,
    InvalidInput,
    QueryError,
  }

  // `KeychainQuery.Error`, without associated values.
  enum KeychainQueryErrorKind {
    UnhandledError,
    UnexpectedDataFetched,
    KeyNotPresent,
    InvalidPasswordConversion,
  }

  // `ReadStream.Error`, without associated values.
  enum ReadStreamErrorKind {
    FailedToCreateStream,
    NoSuchFileOrDirectory,
  }

  // `CapabilityParsingError`, without associated values.
  enum CapabilityParsingErrorKind {
    InvalidCapabilitySet,
    InvalidCapabilityName,
  }

  // `EXT4.Error`, without associated values.
  enum EXT4ErrorKind {
    NotFound,
    CouldNotReadSuperBlock,
    InvalidSuperBlock,
    DeepExtentsUnimplemented,
    InvalidExtents,
    InvalidXattrEntry,
    CouldNotReadBlock,
    InvalidPathEncoding,
    CouldNotReadInode,
    CouldNotReadGroup,
  }

  // `EXT4.PathIOError`, without associated values.
  enum PathIOErrorKind {
    NotFound,
    NotAFile,
    IsDirectory,
    NotADirectory,
    SymlinkLoop,
    InvalidPath,
  }

  // `EXT4.Formatter.Error`, without associated values.
  enum FormatterErrorKind {
    NotDirectory,
    NotFile,
    NotFound,
    AlreadyExists,
    UnsupportedFiletype,
    MaximumLinksExceeded,
    FileTooBig,
    InvalidLink,
    InvalidName,
    NoSpaceForTrailingDEntry,
    InsufficientSpaceForGroupDescriptorBlocks,
    CannotCreateHardlinksToDirTarget,
    CannotTruncateFile,
    CannotCreateSparseFile,
    CannotResizeFS,
    InternalInconsistency,
    InvalidBlockSize,
    JournalTooSmall,
    JournalTooLarge,
  }

  // `EXT4.FileXattrsState.Error`, without associated values.
  enum FileXattrsStateErrorKind {
    InsufficientSpace,
    MalformedXattrBuffer,
    ConvertAsciiString,
    NonAsciiXattrName,
    MissingXAttrHeader,
    InvalidXAttr,
  }

  // `UnpackError`, without associated values.
  enum UnpackErrorKind {
    InvalidName,
    CircularLinks,
    PathTraversal,
  }

  // `RegistryClient.Error`, without associated values.
  enum RegistryClientErrorKind {
    InvalidStatus,
    InsecureCredentialExchange,
  }

  // `ArchiveError`, without associated values.
  enum ArchiveErrorKind {
    UnableToCreateArchive,
    NoUnderlyingArchive,
    NoArchiveInCallback,
    NoDelegateConfigured,
    DelegateFreedBeforeCallback,
    UnableToSetFormat,
    UnableToAddFilter,
    UnableToWriteEntryHeader,
    UnableToWriteData,
    UnableToCloseArchive,
    UnableToOpenArchive,
    UnableToSetOption,
    FailedToSetLocale,
    FailedToGetProperty,
    FailedToDetectFilter,
    FailedToDetectFormat,
    FailedToExtractArchive,
    FailedToCreateArchive,
    InvalidBaseAddressArchiveWrite,
  }

  // `ContainerizationError.Code`.
  enum ContainerizationErrorCode {
    Unknown,
    InvalidArgument,
    InternalError,
    Exists,
    NotFound,
    Cancelled,
    InvalidState,
    Empty,
    Timeout,
    Unsupported,
    Interrupted,
  }

  // vmnet's `operating_modes_t`.
  enum VmnetMode {
    Shared,
    Host,
    Bridged,
  }

  // The concrete type of an `Interface`.
  enum InterfaceType {
    Nat,
    Vmnet,
  }

  // `VirtualMachineInstanceState`.
  enum InstanceState {
    Starting,
    Running,
    Stopped,
    Stopping,
    Unknown,
  }

  // `VirtiofsLayout`.
  enum VirtiofsLayoutKind {
    Unified,
    PerTag,
  }

  // `LinuxPod.PodVolume.Source`, without associated values.
  enum PodVolumeSourceKind {
    Nbd,
    DiskImage,
    Tmpfs,
    Virtiofs,
  }

  extern "Rust" {
    // Declared in sibling modules. The Swift functions below take them, or the
    // configurations here contain them.
    #[swift_bridge(already_declared)]
    type RustIPv6Address;
    #[swift_bridge(already_declared)]
    type RustIpAddress;
    #[swift_bridge(already_declared)]
    type RustPlatform;
    #[swift_bridge(already_declared)]
    type RustDescriptor;
    #[swift_bridge(already_declared)]
    type RustIndex;
    #[swift_bridge(already_declared)]
    type RustImageDescription;
    #[swift_bridge(already_declared)]
    type RustImageConfig;
    #[swift_bridge(already_declared)]
    type RustExt4Unpacker;
    #[swift_bridge(already_declared)]
    type RustFormatterOptions;
    #[swift_bridge(already_declared)]
    type RustArchiveWriterConfiguration;
    #[swift_bridge(already_declared)]
    type RustNatInterface;
    #[swift_bridge(already_declared)]
    type RustDns;
    #[swift_bridge(already_declared)]
    type RustHostsEntry;
    #[swift_bridge(already_declared)]
    type RustHosts;
    #[swift_bridge(already_declared)]
    type RustRootfsCreateOptions;
    #[swift_bridge(already_declared)]
    type RustMount;
    #[swift_bridge(already_declared)]
    type RustLinuxCapabilities;
    #[swift_bridge(already_declared)]
    type RustLinuxProcessConfiguration;
    #[swift_bridge(already_declared)]
    type RustCreateOptions;
    #[swift_bridge(already_declared)]
    type RustLinuxRLimit;
    #[swift_bridge(already_declared)]
    type RustBootLog;
    #[swift_bridge(already_declared)]
    type RustPodVolume;
    #[swift_bridge(already_declared)]
    type RustAttachedFilesystem;
    #[swift_bridge(already_declared)]
    type RustSystemPlatform;
    #[swift_bridge(already_declared)]
    type RustKernel;
    #[swift_bridge(already_declared)]
    type RustSpec;
    #[swift_bridge(already_declared)]
    type RustOciMount;
    #[swift_bridge(already_declared)]
    type RustInterfaceAddress;
    #[swift_bridge(already_declared)]
    type RustLinkRoute;
    #[swift_bridge(already_declared)]
    type RustDefaultRoute;
    #[swift_bridge(already_declared)]
    type RustBinfmtEntry;
    #[swift_bridge(already_declared)]
    type RustProcess;
    #[swift_bridge(already_declared)]
    type RustOciLinuxCapabilities;
    #[swift_bridge(already_declared)]
    type RustHook;
    #[swift_bridge(already_declared)]
    type RustLinuxSeccomp;
    #[swift_bridge(already_declared)]
    type RustConfigureContainer;
    #[swift_bridge(already_declared)]
    type RustConfigureProcess;
    #[swift_bridge(already_declared)]
    type RustConfigurePod;
    #[swift_bridge(already_declared)]
    type RustConfigurePodContainer;
    #[swift_bridge(already_declared)]
    type RustOnMetadata;
    #[swift_bridge(already_declared)]
    type RustProgressHandler;
    #[swift_bridge(already_declared)]
    type RustWithDescriptor;
    #[swift_bridge(already_declared)]
    type RustEnumerate;
    #[swift_bridge(already_declared)]
    type RustIngest;

    // An async call's completion. Swift calls it once, from the task, with
    // the call's result. It is declared here because it takes a Swift type.
    type RustCompletion;
    fn call(self: &RustCompletion, result: CzResult);

    // The configurations that contain Swift objects are declared here because
    // swift-bridge can't declare a Swift type in a second module.
    type RustLinuxContainerConfiguration;
    #[swift_bridge(swift_name = "processMut")]
    fn process_mut(self: &mut RustLinuxContainerConfiguration) -> &mut RustLinuxProcessConfiguration;
    #[swift_bridge(swift_name = "setCpus")]
    fn set_cpus(self: &mut RustLinuxContainerConfiguration, cpus: u32);
    #[swift_bridge(swift_name = "setMemoryInBytes")]
    fn set_memory_in_bytes(self: &mut RustLinuxContainerConfiguration, memory_in_bytes: u64);
    #[swift_bridge(swift_name = "setHostname")]
    fn set_hostname(self: &mut RustLinuxContainerConfiguration, hostname: Option<String>);
    #[swift_bridge(swift_name = "setMaskedPaths")]
    fn set_masked_paths(self: &mut RustLinuxContainerConfiguration, masked_paths: Vec<String>);
    #[swift_bridge(swift_name = "setReadonlyPaths")]
    fn set_readonly_paths(self: &mut RustLinuxContainerConfiguration, readonly_paths: Vec<String>);
    #[swift_bridge(swift_name = "setVirtualization")]
    fn set_virtualization(self: &mut RustLinuxContainerConfiguration, virtualization: bool);
    #[swift_bridge(swift_name = "setOciRuntimePath")]
    fn set_oci_runtime_path(self: &mut RustLinuxContainerConfiguration, oci_runtime_path: Option<String>);
    #[swift_bridge(swift_name = "setUseInit")]
    fn set_use_init(self: &mut RustLinuxContainerConfiguration, use_init: bool);
    #[swift_bridge(swift_name = "clearSysctl")]
    fn clear_sysctl(self: &mut RustLinuxContainerConfiguration);
    #[swift_bridge(swift_name = "clearUnified")]
    fn clear_unified(self: &mut RustLinuxContainerConfiguration);
    #[swift_bridge(swift_name = "clearInterfaces")]
    fn clear_interfaces(self: &mut RustLinuxContainerConfiguration);
    #[swift_bridge(swift_name = "clearSockets")]
    fn clear_sockets(self: &mut RustLinuxContainerConfiguration);
    #[swift_bridge(swift_name = "clearMounts")]
    fn clear_mounts(self: &mut RustLinuxContainerConfiguration);
    #[swift_bridge(swift_name = "clearDns")]
    fn clear_dns(self: &mut RustLinuxContainerConfiguration);
    #[swift_bridge(swift_name = "clearHosts")]
    fn clear_hosts(self: &mut RustLinuxContainerConfiguration);
    #[swift_bridge(swift_name = "clearBootLog")]
    fn clear_boot_log(self: &mut RustLinuxContainerConfiguration);
    #[swift_bridge(swift_name = "insertSysctl")]
    fn insert_sysctl(self: &mut RustLinuxContainerConfiguration, key: String, value: String);
    #[swift_bridge(swift_name = "insertUnified")]
    fn insert_unified(self: &mut RustLinuxContainerConfiguration, key: String, value: String);
    #[swift_bridge(swift_name = "pushInterface")]
    fn push_interface(
      self: &mut RustLinuxContainerConfiguration,
      ipv4_address: u32,
      ipv4_prefix: u8,
      ipv4_gateway: Option<u32>,
      mac_address: Option<u64>,
      mtu: u32,
    );
    #[swift_bridge(swift_name = "setInterfaceIpv6Address")]
    fn set_interface_ipv6_address(
      self: &mut RustLinuxContainerConfiguration,
      high: u64,
      low: u64,
      zone: Option<String>,
      prefix: u8,
    );
    #[swift_bridge(swift_name = "setInterfaceIpv6Gateway")]
    fn set_interface_ipv6_gateway(
      self: &mut RustLinuxContainerConfiguration,
      high: u64,
      low: u64,
      zone: Option<String>,
    );
    #[swift_bridge(swift_name = "pushVmnetInterface")]
    fn push_vmnet_interface(self: &mut RustLinuxContainerConfiguration, interface: CzVmnetInterface);
    #[swift_bridge(swift_name = "pushSocket")]
    fn push_socket(self: &mut RustLinuxContainerConfiguration, socket: CzUnixSocketConfiguration);
    #[swift_bridge(swift_name = "pushMount")]
    fn push_mount(
      self: &mut RustLinuxContainerConfiguration,
      mount_type: String,
      source: String,
      destination: String,
      options: Vec<String>,
      kind: RuntimeOptionsKind,
      runtime_options: Vec<String>,
    );
    #[swift_bridge(swift_name = "setDns")]
    fn set_dns(
      self: &mut RustLinuxContainerConfiguration,
      nameservers: Vec<String>,
      domain: Option<String>,
      search_domains: Vec<String>,
      options: Vec<String>,
    );
    #[swift_bridge(swift_name = "setHosts")]
    fn set_hosts(self: &mut RustLinuxContainerConfiguration, comment: Option<String>);
    #[swift_bridge(swift_name = "pushHostsEntry")]
    fn push_hosts_entry(
      self: &mut RustLinuxContainerConfiguration,
      ip_address: String,
      hostnames: Vec<String>,
      comment: Option<String>,
    );
    #[swift_bridge(swift_name = "setBootLogFile")]
    fn set_boot_log_file(self: &mut RustLinuxContainerConfiguration, path: String, append: bool);
    #[swift_bridge(swift_name = "setBootLogFileHandle")]
    fn set_boot_log_file_handle(self: &mut RustLinuxContainerConfiguration, descriptor: i32);
    #[swift_bridge(swift_name = "setSeccompProfile")]
    fn set_seccomp_profile(self: &mut RustLinuxContainerConfiguration, kind: SeccompProfileKind, profile: CzResult);
    fn process(self: &RustLinuxContainerConfiguration) -> &RustLinuxProcessConfiguration;
    fn cpus(self: &RustLinuxContainerConfiguration) -> u32;
    #[swift_bridge(swift_name = "memoryInBytes")]
    fn memory_in_bytes(self: &RustLinuxContainerConfiguration) -> u64;
    fn hostname(self: &RustLinuxContainerConfiguration) -> Option<&str>;
    #[swift_bridge(swift_name = "sysctlLen")]
    fn sysctl_len(self: &RustLinuxContainerConfiguration) -> usize;
    #[swift_bridge(swift_name = "sysctlKeyAt")]
    fn sysctl_key_at(self: &RustLinuxContainerConfiguration, index: usize) -> &str;
    #[swift_bridge(swift_name = "sysctlValueAt")]
    fn sysctl_value_at(self: &RustLinuxContainerConfiguration, index: usize) -> &str;
    #[swift_bridge(swift_name = "interfacesLen")]
    fn interfaces_len(self: &RustLinuxContainerConfiguration) -> usize;
    #[swift_bridge(swift_name = "interfaceTypeAt")]
    fn interface_type_at(self: &RustLinuxContainerConfiguration, index: usize) -> InterfaceType;
    #[swift_bridge(swift_name = "natInterfaceAt")]
    fn nat_interface_at(self: &RustLinuxContainerConfiguration, index: usize) -> &RustNatInterface;
    #[swift_bridge(swift_name = "vmnetInterfaceAt")]
    fn vmnet_interface_at(self: &RustLinuxContainerConfiguration, index: usize) -> CzVmnetInterface;
    #[swift_bridge(swift_name = "socketsLen")]
    fn sockets_len(self: &RustLinuxContainerConfiguration) -> usize;
    #[swift_bridge(swift_name = "socketsAt")]
    fn sockets_at(self: &RustLinuxContainerConfiguration, index: usize) -> CzUnixSocketConfiguration;
    #[swift_bridge(swift_name = "mountsLen")]
    fn mounts_len(self: &RustLinuxContainerConfiguration) -> usize;
    #[swift_bridge(swift_name = "mountsAt")]
    fn mounts_at(self: &RustLinuxContainerConfiguration, index: usize) -> &RustMount;
    #[swift_bridge(swift_name = "maskedPathsLen")]
    fn masked_paths_len(self: &RustLinuxContainerConfiguration) -> usize;
    #[swift_bridge(swift_name = "maskedPathsAt")]
    fn masked_paths_at(self: &RustLinuxContainerConfiguration, index: usize) -> &str;
    #[swift_bridge(swift_name = "readonlyPathsLen")]
    fn readonly_paths_len(self: &RustLinuxContainerConfiguration) -> usize;
    #[swift_bridge(swift_name = "readonlyPathsAt")]
    fn readonly_paths_at(self: &RustLinuxContainerConfiguration, index: usize) -> &str;
    #[swift_bridge(swift_name = "hasDns")]
    fn has_dns(self: &RustLinuxContainerConfiguration) -> bool;
    fn dns(self: &RustLinuxContainerConfiguration) -> &RustDns;
    #[swift_bridge(swift_name = "hasHosts")]
    fn has_hosts(self: &RustLinuxContainerConfiguration) -> bool;
    fn hosts(self: &RustLinuxContainerConfiguration) -> &RustHosts;
    fn virtualization(self: &RustLinuxContainerConfiguration) -> bool;
    #[swift_bridge(swift_name = "hasBootLog")]
    fn has_boot_log(self: &RustLinuxContainerConfiguration) -> bool;
    #[swift_bridge(swift_name = "bootLog")]
    fn boot_log(self: &RustLinuxContainerConfiguration) -> &RustBootLog;
    #[swift_bridge(swift_name = "ociRuntimePath")]
    fn oci_runtime_path(self: &RustLinuxContainerConfiguration) -> Option<&str>;
    #[swift_bridge(swift_name = "seccompProfileKind")]
    fn seccomp_profile_kind(self: &RustLinuxContainerConfiguration) -> SeccompProfileKind;
    #[swift_bridge(swift_name = "seccompProfile")]
    fn seccomp_profile(self: &RustLinuxContainerConfiguration) -> &RustLinuxSeccomp;
    #[swift_bridge(swift_name = "useInit")]
    fn use_init(self: &RustLinuxContainerConfiguration) -> bool;
    #[swift_bridge(swift_name = "unifiedLen")]
    fn unified_len(self: &RustLinuxContainerConfiguration) -> usize;
    #[swift_bridge(swift_name = "unifiedKeyAt")]
    fn unified_key_at(self: &RustLinuxContainerConfiguration, index: usize) -> &str;
    #[swift_bridge(swift_name = "unifiedValueAt")]
    fn unified_value_at(self: &RustLinuxContainerConfiguration, index: usize) -> &str;

    // `mountsByID` is a map of lists. It is read as the map's length, the key
    // at an index, and the length and mounts of the list at that index.
    type RustVmConfiguration;
    fn cpus(self: &RustVmConfiguration) -> u32;
    #[swift_bridge(swift_name = "memoryInBytes")]
    fn memory_in_bytes(self: &RustVmConfiguration) -> u64;
    #[swift_bridge(swift_name = "interfacesLen")]
    fn interfaces_len(self: &RustVmConfiguration) -> usize;
    #[swift_bridge(swift_name = "interfaceTypeAt")]
    fn interface_type_at(self: &RustVmConfiguration, index: usize) -> InterfaceType;
    #[swift_bridge(swift_name = "natInterfaceAt")]
    fn nat_interface_at(self: &RustVmConfiguration, index: usize) -> &RustNatInterface;
    #[swift_bridge(swift_name = "vmnetInterfaceAt")]
    fn vmnet_interface_at(self: &RustVmConfiguration, index: usize) -> CzVmnetInterface;
    #[swift_bridge(swift_name = "mountsByIdLen")]
    fn mounts_by_id_len(self: &RustVmConfiguration) -> usize;
    #[swift_bridge(swift_name = "mountsByIdKeyAt")]
    fn mounts_by_id_key_at(self: &RustVmConfiguration, index: usize) -> &str;
    #[swift_bridge(swift_name = "mountsByIdMountsLen")]
    fn mounts_by_id_mounts_len(self: &RustVmConfiguration, index: usize) -> usize;
    #[swift_bridge(swift_name = "mountsByIdMountAt")]
    fn mounts_by_id_mount_at(self: &RustVmConfiguration, index: usize, mount: usize) -> &RustMount;
    #[swift_bridge(swift_name = "hasBootLog")]
    fn has_boot_log(self: &RustVmConfiguration) -> bool;
    #[swift_bridge(swift_name = "bootLog")]
    fn boot_log(self: &RustVmConfiguration) -> &RustBootLog;
    #[swift_bridge(swift_name = "nestedVirtualization")]
    fn nested_virtualization(self: &RustVmConfiguration) -> bool;

    // Read and populated like `RustLinuxContainerConfiguration`.
    type RustPodConfiguration;
    #[swift_bridge(swift_name = "setVirtualization")]
    fn set_virtualization(self: &mut RustPodConfiguration, virtualization: bool);
    #[swift_bridge(swift_name = "setShareProcessNamespace")]
    fn set_share_process_namespace(self: &mut RustPodConfiguration, share_process_namespace: bool);
    #[swift_bridge(swift_name = "setHostname")]
    fn set_hostname(self: &mut RustPodConfiguration, hostname: Option<String>);
    #[swift_bridge(swift_name = "setOciRuntimePath")]
    fn set_oci_runtime_path(self: &mut RustPodConfiguration, oci_runtime_path: Option<String>);
    #[swift_bridge(swift_name = "clearInterfaces")]
    fn clear_interfaces(self: &mut RustPodConfiguration);
    #[swift_bridge(swift_name = "pushInterface")]
    fn push_interface(
      self: &mut RustPodConfiguration,
      ipv4_address: u32,
      ipv4_prefix: u8,
      ipv4_gateway: Option<u32>,
      mac_address: Option<u64>,
      mtu: u32,
    );
    #[swift_bridge(swift_name = "setInterfaceIpv6Address")]
    fn set_interface_ipv6_address(
      self: &mut RustPodConfiguration,
      high: u64,
      low: u64,
      zone: Option<String>,
      prefix: u8,
    );
    #[swift_bridge(swift_name = "setInterfaceIpv6Gateway")]
    fn set_interface_ipv6_gateway(self: &mut RustPodConfiguration, high: u64, low: u64, zone: Option<String>);
    #[swift_bridge(swift_name = "pushVmnetInterface")]
    fn push_vmnet_interface(self: &mut RustPodConfiguration, interface: CzVmnetInterface);
    #[swift_bridge(swift_name = "clearDns")]
    fn clear_dns(self: &mut RustPodConfiguration);
    #[swift_bridge(swift_name = "setDns")]
    fn set_dns(
      self: &mut RustPodConfiguration,
      nameservers: Vec<String>,
      domain: Option<String>,
      search_domains: Vec<String>,
      options: Vec<String>,
    );
    #[swift_bridge(swift_name = "clearHosts")]
    fn clear_hosts(self: &mut RustPodConfiguration);
    #[swift_bridge(swift_name = "setHosts")]
    fn set_hosts(self: &mut RustPodConfiguration, comment: Option<String>);
    #[swift_bridge(swift_name = "pushHostsEntry")]
    fn push_hosts_entry(
      self: &mut RustPodConfiguration,
      ip_address: String,
      hostnames: Vec<String>,
      comment: Option<String>,
    );
    #[swift_bridge(swift_name = "clearBootLog")]
    fn clear_boot_log(self: &mut RustPodConfiguration);
    #[swift_bridge(swift_name = "setBootLogFile")]
    fn set_boot_log_file(self: &mut RustPodConfiguration, path: String, append: bool);
    #[swift_bridge(swift_name = "setBootLogFileHandle")]
    fn set_boot_log_file_handle(self: &mut RustPodConfiguration, descriptor: i32);
    #[swift_bridge(swift_name = "setSeccompProfile")]
    fn set_seccomp_profile(self: &mut RustPodConfiguration, kind: SeccompProfileKind, profile: CzResult);
    #[swift_bridge(swift_name = "clearVolumes")]
    fn clear_volumes(self: &mut RustPodConfiguration);
    #[swift_bridge(swift_name = "pushVolume")]
    fn push_volume(
      self: &mut RustPodConfiguration,
      name: String,
      format: String,
      kind: PodVolumeSourceKind,
      location: String,
      timeout: Option<f64>,
      read_only: bool,
      size_bytes: Option<u64>,
    );
    #[swift_bridge(swift_name = "interfacesLen")]
    fn interfaces_len(self: &RustPodConfiguration) -> usize;
    #[swift_bridge(swift_name = "interfaceTypeAt")]
    fn interface_type_at(self: &RustPodConfiguration, index: usize) -> InterfaceType;
    #[swift_bridge(swift_name = "natInterfaceAt")]
    fn nat_interface_at(self: &RustPodConfiguration, index: usize) -> &RustNatInterface;
    #[swift_bridge(swift_name = "vmnetInterfaceAt")]
    fn vmnet_interface_at(self: &RustPodConfiguration, index: usize) -> CzVmnetInterface;
    fn virtualization(self: &RustPodConfiguration) -> bool;
    #[swift_bridge(swift_name = "hasBootLog")]
    fn has_boot_log(self: &RustPodConfiguration) -> bool;
    #[swift_bridge(swift_name = "bootLog")]
    fn boot_log(self: &RustPodConfiguration) -> &RustBootLog;
    #[swift_bridge(swift_name = "shareProcessNamespace")]
    fn share_process_namespace(self: &RustPodConfiguration) -> bool;
    fn hostname(self: &RustPodConfiguration) -> Option<&str>;
    #[swift_bridge(swift_name = "hasDns")]
    fn has_dns(self: &RustPodConfiguration) -> bool;
    fn dns(self: &RustPodConfiguration) -> &RustDns;
    #[swift_bridge(swift_name = "hasHosts")]
    fn has_hosts(self: &RustPodConfiguration) -> bool;
    fn hosts(self: &RustPodConfiguration) -> &RustHosts;
    #[swift_bridge(swift_name = "volumesLen")]
    fn volumes_len(self: &RustPodConfiguration) -> usize;
    #[swift_bridge(swift_name = "volumesAt")]
    fn volumes_at(self: &RustPodConfiguration, index: usize) -> &RustPodVolume;
    #[swift_bridge(swift_name = "ociRuntimePath")]
    fn oci_runtime_path(self: &RustPodConfiguration) -> Option<&str>;
    #[swift_bridge(swift_name = "seccompProfileKind")]
    fn seccomp_profile_kind(self: &RustPodConfiguration) -> SeccompProfileKind;
    #[swift_bridge(swift_name = "seccompProfile")]
    fn seccomp_profile(self: &RustPodConfiguration) -> &RustLinuxSeccomp;

    // Read like `RustLinuxContainerConfiguration`. The seccomp profile is `nil`
    // unless `has_seccomp_profile` is true.
    type RustPodContainerConfiguration;
    fn process(self: &RustPodContainerConfiguration) -> &RustLinuxProcessConfiguration;
    fn cpus(self: &RustPodContainerConfiguration) -> u32;
    #[swift_bridge(swift_name = "memoryInBytes")]
    fn memory_in_bytes(self: &RustPodContainerConfiguration) -> u64;
    fn hostname(self: &RustPodContainerConfiguration) -> Option<&str>;
    #[swift_bridge(swift_name = "sysctlLen")]
    fn sysctl_len(self: &RustPodContainerConfiguration) -> usize;
    #[swift_bridge(swift_name = "sysctlKeyAt")]
    fn sysctl_key_at(self: &RustPodContainerConfiguration, index: usize) -> &str;
    #[swift_bridge(swift_name = "sysctlValueAt")]
    fn sysctl_value_at(self: &RustPodContainerConfiguration, index: usize) -> &str;
    #[swift_bridge(swift_name = "mountsLen")]
    fn mounts_len(self: &RustPodContainerConfiguration) -> usize;
    #[swift_bridge(swift_name = "mountsAt")]
    fn mounts_at(self: &RustPodContainerConfiguration, index: usize) -> &RustMount;
    #[swift_bridge(swift_name = "maskedPathsLen")]
    fn masked_paths_len(self: &RustPodContainerConfiguration) -> usize;
    #[swift_bridge(swift_name = "maskedPathsAt")]
    fn masked_paths_at(self: &RustPodContainerConfiguration, index: usize) -> &str;
    #[swift_bridge(swift_name = "readonlyPathsLen")]
    fn readonly_paths_len(self: &RustPodContainerConfiguration) -> usize;
    #[swift_bridge(swift_name = "readonlyPathsAt")]
    fn readonly_paths_at(self: &RustPodContainerConfiguration, index: usize) -> &str;
    #[swift_bridge(swift_name = "socketsLen")]
    fn sockets_len(self: &RustPodContainerConfiguration) -> usize;
    #[swift_bridge(swift_name = "socketsAt")]
    fn sockets_at(self: &RustPodContainerConfiguration, index: usize) -> CzUnixSocketConfiguration;
    #[swift_bridge(swift_name = "hasDns")]
    fn has_dns(self: &RustPodContainerConfiguration) -> bool;
    fn dns(self: &RustPodContainerConfiguration) -> &RustDns;
    #[swift_bridge(swift_name = "hasHosts")]
    fn has_hosts(self: &RustPodContainerConfiguration) -> bool;
    fn hosts(self: &RustPodContainerConfiguration) -> &RustHosts;
    #[swift_bridge(swift_name = "hasSeccompProfile")]
    fn has_seccomp_profile(self: &RustPodContainerConfiguration) -> bool;
    #[swift_bridge(swift_name = "seccompProfileKind")]
    fn seccomp_profile_kind(self: &RustPodContainerConfiguration) -> SeccompProfileKind;
    #[swift_bridge(swift_name = "seccompProfile")]
    fn seccomp_profile(self: &RustPodContainerConfiguration) -> &RustLinuxSeccomp;
    #[swift_bridge(swift_name = "useInit")]
    fn use_init(self: &RustPodContainerConfiguration) -> bool;
    #[swift_bridge(swift_name = "unifiedLen")]
    fn unified_len(self: &RustPodContainerConfiguration) -> usize;
    #[swift_bridge(swift_name = "unifiedKeyAt")]
    fn unified_key_at(self: &RustPodContainerConfiguration, index: usize) -> &str;
    #[swift_bridge(swift_name = "unifiedValueAt")]
    fn unified_value_at(self: &RustPodContainerConfiguration, index: usize) -> &str;
  }

  // One `extern "Swift"` block per Swift file, in the order below, each
  // headed by the file's name. A type's getters on `CzResult` are in the
  // block of the file that binds the type.

  extern "Swift" {
    // Bridged.swift
    //
    // The value or error of a throwing call. Rust checks `error` first, then
    // takes the value once. The getters in this block read general types, such
    // as lists and integers.
    type CzResult;
    // Swift's description of the thrown error, or `None` if the call succeeded.
    fn error(self: &CzResult) -> Option<String>;
    // The error thrown by Containerization, for the getters in Errors.swift, or
    // `Absent` if the bridge itself failed.
    fn thrown(self: &CzResult) -> CzResult;
    // Returns false for `Absent`.
    #[swift_bridge(swift_name = "isSome")]
    fn is_some(self: &CzResult) -> bool;
    // The length and elements of a list, and the keys and values of a
    // `[String: String]`, in the same order.
    fn len(self: &CzResult) -> usize;
    fn at(self: &CzResult, index: usize) -> CzResult;
    #[swift_bridge(swift_name = "mapKeys")]
    fn map_keys(self: &CzResult) -> Vec<String>;
    #[swift_bridge(swift_name = "mapValues")]
    fn map_values(self: &CzResult) -> Vec<String>;
    // The sorted keys of a `[String: T]`, and a list of its values in the same
    // order.
    #[swift_bridge(swift_name = "entryKeys")]
    fn entry_keys(self: &CzResult) -> Vec<String>;
    #[swift_bridge(swift_name = "entryValues")]
    fn entry_values(self: &CzResult) -> CzResult;
    fn boolean(self: &CzResult) -> bool;
    fn int32(self: &CzResult) -> i32;
    fn uint32(self: &CzResult) -> u32;
    fn int64(self: &CzResult) -> i64;
    fn uint64(self: &CzResult) -> u64;
    // The halves of a `UInt128`.
    #[swift_bridge(swift_name = "uint128High")]
    fn uint128_high(self: &CzResult) -> u64;
    #[swift_bridge(swift_name = "uint128Low")]
    fn uint128_low(self: &CzResult) -> u64;
    fn text(self: &CzResult) -> String;
    fn strings(self: &CzResult) -> Vec<String>;
    #[swift_bridge(swift_name = "hasBytes")]
    fn has_bytes(self: &CzResult) -> bool;
    fn bytes(self: &CzResult) -> Vec<u8>;
  }

  extern "Swift" {
    // Errors.swift
    //
    // An error's Swift type and description, and a `ContainerizationError`'s
    // fields. Each other type's fields are read through getters in the block
    // of the file that binds its module.
    #[swift_bridge(swift_name = "errorType")]
    fn error_type(self: &CzResult) -> ErrorType;
    #[swift_bridge(swift_name = "errorDescription")]
    fn error_description(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "containerizationErrorCode")]
    fn containerization_error_code(self: &CzResult) -> ContainerizationErrorCode;
    #[swift_bridge(swift_name = "containerizationErrorMessage")]
    fn containerization_error_message(self: &CzResult) -> String;
    // The `cause`, or `Absent`.
    #[swift_bridge(swift_name = "containerizationErrorCause")]
    fn containerization_error_cause(self: &CzResult) -> CzResult;
    // A `POSIXError`'s code, as its `rawValue`.
    #[swift_bridge(swift_name = "posixErrorCode")]
    fn posix_error_code(self: &CzResult) -> i32;
  }

  extern "Swift" {
    // Awaiting.swift
    //
    // An async method takes a `RustCompletion` and returns its task, which
    // Rust cancels if it stops waiting before the task finishes.
    type CzTask;
    fn cancel(self: &CzTask);
  }

  extern "Swift" {
    // Model/ImageModel.swift
    //
    // `Platform` and the OCI image types, field by field. Nested values, lists
    // of them, and optional lists and maps are returned as another `CzResult`.
    #[swift_bridge(swift_name = "platformArchitecture")]
    fn platform_architecture(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "platformOs")]
    fn platform_os(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "platformOsVersion")]
    fn platform_os_version(self: &CzResult) -> Option<String>;
    #[swift_bridge(swift_name = "platformOsFeatures")]
    fn platform_os_features(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "platformVariant")]
    fn platform_variant(self: &CzResult) -> Option<String>;

    #[swift_bridge(swift_name = "descriptorMediaType")]
    fn descriptor_media_type(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "descriptorDigest")]
    fn descriptor_digest(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "descriptorSize")]
    fn descriptor_size(self: &CzResult) -> i64;
    #[swift_bridge(swift_name = "descriptorUrls")]
    fn descriptor_urls(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "descriptorAnnotations")]
    fn descriptor_annotations(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "descriptorPlatform")]
    fn descriptor_platform(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "descriptorArtifactType")]
    fn descriptor_artifact_type(self: &CzResult) -> Option<String>;

    #[swift_bridge(swift_name = "indexSchemaVersion")]
    fn index_schema_version(self: &CzResult) -> isize;
    #[swift_bridge(swift_name = "indexMediaType")]
    fn index_media_type(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "indexManifests")]
    fn index_manifests(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "indexAnnotations")]
    fn index_annotations(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "indexSubject")]
    fn index_subject(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "indexArtifactType")]
    fn index_artifact_type(self: &CzResult) -> Option<String>;

    #[swift_bridge(swift_name = "manifestSchemaVersion")]
    fn manifest_schema_version(self: &CzResult) -> isize;
    #[swift_bridge(swift_name = "manifestMediaType")]
    fn manifest_media_type(self: &CzResult) -> Option<String>;
    #[swift_bridge(swift_name = "manifestConfig")]
    fn manifest_config(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "manifestLayers")]
    fn manifest_layers(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "manifestAnnotations")]
    fn manifest_annotations(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "manifestSubject")]
    fn manifest_subject(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "manifestArtifactType")]
    fn manifest_artifact_type(self: &CzResult) -> Option<String>;

    #[swift_bridge(swift_name = "imageConfigUser")]
    fn image_config_user(self: &CzResult) -> Option<String>;
    #[swift_bridge(swift_name = "imageConfigEnv")]
    fn image_config_env(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "imageConfigEntrypoint")]
    fn image_config_entrypoint(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "imageConfigCmd")]
    fn image_config_cmd(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "imageConfigWorkingDir")]
    fn image_config_working_dir(self: &CzResult) -> Option<String>;
    #[swift_bridge(swift_name = "imageConfigLabels")]
    fn image_config_labels(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "imageConfigStopSignal")]
    fn image_config_stop_signal(self: &CzResult) -> Option<String>;

    #[swift_bridge(swift_name = "rootfsType")]
    fn rootfs_type(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "rootfsDiffIDs")]
    fn rootfs_diff_ids(self: &CzResult) -> Vec<String>;

    #[swift_bridge(swift_name = "historyCreated")]
    fn history_created(self: &CzResult) -> Option<String>;
    #[swift_bridge(swift_name = "historyCreatedBy")]
    fn history_created_by(self: &CzResult) -> Option<String>;
    #[swift_bridge(swift_name = "historyAuthor")]
    fn history_author(self: &CzResult) -> Option<String>;
    #[swift_bridge(swift_name = "historyComment")]
    fn history_comment(self: &CzResult) -> Option<String>;
    #[swift_bridge(swift_name = "historyEmptyLayer")]
    fn history_empty_layer(self: &CzResult) -> Option<bool>;

    #[swift_bridge(swift_name = "ociImageCreated")]
    fn oci_image_created(self: &CzResult) -> Option<String>;
    #[swift_bridge(swift_name = "ociImageAuthor")]
    fn oci_image_author(self: &CzResult) -> Option<String>;
    #[swift_bridge(swift_name = "ociImageArchitecture")]
    fn oci_image_architecture(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "ociImageOs")]
    fn oci_image_os(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "ociImageOsVersion")]
    fn oci_image_os_version(self: &CzResult) -> Option<String>;
    #[swift_bridge(swift_name = "ociImageOsFeatures")]
    fn oci_image_os_features(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "ociImageVariant")]
    fn oci_image_variant(self: &CzResult) -> Option<String>;
    #[swift_bridge(swift_name = "ociImageConfig")]
    fn oci_image_config(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "ociImageRootfs")]
    fn oci_image_rootfs(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "ociImageHistory")]
    fn oci_image_history(self: &CzResult) -> CzResult;

    // Test only: Swift's `MediaTypes` and `AnnotationKeys`, in the order of
    // Rust's `ALL`.
    #[swift_bridge(swift_name = "mediaTypes")]
    fn cz_media_types() -> Vec<String>;
    #[swift_bridge(swift_name = "annotationKeys")]
    fn cz_annotation_keys() -> Vec<String>;

    #[swift_bridge(swift_name = "currentPlatform")]
    fn cz_platform_current() -> CzResult;
    #[swift_bridge(swift_name = "parsePlatform")]
    fn cz_platform_parse(platform: &str) -> CzResult;
    #[swift_bridge(swift_name = "platformDescription")]
    fn cz_platform_description(platform: RustPlatform) -> CzResult;
    #[swift_bridge(swift_name = "platformEquals")]
    fn cz_platform_equals(lhs: RustPlatform, rhs: RustPlatform) -> CzResult;
    #[swift_bridge(swift_name = "platformMatches")]
    fn cz_platform_matches(lhs: RustPlatform, rhs: RustPlatform) -> CzResult;

    // `Index.runnablePlatforms`. The result contains a list of platforms.
    #[swift_bridge(swift_name = "indexRunnablePlatforms")]
    fn cz_index_runnable_platforms(index: RustIndex) -> CzResult;
  }

  extern "Swift" {
    // Model/CloudHypervisorModel.swift
    //
    // CloudHypervisor's `DiskConfig`, field by field, with its `ImageType` as a
    // `rawValue`. Test only: `ImageType`'s raw values, in Swift's order.
    #[swift_bridge(swift_name = "diskConfigPath")]
    fn disk_config_path(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "diskConfigReadonly")]
    fn disk_config_readonly(self: &CzResult) -> Option<bool>;
    #[swift_bridge(swift_name = "diskConfigDirect")]
    fn disk_config_direct(self: &CzResult) -> Option<bool>;
    #[swift_bridge(swift_name = "diskConfigIommu")]
    fn disk_config_iommu(self: &CzResult) -> Option<bool>;
    #[swift_bridge(swift_name = "diskConfigId")]
    fn disk_config_id(self: &CzResult) -> Option<String>;
    #[swift_bridge(swift_name = "diskConfigPciSegment")]
    fn disk_config_pci_segment(self: &CzResult) -> Option<u16>;
    #[swift_bridge(swift_name = "diskConfigImageType")]
    fn disk_config_image_type(self: &CzResult) -> Option<String>;
    #[swift_bridge(swift_name = "imageTypeRawValues")]
    fn cz_image_type_raw_values() -> Vec<String>;
  }

  extern "Swift" {
    // Model/SpecModel.swift
    //
    // The OCI runtime spec, field by field. Enums are returned as their
    // `rawValue`s.
    #[swift_bridge(swift_name = "specVersion")]
    fn spec_version(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "specHooks")]
    fn spec_hooks(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "specProcess")]
    fn spec_process(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "specHostname")]
    fn spec_hostname(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "specDomainname")]
    fn spec_domainname(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "specMounts")]
    fn spec_mounts(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "specAnnotations")]
    fn spec_annotations(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "specRoot")]
    fn spec_root(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "specLinux")]
    fn spec_linux(self: &CzResult) -> CzResult;

    #[swift_bridge(swift_name = "rootPath")]
    fn root_path(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "rootReadonly")]
    fn root_readonly(self: &CzResult) -> bool;

    #[swift_bridge(swift_name = "runtimeSpecVersionMajor")]
    fn runtime_spec_version_major(self: &CzResult) -> isize;
    #[swift_bridge(swift_name = "runtimeSpecVersionMinor")]
    fn runtime_spec_version_minor(self: &CzResult) -> isize;
    #[swift_bridge(swift_name = "runtimeSpecVersionPatch")]
    fn runtime_spec_version_patch(self: &CzResult) -> isize;
    #[swift_bridge(swift_name = "runtimeSpecVersionDev")]
    fn runtime_spec_version_dev(self: &CzResult) -> String;
  }

  extern "Swift" {
    // Model/Spec/Process.swift
    #[swift_bridge(swift_name = "processCwd")]
    fn process_cwd(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "processEnv")]
    fn process_env(self: &CzResult) -> Vec<String>;
    #[swift_bridge(swift_name = "processConsoleSize")]
    fn process_console_size(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "processSelinuxLabel")]
    fn process_selinux_label(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "processNoNewPrivileges")]
    fn process_no_new_privileges(self: &CzResult) -> bool;
    #[swift_bridge(swift_name = "processCommandLine")]
    fn process_command_line(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "processOomScoreAdj")]
    fn process_oom_score_adj(self: &CzResult) -> Option<isize>;
    #[swift_bridge(swift_name = "processCapabilities")]
    fn process_capabilities(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "processApparmorProfile")]
    fn process_apparmor_profile(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "processUser")]
    fn process_user(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "processRlimits")]
    fn process_rlimits(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "processArgs")]
    fn process_args(self: &CzResult) -> Vec<String>;
    #[swift_bridge(swift_name = "processTerminal")]
    fn process_terminal(self: &CzResult) -> bool;

    // `Box`'s fields are internal, so Swift reads them by reflection.
    #[swift_bridge(swift_name = "boxHeight")]
    fn box_height(self: &CzResult) -> usize;
    #[swift_bridge(swift_name = "boxWidth")]
    fn box_width(self: &CzResult) -> usize;

    #[swift_bridge(swift_name = "userUid")]
    fn user_uid(self: &CzResult) -> u32;
    #[swift_bridge(swift_name = "userGid")]
    fn user_gid(self: &CzResult) -> u32;
    #[swift_bridge(swift_name = "userUmask")]
    fn user_umask(self: &CzResult) -> Option<u32>;
    #[swift_bridge(swift_name = "userAdditionalGids")]
    fn user_additional_gids(self: &CzResult) -> Vec<u32>;
    #[swift_bridge(swift_name = "userUsername")]
    fn user_username(self: &CzResult) -> String;

    #[swift_bridge(swift_name = "capabilitiesSet")]
    fn capabilities_set(self: &CzResult, set: CapabilitySet) -> CzResult;

    #[swift_bridge(swift_name = "rlimitType")]
    fn rlimit_type(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "rlimitHard")]
    fn rlimit_hard(self: &CzResult) -> u64;
    #[swift_bridge(swift_name = "rlimitSoft")]
    fn rlimit_soft(self: &CzResult) -> u64;
  }

  extern "Swift" {
    // Model/Spec/Mount.swift
    #[swift_bridge(swift_name = "ociMountType")]
    fn oci_mount_type(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "ociMountSource")]
    fn oci_mount_source(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "ociMountDestination")]
    fn oci_mount_destination(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "ociMountOptions")]
    fn oci_mount_options(self: &CzResult) -> Vec<String>;
    #[swift_bridge(swift_name = "ociMountUidMappings")]
    fn oci_mount_uid_mappings(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "ociMountGidMappings")]
    fn oci_mount_gid_mappings(self: &CzResult) -> CzResult;
  }

  extern "Swift" {
    // Model/Spec/Hooks.swift
    #[swift_bridge(swift_name = "hookPath")]
    fn hook_path(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "hookArgs")]
    fn hook_args(self: &CzResult) -> Vec<String>;
    #[swift_bridge(swift_name = "hookEnv")]
    fn hook_env(self: &CzResult) -> Vec<String>;
    #[swift_bridge(swift_name = "hookTimeout")]
    fn hook_timeout(self: &CzResult) -> Option<isize>;
    #[swift_bridge(swift_name = "hooksOf")]
    fn hooks_of(self: &CzResult, kind: HooksProperty) -> CzResult;
  }

  extern "Swift" {
    // Model/Spec/Linux.swift
    #[swift_bridge(swift_name = "linuxUidMappings")]
    fn linux_uid_mappings(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "linuxGidMappings")]
    fn linux_gid_mappings(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "linuxSysctl")]
    fn linux_sysctl(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "linuxResources")]
    fn linux_resources(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "linuxCgroupsPath")]
    fn linux_cgroups_path(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "linuxNamespaces")]
    fn linux_namespaces(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "linuxDevices")]
    fn linux_devices(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "linuxSeccomp")]
    fn linux_seccomp(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "linuxRootfsPropagation")]
    fn linux_rootfs_propagation(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "linuxMaskedPaths")]
    fn linux_masked_paths(self: &CzResult) -> Vec<String>;
    #[swift_bridge(swift_name = "linuxReadonlyPaths")]
    fn linux_readonly_paths(self: &CzResult) -> Vec<String>;
    #[swift_bridge(swift_name = "linuxMountLabel")]
    fn linux_mount_label(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "linuxPersonality")]
    fn linux_personality(self: &CzResult) -> CzResult;

    #[swift_bridge(swift_name = "namespaceType")]
    fn namespace_type(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "namespacePath")]
    fn namespace_path(self: &CzResult) -> String;

    #[swift_bridge(swift_name = "idMappingContainerID")]
    fn id_mapping_container_id(self: &CzResult) -> u32;
    #[swift_bridge(swift_name = "idMappingHostID")]
    fn id_mapping_host_id(self: &CzResult) -> u32;
    #[swift_bridge(swift_name = "idMappingSize")]
    fn id_mapping_size(self: &CzResult) -> u32;

    #[swift_bridge(swift_name = "devicePath")]
    fn device_path(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "deviceType")]
    fn device_type(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "deviceMajor")]
    fn device_major(self: &CzResult) -> i64;
    #[swift_bridge(swift_name = "deviceMinor")]
    fn device_minor(self: &CzResult) -> i64;
    #[swift_bridge(swift_name = "deviceFileMode")]
    fn device_file_mode(self: &CzResult) -> Option<u32>;
    #[swift_bridge(swift_name = "deviceUid")]
    fn device_uid(self: &CzResult) -> Option<u32>;
    #[swift_bridge(swift_name = "deviceGid")]
    fn device_gid(self: &CzResult) -> Option<u32>;

    #[swift_bridge(swift_name = "personalityDomain")]
    fn personality_domain(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "personalityFlags")]
    fn personality_flags(self: &CzResult) -> Vec<String>;
  }

  extern "Swift" {
    // Model/Spec/Resources.swift
    #[swift_bridge(swift_name = "resourcesDevices")]
    fn resources_devices(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "resourcesMemory")]
    fn resources_memory(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "resourcesCpu")]
    fn resources_cpu(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "resourcesPids")]
    fn resources_pids(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "resourcesBlockIO")]
    fn resources_block_io(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "resourcesHugepageLimits")]
    fn resources_hugepage_limits(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "resourcesNetwork")]
    fn resources_network(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "resourcesRdma")]
    fn resources_rdma(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "resourcesUnified")]
    fn resources_unified(self: &CzResult) -> CzResult;

    #[swift_bridge(swift_name = "memoryLimit")]
    fn memory_limit(self: &CzResult) -> Option<i64>;
    #[swift_bridge(swift_name = "memoryReservation")]
    fn memory_reservation(self: &CzResult) -> Option<i64>;
    #[swift_bridge(swift_name = "memorySwap")]
    fn memory_swap(self: &CzResult) -> Option<i64>;
    #[swift_bridge(swift_name = "memoryKernel")]
    fn memory_kernel(self: &CzResult) -> Option<i64>;
    #[swift_bridge(swift_name = "memoryKernelTCP")]
    fn memory_kernel_tcp(self: &CzResult) -> Option<i64>;
    #[swift_bridge(swift_name = "memorySwappiness")]
    fn memory_swappiness(self: &CzResult) -> Option<u64>;
    #[swift_bridge(swift_name = "memoryDisableOOMKiller")]
    fn memory_disable_oom_killer(self: &CzResult) -> Option<bool>;
    #[swift_bridge(swift_name = "memoryUseHierarchy")]
    fn memory_use_hierarchy(self: &CzResult) -> Option<bool>;
    #[swift_bridge(swift_name = "memoryCheckBeforeUpdate")]
    fn memory_check_before_update(self: &CzResult) -> Option<bool>;

    #[swift_bridge(swift_name = "cpuShares")]
    fn cpu_shares(self: &CzResult) -> Option<u64>;
    #[swift_bridge(swift_name = "cpuQuota")]
    fn cpu_quota(self: &CzResult) -> Option<i64>;
    #[swift_bridge(swift_name = "cpuBurst")]
    fn cpu_burst(self: &CzResult) -> Option<u64>;
    #[swift_bridge(swift_name = "cpuPeriod")]
    fn cpu_period(self: &CzResult) -> Option<u64>;
    #[swift_bridge(swift_name = "cpuRealtimeRuntime")]
    fn cpu_realtime_runtime(self: &CzResult) -> Option<i64>;
    #[swift_bridge(swift_name = "cpuRealtimePeriod")]
    fn cpu_realtime_period(self: &CzResult) -> Option<i64>;
    #[swift_bridge(swift_name = "cpuCpus")]
    fn cpu_cpus(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "cpuMems")]
    fn cpu_mems(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "cpuIdle")]
    fn cpu_idle(self: &CzResult) -> Option<i64>;

    #[swift_bridge(swift_name = "pidsLimit")]
    fn pids_limit(self: &CzResult) -> i64;

    #[swift_bridge(swift_name = "blockIOWeight")]
    fn block_io_weight(self: &CzResult) -> Option<u16>;
    #[swift_bridge(swift_name = "blockIOLeafWeight")]
    fn block_io_leaf_weight(self: &CzResult) -> Option<u16>;
    #[swift_bridge(swift_name = "blockIOWeightDevice")]
    fn block_io_weight_device(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "blockIOThrottle")]
    fn block_io_throttle(self: &CzResult, kind: ThrottleProperty) -> CzResult;
    #[swift_bridge(swift_name = "weightDeviceMajor")]
    fn weight_device_major(self: &CzResult) -> i64;
    #[swift_bridge(swift_name = "weightDeviceMinor")]
    fn weight_device_minor(self: &CzResult) -> i64;
    #[swift_bridge(swift_name = "weightDeviceWeight")]
    fn weight_device_weight(self: &CzResult) -> Option<u16>;
    #[swift_bridge(swift_name = "weightDeviceLeafWeight")]
    fn weight_device_leaf_weight(self: &CzResult) -> Option<u16>;
    #[swift_bridge(swift_name = "throttleDeviceMajor")]
    fn throttle_device_major(self: &CzResult) -> i64;
    #[swift_bridge(swift_name = "throttleDeviceMinor")]
    fn throttle_device_minor(self: &CzResult) -> i64;
    #[swift_bridge(swift_name = "throttleDeviceRate")]
    fn throttle_device_rate(self: &CzResult) -> u64;

    #[swift_bridge(swift_name = "hugepageLimitPagesize")]
    fn hugepage_limit_pagesize(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "hugepageLimitLimit")]
    fn hugepage_limit_limit(self: &CzResult) -> u64;

    #[swift_bridge(swift_name = "networkClassID")]
    fn network_class_id(self: &CzResult) -> Option<u32>;
    #[swift_bridge(swift_name = "networkPriorities")]
    fn network_priorities(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "interfacePriorityName")]
    fn interface_priority_name(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "interfacePriorityPriority")]
    fn interface_priority_priority(self: &CzResult) -> u32;

    #[swift_bridge(swift_name = "rdmaHcsHandles")]
    fn rdma_hcs_handles(self: &CzResult) -> Option<u32>;
    #[swift_bridge(swift_name = "rdmaHcaObjects")]
    fn rdma_hca_objects(self: &CzResult) -> Option<u32>;

    #[swift_bridge(swift_name = "deviceCgroupAllow")]
    fn device_cgroup_allow(self: &CzResult) -> bool;
    #[swift_bridge(swift_name = "deviceCgroupType")]
    fn device_cgroup_type(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "deviceCgroupMajor")]
    fn device_cgroup_major(self: &CzResult) -> Option<i64>;
    #[swift_bridge(swift_name = "deviceCgroupMinor")]
    fn device_cgroup_minor(self: &CzResult) -> Option<i64>;
    #[swift_bridge(swift_name = "deviceCgroupAccess")]
    fn device_cgroup_access(self: &CzResult) -> Option<String>;
  }

  extern "Swift" {
    // Model/Spec/Seccomp.swift
    #[swift_bridge(swift_name = "seccompDefaultAction")]
    fn seccomp_default_action(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "seccompDefaultErrnoRet")]
    fn seccomp_default_errno_ret(self: &CzResult) -> Option<usize>;
    #[swift_bridge(swift_name = "seccompArchitectures")]
    fn seccomp_architectures(self: &CzResult) -> Vec<String>;
    #[swift_bridge(swift_name = "seccompFlags")]
    fn seccomp_flags(self: &CzResult) -> Vec<String>;
    #[swift_bridge(swift_name = "seccompListenerPath")]
    fn seccomp_listener_path(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "seccompListenerMetadata")]
    fn seccomp_listener_metadata(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "seccompSyscalls")]
    fn seccomp_syscalls(self: &CzResult) -> CzResult;

    #[swift_bridge(swift_name = "syscallNames")]
    fn syscall_names(self: &CzResult) -> Vec<String>;
    #[swift_bridge(swift_name = "syscallAction")]
    fn syscall_action(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "syscallErrnoRet")]
    fn syscall_errno_ret(self: &CzResult) -> Option<usize>;
    #[swift_bridge(swift_name = "syscallArgs")]
    fn syscall_args(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "seccompArgIndex")]
    fn seccomp_arg_index(self: &CzResult) -> usize;
    #[swift_bridge(swift_name = "seccompArgValue")]
    fn seccomp_arg_value(self: &CzResult) -> u64;
    #[swift_bridge(swift_name = "seccompArgValueTwo")]
    fn seccomp_arg_value_two(self: &CzResult) -> u64;
    #[swift_bridge(swift_name = "seccompArgOp")]
    fn seccomp_arg_op(self: &CzResult) -> String;
  }

  extern "Swift" {
    // Spec.swift
    #[swift_bridge(swift_name = "processFromImageConfig")]
    fn cz_process_from_image_config(config: RustImageConfig) -> CzResult;
    #[swift_bridge(swift_name = "processDescription")]
    fn cz_process_description(process: RustProcess) -> CzResult;
    #[swift_bridge(swift_name = "hookDescription")]
    fn cz_hook_description(hook: RustHook) -> CzResult;
    #[swift_bridge(swift_name = "decodeLinuxSeccomp")]
    fn cz_linux_seccomp_decode(data: Vec<u8>) -> CzResult;
    // `capabilities` is ignored unless `has_capabilities` is true.
    #[swift_bridge(swift_name = "defaultSeccompProfile")]
    fn cz_linux_seccomp_default_profile(
      #[swift_bridge(label = "hasCapabilities")] has_capabilities: bool,
      capabilities: RustOciLinuxCapabilities,
      arch: &str,
    ) -> CzResult;
    // The result contains the case's `rawValue`, or `Absent`.
    #[swift_bridge(swift_name = "currentArch")]
    fn cz_arch_current() -> CzResult;
    #[swift_bridge(swift_name = "currentVerifiedArch")]
    fn cz_arch_current_verified() -> CzResult;
    #[swift_bridge(swift_name = "currentRuntimeSpecVersion")]
    fn cz_runtime_spec_version_current() -> CzResult;
    #[swift_bridge(swift_name = "linuxRLimitToOCI")]
    fn cz_linux_rlimit_to_oci(rlimit: RustLinuxRLimit) -> CzResult;
    #[swift_bridge(swift_name = "linuxCapabilitiesToOCI")]
    fn cz_linux_capabilities_to_oci(capabilities: RustLinuxCapabilities) -> CzResult;
    #[swift_bridge(swift_name = "systemPlatformOCIPlatform")]
    fn cz_system_platform_oci_platform(platform: RustSystemPlatform) -> CzResult;
    #[swift_bridge(swift_name = "systemPlatformLinuxHost")]
    fn cz_system_platform_linux_host() -> CzResult;
    // A `SystemPlatform` is returned as the raw values of its OS and
    // architecture.
    #[swift_bridge(swift_name = "systemPlatformOs")]
    fn system_platform_os(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "systemPlatformArchitecture")]
    fn system_platform_architecture(self: &CzResult) -> String;

    // `Bundle`. `loadConfig`'s result contains a `Spec`, and `delete`'s
    // contains no value.
    type CzBundle;
    #[swift_bridge(swift_name = "createBundle")]
    fn cz_bundle_create(path: &str, spec: RustSpec) -> CzResult;
    #[swift_bridge(swift_name = "createBundleFromData")]
    fn cz_bundle_create_from_data(path: &str, spec: Vec<u8>) -> CzResult;
    #[swift_bridge(swift_name = "loadBundle")]
    fn cz_bundle_load(path: &str) -> CzResult;
    fn bundle(self: &CzResult) -> CzBundle;
    fn duplicate(self: &CzBundle) -> CzBundle;
    fn path(self: &CzBundle) -> String;
    #[swift_bridge(swift_name = "configPath")]
    fn config_path(self: &CzBundle) -> String;
    #[swift_bridge(swift_name = "rootfsPath")]
    fn rootfs_path(self: &CzBundle) -> String;
    fn delete(self: &CzBundle) -> CzResult;
    #[swift_bridge(swift_name = "loadConfig")]
    fn load_config(self: &CzBundle) -> CzResult;

    // Test only: an enum's raw values in the order of Rust's `ALL`,
    // `seccompFdName`, and the result of a type's initializer with no
    // arguments.
    #[swift_bridge(swift_name = "rawValues")]
    fn cz_raw_values(name: &str) -> Vec<String>;
    #[swift_bridge(swift_name = "seccompFdName")]
    fn cz_seccomp_fd_name() -> String;
    #[swift_bridge(swift_name = "defaultValue")]
    fn cz_default(name: &str) -> CzResult;
  }

  extern "Swift" {
    // Reference.swift
    type CzReference;
    #[swift_bridge(swift_name = "newReference")]
    fn cz_reference_new(path: &str, domain: Option<String>, tag: Option<String>, digest: Option<String>) -> CzResult;
    #[swift_bridge(swift_name = "parseReference")]
    fn cz_reference_parse(string: &str) -> CzResult;
    #[swift_bridge(swift_name = "referenceWithName")]
    fn cz_reference_with_name(name: &str) -> CzResult;
    #[swift_bridge(swift_name = "referenceResolveDomain")]
    fn cz_reference_resolve_domain(domain: &str) -> CzResult;
    fn reference(self: &CzResult) -> CzReference;
    fn domain(self: &CzReference) -> Option<String>;
    #[swift_bridge(swift_name = "resolvedDomain")]
    fn resolved_domain(self: &CzReference) -> Option<String>;
    fn path(self: &CzReference) -> String;
    fn tag(self: &CzReference) -> Option<String>;
    fn digest(self: &CzReference) -> Option<String>;
    fn name(self: &CzReference) -> String;
    fn description(self: &CzReference) -> String;
    #[swift_bridge(swift_name = "withTag")]
    fn with_tag(self: &CzReference, tag: &str) -> CzResult;
    #[swift_bridge(swift_name = "withDigest")]
    fn with_digest(self: &CzReference, digest: &str) -> CzResult;
    fn normalize(self: &CzReference);

    // `ParsedDigest`, as its `encoded`.
    #[swift_bridge(swift_name = "parsedDigestEncoded")]
    fn parsed_digest_encoded(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "parseDigest")]
    fn cz_parsed_digest_parse(digest: &str) -> CzResult;
    #[swift_bridge(swift_name = "parseDigestPathComponent")]
    fn cz_parsed_digest_parse_path_component(component: &str) -> CzResult;
    #[swift_bridge(swift_name = "digestIsValid")]
    fn cz_parsed_digest_is_valid(digest: &str) -> CzResult;
    #[swift_bridge(swift_name = "digestDescription")]
    fn cz_parsed_digest_description(encoded: &str) -> CzResult;
    #[swift_bridge(swift_name = "digestPath")]
    fn cz_parsed_digest_path(encoded: &str, root: &str) -> CzResult;
    // Test only: Swift's value of a constant that Rust duplicates.
    #[swift_bridge(swift_name = "digestAlgorithm")]
    fn cz_parsed_digest_algorithm() -> String;
  }

  extern "Swift" {
    // Extras.swift
    //
    // `ProgressEvent.event`, for the event with this kind and value.
    #[swift_bridge(swift_name = "progressEventEvent")]
    fn cz_progress_event_event(kind: ProgressEventKind, value: i64) -> CzResult;

    // `ProxyUtils.proxyFromEnvironment(scheme:host:env:)`, with `env` passed as
    // its keys and values. Swift's default `env` is used if `has_env` is false.
    // The result contains the URL's `absoluteString`, or `Absent`.
    #[swift_bridge(swift_name = "proxyFromEnvironment")]
    fn cz_proxy_from_environment(
      scheme: Option<String>,
      host: &str,
      #[swift_bridge(label = "hasEnv")] has_env: bool,
      #[swift_bridge(label = "envKeys")] env_keys: Vec<String>,
      #[swift_bridge(label = "envValues")] env_values: Vec<String>,
    ) -> CzResult;
    // An `AllocatorError`'s case, and a list of its associated values.
    #[swift_bridge(swift_name = "allocatorErrorKind")]
    fn allocator_error_kind(self: &CzResult) -> AllocatorErrorKind;
    #[swift_bridge(swift_name = "allocatorErrorPayload")]
    fn allocator_error_payload(self: &CzResult) -> CzResult;
  }

  extern "Swift" {
    // Model/AddressModel.swift
    //
    // Addresses, field by field. The address getters also read the address of
    // an `IPAddress`, CIDR block or `CIDR`, and `prefixLength` reads the prefix
    // of a CIDR block or `CIDR`.
    #[swift_bridge(swift_name = "isIPv6")]
    fn is_ipv6(self: &CzResult) -> bool;
    #[swift_bridge(swift_name = "ipv4Value")]
    fn ipv4_value(self: &CzResult) -> u32;
    #[swift_bridge(swift_name = "ipv6High")]
    fn ipv6_high(self: &CzResult) -> u64;
    #[swift_bridge(swift_name = "ipv6Low")]
    fn ipv6_low(self: &CzResult) -> u64;
    #[swift_bridge(swift_name = "ipv6Zone")]
    fn ipv6_zone(self: &CzResult) -> Option<String>;
    #[swift_bridge(swift_name = "prefixLength")]
    fn prefix_length(self: &CzResult) -> u8;
    #[swift_bridge(swift_name = "macValue")]
    fn mac_value(self: &CzResult) -> u64;
  }

  extern "Swift" {
    // Addresses.swift
    //
    // `IPv4Address`, as its value.
    #[swift_bridge(swift_name = "ipv4AddressFromBytes")]
    fn cz_ipv4_address_from_bytes(bytes: Vec<u8>) -> CzResult;
    #[swift_bridge(swift_name = "parseIPv4Address")]
    fn cz_ipv4_address_parse(string: &str) -> CzResult;
    #[swift_bridge(swift_name = "ipv4AddressBytes")]
    fn cz_ipv4_address_bytes(value: u32) -> CzResult;
    #[swift_bridge(swift_name = "ipv4AddressDescription")]
    fn cz_ipv4_address_description(value: u32) -> CzResult;
    #[swift_bridge(swift_name = "ipv4AddressIsUnspecified")]
    fn cz_ipv4_address_is_unspecified(value: u32) -> CzResult;
    #[swift_bridge(swift_name = "ipv4AddressIsLoopback")]
    fn cz_ipv4_address_is_loopback(value: u32) -> CzResult;
    #[swift_bridge(swift_name = "ipv4AddressIsMulticast")]
    fn cz_ipv4_address_is_multicast(value: u32) -> CzResult;
    #[swift_bridge(swift_name = "ipv4AddressIsLinkLocal")]
    fn cz_ipv4_address_is_link_local(value: u32) -> CzResult;
    #[swift_bridge(swift_name = "ipv4AddressIsBroadcast")]
    fn cz_ipv4_address_is_broadcast(value: u32) -> CzResult;
    #[swift_bridge(swift_name = "ipv4AddressLessThan")]
    fn cz_ipv4_address_less_than(lhs: u32, rhs: u32) -> CzResult;

    #[swift_bridge(swift_name = "parseIPv6Address")]
    fn cz_ipv6_address_parse(address: &str) -> CzResult;
    #[swift_bridge(swift_name = "ipv6AddressFromBytes")]
    fn cz_ipv6_address_from_bytes(bytes: Vec<u8>, zone: Option<String>) -> CzResult;
    #[swift_bridge(swift_name = "ipv6AddressUnspecified")]
    fn cz_ipv6_address_unspecified() -> CzResult;
    #[swift_bridge(swift_name = "ipv6AddressLoopback")]
    fn cz_ipv6_address_loopback() -> CzResult;
    #[swift_bridge(swift_name = "ipv6AddressBytes")]
    fn cz_ipv6_address_bytes(address: RustIPv6Address) -> CzResult;
    #[swift_bridge(swift_name = "ipv6AddressDescription")]
    fn cz_ipv6_address_description(address: RustIPv6Address) -> CzResult;
    #[swift_bridge(swift_name = "ipv6AddressIsUnspecified")]
    fn cz_ipv6_address_is_unspecified(address: RustIPv6Address) -> CzResult;
    #[swift_bridge(swift_name = "ipv6AddressIsLoopback")]
    fn cz_ipv6_address_is_loopback(address: RustIPv6Address) -> CzResult;
    #[swift_bridge(swift_name = "ipv6AddressIsMulticast")]
    fn cz_ipv6_address_is_multicast(address: RustIPv6Address) -> CzResult;
    #[swift_bridge(swift_name = "ipv6AddressIsLinkLocal")]
    fn cz_ipv6_address_is_link_local(address: RustIPv6Address) -> CzResult;
    #[swift_bridge(swift_name = "ipv6AddressIsUniqueLocal")]
    fn cz_ipv6_address_is_unique_local(address: RustIPv6Address) -> CzResult;
    #[swift_bridge(swift_name = "ipv6AddressIsGlobalUnicast")]
    fn cz_ipv6_address_is_global_unicast(address: RustIPv6Address) -> CzResult;
    #[swift_bridge(swift_name = "ipv6AddressIsDocumentation")]
    fn cz_ipv6_address_is_documentation(address: RustIPv6Address) -> CzResult;
    #[swift_bridge(swift_name = "ipv6AddressLessThan")]
    fn cz_ipv6_address_less_than(lhs: RustIPv6Address, rhs: RustIPv6Address) -> CzResult;

    #[swift_bridge(swift_name = "parseIPAddress")]
    fn cz_ip_address_parse(string: &str) -> CzResult;
    #[swift_bridge(swift_name = "ipAddressDescription")]
    fn cz_ip_address_description(address: RustIpAddress) -> CzResult;
    #[swift_bridge(swift_name = "ipAddressIsV4")]
    fn cz_ip_address_is_v4(address: RustIpAddress) -> CzResult;
    #[swift_bridge(swift_name = "ipAddressIsV6")]
    fn cz_ip_address_is_v6(address: RustIpAddress) -> CzResult;
    #[swift_bridge(swift_name = "ipAddressIPv4")]
    fn cz_ip_address_ipv4(address: RustIpAddress) -> CzResult;
    #[swift_bridge(swift_name = "ipAddressIPv6")]
    fn cz_ip_address_ipv6(address: RustIpAddress) -> CzResult;
    #[swift_bridge(swift_name = "ipAddressIsLoopback")]
    fn cz_ip_address_is_loopback(address: RustIpAddress) -> CzResult;
    #[swift_bridge(swift_name = "ipAddressIsMulticast")]
    fn cz_ip_address_is_multicast(address: RustIpAddress) -> CzResult;
    #[swift_bridge(swift_name = "ipAddressIsUnspecified")]
    fn cz_ip_address_is_unspecified(address: RustIpAddress) -> CzResult;

    // `Prefix`, as its length.
    #[swift_bridge(swift_name = "prefixWithLength")]
    fn cz_prefix_new(length: u8) -> CzResult;
    #[swift_bridge(swift_name = "prefixIPv4")]
    fn cz_prefix_ipv4(length: u8) -> CzResult;
    #[swift_bridge(swift_name = "prefixIPv6")]
    fn cz_prefix_ipv6(length: u8) -> CzResult;
    #[swift_bridge(swift_name = "prefixDescription")]
    fn cz_prefix_description(length: u8) -> CzResult;
    #[swift_bridge(swift_name = "prefixSuffixMask32")]
    fn cz_prefix_suffix_mask32(length: u8) -> CzResult;
    #[swift_bridge(swift_name = "prefixPrefixMask32")]
    fn cz_prefix_prefix_mask32(length: u8) -> CzResult;
    #[swift_bridge(swift_name = "prefixSuffixMask128")]
    fn cz_prefix_suffix_mask128(length: u8) -> CzResult;
    #[swift_bridge(swift_name = "prefixPrefixMask128")]
    fn cz_prefix_prefix_mask128(length: u8) -> CzResult;

    // `CIDRv4`, as its address's value and its prefix's length.
    #[swift_bridge(swift_name = "parseCIDRv4")]
    fn cz_cidr_v4_parse(cidr: &str) -> CzResult;
    #[swift_bridge(swift_name = "cidrV4")]
    fn cz_cidr_v4_new(address: u32, prefix: u8) -> CzResult;
    #[swift_bridge(swift_name = "cidrV4FromRange")]
    fn cz_cidr_v4_from_range(lower: u32, upper: u32) -> CzResult;
    #[swift_bridge(swift_name = "cidrV4Lower")]
    fn cz_cidr_v4_lower(address: u32, prefix: u8) -> CzResult;
    #[swift_bridge(swift_name = "cidrV4Upper")]
    fn cz_cidr_v4_upper(address: u32, prefix: u8) -> CzResult;
    #[swift_bridge(swift_name = "cidrV4Gateway")]
    fn cz_cidr_v4_gateway(address: u32, prefix: u8) -> CzResult;
    #[swift_bridge(swift_name = "cidrV4Contains")]
    fn cz_cidr_v4_contains(address: u32, prefix: u8, ip: u32) -> CzResult;
    #[swift_bridge(swift_name = "cidrV4Description")]
    fn cz_cidr_v4_description(address: u32, prefix: u8) -> CzResult;

    // `CIDRv6`, as its address and its prefix's length.
    #[swift_bridge(swift_name = "parseCIDRv6")]
    fn cz_cidr_v6_parse(cidr: &str) -> CzResult;
    #[swift_bridge(swift_name = "cidrV6")]
    fn cz_cidr_v6_new(address: RustIPv6Address, prefix: u8) -> CzResult;
    #[swift_bridge(swift_name = "cidrV6FromRange")]
    fn cz_cidr_v6_from_range(lower: RustIPv6Address, upper: RustIPv6Address) -> CzResult;
    #[swift_bridge(swift_name = "cidrV6Lower")]
    fn cz_cidr_v6_lower(address: RustIPv6Address, prefix: u8) -> CzResult;
    #[swift_bridge(swift_name = "cidrV6Upper")]
    fn cz_cidr_v6_upper(address: RustIPv6Address, prefix: u8) -> CzResult;
    #[swift_bridge(swift_name = "cidrV6Gateway")]
    fn cz_cidr_v6_gateway(address: RustIPv6Address, prefix: u8) -> CzResult;
    #[swift_bridge(swift_name = "cidrV6Contains")]
    fn cz_cidr_v6_contains(address: RustIPv6Address, prefix: u8, ip: RustIPv6Address) -> CzResult;
    #[swift_bridge(swift_name = "cidrV6Description")]
    fn cz_cidr_v6_description(address: RustIPv6Address, prefix: u8) -> CzResult;

    // `CIDR`, as the address of either case and its prefix's length.
    #[swift_bridge(swift_name = "parseCIDR")]
    fn cz_cidr_parse(cidr: &str) -> CzResult;
    #[swift_bridge(swift_name = "cidr")]
    fn cz_cidr_new(address: RustIpAddress, prefix: u8) -> CzResult;
    #[swift_bridge(swift_name = "cidrFromRange")]
    fn cz_cidr_from_range(lower: RustIpAddress, upper: RustIpAddress) -> CzResult;
    #[swift_bridge(swift_name = "cidrAddress")]
    fn cz_cidr_address(address: RustIpAddress, prefix: u8) -> CzResult;
    #[swift_bridge(swift_name = "cidrPrefix")]
    fn cz_cidr_prefix(address: RustIpAddress, prefix: u8) -> CzResult;
    #[swift_bridge(swift_name = "cidrLower")]
    fn cz_cidr_lower(address: RustIpAddress, prefix: u8) -> CzResult;
    #[swift_bridge(swift_name = "cidrUpper")]
    fn cz_cidr_upper(address: RustIpAddress, prefix: u8) -> CzResult;
    #[swift_bridge(swift_name = "cidrContains")]
    fn cz_cidr_contains(address: RustIpAddress, prefix: u8, ip: RustIpAddress) -> CzResult;
    #[swift_bridge(swift_name = "cidrDescription")]
    fn cz_cidr_description(address: RustIpAddress, prefix: u8) -> CzResult;

    // `MACAddress`, as its value.
    #[swift_bridge(swift_name = "macAddress")]
    fn cz_mac_address_new(value: u64) -> CzResult;
    #[swift_bridge(swift_name = "macAddressFromBytes")]
    fn cz_mac_address_from_bytes(bytes: Vec<u8>) -> CzResult;
    #[swift_bridge(swift_name = "parseMACAddress")]
    fn cz_mac_address_parse(string: &str) -> CzResult;
    #[swift_bridge(swift_name = "macAddressBytes")]
    fn cz_mac_address_bytes(value: u64) -> CzResult;
    #[swift_bridge(swift_name = "macAddressDescription")]
    fn cz_mac_address_description(value: u64) -> CzResult;
    #[swift_bridge(swift_name = "macAddressIsLocallyAdministered")]
    fn cz_mac_address_is_locally_administered(value: u64) -> CzResult;
    #[swift_bridge(swift_name = "macAddressIsMulticast")]
    fn cz_mac_address_is_multicast(value: u64) -> CzResult;
    #[swift_bridge(swift_name = "macAddressIPv6Address")]
    fn cz_mac_address_ipv6_address(value: u64, network: RustIPv6Address) -> CzResult;
    #[swift_bridge(swift_name = "macAddressLessThan")]
    fn cz_mac_address_less_than(lhs: u64, rhs: u64) -> CzResult;
    // An `AddressError`'s static property, and a `CIDR.Error`'s case and a list
    // of its associated values.
    #[swift_bridge(swift_name = "addressErrorKind")]
    fn address_error_kind(self: &CzResult) -> AddressErrorKind;
    #[swift_bridge(swift_name = "cidrErrorKind")]
    fn cidr_error_kind(self: &CzResult) -> CIDRErrorKind;
    #[swift_bridge(swift_name = "cidrErrorPayload")]
    fn cidr_error_payload(self: &CzResult) -> CzResult;
  }

  extern "Swift" {
    // Ext4.swift
    //
    // ContainerizationEXT4. A `SuperBlock` or an `Inode` is returned as its
    // bytes. An archive's format and filter are passed as their `rawValue`s.
    type CzExt4Reader;
    #[swift_bridge(swift_name = "openExt4Reader")]
    fn cz_ext4_reader_new(#[swift_bridge(label = "blockDevice")] block_device: &str) -> CzResult;
    #[swift_bridge(swift_name = "ext4Reader")]
    fn ext4_reader(self: &CzResult) -> CzExt4Reader;
    #[swift_bridge(swift_name = "superBlock")]
    fn super_block(self: &CzExt4Reader) -> Vec<u8>;
    fn exists(self: &CzExt4Reader, path: &str, #[swift_bridge(label = "followSymlinks")] follow_symlinks: bool)
    -> bool;
    // The result contains the inode's number and the inode.
    fn stat(
      self: &CzExt4Reader,
      path: &str,
      #[swift_bridge(label = "followSymlinks")] follow_symlinks: bool,
    ) -> CzResult;
    #[swift_bridge(swift_name = "listDirectory")]
    fn list_directory(self: &CzExt4Reader, path: &str) -> CzResult;
    #[swift_bridge(swift_name = "readFile")]
    fn read_file(
      self: &CzExt4Reader,
      at: &str,
      offset: u64,
      count: Option<usize>,
      #[swift_bridge(label = "followSymlinks")] follow_symlinks: bool,
    ) -> CzResult;
    fn export(self: &CzExt4Reader, archive: &str) -> CzResult;
    // Each result contains the attributes, which Rust only counts.
    #[swift_bridge(swift_name = "readInlineExtendedAttributes")]
    fn cz_ext4_reader_read_inline_extended_attributes(buffer: Vec<u8>) -> CzResult;
    #[swift_bridge(swift_name = "readBlockExtendedAttributes")]
    fn cz_ext4_reader_read_block_extended_attributes(buffer: Vec<u8>) -> CzResult;
    #[swift_bridge(swift_name = "readFileXattrs")]
    fn cz_ext4_file_xattrs_state_read(buffer: Vec<u8>, start: usize, offset: usize) -> CzResult;
    #[swift_bridge(swift_name = "inodeNumber")]
    fn inode_number(self: &CzResult) -> u32;
    #[swift_bridge(swift_name = "inodeBytes")]
    fn inode_bytes(self: &CzResult) -> Vec<u8>;
    #[swift_bridge(swift_name = "rootInode")]
    fn cz_ext4_inode_root() -> CzResult;

    // `compressName`'s result contains the prefix ID and the rest of the name.
    #[swift_bridge(swift_name = "compressExtendedAttributeName")]
    fn cz_ext4_extended_attribute_compress_name(name: &str) -> CzResult;
    #[swift_bridge(swift_name = "compressedNameId")]
    fn compressed_name_id(self: &CzResult) -> u8;
    #[swift_bridge(swift_name = "compressedNameStr")]
    fn compressed_name_str(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "decompressExtendedAttributeName")]
    fn cz_ext4_extended_attribute_decompress_name(id: isize, suffix: &str) -> CzResult;

    // `create`'s timestamps are passed as seconds since 1970. `buf` is ignored
    // unless `has_buf` is true, and the xattrs are ignored unless `has_xattrs`
    // is true. The xattrs' values are concatenated, with their lengths passed
    // separately.
    type CzExt4Formatter;
    #[swift_bridge(swift_name = "newExt4Formatter")]
    fn cz_ext4_formatter_new(
      #[swift_bridge(label = "devicePath")] device_path: &str,
      options: RustFormatterOptions,
    ) -> CzResult;
    #[swift_bridge(swift_name = "ext4Formatter")]
    fn ext4_formatter(self: &CzResult) -> CzExt4Formatter;
    fn link(self: &CzExt4Formatter, link: &str, target: &str) -> CzResult;
    fn unlink(
      self: &CzExt4Formatter,
      path: &str,
      #[swift_bridge(label = "directoryWhiteout")] directory_whiteout: bool,
    ) -> CzResult;
    fn create(
      self: &CzExt4Formatter,
      path: &str,
      link: Option<String>,
      mode: u16,
      access: f64,
      modification: f64,
      creation: f64,
      now: f64,
      #[swift_bridge(label = "hasBuf")] has_buf: bool,
      buf: Vec<u8>,
      uid: Option<u32>,
      gid: Option<u32>,
      #[swift_bridge(label = "hasXattrs")] has_xattrs: bool,
      #[swift_bridge(label = "xattrNames")] xattr_names: Vec<String>,
      #[swift_bridge(label = "xattrLengths")] xattr_lengths: Vec<u64>,
      #[swift_bridge(label = "xattrValues")] xattr_values: Vec<u8>,
      recursion: bool,
    ) -> CzResult;
    fn close(self: &CzExt4Formatter) -> CzResult;
    fn unpack(
      self: &CzExt4Formatter,
      source: &str,
      format: &str,
      compression: &str,
      progress: RustProgressHandler,
      completion: RustCompletion,
    ) -> CzTask;
    // `unpack(reader:progress:)`, with the reader as a `duplicate()`.
    #[swift_bridge(swift_name = "unpackReader")]
    fn unpack_reader(
      self: &CzExt4Formatter,
      reader: CzArchiveReader,
      progress: RustProgressHandler,
      completion: RustCompletion,
    ) -> CzTask;
    // The result contains the size and the number of items.
    #[swift_bridge(swift_name = "scanArchiveHeaders")]
    fn cz_ext4_formatter_scan_archive_headers(format: &str, filter: &str, file: &str) -> CzResult;
    #[swift_bridge(swift_name = "scannedSize")]
    fn scanned_size(self: &CzResult) -> i64;
    #[swift_bridge(swift_name = "scannedItems")]
    fn scanned_items(self: &CzResult) -> isize;

    // Test only: each `FileModeFlag` as `Inode.Mode(flag, 0)`, in the order of
    // Rust's `ALL`; `ExtendedAttribute.prefixMap`, sorted by key;
    // `SuperBlockMagic`; the sizes of `SuperBlock` and `Inode` and the
    // offsets of their last fields.
    #[swift_bridge(swift_name = "ext4FileModeFlags")]
    fn cz_ext4_file_mode_flags() -> Vec<u16>;
    #[swift_bridge(swift_name = "ext4PrefixMapKeys")]
    fn cz_ext4_prefix_map_keys() -> Vec<isize>;
    #[swift_bridge(swift_name = "ext4PrefixMapValues")]
    fn cz_ext4_prefix_map_values() -> Vec<String>;
    #[swift_bridge(swift_name = "ext4SuperBlockMagic")]
    fn cz_ext4_super_block_magic() -> u16;
    #[swift_bridge(swift_name = "ext4Layout")]
    fn cz_ext4_layout() -> Vec<u64>;

    // `FileTimestamps`, with dates as seconds since 1970. The result lists
    // `accessLo`, `accessHi`, `modificationLo`, `modificationHi`,
    // `creationLo`, `creationHi`, `nowLo` and `nowHi`.
    #[swift_bridge(swift_name = "fileTimestampsFields")]
    fn cz_file_timestamps_fields(access: f64, modification: f64, creation: f64, now: f64) -> CzResult;

    // `EXT4Unpacker.unpack(_:for:at:progress:)`, with the image as a
    // `duplicate()`.
    #[swift_bridge(swift_name = "unpackExt4")]
    fn cz_ext4_unpack(
      unpacker: RustExt4Unpacker,
      image: CzImage,
      platform: RustPlatform,
      at: &str,
      progress: RustProgressHandler,
      completion: RustCompletion,
    ) -> CzTask;

    // Each error's case, and a list of its associated values. Every
    // `PathIOError` case has only a path.
    #[swift_bridge(swift_name = "ext4ErrorKind")]
    fn ext4_error_kind(self: &CzResult) -> EXT4ErrorKind;
    #[swift_bridge(swift_name = "ext4ErrorPayload")]
    fn ext4_error_payload(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "pathIOErrorKind")]
    fn path_io_error_kind(self: &CzResult) -> PathIOErrorKind;
    #[swift_bridge(swift_name = "pathIOErrorPath")]
    fn path_io_error_path(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "formatterErrorKind")]
    fn formatter_error_kind(self: &CzResult) -> FormatterErrorKind;
    #[swift_bridge(swift_name = "formatterErrorPayload")]
    fn formatter_error_payload(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "fileXattrsStateErrorKind")]
    fn file_xattrs_state_error_kind(self: &CzResult) -> FileXattrsStateErrorKind;
    #[swift_bridge(swift_name = "fileXattrsStateErrorPayload")]
    fn file_xattrs_state_error_payload(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "unpackErrorKind")]
    fn unpack_error_kind(self: &CzResult) -> UnpackErrorKind;
    #[swift_bridge(swift_name = "unpackErrorPayload")]
    fn unpack_error_payload(self: &CzResult) -> CzResult;
  }

  extern "Swift" {
    // IO.swift
    //
    // ContainerizationIO. `next`'s result contains the next chunk, or `Absent`.
    type CzReadStream;
    #[swift_bridge(swift_name = "newReadStream")]
    fn cz_read_stream_new() -> CzResult;
    #[swift_bridge(swift_name = "readStreamWithURL")]
    fn cz_read_stream_with_url(url: &str, #[swift_bridge(label = "bufferSize")] buffer_size: usize) -> CzResult;
    #[swift_bridge(swift_name = "readStreamWithData")]
    fn cz_read_stream_with_data(data: Vec<u8>, #[swift_bridge(label = "bufferSize")] buffer_size: usize) -> CzResult;
    #[swift_bridge(swift_name = "readStream")]
    fn read_stream(self: &CzResult) -> CzReadStream;
    fn reset(self: &CzReadStream) -> CzResult;
    #[swift_bridge(swift_name = "dataStream")]
    fn data_stream(self: &CzReadStream) -> CzDataStream;
    type CzDataStream;
    fn next(self: &CzDataStream, completion: RustCompletion) -> CzTask;
    // Test only: `ReadStream.bufferSize`.
    #[swift_bridge(swift_name = "readStreamBufferSize")]
    fn cz_read_stream_buffer_size() -> isize;
    // A `ReadStream.Error`'s case, and a `noSuchFileOrDirectory`'s path.
    #[swift_bridge(swift_name = "readStreamErrorKind")]
    fn read_stream_error_kind(self: &CzResult) -> ReadStreamErrorKind;
    #[swift_bridge(swift_name = "readStreamErrorPath")]
    fn read_stream_error_path(self: &CzResult) -> String;
  }

  extern "Swift" {
    // Archive.swift
    //
    // `EXT4Unpacker.unpack(archive:compression:at:)`, with the filter as its
    // `rawValue`.
    #[swift_bridge(swift_name = "unpackExt4Archive")]
    fn cz_ext4_unpack_archive(
      unpacker: RustExt4Unpacker,
      archive: &str,
      compression: &str,
      at: &str,
      completion: RustCompletion,
    ) -> CzTask;

    // ContainerizationArchive. Enums are passed as their `rawValue`s, and a
    // `WriteEntry` argument as a `duplicate()`.
    #[swift_bridge(swift_name = "xattrFormatDescription")]
    fn cz_xattr_format_description(format: &str) -> CzResult;
    // Test only: an enum's raw values in the order of Rust's `ALL`, and
    // `ArchiveWriterConfiguration.defaultLocales`.
    #[swift_bridge(swift_name = "archiveRawValues")]
    fn cz_archive_raw_values(name: &str) -> Vec<String>;
    #[swift_bridge(swift_name = "archiveDefaultLocales")]
    fn cz_archive_default_locales() -> Vec<String>;

    type CzWriteEntry;
    #[swift_bridge(swift_name = "newWriteEntry")]
    fn cz_write_entry_new() -> CzResult;
    fn duplicate(self: &CzWriteEntry) -> CzWriteEntry;
    fn size(self: &CzWriteEntry) -> Option<i64>;
    #[swift_bridge(swift_name = "setSize")]
    fn set_size(self: &CzWriteEntry, size: Option<i64>);
    fn permissions(self: &CzWriteEntry) -> u16;
    #[swift_bridge(swift_name = "setPermissions")]
    fn set_permissions(self: &CzWriteEntry, permissions: u16);
    fn owner(self: &CzWriteEntry) -> Option<u32>;
    #[swift_bridge(swift_name = "setOwner")]
    fn set_owner(self: &CzWriteEntry, owner: Option<u32>);
    fn group(self: &CzWriteEntry) -> Option<u32>;
    #[swift_bridge(swift_name = "setGroup")]
    fn set_group(self: &CzWriteEntry, group: Option<u32>);
    fn hardlink(self: &CzWriteEntry) -> Option<String>;
    #[swift_bridge(swift_name = "setHardlink")]
    fn set_hardlink(self: &CzWriteEntry, hardlink: Option<String>);
    #[swift_bridge(swift_name = "hardlinkUtf8")]
    fn hardlink_utf8(self: &CzWriteEntry) -> Option<String>;
    #[swift_bridge(swift_name = "setHardlinkUtf8")]
    fn set_hardlink_utf8(self: &CzWriteEntry, hardlink: Option<String>);
    fn strmode(self: &CzWriteEntry) -> Option<String>;
    #[swift_bridge(swift_name = "fileType")]
    fn file_type(self: &CzWriteEntry) -> String;
    #[swift_bridge(swift_name = "setFileType")]
    fn set_file_type(self: &CzWriteEntry, #[swift_bridge(label = "fileType")] file_type: &str);
    // Dates are passed as seconds since 1970.
    #[swift_bridge(swift_name = "contentAccessDate")]
    fn content_access_date(self: &CzWriteEntry) -> Option<f64>;
    #[swift_bridge(swift_name = "setContentAccessDate")]
    fn set_content_access_date(self: &CzWriteEntry, seconds: Option<f64>);
    #[swift_bridge(swift_name = "creationDate")]
    fn creation_date(self: &CzWriteEntry) -> Option<f64>;
    #[swift_bridge(swift_name = "setCreationDate")]
    fn set_creation_date(self: &CzWriteEntry, seconds: Option<f64>);
    #[swift_bridge(swift_name = "modificationDate")]
    fn modification_date(self: &CzWriteEntry) -> Option<f64>;
    #[swift_bridge(swift_name = "setModificationDate")]
    fn set_modification_date(self: &CzWriteEntry, seconds: Option<f64>);
    fn path(self: &CzWriteEntry) -> Option<String>;
    #[swift_bridge(swift_name = "setPath")]
    fn set_path(self: &CzWriteEntry, path: Option<String>);
    #[swift_bridge(swift_name = "pathUtf8")]
    fn path_utf8(self: &CzWriteEntry) -> Option<String>;
    #[swift_bridge(swift_name = "setPathUtf8")]
    fn set_path_utf8(self: &CzWriteEntry, path: Option<String>);
    #[swift_bridge(swift_name = "symlinkTarget")]
    fn symlink_target(self: &CzWriteEntry) -> Option<String>;
    #[swift_bridge(swift_name = "setSymlinkTarget")]
    fn set_symlink_target(self: &CzWriteEntry, target: Option<String>);
    // The result contains the `[String: Data]`. The setter's values are
    // concatenated, with their lengths passed separately.
    fn xattrs(self: &CzWriteEntry) -> CzResult;
    #[swift_bridge(swift_name = "setXattrs")]
    fn set_xattrs(self: &CzWriteEntry, names: Vec<String>, lengths: Vec<u64>, values: Vec<u8>);

    // A `WriteEntry`, alone or with the data or reader an iterator returned
    // it with.
    #[swift_bridge(swift_name = "writeEntry")]
    fn write_entry(self: &CzResult) -> CzWriteEntry;
    #[swift_bridge(swift_name = "entryData")]
    fn entry_data(self: &CzResult) -> Vec<u8>;
    #[swift_bridge(swift_name = "archiveEntryReader")]
    fn archive_entry_reader(self: &CzResult) -> CzArchiveEntryReader;
    // The keys of a `[String: Data]`, and the value for a key.
    #[swift_bridge(swift_name = "dataMapKeys")]
    fn data_map_keys(self: &CzResult) -> Vec<String>;
    #[swift_bridge(swift_name = "dataMapValue")]
    fn data_map_value(self: &CzResult, key: &str) -> Vec<u8>;

    type CzArchiveWriter;
    #[swift_bridge(swift_name = "newArchiveWriter")]
    fn cz_archive_writer_new(configuration: RustArchiveWriterConfiguration) -> CzResult;
    #[swift_bridge(swift_name = "archiveWriter")]
    fn archive_writer(self: &CzResult) -> CzArchiveWriter;
    // `ArchiveWriter(format:filter:options:locales:file:)`, with its
    // arguments in a configuration.
    #[swift_bridge(swift_name = "archiveWriterWithFile")]
    fn cz_archive_writer_with_file(configuration: RustArchiveWriterConfiguration, file: &str) -> CzResult;
    // `WriteEntry(_:)`, as a method on the writer it takes.
    #[swift_bridge(swift_name = "newEntry")]
    fn new_entry(self: &CzArchiveWriter) -> CzWriteEntry;
    fn open(self: &CzArchiveWriter, file: &str) -> CzResult;
    #[swift_bridge(swift_name = "openFileDescriptor")]
    fn open_file_descriptor(
      self: &CzArchiveWriter,
      #[swift_bridge(label = "fileDescriptor")] file_descriptor: i32,
    ) -> CzResult;
    #[swift_bridge(swift_name = "finishEncoding")]
    fn finish_encoding(self: &CzArchiveWriter) -> CzResult;
    #[swift_bridge(swift_name = "makeTransactionWriter")]
    fn make_transaction_writer(self: &CzArchiveWriter) -> CzArchiveWriterTransaction;
    // `data` is ignored unless `has_data` is true.
    #[swift_bridge(swift_name = "writeEntry")]
    fn write_entry(
      self: &CzArchiveWriter,
      entry: CzWriteEntry,
      #[swift_bridge(label = "hasData")] has_data: bool,
      data: Vec<u8>,
    ) -> CzResult;
    #[swift_bridge(swift_name = "archiveDirectory")]
    fn archive_directory(self: &CzArchiveWriter, dir: &str) -> CzResult;
    fn archive(self: &CzArchiveWriter, paths: Vec<String>, base: &str) -> CzResult;

    type CzArchiveWriterTransaction;
    #[swift_bridge(swift_name = "writeHeader")]
    fn write_header(self: &CzArchiveWriterTransaction, entry: CzWriteEntry) -> CzResult;
    #[swift_bridge(swift_name = "writeChunk")]
    fn write_chunk(self: &CzArchiveWriterTransaction, data: Vec<u8>) -> CzResult;
    fn finish(self: &CzArchiveWriterTransaction) -> CzResult;

    type CzArchiveReader;
    #[swift_bridge(swift_name = "openArchiveReader")]
    fn cz_archive_reader_new(file: &str) -> CzResult;
    #[swift_bridge(swift_name = "archiveReader")]
    fn archive_reader(self: &CzResult) -> CzArchiveReader;
    #[swift_bridge(swift_name = "archiveReaderWithFormat")]
    fn cz_archive_reader_with_format(format: &str, filter: &str, file: &str) -> CzResult;
    // The reader owns the descriptor, and closes it.
    #[swift_bridge(swift_name = "archiveReaderWithFileHandle")]
    fn cz_archive_reader_with_file_handle(
      format: &str,
      filter: &str,
      #[swift_bridge(label = "fileHandle")] file_handle: i32,
    ) -> CzResult;
    #[swift_bridge(swift_name = "archiveReaderWithBundle")]
    fn cz_archive_reader_with_bundle(
      name: &str,
      bundle: Vec<u8>,
      #[swift_bridge(label = "tempDirectoryBaseName")] temp_directory_base_name: Option<String>,
    ) -> CzResult;
    fn duplicate(self: &CzArchiveReader) -> CzArchiveReader;
    #[swift_bridge(swift_name = "makeIterator")]
    fn make_iterator(self: &CzArchiveReader) -> CzArchiveIterator;
    #[swift_bridge(swift_name = "makeStreamingIterator")]
    fn make_streaming_iterator(self: &CzArchiveReader) -> CzStreamingIterator;
    #[swift_bridge(swift_name = "throwIfStreamFailed")]
    fn throw_if_stream_failed(self: &CzArchiveReader) -> CzResult;
    #[swift_bridge(swift_name = "extractContents")]
    fn extract_contents(self: &CzArchiveReader, to: &str) -> CzResult;
    // The result contains the entry and its data.
    #[swift_bridge(swift_name = "extractFile")]
    fn extract_file(self: &CzArchiveReader, path: &str) -> CzResult;

    // Each `next` result contains the entry and its data or reader, or
    // `Absent`.
    type CzArchiveIterator;
    fn next(self: &CzArchiveIterator) -> CzResult;
    type CzStreamingIterator;
    fn next(self: &CzStreamingIterator) -> CzResult;

    // `read(_:maxLength:)`. The result contains the bytes read, or an error if
    // Swift's call returns `-1`.
    type CzArchiveEntryReader;
    fn read(self: &CzArchiveEntryReader, #[swift_bridge(label = "maxLength")] max_length: usize) -> CzResult;

    // An `ArchiveError`'s case, and a list of its associated values.
    #[swift_bridge(swift_name = "archiveErrorKind")]
    fn archive_error_kind(self: &CzResult) -> ArchiveErrorKind;
    #[swift_bridge(swift_name = "archiveErrorPayload")]
    fn archive_error_payload(self: &CzResult) -> CzResult;
    // A `LibArchiveError`'s fields. Its source is another error, returned in a
    // `CzResult`.
    #[swift_bridge(swift_name = "libArchiveErrorSource")]
    fn lib_archive_error_source(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "libArchiveErrorDescription")]
    fn lib_archive_error_description(self: &CzResult) -> String;
  }

  extern "Swift" {
    // OS.swift
    //
    // ContainerizationOS. `CapabilityName` and `CapabilitySet` are returned as
    // their `description`s. Test only: `CapabilityName.allCases`' descriptions
    // and `capValue`s, and each `CapabilitySet`'s description in the order of
    // Rust's `ALL`.
    #[swift_bridge(swift_name = "capabilityNameDescriptions")]
    fn cz_capability_name_descriptions() -> Vec<String>;
    #[swift_bridge(swift_name = "capabilityNameCapValues")]
    fn cz_capability_name_cap_values() -> Vec<u32>;
    #[swift_bridge(swift_name = "capabilitySetDescriptions")]
    fn cz_capability_set_descriptions() -> Vec<String>;
    #[swift_bridge(swift_name = "parseCapabilityName")]
    fn cz_capability_name_parse(#[swift_bridge(label = "rawValue")] raw_value: &str) -> CzResult;
    #[swift_bridge(swift_name = "parseCapabilitySet")]
    fn cz_capability_set_parse(#[swift_bridge(label = "rawValue")] raw_value: &str) -> CzResult;

    // `Terminal`. A `Terminal.Size?` is passed as a flag, a width and a height,
    // and a `Terminal` argument as a `duplicate()`.
    type CzTerminal;
    #[swift_bridge(swift_name = "newTerminal")]
    fn cz_terminal_new(descriptor: i32, #[swift_bridge(label = "setInitState")] set_init_state: bool) -> CzResult;
    #[swift_bridge(swift_name = "currentTerminal")]
    fn cz_terminal_current() -> CzResult;
    #[swift_bridge(swift_name = "createTerminal")]
    fn cz_terminal_create(
      #[swift_bridge(label = "hasInitialSize")] has_initial_size: bool,
      width: u16,
      height: u16,
    ) -> CzResult;
    fn terminal(self: &CzResult) -> CzTerminal;
    #[swift_bridge(swift_name = "parentTerminal")]
    fn parent_terminal(self: &CzResult) -> CzTerminal;
    #[swift_bridge(swift_name = "childTerminal")]
    fn child_terminal(self: &CzResult) -> CzTerminal;
    #[swift_bridge(swift_name = "terminalSizeWidth")]
    fn terminal_size_width(self: &CzResult) -> u16;
    #[swift_bridge(swift_name = "terminalSizeHeight")]
    fn terminal_size_height(self: &CzResult) -> u16;
    fn duplicate(self: &CzTerminal) -> CzTerminal;
    fn handle(self: &CzTerminal) -> i32;
    fn write(self: &CzTerminal, data: Vec<u8>) -> CzResult;
    fn size(self: &CzTerminal) -> CzResult;
    #[swift_bridge(swift_name = "resizeFrom")]
    fn resize_from(self: &CzTerminal, pty: CzTerminal) -> CzResult;
    // `resize(size:)`, with the size's width and height.
    #[swift_bridge(swift_name = "resizeSize")]
    fn resize_size(self: &CzTerminal, width: u16, height: u16) -> CzResult;
    fn resize(self: &CzTerminal, width: u16, height: u16) -> CzResult;
    fn setraw(self: &CzTerminal) -> CzResult;
    #[swift_bridge(swift_name = "enableEcho")]
    fn enable_echo(self: &CzTerminal) -> CzResult;
    #[swift_bridge(swift_name = "disableEcho")]
    fn disable_echo(self: &CzTerminal) -> CzResult;
    fn close(self: &CzTerminal) -> CzResult;
    fn reset(self: &CzTerminal) -> CzResult;
    #[swift_bridge(swift_name = "tryReset")]
    fn try_reset(self: &CzTerminal);

    // `KeychainQuery`. `get`'s result contains a `KeychainQueryResult?`, and
    // `list`'s a `[RegistryInfo]`. Dates are returned as seconds since 1970.
    #[swift_bridge(swift_name = "keychainQuerySave")]
    fn cz_keychain_query_save(
      #[swift_bridge(label = "securityDomain")] security_domain: &str,
      #[swift_bridge(label = "accessGroup")] access_group: Option<String>,
      hostname: &str,
      username: &str,
      password: &str,
    ) -> CzResult;
    #[swift_bridge(swift_name = "keychainQueryDelete")]
    fn cz_keychain_query_delete(
      #[swift_bridge(label = "securityDomain")] security_domain: &str,
      #[swift_bridge(label = "accessGroup")] access_group: Option<String>,
      hostname: &str,
    ) -> CzResult;
    #[swift_bridge(swift_name = "keychainQueryGet")]
    fn cz_keychain_query_get(
      #[swift_bridge(label = "securityDomain")] security_domain: &str,
      #[swift_bridge(label = "accessGroup")] access_group: Option<String>,
      hostname: &str,
    ) -> CzResult;
    #[swift_bridge(swift_name = "keychainQueryList")]
    fn cz_keychain_query_list(
      #[swift_bridge(label = "securityDomain")] security_domain: &str,
      #[swift_bridge(label = "accessGroup")] access_group: Option<String>,
    ) -> CzResult;
    #[swift_bridge(swift_name = "keychainQueryExists")]
    fn cz_keychain_query_exists(
      #[swift_bridge(label = "securityDomain")] security_domain: &str,
      #[swift_bridge(label = "accessGroup")] access_group: Option<String>,
      hostname: &str,
    ) -> CzResult;
    #[swift_bridge(swift_name = "keychainQueryResultUsername")]
    fn keychain_query_result_username(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "keychainQueryResultPassword")]
    fn keychain_query_result_password(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "keychainQueryResultModifiedDate")]
    fn keychain_query_result_modified_date(self: &CzResult) -> f64;
    #[swift_bridge(swift_name = "keychainQueryResultCreatedDate")]
    fn keychain_query_result_created_date(self: &CzResult) -> f64;

    // `Sysctl.byName(_:)`. The result contains an `Int64`.
    #[swift_bridge(swift_name = "sysctlByName")]
    fn cz_sysctl_by_name(name: &str) -> CzResult;

    // `ProcNetSnmp(snmp:netstat:snmp6:)` and `ProcNetSnmp.read(pid:)`. The
    // result contains a `ProcNetSnmp`, read as a list of its `Counters` in
    // Swift's order. An IPv6 element is `Absent` if it is `nil`. Each
    // `Counters` is read as its `UInt64` fields, then its `UInt64?` fields as
    // numbers or `Absent`, both in Swift's order.
    #[swift_bridge(swift_name = "procNetSnmp")]
    fn cz_proc_net_snmp_new(snmp: &str, netstat: Option<String>, snmp6: Option<String>) -> CzResult;
    #[swift_bridge(swift_name = "readProcNetSnmp")]
    fn cz_proc_net_snmp_read(pid: Option<i32>) -> CzResult;
    #[swift_bridge(swift_name = "procNetSnmpCounters")]
    fn proc_net_snmp_counters(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "procNetSnmpCountersNumbers")]
    fn proc_net_snmp_counters_numbers(self: &CzResult) -> Vec<u64>;
    #[swift_bridge(swift_name = "procNetSnmpCountersOptionalNumbers")]
    fn proc_net_snmp_counters_optional_numbers(self: &CzResult) -> CzResult;

    // `File.info(_:)`, and the `FileInfo` it returns. Swift's `Int`s are
    // returned as `Int64`s.
    type CzFileInfo;
    #[swift_bridge(swift_name = "fileInfoAt")]
    fn cz_file_info(path: &str) -> CzResult;
    #[swift_bridge(swift_name = "fileInfo")]
    fn file_info(self: &CzResult) -> CzFileInfo;
    fn mode(self: &CzFileInfo) -> u16;
    fn uid(self: &CzFileInfo) -> i64;
    fn gid(self: &CzFileInfo) -> i64;
    fn dev(self: &CzFileInfo) -> i64;
    fn ino(self: &CzFileInfo) -> i64;
    fn size(self: &CzFileInfo) -> i64;
    fn path(self: &CzFileInfo) -> String;
    #[swift_bridge(swift_name = "isDirectory")]
    fn is_directory(self: &CzFileInfo) -> bool;
    #[swift_bridge(swift_name = "isPipe")]
    fn is_pipe(self: &CzFileInfo) -> bool;
    #[swift_bridge(swift_name = "isSocket")]
    fn is_socket(self: &CzFileInfo) -> bool;
    #[swift_bridge(swift_name = "isLink")]
    fn is_link(self: &CzFileInfo) -> bool;
    #[swift_bridge(swift_name = "isRegularFile")]
    fn is_regular_file(self: &CzFileInfo) -> bool;
    #[swift_bridge(swift_name = "isBlock")]
    fn is_block(self: &CzFileInfo) -> bool;
    #[swift_bridge(swift_name = "isChar")]
    fn is_char(self: &CzFileInfo) -> bool;

    // A `Stat`'s unsigned fields in Swift's order (`dev` to `rdev`), then its
    // signed fields (`size`, `blksize`, `blocks`, and each `TimeSpec`'s seconds
    // and nanoseconds).
    #[swift_bridge(swift_name = "statUnsigned")]
    fn stat_unsigned(self: &CzResult) -> Vec<u64>;
    #[swift_bridge(swift_name = "statSigned")]
    fn stat_signed(self: &CzResult) -> Vec<i64>;
    // Test only: `Binfmt.path`.
    #[swift_bridge(swift_name = "binfmtPath")]
    fn cz_binfmt_path() -> String;
    // `Binfmt.Entry.amd64()`. The result contains its fields in Swift's order.
    #[swift_bridge(swift_name = "binfmtEntryAmd64")]
    fn cz_binfmt_entry_amd64() -> CzResult;
    // A `KeychainQuery.Error`'s case and a list of its associated values, a
    // `File.Error`'s errno, and a `CapabilityParsingError`'s case and value.
    #[swift_bridge(swift_name = "keychainQueryErrorKind")]
    fn keychain_query_error_kind(self: &CzResult) -> KeychainQueryErrorKind;
    #[swift_bridge(swift_name = "keychainQueryErrorPayload")]
    fn keychain_query_error_payload(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "fileErrorNumber")]
    fn file_error_number(self: &CzResult) -> i32;
    #[swift_bridge(swift_name = "capabilityParsingErrorKind")]
    fn capability_parsing_error_kind(self: &CzResult) -> CapabilityParsingErrorKind;
    #[swift_bridge(swift_name = "capabilityParsingErrorValue")]
    fn capability_parsing_error_value(self: &CzResult) -> String;
    // A `UnixType.Error`'s name, and a `SocketError`'s case and a list of its
    // associated values.
    #[swift_bridge(swift_name = "unixTypeErrorName")]
    fn unix_type_error_name(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "socketErrorKind")]
    fn socket_error_kind(self: &CzResult) -> SocketErrorKind;
    #[swift_bridge(swift_name = "socketErrorPayload")]
    fn socket_error_payload(self: &CzResult) -> CzResult;
  }

  extern "Swift" {
    // FileDescriptorOps.swift
    //
    // `FileDescriptorOps`. Each function takes the caller's descriptor as an
    // `Int32`, and Swift doesn't close it. A descriptor that Swift opens is
    // returned as an `Int32`, and is owned by the caller. A `FilePermissions?`
    // is passed as its raw value. The result for an `EntryType?` or
    // `FileStatus?` contains the value, or `Absent`.
    #[swift_bridge(swift_name = "fileDescriptorOpsEntryType")]
    fn cz_file_descriptor_ops_entry_type(fd: i32, name: &str) -> CzResult;
    #[swift_bridge(swift_name = "fileDescriptorOpsOpenDirectory")]
    fn cz_file_descriptor_ops_open_directory(fd: i32, name: &str) -> CzResult;
    #[swift_bridge(swift_name = "fileDescriptorOpsMakeDirectory")]
    fn cz_file_descriptor_ops_make_directory(fd: i32, name: &str, permissions: Option<u16>) -> CzResult;
    #[swift_bridge(swift_name = "fileDescriptorOpsUnlink")]
    fn cz_file_descriptor_ops_unlink(fd: i32, name: &str) -> CzResult;
    #[swift_bridge(swift_name = "fileDescriptorOpsStatusOf")]
    fn cz_file_descriptor_ops_status_of(fd: i32) -> CzResult;
    #[swift_bridge(swift_name = "fileDescriptorOpsStatus")]
    fn cz_file_descriptor_ops_status(fd: i32, name: &str) -> CzResult;
    #[swift_bridge(swift_name = "fileDescriptorOpsStatusRelativePath")]
    fn cz_file_descriptor_ops_status_relative_path(
      fd: i32,
      #[swift_bridge(label = "relativePath")] relative_path: &str,
      symlinks: FileDescriptorOpsSymlinkPolicy,
    ) -> CzResult;
    #[swift_bridge(swift_name = "fileDescriptorOpsOpenFile")]
    fn cz_file_descriptor_ops_open_file(fd: i32, name: &str) -> CzResult;
    #[swift_bridge(swift_name = "fileDescriptorOpsOpenFileRelativePath")]
    fn cz_file_descriptor_ops_open_file_relative_path(
      fd: i32,
      #[swift_bridge(label = "relativePath")] relative_path: &str,
      symlinks: FileDescriptorOpsSymlinkPolicy,
    ) -> CzResult;
    #[swift_bridge(swift_name = "fileDescriptorOpsCreateFile")]
    fn cz_file_descriptor_ops_create_file(fd: i32, name: &str, permissions: Option<u16>) -> CzResult;
    #[swift_bridge(swift_name = "fileDescriptorOpsMakeSymlink")]
    fn cz_file_descriptor_ops_make_symlink(fd: i32, name: &str, target: &str) -> CzResult;
    #[swift_bridge(swift_name = "fileDescriptorOpsReadSymlink")]
    fn cz_file_descriptor_ops_read_symlink(fd: i32, name: &str) -> CzResult;
    #[swift_bridge(swift_name = "fileDescriptorOpsUnlinkRecursive")]
    fn cz_file_descriptor_ops_unlink_recursive(fd: i32, filename: &str) -> CzResult;
    #[swift_bridge(swift_name = "fileDescriptorOpsEnumerate")]
    fn cz_file_descriptor_ops_enumerate(fd: i32, body: RustEnumerate) -> CzResult;
    #[swift_bridge(swift_name = "fileDescriptorOpsGetCanonicalPath")]
    fn cz_file_descriptor_ops_get_canonical_path(fd: i32) -> CzResult;
    #[swift_bridge(swift_name = "fileDescriptorOpsMkdir")]
    fn cz_file_descriptor_ops_mkdir(
      fd: i32,
      #[swift_bridge(label = "relativePath")] relative_path: &str,
      permissions: Option<u16>,
      #[swift_bridge(label = "makeIntermediates")] make_intermediates: bool,
      completion: RustWithDescriptor,
    ) -> CzResult;
    // Test only: `FileDescriptorOps.maximumSymlinksFollowed`.
    #[swift_bridge(swift_name = "fileDescriptorOpsMaximumSymlinksFollowed")]
    fn cz_file_descriptor_ops_maximum_symlinks_followed() -> usize;
    // An `EntryType`, and a `FileStatus`'s fields.
    #[swift_bridge(swift_name = "entryType")]
    fn entry_type(self: &CzResult) -> FileDescriptorOpsEntryType;
    #[swift_bridge(swift_name = "statusType")]
    fn status_type(self: &CzResult) -> FileDescriptorOpsEntryType;
    #[swift_bridge(swift_name = "statusPermissions")]
    fn status_permissions(self: &CzResult) -> u16;
    #[swift_bridge(swift_name = "statusSize")]
    fn status_size(self: &CzResult) -> i64;
    #[swift_bridge(swift_name = "statusUserId")]
    fn status_user_id(self: &CzResult) -> u32;
    #[swift_bridge(swift_name = "statusGroupId")]
    fn status_group_id(self: &CzResult) -> u32;
    #[swift_bridge(swift_name = "statusModificationSeconds")]
    fn status_modification_seconds(self: &CzResult) -> i64;
    #[swift_bridge(swift_name = "statusModificationNanoseconds")]
    fn status_modification_nanoseconds(self: &CzResult) -> i64;
    // A `FileDescriptorOps.Error`'s case, and its associated values.
    #[swift_bridge(swift_name = "fileDescriptorOpsErrorKind")]
    fn file_descriptor_ops_error_kind(self: &CzResult) -> FileDescriptorOpsErrorKind;
    #[swift_bridge(swift_name = "fileDescriptorOpsErrorEntryType")]
    fn file_descriptor_ops_error_entry_type(self: &CzResult) -> FileDescriptorOpsEntryType;
    #[swift_bridge(swift_name = "fileDescriptorOpsErrorOperation")]
    fn file_descriptor_ops_error_operation(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "fileDescriptorOpsErrorNumber")]
    fn file_descriptor_ops_error_number(self: &CzResult) -> i32;
  }

  extern "Swift" {
    // VolumeSubpath.swift
    //
    // `VolumeSubpath`. `extract(from:)`'s result contains the subpath and the
    // other options.
    #[swift_bridge(swift_name = "volumeSubpathIsSubpathMount")]
    fn cz_volume_subpath_is_subpath_mount(options: Vec<String>) -> CzResult;
    #[swift_bridge(swift_name = "volumeSubpathExtract")]
    fn cz_volume_subpath_extract(options: Vec<String>) -> CzResult;
    #[swift_bridge(swift_name = "volumeSubpathToMountOption")]
    fn cz_volume_subpath_to_mount_option(subpath: &str) -> CzResult;
    #[swift_bridge(swift_name = "volumeSubpathExtractedSubpath")]
    fn volume_subpath_extracted_subpath(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "volumeSubpathExtractedOptions")]
    fn volume_subpath_extracted_options(self: &CzResult) -> Vec<String>;
    // A `VolumeSubpath.Error`'s case, and its associated values.
    #[swift_bridge(swift_name = "volumeSubpathErrorKind")]
    fn volume_subpath_error_kind(self: &CzResult) -> VolumeSubpathErrorKind;
    #[swift_bridge(swift_name = "volumeSubpathErrorSubpath")]
    fn volume_subpath_error_subpath(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "volumeSubpathErrorReason")]
    fn volume_subpath_error_reason(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "volumeSubpathErrorOptions")]
    fn volume_subpath_error_options(self: &CzResult) -> Vec<String>;
    #[swift_bridge(swift_name = "volumeSubpathErrorNumber")]
    fn volume_subpath_error_number(self: &CzResult) -> i32;
  }

  extern "Swift" {
    // Model/ContainerModel.swift
    //
    // `Mount` and `ExitStatus`, field by field.
    #[swift_bridge(swift_name = "mountType")]
    fn mount_type(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "mountSource")]
    fn mount_source(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "mountDestination")]
    fn mount_destination(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "mountOptions")]
    fn mount_options(self: &CzResult) -> Vec<String>;
    #[swift_bridge(swift_name = "mountRuntimeOptionsKind")]
    fn mount_runtime_options_kind(self: &CzResult) -> RuntimeOptionsKind;
    #[swift_bridge(swift_name = "mountRuntimeOptions")]
    fn mount_runtime_options(self: &CzResult) -> Vec<String>;
    #[swift_bridge(swift_name = "exitCode")]
    fn exit_code(self: &CzResult) -> i32;
    #[swift_bridge(swift_name = "exitedAt")]
    fn exited_at(self: &CzResult) -> f64;
  }

  extern "Swift" {
    // Model/VMModel.swift
    //
    // `AttachedFilesystem`, field by field.
    #[swift_bridge(swift_name = "attachedFilesystemType")]
    fn attached_filesystem_type(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "attachedFilesystemSource")]
    fn attached_filesystem_source(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "attachedFilesystemDestination")]
    fn attached_filesystem_destination(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "attachedFilesystemOptions")]
    fn attached_filesystem_options(self: &CzResult) -> Vec<String>;
  }

  extern "Swift" {
    // Values.swift
    //
    // Methods of Containerization's value types. Each takes the value as an
    // argument, and its result contains the Swift method's return value.
    //
    // A `Kernel.CommandLine` is passed as its two lists. The result of each
    // edit contains the edited command line.
    #[swift_bridge(swift_name = "kernelCommandLineAddDebug")]
    fn cz_kernel_command_line_add_debug(
      #[swift_bridge(label = "kernelArgs")] kernel_args: Vec<String>,
      #[swift_bridge(label = "initArgs")] init_args: Vec<String>,
    ) -> CzResult;
    #[swift_bridge(swift_name = "kernelCommandLineAddPanic")]
    fn cz_kernel_command_line_add_panic(
      #[swift_bridge(label = "kernelArgs")] kernel_args: Vec<String>,
      #[swift_bridge(label = "initArgs")] init_args: Vec<String>,
      level: i64,
    ) -> CzResult;
    #[swift_bridge(swift_name = "kernelCommandLineSetAgentLogLevel")]
    fn cz_kernel_command_line_set_agent_log_level(
      #[swift_bridge(label = "kernelArgs")] kernel_args: Vec<String>,
      #[swift_bridge(label = "initArgs")] init_args: Vec<String>,
      level: LogLevel,
    ) -> CzResult;
    #[swift_bridge(swift_name = "commandLineKernelArgs")]
    fn command_line_kernel_args(self: &CzResult) -> Vec<String>;
    #[swift_bridge(swift_name = "commandLineInitArgs")]
    fn command_line_init_args(self: &CzResult) -> Vec<String>;
    // `clone(to:)`'s result contains a `Mount`, `tagHash`'s a string, and
    // `chDiskConfig(id:)`'s a `CloudHypervisor.DiskConfig` or `Absent`.
    #[swift_bridge(swift_name = "cloneMount")]
    fn cz_mount_clone(mount: RustMount, to: &str) -> CzResult;
    #[swift_bridge(swift_name = "mountTagHash")]
    fn cz_mount_tag_hash(mount: RustMount) -> CzResult;
    #[swift_bridge(swift_name = "mountChDiskConfig")]
    fn cz_mount_ch_disk_config(mount: RustMount, id: &str) -> CzResult;
    #[swift_bridge(swift_name = "validateDNS")]
    fn cz_dns_validate(dns: RustDns) -> CzResult;
    #[swift_bridge(swift_name = "dnsResolvConf")]
    fn cz_dns_resolv_conf(dns: RustDns) -> CzResult;
    #[swift_bridge(swift_name = "hostsFile")]
    fn cz_hosts_file(hosts: RustHosts) -> CzResult;
    #[swift_bridge(swift_name = "hostsEntryRendered")]
    fn cz_hosts_entry_rendered(entry: RustHostsEntry) -> CzResult;
    // The result contains a `Hosts.Entry`.
    #[swift_bridge(swift_name = "namedHostsEntry")]
    fn cz_hosts_entry_named(name: HostsEntryName, comment: Option<String>) -> CzResult;
    #[swift_bridge(swift_name = "hostsEntryIpAddress")]
    fn hosts_entry_ip_address(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "hostsEntryHostnames")]
    fn hosts_entry_hostnames(self: &CzResult) -> Vec<String>;
    #[swift_bridge(swift_name = "hostsEntryComment")]
    fn hosts_entry_comment(self: &CzResult) -> Option<String>;
    // The result contains an `ExitStatus`.
    #[swift_bridge(swift_name = "newExitStatus")]
    fn cz_exit_status_new(#[swift_bridge(label = "exitCode")] exit_code: i32) -> CzResult;
    // The result contains the kind's `description`.
    #[swift_bridge(swift_name = "parseLinuxRLimitKind")]
    fn cz_linux_rlimit_kind_parse(string: &str) -> CzResult;
    // Swift populates `seed` with the configuration it creates, and passes it
    // to `receive`.
    #[swift_bridge(swift_name = "linuxProcessConfigurationFromImageConfig")]
    fn cz_linux_process_configuration_from_image_config(
      config: RustImageConfig,
      seed: RustLinuxProcessConfiguration,
      receive: RustConfigureProcess,
    ) -> CzResult;
    // Swift reads `process`, sets its terminal, writes the changes back to
    // `process`, and passes it to `receive`.
    #[swift_bridge(swift_name = "linuxProcessConfigurationSetTerminalIO")]
    fn cz_linux_process_configuration_set_terminal_io(
      process: RustLinuxProcessConfiguration,
      terminal: CzTerminal,
      receive: RustConfigureProcess,
    ) -> CzResult;
    // `Signal`. The parse functions' results contain a raw value, the maps' a
    // `[String: Int32]`, `platformName`'s a name or `Absent`, and
    // `linuxSignal`'s a raw value or `Absent`.
    #[swift_bridge(swift_name = "parseSignal")]
    fn cz_signal_parse(name: &str) -> CzResult;
    #[swift_bridge(swift_name = "parseSignalFrom")]
    fn cz_signal_parse_from(name: &str, names: Vec<String>, values: Vec<i32>) -> CzResult;
    #[swift_bridge(swift_name = "linuxSignals")]
    fn cz_signal_linux() -> CzResult;
    #[swift_bridge(swift_name = "platformSignals")]
    fn cz_signal_platform() -> CzResult;
    #[swift_bridge(swift_name = "signalPlatformName")]
    fn cz_signal_platform_name(signal: i32) -> CzResult;
    #[swift_bridge(swift_name = "signalLinuxSignal")]
    fn cz_signal_linux_signal(signal: i32) -> CzResult;

    // Test only: `LinuxRLimit.Kind`'s descriptions in Swift's order;
    // `LinuxCapabilities.allCapabilities` and `defaultOCICapabilities`, as
    // their `toOCI()`; the raw values of `Signal.Linux`'s and
    // `Signal.Darwin`'s signals, in Swift's order, with `rtmin()` last in
    // Linux's; and the raw values of `SystemPlatform.OS.allCases` and then
    // `Architecture.allCases`.
    #[swift_bridge(swift_name = "linuxRLimitKindDescriptions")]
    fn cz_linux_rlimit_kind_descriptions() -> Vec<String>;
    #[swift_bridge(swift_name = "linuxCapabilitiesPresets")]
    fn cz_linux_capabilities_presets() -> CzResult;
    #[swift_bridge(swift_name = "linuxSignalValues")]
    fn cz_signal_linux_values() -> Vec<i32>;
    #[swift_bridge(swift_name = "darwinSignalValues")]
    fn cz_signal_darwin_values() -> Vec<i32>;
    #[swift_bridge(swift_name = "systemPlatformRawValues")]
    fn cz_system_platform_raw_values() -> Vec<String>;
    // A `SignalError`'s signal.
    #[swift_bridge(swift_name = "signalErrorSignal")]
    fn signal_error_signal(self: &CzResult) -> String;
  }

  extern "Swift" {
    // LocalContentStore.swift
    type CzLocalContentStore;
    #[swift_bridge(swift_name = "openLocalContentStore")]
    fn cz_local_content_store_new(path: &str) -> CzResult;
    #[swift_bridge(swift_name = "localContentStore")]
    fn local_content_store(self: &CzResult) -> CzLocalContentStore;
    fn get(self: &CzLocalContentStore, digest: &str, completion: RustCompletion) -> CzTask;
    fn copy(self: &CzLocalContentStore, digest: &str, to: &str, completion: RustCompletion) -> CzTask;
    #[swift_bridge(swift_name = "deleteDigests")]
    fn delete_digests(self: &CzLocalContentStore, digests: Vec<String>, completion: RustCompletion) -> CzTask;
    #[swift_bridge(swift_name = "deleteKeeping")]
    fn delete_keeping(self: &CzLocalContentStore, keeping: Vec<String>, completion: RustCompletion) -> CzTask;
    #[swift_bridge(swift_name = "totalAllocatedSize")]
    fn total_allocated_size(self: &CzLocalContentStore, completion: RustCompletion) -> CzTask;
    fn duplicate(self: &CzLocalContentStore) -> CzLocalContentStore;
    fn ingest(self: &CzLocalContentStore, body: RustIngest, completion: RustCompletion) -> CzTask;
    #[swift_bridge(swift_name = "newIngestSession")]
    fn new_ingest_session(self: &CzLocalContentStore, completion: RustCompletion) -> CzTask;
    #[swift_bridge(swift_name = "completeIngestSession")]
    fn complete_ingest_session(self: &CzLocalContentStore, id: &str, completion: RustCompletion) -> CzTask;
    #[swift_bridge(swift_name = "cancelIngestSession")]
    fn cancel_ingest_session(self: &CzLocalContentStore, id: &str, completion: RustCompletion) -> CzTask;
    // The ID and directory returned by `newIngestSession`.
    #[swift_bridge(swift_name = "ingestSessionId")]
    fn ingest_session_id(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "ingestSessionDirectory")]
    fn ingest_session_directory(self: &CzResult) -> String;

    // `LocalContent(path:)`. The result contains a `Content`.
    #[swift_bridge(swift_name = "openLocalContent")]
    fn cz_local_content_open(path: &str) -> CzResult;
    // Test only: Swift's value of a constant that Rust duplicates.
    #[swift_bridge(swift_name = "localContentMaxDecodedSize")]
    fn cz_local_content_max_decoded_size() -> isize;

    // A `Content?`. Rust checks `is_some` before calling any other method.
    type CzContent;
    fn content(self: &CzResult) -> CzContent;
    #[swift_bridge(swift_name = "isSome")]
    fn is_some(self: &CzContent) -> bool;
    fn path(self: &CzContent) -> String;
    fn digest(self: &CzContent) -> CzResult;
    fn size(self: &CzContent) -> CzResult;
    fn data(self: &CzContent) -> CzResult;
    #[swift_bridge(swift_name = "dataOffsetLength")]
    fn data_offset_length(self: &CzContent, offset: u64, length: usize) -> CzResult;
  }

  extern "Swift" {
    // ContentWriter.swift
    type CzContentWriter;
    #[swift_bridge(swift_name = "openContentWriter")]
    fn cz_content_writer_new(base: &str) -> CzResult;
    #[swift_bridge(swift_name = "contentWriter")]
    fn content_writer(self: &CzResult) -> CzContentWriter;
    fn write(self: &CzContentWriter, data: Vec<u8>) -> CzResult;
    fn create(self: &CzContentWriter, from: &str) -> CzResult;
    #[swift_bridge(swift_name = "copyContent")]
    fn cz_content_writer_copy(from: &str, destination: &str) -> CzResult;
    // The size and digest of the content a `ContentWriter` wrote.
    #[swift_bridge(swift_name = "writtenSize")]
    fn written_size(self: &CzResult) -> i64;
    #[swift_bridge(swift_name = "writtenDigest")]
    fn written_digest(self: &CzResult) -> String;
  }

  extern "Swift" {
    // Authentication.swift
    //
    // An `Authentication?`.
    type CzAuthentication;
    #[swift_bridge(swift_name = "basicAuthentication")]
    fn cz_basic_authentication(username: &str, password: &str) -> CzResult;
    #[swift_bridge(swift_name = "noAuthentication")]
    fn cz_no_authentication() -> CzResult;
    fn authentication(self: &CzResult) -> CzAuthentication;
    fn duplicate(self: &CzAuthentication) -> CzAuthentication;
    fn token(self: &CzAuthentication, completion: RustCompletion) -> CzTask;

    // `KeychainHelper`, as its security domain and access group. `list`'s
    // result contains a `[RegistryInfo]`, with dates as seconds since 1970.
    #[swift_bridge(swift_name = "keychainHelperLookup")]
    fn cz_keychain_helper_lookup(
      #[swift_bridge(label = "securityDomain")] security_domain: &str,
      #[swift_bridge(label = "accessGroup")] access_group: Option<String>,
      hostname: &str,
    ) -> CzResult;
    #[swift_bridge(swift_name = "keychainHelperList")]
    fn cz_keychain_helper_list(
      #[swift_bridge(label = "securityDomain")] security_domain: &str,
      #[swift_bridge(label = "accessGroup")] access_group: Option<String>,
    ) -> CzResult;
    #[swift_bridge(swift_name = "keychainHelperDelete")]
    fn cz_keychain_helper_delete(
      #[swift_bridge(label = "securityDomain")] security_domain: &str,
      #[swift_bridge(label = "accessGroup")] access_group: Option<String>,
      hostname: &str,
    ) -> CzResult;
    #[swift_bridge(swift_name = "keychainHelperSave")]
    fn cz_keychain_helper_save(
      #[swift_bridge(label = "securityDomain")] security_domain: &str,
      #[swift_bridge(label = "accessGroup")] access_group: Option<String>,
      hostname: &str,
      username: &str,
      password: &str,
    ) -> CzResult;
    #[swift_bridge(swift_name = "registryInfoHostname")]
    fn registry_info_hostname(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "registryInfoUsername")]
    fn registry_info_username(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "registryInfoModifiedDate")]
    fn registry_info_modified_date(self: &CzResult) -> f64;
    #[swift_bridge(swift_name = "registryInfoCreatedDate")]
    fn registry_info_created_date(self: &CzResult) -> f64;
    // A `KeychainHelper.Error`'s case, and a `queryError`'s message.
    #[swift_bridge(swift_name = "keychainHelperErrorKind")]
    fn keychain_helper_error_kind(self: &CzResult) -> KeychainHelperErrorKind;
    #[swift_bridge(swift_name = "keychainHelperErrorMessage")]
    fn keychain_helper_error_message(self: &CzResult) -> String;
  }

  extern "Swift" {
    // RegistryClient.swift
    //
    // `RegistryClient`'s inits. `max_retries` and `retry_interval` are ignored
    // unless `has_retry_options` is true.
    type CzRegistryClient;
    #[swift_bridge(swift_name = "newRegistryClient")]
    fn cz_registry_client_new(reference: &str, insecure: bool, auth: CzAuthentication) -> CzResult;
    #[swift_bridge(swift_name = "registryClientWithHost")]
    fn cz_registry_client_with_host(
      host: &str,
      scheme: Option<String>,
      port: Option<u16>,
      authentication: CzAuthentication,
      #[swift_bridge(label = "clientID")] client_id: Option<String>,
      #[swift_bridge(label = "hasRetryOptions")] has_retry_options: bool,
      #[swift_bridge(label = "maxRetries")] max_retries: isize,
      #[swift_bridge(label = "retryInterval")] retry_interval: u64,
      #[swift_bridge(label = "bufferSize")] buffer_size: usize,
    ) -> CzResult;
    #[swift_bridge(swift_name = "registryClient")]
    fn registry_client(self: &CzResult) -> CzRegistryClient;
    fn ping(self: &CzRegistryClient, completion: RustCompletion) -> CzTask;
    fn resolve(self: &CzRegistryClient, name: &str, tag: &str, completion: RustCompletion) -> CzTask;
    #[swift_bridge(swift_name = "fetchData")]
    fn fetch_data(
      self: &CzRegistryClient,
      name: &str,
      descriptor: RustDescriptor,
      completion: RustCompletion,
    ) -> CzTask;
    // The result contains the size and the digest, like `ContentWriter`'s.
    #[swift_bridge(swift_name = "fetchBlob")]
    fn fetch_blob(
      self: &CzRegistryClient,
      name: &str,
      descriptor: RustDescriptor,
      into: &str,
      progress: RustProgressHandler,
      completion: RustCompletion,
    ) -> CzTask;
    fn catalog(
      self: &CzRegistryClient,
      prefix: Option<String>,
      #[swift_bridge(label = "maxEntries")] max_entries: isize,
      completion: RustCompletion,
    ) -> CzTask;
    fn tags(
      self: &CzRegistryClient,
      name: &str,
      #[swift_bridge(label = "maxEntries")] max_entries: isize,
      completion: RustCompletion,
    ) -> CzTask;
    // Test only: Swift's value of a constant that Rust duplicates.
    #[swift_bridge(swift_name = "registryClientDefaultMaxListEntries")]
    fn cz_registry_client_default_max_list_entries() -> isize;
    fn referrers(
      self: &CzRegistryClient,
      name: &str,
      digest: &str,
      #[swift_bridge(label = "artifactType")] artifact_type: Option<String>,
      completion: RustCompletion,
    ) -> CzTask;
    // A `RegistryClient.Error`'s case, and a list of its associated values.
    #[swift_bridge(swift_name = "registryClientErrorKind")]
    fn registry_client_error_kind(self: &CzResult) -> RegistryClientErrorKind;
    #[swift_bridge(swift_name = "registryClientErrorPayload")]
    fn registry_client_error_payload(self: &CzResult) -> CzResult;
  }

  extern "Swift" {
    // ImageStore.swift
    type CzImageStore;
    #[swift_bridge(swift_name = "openImageStore")]
    fn cz_image_store_new(path: &str) -> CzResult;
    #[swift_bridge(swift_name = "defaultImageStore")]
    fn cz_image_store_default() -> CzResult;
    #[swift_bridge(swift_name = "imageStore")]
    fn image_store(self: &CzResult) -> CzImageStore;
    // `ImageStore(path:contentStore:)` and `Image(description:contentStore:)`,
    // as methods on the content store they take.
    #[swift_bridge(swift_name = "imageStore")]
    fn image_store(self: &CzLocalContentStore, path: &str) -> CzResult;
    fn image(self: &CzLocalContentStore, description: RustImageDescription) -> CzImage;
    fn path(self: &CzImageStore) -> String;
    fn get(self: &CzImageStore, reference: &str, pull: bool, completion: RustCompletion) -> CzTask;
    // The result contains an image, or `Absent`.
    #[swift_bridge(swift_name = "getOrNil")]
    fn get_or_nil(self: &CzImageStore, reference: &str, completion: RustCompletion) -> CzTask;
    fn list(self: &CzImageStore, completion: RustCompletion) -> CzTask;
    fn delete(
      self: &CzImageStore,
      reference: &str,
      #[swift_bridge(label = "performCleanup")] perform_cleanup: bool,
      completion: RustCompletion,
    ) -> CzTask;
    fn tag(self: &CzImageStore, existing: &str, new: &str, completion: RustCompletion) -> CzTask;
    // Here and below, `platform` is ignored unless `has_platform` is true.
    fn pull(
      self: &CzImageStore,
      reference: &str,
      #[swift_bridge(label = "hasPlatform")] has_platform: bool,
      platform: RustPlatform,
      insecure: bool,
      auth: CzAuthentication,
      progress: RustProgressHandler,
      #[swift_bridge(label = "maxConcurrentDownloads")] max_concurrent_downloads: usize,
      completion: RustCompletion,
    ) -> CzTask;
    // The result contains a list of platforms.
    fn platforms(
      self: &CzImageStore,
      reference: &str,
      insecure: bool,
      auth: CzAuthentication,
      completion: RustCompletion,
    ) -> CzTask;
    fn push(
      self: &CzImageStore,
      reference: &str,
      #[swift_bridge(label = "hasPlatform")] has_platform: bool,
      platform: RustPlatform,
      insecure: bool,
      auth: CzAuthentication,
      progress: RustProgressHandler,
      completion: RustCompletion,
    ) -> CzTask;
    #[swift_bridge(swift_name = "pushReferences")]
    fn push_references(
      self: &CzImageStore,
      references: Vec<String>,
      #[swift_bridge(label = "hasPlatform")] has_platform: bool,
      platform: RustPlatform,
      insecure: bool,
      auth: CzAuthentication,
      #[swift_bridge(label = "maxConcurrentUploads")] max_concurrent_uploads: usize,
      progress: RustProgressHandler,
      completion: RustCompletion,
    ) -> CzTask;
    #[swift_bridge(swift_name = "getInitImage")]
    fn get_init_image(
      self: &CzImageStore,
      reference: &str,
      auth: CzAuthentication,
      progress: RustProgressHandler,
      completion: RustCompletion,
    ) -> CzTask;
    fn save(
      self: &CzImageStore,
      references: Vec<String>,
      out: &str,
      #[swift_bridge(label = "hasPlatform")] has_platform: bool,
      platform: RustPlatform,
      completion: RustCompletion,
    ) -> CzTask;
    #[swift_bridge(swift_name = "cleanUpOrphanedBlobs")]
    fn clean_up_orphaned_blobs(self: &CzImageStore, completion: RustCompletion) -> CzTask;
    #[swift_bridge(swift_name = "calculateOrphanedBlobsSize")]
    fn calculate_orphaned_blobs_size(self: &CzImageStore, completion: RustCompletion) -> CzTask;
    fn create(self: &CzImageStore, description: RustImageDescription, completion: RustCompletion) -> CzTask;
    fn load(self: &CzImageStore, from: &str, progress: RustProgressHandler, completion: RustCompletion) -> CzTask;
    #[swift_bridge(swift_name = "loadAs")]
    fn load_as(
      self: &CzImageStore,
      from: &str,
      reference: &str,
      #[swift_bridge(label = "hasPlatform")] has_platform: bool,
      platform: RustPlatform,
      progress: RustProgressHandler,
      completion: RustCompletion,
    ) -> CzTask;
    // `InitImage.create` and `KernelImage.create`, as methods on the image
    // store they take. The content store is passed as a `duplicate()`, and
    // `labels` as its keys and values.
    #[swift_bridge(swift_name = "createInitImage")]
    fn create_init_image(
      self: &CzImageStore,
      reference: &str,
      rootfs: &str,
      platform: RustPlatform,
      #[swift_bridge(label = "labelKeys")] label_keys: Vec<String>,
      #[swift_bridge(label = "labelValues")] label_values: Vec<String>,
      #[swift_bridge(label = "contentStore")] content_store: CzLocalContentStore,
      completion: RustCompletion,
    ) -> CzTask;
    #[swift_bridge(swift_name = "createKernelImage")]
    fn create_kernel_image(
      self: &CzImageStore,
      reference: &str,
      binaries: Vec<RustKernel>,
      #[swift_bridge(label = "labelKeys")] label_keys: Vec<String>,
      #[swift_bridge(label = "labelValues")] label_values: Vec<String>,
      #[swift_bridge(label = "contentStore")] content_store: CzLocalContentStore,
      completion: RustCompletion,
    ) -> CzTask;

    type CzImages;
    fn images(self: &CzResult) -> CzImages;
    fn len(self: &CzImages) -> usize;
    fn at(self: &CzImages, index: usize) -> CzImage;

    type CzImage;
    fn image(self: &CzResult) -> CzImage;
    fn duplicate(self: &CzImage) -> CzImage;
    fn reference(self: &CzImage) -> String;
    fn digest(self: &CzImage) -> String;
    #[swift_bridge(swift_name = "mediaType")]
    fn media_type(self: &CzImage) -> String;
    fn descriptor(self: &CzImage) -> CzResult;
    fn index(self: &CzImage, completion: RustCompletion) -> CzTask;
    fn manifest(self: &CzImage, platform: RustPlatform, completion: RustCompletion) -> CzTask;
    #[swift_bridge(swift_name = "descriptorFor")]
    fn descriptor_for(self: &CzImage, platform: RustPlatform, completion: RustCompletion) -> CzTask;
    fn config(self: &CzImage, platform: RustPlatform, completion: RustCompletion) -> CzTask;
    #[swift_bridge(swift_name = "referencedDigests")]
    fn referenced_digests(self: &CzImage, completion: RustCompletion) -> CzTask;
    #[swift_bridge(swift_name = "getContent")]
    fn get_content(self: &CzImage, digest: &str, completion: RustCompletion) -> CzTask;
    // `InitImage(image:)` and `KernelImage(image:)`.
    #[swift_bridge(swift_name = "initImage")]
    fn init_image(self: &CzImage) -> CzInitImage;
    #[swift_bridge(swift_name = "kernelImage")]
    fn kernel_image(self: &CzImage) -> CzKernelImage;

    type CzKernelImage;
    #[swift_bridge(swift_name = "kernelImage")]
    fn kernel_image(self: &CzResult) -> CzKernelImage;
    fn duplicate(self: &CzKernelImage) -> CzKernelImage;
    fn name(self: &CzKernelImage) -> String;
    fn kernel(self: &CzKernelImage, platform: RustSystemPlatform, completion: RustCompletion) -> CzTask;
    // Test only: Swift's value of a constant that Rust duplicates.
    #[swift_bridge(swift_name = "kernelImageMediaType")]
    fn cz_kernel_image_media_type() -> String;
    // `Kernel`, field by field.
    #[swift_bridge(swift_name = "kernelPath")]
    fn kernel_path(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "kernelPlatformOs")]
    fn kernel_platform_os(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "kernelPlatformArchitecture")]
    fn kernel_platform_architecture(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "kernelKernelArgs")]
    fn kernel_kernel_args(self: &CzResult) -> Vec<String>;
    #[swift_bridge(swift_name = "kernelInitArgs")]
    fn kernel_init_args(self: &CzResult) -> Vec<String>;

    type CzInitImage;
    #[swift_bridge(swift_name = "initImage")]
    fn init_image(self: &CzResult) -> CzInitImage;
    fn duplicate(self: &CzInitImage) -> CzInitImage;
    fn name(self: &CzInitImage) -> String;
    #[swift_bridge(swift_name = "initBlock")]
    fn init_block(self: &CzInitImage, at: &str, platform: RustSystemPlatform, completion: RustCompletion) -> CzTask;

    // An `[Image]` populated from Rust, for `SnapshotManager.delete(keeping:)`.
    // swift-bridge 0.1.59 can't pass a `Vec` of a Swift type.
    type CzImageList;
    #[swift_bridge(swift_name = "newImageList")]
    fn cz_image_list_new() -> CzImageList;
    fn push(self: &CzImageList, image: CzImage);
  }

  extern "Swift" {
    // SnapshotManager.swift
    //
    // Each method takes the image as a `duplicate()`. `platform` is ignored
    // unless `has_platform` is true, and defaults to `Platform.current`.
    // `unpack` and `get` return the snapshot's path, and `get` returns `Absent`
    // for `nil`. `delete` returns an unlabeled `([String], UInt64)`, which is
    // read with `strings` and `uint64`.
    type CzSnapshotManager;
    #[swift_bridge(swift_name = "snapshotManager")]
    fn snapshot_manager(self: &CzResult) -> CzSnapshotManager;
    #[swift_bridge(swift_name = "snapshotManager")]
    fn cz_snapshot_manager_new(
      path: &str,
      #[swift_bridge(label = "capacityInBytes")] capacity_in_bytes: u64,
    ) -> CzResult;
    fn duplicate(self: &CzSnapshotManager) -> CzSnapshotManager;
    fn path(self: &CzSnapshotManager) -> String;
    fn unpack(
      self: &CzSnapshotManager,
      image: CzImage,
      #[swift_bridge(label = "hasPlatform")] has_platform: bool,
      platform: RustPlatform,
      progress: RustProgressHandler,
      completion: RustCompletion,
    ) -> CzTask;
    fn get(
      self: &CzSnapshotManager,
      image: CzImage,
      #[swift_bridge(label = "hasPlatform")] has_platform: bool,
      platform: RustPlatform,
      completion: RustCompletion,
    ) -> CzTask;
    #[swift_bridge(swift_name = "snapshotKey")]
    fn cz_snapshot_manager_key(
      image: CzImage,
      #[swift_bridge(label = "hasPlatform")] has_platform: bool,
      platform: RustPlatform,
      completion: RustCompletion,
    ) -> CzTask;
    #[swift_bridge(swift_name = "clone")]
    fn clone_to(
      self: &CzSnapshotManager,
      image: CzImage,
      #[swift_bridge(label = "hasPlatform")] has_platform: bool,
      platform: RustPlatform,
      to: &str,
      completion: RustCompletion,
    ) -> CzTask;
    fn delete(self: &CzSnapshotManager, keeping: CzImageList, completion: RustCompletion) -> CzTask;

    // A `SnapshotManager?`, for the container manager's inits. It exists for
    // the same reason as `CzNetwork`.
    type CzSnapshots;
    #[swift_bridge(swift_name = "noSnapshots")]
    fn cz_no_snapshots() -> CzSnapshots;
    #[swift_bridge(swift_name = "asSnapshots")]
    fn as_snapshots(self: &CzSnapshotManager) -> CzSnapshots;
  }

  extern "Swift" {
    // ContainerManager.swift
    //
    // `create` and the `createWithRootfs` methods take the image as a
    // `duplicate()`, because swift-bridge can't pass a `&` Swift type. Swift
    // populates each create method's `seed` with the manager's initial
    // configuration, then passes it to `configuration`.
    type CzContainerManager;
    #[swift_bridge(swift_name = "containerManager")]
    fn container_manager(self: &CzResult) -> CzContainerManager;
    // `ContainerManager`'s inits that take an image store are methods on that
    // store, because swift-bridge can't pass a `&` Swift type as an argument.
    #[swift_bridge(swift_name = "containerManager")]
    fn container_manager(
      self: &CzImageStore,
      kernel: RustKernel,
      initfs: RustMount,
      network: CzNetwork,
      rosetta: bool,
      #[swift_bridge(label = "nestedVirtualization")] nested_virtualization: bool,
      snapshots: CzSnapshots,
    ) -> CzResult;
    #[swift_bridge(swift_name = "containerManager")]
    fn container_manager_with_initfs_reference(
      self: &CzImageStore,
      kernel: RustKernel,
      #[swift_bridge(label = "initfsReference")] initfs_reference: &str,
      network: CzNetwork,
      rosetta: bool,
      #[swift_bridge(label = "nestedVirtualization")] nested_virtualization: bool,
      snapshots: CzSnapshots,
      completion: RustCompletion,
    ) -> CzTask;
    #[swift_bridge(swift_name = "containerManagerAtRoot")]
    fn cz_container_manager_at_root(
      kernel: RustKernel,
      initfs: RustMount,
      root: Option<String>,
      network: CzNetwork,
      rosetta: bool,
      #[swift_bridge(label = "nestedVirtualization")] nested_virtualization: bool,
      snapshots: CzSnapshots,
    ) -> CzResult;
    #[swift_bridge(swift_name = "containerManagerAtRoot")]
    fn cz_container_manager_at_root_with_initfs_reference(
      kernel: RustKernel,
      #[swift_bridge(label = "initfsReference")] initfs_reference: &str,
      root: Option<String>,
      network: CzNetwork,
      rosetta: bool,
      #[swift_bridge(label = "nestedVirtualization")] nested_virtualization: bool,
      snapshots: CzSnapshots,
      completion: RustCompletion,
    ) -> CzTask;
    #[swift_bridge(swift_name = "imageStore")]
    fn image_store(self: &CzContainerManager) -> CzImageStore;
    // The result contains a `CzSnapshotManager`, or `Absent` for `nil`.
    fn snapshots(self: &CzContainerManager) -> CzResult;
    #[swift_bridge(swift_name = "createFromReference")]
    fn create_from_reference(
      self: &CzContainerManager,
      id: &str,
      reference: &str,
      options: RustCreateOptions,
      progress: RustProgressHandler,
      seed: RustLinuxContainerConfiguration,
      configuration: RustConfigureContainer,
      completion: RustCompletion,
    ) -> CzTask;
    fn create(
      self: &CzContainerManager,
      id: &str,
      image: CzImage,
      options: RustCreateOptions,
      progress: RustProgressHandler,
      seed: RustLinuxContainerConfiguration,
      configuration: RustConfigureContainer,
      completion: RustCompletion,
    ) -> CzTask;
    #[swift_bridge(swift_name = "createWithRootfs")]
    fn create_with_rootfs(
      self: &CzContainerManager,
      id: &str,
      image: CzImage,
      rootfs: RustMount,
      options: RustRootfsCreateOptions,
      seed: RustLinuxContainerConfiguration,
      configuration: RustConfigureContainer,
      completion: RustCompletion,
    ) -> CzTask;
    #[swift_bridge(swift_name = "createWithRootfsAndWritableLayerSize")]
    fn create_with_rootfs_and_writable_layer_size(
      self: &CzContainerManager,
      id: &str,
      image: CzImage,
      rootfs: RustMount,
      #[swift_bridge(label = "writableLayerSizeInBytes")] writable_layer_size_in_bytes: u64,
      networking: bool,
      #[swift_bridge(label = "vmCpus")] vm_cpus: u32,
      #[swift_bridge(label = "vmMemoryInBytes")] vm_memory_in_bytes: u64,
      seed: RustLinuxContainerConfiguration,
      configuration: RustConfigureContainer,
      completion: RustCompletion,
    ) -> CzTask;
    #[swift_bridge(swift_name = "containerManager")]
    fn container_manager_with_vmm(
      self: &CzImageStore,
      vmm: CzVirtualMachineManager,
      network: CzNetwork,
      snapshots: CzSnapshots,
    ) -> CzResult;
    #[swift_bridge(swift_name = "containerManagerAtRoot")]
    fn cz_container_manager_at_root_with_vmm(
      vmm: CzVirtualMachineManager,
      root: Option<String>,
      network: CzNetwork,
      snapshots: CzSnapshots,
    ) -> CzResult;
    #[swift_bridge(swift_name = "releaseNetwork")]
    fn release_network(self: &CzContainerManager, id: &str) -> CzResult;
    fn delete(self: &CzContainerManager, id: &str) -> CzResult;
  }

  extern "Swift" {
    // VirtualMachine.swift
    //
    // `VZVirtualMachineManager`, passed to other functions as a `duplicate()`.
    type CzVirtualMachineManager;
    #[swift_bridge(swift_name = "virtualMachineManager")]
    fn cz_virtual_machine_manager_new(
      kernel: RustKernel,
      #[swift_bridge(label = "initialFilesystem")] initial_filesystem: RustMount,
      rosetta: bool,
      #[swift_bridge(label = "nestedVirtualization")] nested_virtualization: bool,
    ) -> CzResult;
    #[swift_bridge(swift_name = "virtualMachineManager")]
    fn virtual_machine_manager(self: &CzResult) -> CzVirtualMachineManager;
    fn duplicate(self: &CzVirtualMachineManager) -> CzVirtualMachineManager;
    fn create(self: &CzVirtualMachineManager, config: RustVmConfiguration) -> CzResult;

    // `mounts`' result contains the `[String: [AttachedFilesystem]]`, and
    // `dial`'s the connection's descriptor, which the caller owns.
    type CzVirtualMachineInstance;
    #[swift_bridge(swift_name = "virtualMachineInstance")]
    fn virtual_machine_instance(self: &CzResult) -> CzVirtualMachineInstance;
    fn state(self: &CzVirtualMachineInstance) -> InstanceState;
    fn mounts(self: &CzVirtualMachineInstance) -> CzResult;
    #[swift_bridge(swift_name = "virtiofsLayout")]
    fn virtiofs_layout(self: &CzVirtualMachineInstance) -> VirtiofsLayoutKind;
    fn start(self: &CzVirtualMachineInstance, completion: RustCompletion) -> CzTask;
    fn stop(self: &CzVirtualMachineInstance, completion: RustCompletion) -> CzTask;
    fn pause(self: &CzVirtualMachineInstance, completion: RustCompletion) -> CzTask;
    fn resume(self: &CzVirtualMachineInstance, completion: RustCompletion) -> CzTask;
    fn dial(self: &CzVirtualMachineInstance, port: u32, completion: RustCompletion) -> CzTask;
    fn listen(self: &CzVirtualMachineInstance, port: u32) -> CzResult;
    fn hotplug(self: &CzVirtualMachineInstance, block: RustMount, id: &str, completion: RustCompletion) -> CzTask;
    #[swift_bridge(swift_name = "registerMounts")]
    fn register_mounts(
      self: &CzVirtualMachineInstance,
      id: &str,
      rootfs: RustAttachedFilesystem,
      #[swift_bridge(label = "additionalMounts")] additional_mounts: Vec<RustMount>,
    ) -> CzResult;
    #[swift_bridge(swift_name = "releaseHotplug")]
    fn release_hotplug(self: &CzVirtualMachineInstance, id: &str, completion: RustCompletion) -> CzTask;
    #[swift_bridge(swift_name = "hotplugVirtioFS")]
    fn hotplug_virtio_fs(
      self: &CzVirtualMachineInstance,
      mounts: Vec<RustMount>,
      id: &str,
      completion: RustCompletion,
    ) -> CzTask;
    #[swift_bridge(swift_name = "releaseVirtioFS")]
    fn release_virtio_fs(self: &CzVirtualMachineInstance, id: &str, completion: RustCompletion) -> CzTask;
    #[swift_bridge(swift_name = "installRosetta")]
    fn cz_install_rosetta(completion: RustCompletion) -> CzTask;

    // `next` awaits a connection. Its result contains the descriptor, which the
    // caller owns, or `Absent` once the listener is finished.
    type CzVsockListener;
    #[swift_bridge(swift_name = "vsockListener")]
    fn vsock_listener(self: &CzResult) -> CzVsockListener;
    fn port(self: &CzVsockListener) -> u32;
    fn next(self: &CzVsockListener, completion: RustCompletion) -> CzTask;
    fn finish(self: &CzVsockListener) -> CzResult;
  }

  extern "Swift" {
    // Vminitd.swift
    //
    // The result contains the `Vminitd`.
    #[swift_bridge(swift_name = "dialAgent")]
    fn dial_agent(self: &CzVirtualMachineInstance, completion: RustCompletion) -> CzTask;

    // `Vminitd`, whose methods are all async. `createProcess` ignores `options`
    // unless `has_options` is true. `sysctl`'s settings are passed as their
    // keys and their values, in the same order.
    //
    // `kill`'s and `startProcess`'s results contain an `Int32`, `getenv`'s a
    // `String`, `waitProcess`'s an `ExitStatus`, `containerStatistics`' a
    // `[ContainerStatistics]` and `stat`'s a `Stat`.
    type CzVminitd;
    fn vminitd(self: &CzResult) -> CzVminitd;
    fn duplicate(self: &CzVminitd) -> CzVminitd;
    #[swift_bridge(swift_name = "standardSetup")]
    fn standard_setup(self: &CzVminitd, completion: RustCompletion) -> CzTask;
    fn close(self: &CzVminitd, completion: RustCompletion) -> CzTask;
    #[swift_bridge(swift_name = "filesystemOperation")]
    fn filesystem_operation(
      self: &CzVminitd,
      operation: FilesystemOperationKind,
      path: &str,
      #[swift_bridge(label = "containerID")] container_id: Option<String>,
      completion: RustCompletion,
    ) -> CzTask;
    fn getenv(self: &CzVminitd, key: &str, completion: RustCompletion) -> CzTask;
    fn setenv(self: &CzVminitd, key: &str, value: &str, completion: RustCompletion) -> CzTask;
    fn mount(self: &CzVminitd, mount: RustOciMount, completion: RustCompletion) -> CzTask;
    fn umount(self: &CzVminitd, path: &str, flags: i32, completion: RustCompletion) -> CzTask;
    fn mkdir(self: &CzVminitd, path: &str, all: bool, perms: u32, completion: RustCompletion) -> CzTask;
    fn kill(self: &CzVminitd, pid: i32, signal: i32, completion: RustCompletion) -> CzTask;
    fn sync(self: &CzVminitd, completion: RustCompletion) -> CzTask;
    #[swift_bridge(swift_name = "createProcess")]
    fn create_process(
      self: &CzVminitd,
      id: &str,
      #[swift_bridge(label = "containerID")] container_id: Option<String>,
      #[swift_bridge(label = "stdinPort")] stdin_port: Option<u32>,
      #[swift_bridge(label = "stdoutPort")] stdout_port: Option<u32>,
      #[swift_bridge(label = "stderrPort")] stderr_port: Option<u32>,
      #[swift_bridge(label = "ociRuntimePath")] oci_runtime_path: Option<String>,
      configuration: RustSpec,
      #[swift_bridge(label = "hasOptions")] has_options: bool,
      options: Vec<u8>,
      completion: RustCompletion,
    ) -> CzTask;
    #[swift_bridge(swift_name = "startProcess")]
    fn start_process(
      self: &CzVminitd,
      id: &str,
      #[swift_bridge(label = "containerID")] container_id: Option<String>,
      completion: RustCompletion,
    ) -> CzTask;
    #[swift_bridge(swift_name = "signalProcess")]
    fn signal_process(
      self: &CzVminitd,
      id: &str,
      #[swift_bridge(label = "containerID")] container_id: Option<String>,
      signal: i32,
      completion: RustCompletion,
    ) -> CzTask;
    #[swift_bridge(swift_name = "resizeProcess")]
    fn resize_process(
      self: &CzVminitd,
      id: &str,
      #[swift_bridge(label = "containerID")] container_id: Option<String>,
      columns: u32,
      rows: u32,
      completion: RustCompletion,
    ) -> CzTask;
    #[swift_bridge(swift_name = "waitProcess")]
    fn wait_process(
      self: &CzVminitd,
      id: &str,
      #[swift_bridge(label = "containerID")] container_id: Option<String>,
      #[swift_bridge(label = "timeoutInSeconds")] timeout_in_seconds: Option<i64>,
      completion: RustCompletion,
    ) -> CzTask;
    #[swift_bridge(swift_name = "deleteProcess")]
    fn delete_process(
      self: &CzVminitd,
      id: &str,
      #[swift_bridge(label = "containerID")] container_id: Option<String>,
      completion: RustCompletion,
    ) -> CzTask;
    #[swift_bridge(swift_name = "closeProcessStdin")]
    fn close_process_stdin(
      self: &CzVminitd,
      id: &str,
      #[swift_bridge(label = "containerID")] container_id: Option<String>,
      completion: RustCompletion,
    ) -> CzTask;
    fn up(self: &CzVminitd, name: &str, mtu: Option<u32>, completion: RustCompletion) -> CzTask;
    fn down(self: &CzVminitd, name: &str, completion: RustCompletion) -> CzTask;
    #[swift_bridge(swift_name = "addressAdd")]
    fn address_add(self: &CzVminitd, name: &str, address: RustInterfaceAddress, completion: RustCompletion) -> CzTask;
    #[swift_bridge(swift_name = "routeAddLink")]
    fn route_add_link(self: &CzVminitd, name: &str, route: RustLinkRoute, completion: RustCompletion) -> CzTask;
    #[swift_bridge(swift_name = "routeAddDefault")]
    fn route_add_default(self: &CzVminitd, name: &str, route: RustDefaultRoute, completion: RustCompletion) -> CzTask;
    #[swift_bridge(swift_name = "configureDNS")]
    fn configure_dns(self: &CzVminitd, config: RustDns, location: &str, completion: RustCompletion) -> CzTask;
    #[swift_bridge(swift_name = "configureHosts")]
    fn configure_hosts(self: &CzVminitd, config: RustHosts, location: &str, completion: RustCompletion) -> CzTask;
    // `categories` is a `StatCategory`'s raw value.
    #[swift_bridge(swift_name = "containerStatistics")]
    fn container_statistics(
      self: &CzVminitd,
      #[swift_bridge(label = "containerIDs")] container_ids: Vec<String>,
      categories: i64,
      completion: RustCompletion,
    ) -> CzTask;
    #[swift_bridge(swift_name = "setupEmulator")]
    fn setup_emulator(
      self: &CzVminitd,
      #[swift_bridge(label = "binaryPath")] binary_path: &str,
      configuration: RustBinfmtEntry,
      completion: RustCompletion,
    ) -> CzTask;
    #[swift_bridge(swift_name = "setTime")]
    fn set_time(self: &CzVminitd, sec: i64, usec: i32, completion: RustCompletion) -> CzTask;
    fn sysctl(self: &CzVminitd, keys: Vec<String>, values: Vec<String>, completion: RustCompletion) -> CzTask;
    fn stat(self: &CzVminitd, root: &str, path: &str, completion: RustCompletion) -> CzTask;
    fn copy(
      self: &CzVminitd,
      direction: CopyDirection,
      root: &str,
      path: &str,
      #[swift_bridge(label = "vsockPort")] vsock_port: u32,
      mode: u32,
      #[swift_bridge(label = "createParents")] create_parents: bool,
      #[swift_bridge(label = "isArchive")] is_archive: bool,
      #[swift_bridge(label = "onMetadata")] on_metadata: RustOnMetadata,
      completion: RustCompletion,
    ) -> CzTask;
    #[swift_bridge(swift_name = "enableRosetta")]
    fn enable_rosetta(self: &CzVminitd, completion: RustCompletion) -> CzTask;
    #[swift_bridge(swift_name = "relaySocket")]
    fn relay_socket(
      self: &CzVminitd,
      port: u32,
      configuration: CzUnixSocketConfiguration,
      completion: RustCompletion,
    ) -> CzTask;
    #[swift_bridge(swift_name = "stopSocketRelay")]
    fn stop_socket_relay(
      self: &CzVminitd,
      configuration: CzUnixSocketConfiguration,
      completion: RustCompletion,
    ) -> CzTask;
  }

  extern "Swift" {
    // VmnetNetwork.swift
    //
    // A `Network?`, for the container manager's inits. swift-bridge 0.1.59
    // can't pass an `Option` of a Swift type.
    type CzNetwork;
    #[swift_bridge(swift_name = "noNetwork")]
    fn cz_no_network() -> CzNetwork;

    // `subnet` and `prefixV6` return a CIDR block, and the gateways an address.
    // `prefixV6` and `ipv6Gateway` return `Absent` for `nil`. The `create`
    // methods return a `CzVmnetInterface` or `Absent`.
    type CzVmnetNetwork;
    #[swift_bridge(swift_name = "vmnetNetwork")]
    fn vmnet_network(self: &CzResult) -> CzVmnetNetwork;
    #[swift_bridge(swift_name = "asNetwork")]
    fn as_network(self: &CzVmnetNetwork) -> CzNetwork;
    #[swift_bridge(swift_name = "vmnetNetwork")]
    fn cz_vmnet_network_new(
      mode: VmnetMode,
      #[swift_bridge(label = "subnetAddress")] subnet_address: Option<u32>,
      #[swift_bridge(label = "subnetPrefix")] subnet_prefix: u8,
      #[swift_bridge(label = "hasPrefixV6")] has_prefix_v6: bool,
      #[swift_bridge(label = "prefixV6Address")] prefix_v6_address: RustIPv6Address,
      #[swift_bridge(label = "prefixV6Length")] prefix_v6_length: u8,
    ) -> CzResult;
    fn subnet(self: &CzVmnetNetwork) -> CzResult;
    #[swift_bridge(swift_name = "prefixV6")]
    fn prefix_v6(self: &CzVmnetNetwork) -> CzResult;
    #[swift_bridge(swift_name = "ipv4Gateway")]
    fn ipv4_gateway(self: &CzVmnetNetwork) -> CzResult;
    #[swift_bridge(swift_name = "ipv6Gateway")]
    fn ipv6_gateway(self: &CzVmnetNetwork) -> CzResult;
    #[swift_bridge(swift_name = "createInterface")]
    fn create_interface(self: &CzVmnetNetwork, id: &str) -> CzResult;
    #[swift_bridge(swift_name = "createInterface")]
    fn create_interface_with_mtu(self: &CzVmnetNetwork, id: &str, mtu: u32) -> CzResult;
    #[swift_bridge(swift_name = "createInterfaceWithoutGateway")]
    fn create_interface_without_gateway(self: &CzVmnetNetwork, id: &str) -> CzResult;
    #[swift_bridge(swift_name = "releaseInterface")]
    fn release_interface(self: &CzVmnetNetwork, id: &str) -> CzResult;

    // `VmnetNetwork.Interface`. The address getters return `Absent` for `nil`.
    type CzVmnetInterface;
    #[swift_bridge(swift_name = "vmnetInterface")]
    fn vmnet_interface(self: &CzResult) -> CzVmnetInterface;
    fn duplicate(self: &CzVmnetInterface) -> CzVmnetInterface;
    #[swift_bridge(swift_name = "ipv4Address")]
    fn ipv4_address(self: &CzVmnetInterface) -> CzResult;
    #[swift_bridge(swift_name = "ipv4Gateway")]
    fn ipv4_gateway(self: &CzVmnetInterface) -> CzResult;
    #[swift_bridge(swift_name = "ipv6Address")]
    fn ipv6_address(self: &CzVmnetInterface) -> CzResult;
    #[swift_bridge(swift_name = "ipv6Gateway")]
    fn ipv6_gateway(self: &CzVmnetInterface) -> CzResult;
    #[swift_bridge(swift_name = "macAddress")]
    fn mac_address(self: &CzVmnetInterface) -> CzResult;
    fn mtu(self: &CzVmnetInterface) -> u32;
  }

  extern "Swift" {
    // UnixSocketConfiguration.swift
    //
    // `UnixSocketConfiguration`, exposed as an object rather than field by
    // field to preserve its private `id`. Permissions are passed as a `CModeT`.
    type CzUnixSocketConfiguration;
    #[swift_bridge(swift_name = "unixSocketConfiguration")]
    fn cz_unix_socket_configuration_new(
      source: &str,
      destination: &str,
      permissions: Option<u16>,
      direction: SocketDirection,
    ) -> CzResult;
    #[swift_bridge(swift_name = "unixSocketConfiguration")]
    fn unix_socket_configuration(self: &CzResult) -> CzUnixSocketConfiguration;
    fn duplicate(self: &CzUnixSocketConfiguration) -> CzUnixSocketConfiguration;
    fn id(self: &CzUnixSocketConfiguration) -> String;
    fn source(self: &CzUnixSocketConfiguration) -> String;
    fn destination(self: &CzUnixSocketConfiguration) -> String;
    fn permissions(self: &CzUnixSocketConfiguration) -> Option<u16>;
    fn direction(self: &CzUnixSocketConfiguration) -> SocketDirection;
    #[swift_bridge(swift_name = "setSource")]
    fn set_source(self: &CzUnixSocketConfiguration, source: &str);
    #[swift_bridge(swift_name = "setDestination")]
    fn set_destination(self: &CzUnixSocketConfiguration, destination: &str);
    #[swift_bridge(swift_name = "setPermissions")]
    fn set_permissions(self: &CzUnixSocketConfiguration, permissions: Option<u16>);
    #[swift_bridge(swift_name = "setDirection")]
    fn set_direction(self: &CzUnixSocketConfiguration, direction: SocketDirection);
  }

  extern "Swift" {
    // LinuxContainer.swift
    //
    // `rootfs` and `writableLayer` return a `Mount` or `Absent`. `config`
    // populates `seed` with the container's configuration and passes it to
    // `receive`. `execWith` populates `seed` and passes it to `configuration`,
    // like the manager's `create`.
    type CzLinuxContainer;
    #[swift_bridge(swift_name = "linuxContainer")]
    fn linux_container(self: &CzResult) -> CzLinuxContainer;
    // `writable_layer` is ignored unless `has_writable_layer` is true.
    #[swift_bridge(swift_name = "linuxContainer")]
    fn cz_linux_container_new(
      id: &str,
      rootfs: RustMount,
      #[swift_bridge(label = "hasWritableLayer")] has_writable_layer: bool,
      #[swift_bridge(label = "writableLayer")] writable_layer: RustMount,
      vmm: CzVirtualMachineManager,
      #[swift_bridge(label = "vmCpus")] vm_cpus: u32,
      #[swift_bridge(label = "vmMemoryInBytes")] vm_memory_in_bytes: u64,
      configuration: RustLinuxContainerConfiguration,
    ) -> CzResult;
    fn id(self: &CzLinuxContainer) -> String;
    fn rootfs(self: &CzLinuxContainer) -> CzResult;
    #[swift_bridge(swift_name = "writableLayer")]
    fn writable_layer(self: &CzLinuxContainer) -> CzResult;
    fn config(self: &CzLinuxContainer, seed: RustLinuxContainerConfiguration, receive: RustConfigureContainer);
    #[swift_bridge(swift_name = "vmCpus")]
    fn vm_cpus(self: &CzLinuxContainer) -> u32;
    #[swift_bridge(swift_name = "vmMemoryInBytes")]
    fn vm_memory_in_bytes(self: &CzLinuxContainer) -> u64;
    fn create(self: &CzLinuxContainer, completion: RustCompletion) -> CzTask;
    fn start(self: &CzLinuxContainer, completion: RustCompletion) -> CzTask;
    fn stop(self: &CzLinuxContainer, completion: RustCompletion) -> CzTask;
    fn kill(self: &CzLinuxContainer, signal: i32, completion: RustCompletion) -> CzTask;
    fn wait(
      self: &CzLinuxContainer,
      #[swift_bridge(label = "timeoutInSeconds")] timeout_in_seconds: Option<i64>,
      completion: RustCompletion,
    ) -> CzTask;
    fn resize(self: &CzLinuxContainer, width: u16, height: u16, completion: RustCompletion) -> CzTask;
    fn exec(
      self: &CzLinuxContainer,
      id: &str,
      configuration: RustLinuxProcessConfiguration,
      completion: RustCompletion,
    ) -> CzTask;
    #[swift_bridge(swift_name = "execWith")]
    fn exec_with(
      self: &CzLinuxContainer,
      id: &str,
      seed: RustLinuxProcessConfiguration,
      configuration: RustConfigureProcess,
      completion: RustCompletion,
    ) -> CzTask;
    // The result contains the connection's descriptor, which the caller owns.
    #[swift_bridge(swift_name = "dialVsock")]
    fn dial_vsock(self: &CzLinuxContainer, port: u32, completion: RustCompletion) -> CzTask;
    // The result contains the instance that `withVirtualMachineInstance` passes
    // to its closure.
    #[swift_bridge(swift_name = "virtualMachineInstance")]
    fn virtual_machine_instance(self: &CzLinuxContainer, completion: RustCompletion) -> CzTask;
    #[swift_bridge(swift_name = "closeStdin")]
    fn close_stdin(self: &CzLinuxContainer, completion: RustCompletion) -> CzTask;
    // `categories` is a `StatCategory`'s raw value.
    fn statistics(self: &CzLinuxContainer, categories: i64, completion: RustCompletion) -> CzTask;
    #[swift_bridge(swift_name = "filesystemOperation")]
    fn filesystem_operation(
      self: &CzLinuxContainer,
      operation: FilesystemOperationKind,
      path: &str,
      completion: RustCompletion,
    ) -> CzTask;
    #[swift_bridge(swift_name = "copyIn")]
    fn copy_in(
      self: &CzLinuxContainer,
      source: &str,
      destination: &str,
      mode: u32,
      #[swift_bridge(label = "createParents")] create_parents: bool,
      #[swift_bridge(label = "chunkSize")] chunk_size: usize,
      completion: RustCompletion,
    ) -> CzTask;
    #[swift_bridge(swift_name = "copyOut")]
    fn copy_out(
      self: &CzLinuxContainer,
      source: &str,
      destination: &str,
      #[swift_bridge(label = "createParents")] create_parents: bool,
      #[swift_bridge(label = "chunkSize")] chunk_size: usize,
      completion: RustCompletion,
    ) -> CzTask;

    // `LinuxContainer.defaultMounts()` and `defaultOCIMounts()`, each a list
    // of mounts.
    #[swift_bridge(swift_name = "linuxContainerDefaultMounts")]
    fn cz_linux_container_default_mounts() -> CzResult;
    #[swift_bridge(swift_name = "linuxContainerDefaultOCIMounts")]
    fn cz_linux_container_default_oci_mounts() -> CzResult;
    // Test only: `LinuxContainer.defaultCopyChunkSize`.
    #[swift_bridge(swift_name = "linuxContainerDefaultCopyChunkSize")]
    fn cz_linux_container_default_copy_chunk_size() -> usize;

    // `ContainerStatistics`, returned by `LinuxContainer.statistics`, and the
    // statistics types it contains.
    //
    // `statisticsName` is the `id`, `interface` or `mountPoint`. The numbers
    // are the `UInt64` fields in Swift's order, and the optional numbers are a
    // list of the `UInt64?` fields, as numbers or `Absent`.
    // `statisticsCategory` returns the statistics for a `StatCategory`, or
    // `Absent`. For block I/O, they are its `devices`.
    // `statisticsNetworkProtocols` returns `Absent` or a list of the `tcp`,
    // `udp`, `icmp`, `ip`, `udp6`, `icmp6` and `ip6` counters, in that order.
    // Each of the last three may be `Absent`.
    #[swift_bridge(swift_name = "statisticsName")]
    fn statistics_name(self: &CzResult) -> String;
    #[swift_bridge(swift_name = "statisticsNumbers")]
    fn statistics_numbers(self: &CzResult) -> Vec<u64>;
    #[swift_bridge(swift_name = "statisticsOptionalNumbers")]
    fn statistics_optional_numbers(self: &CzResult) -> CzResult;
    #[swift_bridge(swift_name = "statisticsCategory")]
    fn statistics_category(self: &CzResult, category: i64) -> CzResult;
    #[swift_bridge(swift_name = "statisticsNetworkProtocols")]
    fn statistics_network_protocols(self: &CzResult) -> CzResult;

    type CzLinuxProcess;
    #[swift_bridge(swift_name = "linuxProcess")]
    fn linux_process(self: &CzResult) -> CzLinuxProcess;
    fn id(self: &CzLinuxProcess) -> String;
    #[swift_bridge(swift_name = "owningContainer")]
    fn owning_container(self: &CzLinuxProcess) -> Option<String>;
    fn pid(self: &CzLinuxProcess) -> i32;
    fn start(self: &CzLinuxProcess, completion: RustCompletion) -> CzTask;
    fn kill(self: &CzLinuxProcess, signal: i32, completion: RustCompletion) -> CzTask;
    fn resize(self: &CzLinuxProcess, width: u16, height: u16, completion: RustCompletion) -> CzTask;
    #[swift_bridge(swift_name = "closeStdin")]
    fn close_stdin(self: &CzLinuxProcess, completion: RustCompletion) -> CzTask;
    fn wait(
      self: &CzLinuxProcess,
      #[swift_bridge(label = "timeoutInSeconds")] timeout_in_seconds: Option<i64>,
      completion: RustCompletion,
    ) -> CzTask;
    fn delete(self: &CzLinuxProcess, completion: RustCompletion) -> CzTask;
  }

  extern "Swift" {
    // LinuxPod.swift
    //
    // `config` and `execInContainer` populate `seed` like the container's
    // `config` and `execWith`. `addContainer` passes `seed` to `configuration`
    // without populating it, because Rust's default matches Swift's.
    // `statistics` ignores `container_ids` unless `has_container_ids` is true,
    // and its result contains a `[ContainerStatistics]`.
    type CzLinuxPod;
    #[swift_bridge(swift_name = "linuxPod")]
    fn linux_pod(self: &CzResult) -> CzLinuxPod;
    #[swift_bridge(swift_name = "linuxPod")]
    fn cz_linux_pod_new(
      id: &str,
      vmm: CzVirtualMachineManager,
      #[swift_bridge(label = "vmCpus")] vm_cpus: u32,
      #[swift_bridge(label = "vmMemoryInBytes")] vm_memory_in_bytes: u64,
      configuration: RustPodConfiguration,
    ) -> CzResult;
    fn id(self: &CzLinuxPod) -> String;
    fn config(self: &CzLinuxPod, seed: RustPodConfiguration, receive: RustConfigurePod);
    #[swift_bridge(swift_name = "vmCpus")]
    fn vm_cpus(self: &CzLinuxPod) -> u32;
    #[swift_bridge(swift_name = "vmMemoryInBytes")]
    fn vm_memory_in_bytes(self: &CzLinuxPod) -> u64;
    #[swift_bridge(swift_name = "addContainer")]
    fn add_container(
      self: &CzLinuxPod,
      id: &str,
      rootfs: RustMount,
      seed: RustPodContainerConfiguration,
      configuration: RustConfigurePodContainer,
      completion: RustCompletion,
    ) -> CzTask;
    fn create(self: &CzLinuxPod, completion: RustCompletion) -> CzTask;
    #[swift_bridge(swift_name = "startContainer")]
    fn start_container(self: &CzLinuxPod, id: &str, completion: RustCompletion) -> CzTask;
    #[swift_bridge(swift_name = "stopContainer")]
    fn stop_container(self: &CzLinuxPod, id: &str, completion: RustCompletion) -> CzTask;
    fn stop(self: &CzLinuxPod, completion: RustCompletion) -> CzTask;
    #[swift_bridge(swift_name = "killContainer")]
    fn kill_container(self: &CzLinuxPod, id: &str, signal: i32, completion: RustCompletion) -> CzTask;
    #[swift_bridge(swift_name = "waitContainer")]
    fn wait_container(
      self: &CzLinuxPod,
      id: &str,
      #[swift_bridge(label = "timeoutInSeconds")] timeout_in_seconds: Option<i64>,
      completion: RustCompletion,
    ) -> CzTask;
    #[swift_bridge(swift_name = "resizeContainer")]
    fn resize_container(self: &CzLinuxPod, id: &str, width: u16, height: u16, completion: RustCompletion) -> CzTask;
    #[swift_bridge(swift_name = "execInContainer")]
    fn exec_in_container(
      self: &CzLinuxPod,
      id: &str,
      #[swift_bridge(label = "processID")] process_id: &str,
      seed: RustLinuxProcessConfiguration,
      configuration: RustConfigureProcess,
      completion: RustCompletion,
    ) -> CzTask;
    #[swift_bridge(swift_name = "listContainers")]
    fn list_containers(self: &CzLinuxPod, completion: RustCompletion) -> CzTask;
    fn statistics(
      self: &CzLinuxPod,
      #[swift_bridge(label = "hasContainerIDs")] has_container_ids: bool,
      #[swift_bridge(label = "containerIDs")] container_ids: Vec<String>,
      categories: i64,
      completion: RustCompletion,
    ) -> CzTask;
    #[swift_bridge(swift_name = "dialVsock")]
    fn dial_vsock(self: &CzLinuxPod, port: u32, completion: RustCompletion) -> CzTask;
    #[swift_bridge(swift_name = "virtualMachineInstance")]
    fn virtual_machine_instance(self: &CzLinuxPod, completion: RustCompletion) -> CzTask;
    #[swift_bridge(swift_name = "filesystemOperation")]
    fn filesystem_operation(
      self: &CzLinuxPod,
      id: &str,
      operation: FilesystemOperationKind,
      path: &str,
      completion: RustCompletion,
    ) -> CzTask;
    #[swift_bridge(swift_name = "filesystemOperation")]
    fn filesystem_operation_with_volume(
      self: &CzLinuxPod,
      volume: &str,
      operation: FilesystemOperationKind,
      completion: RustCompletion,
    ) -> CzTask;
    #[swift_bridge(swift_name = "closeContainerStdin")]
    fn close_container_stdin(self: &CzLinuxPod, id: &str, completion: RustCompletion) -> CzTask;
    #[swift_bridge(swift_name = "relayUnixSocket")]
    fn relay_unix_socket(
      self: &CzLinuxPod,
      id: &str,
      socket: CzUnixSocketConfiguration,
      completion: RustCompletion,
    ) -> CzTask;
    #[swift_bridge(swift_name = "attachVolume")]
    fn attach_volume(self: &CzLinuxPod, volume: RustPodVolume, completion: RustCompletion) -> CzTask;
  }

  extern "Swift" {
    // NBDServer.swift
    type CzNbdServer;
    #[swift_bridge(swift_name = "nbdServer")]
    fn nbd_server(self: &CzResult) -> CzNbdServer;
    #[swift_bridge(swift_name = "nbdServer")]
    fn cz_nbd_server_new(
      #[swift_bridge(label = "filePath")] file_path: &str,
      #[swift_bridge(label = "socketPath")] socket_path: &str,
    ) -> CzResult;
    #[swift_bridge(swift_name = "nbdServer")]
    fn cz_nbd_server_with_port(#[swift_bridge(label = "filePath")] file_path: &str, port: u16) -> CzResult;
    fn url(self: &CzNbdServer) -> String;
    fn stop(self: &CzNbdServer);
  }
}
