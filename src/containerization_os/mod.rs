//! Containerization's `ContainerizationOS` module: files, terminals, sysctls,
//! volume subpaths, the keychain and some Linux interfaces.
//!
//! As in Swift's `Keychain` and `Linux` directories, the keychain types are in
//! [`keychain`], and binfmt_misc, capabilities and network protocol counters
//! are in [`linux`]. Reading the Linux counters fails on macOS.

pub mod file;
pub mod file_descriptor_ops;
mod file_info;
pub mod keychain;
pub mod linux;
mod socket_error;
mod stat;
pub mod sysctl;
pub mod terminal;
pub mod unix_type;
pub mod volume_subpath;

pub use self::file_info::FileInfo;
pub use self::socket_error::SocketError;
pub use self::stat::Stat;
pub use self::stat::TimeSpec;
pub use self::terminal::Terminal;
