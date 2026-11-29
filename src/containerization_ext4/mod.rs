//! Containerization's `ContainerizationEXT4` module.
//!
//! Most of its types are nested in Swift's `EXT4` namespace, so they are in
//! [`ext4`].

pub mod ext4;
mod file_timestamps;
mod unpack_error;

pub use self::file_timestamps::FileTimestamps;
pub use self::unpack_error::UnpackError;
