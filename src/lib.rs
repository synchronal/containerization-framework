#![cfg_attr(feature = "strict", deny(warnings))]

//! Rust bindings for Apple's [Containerization] framework, which runs each
//! Linux container in its own lightweight VM, in-process and with no daemon.
//!
//! # API layout
//!
//! The Rust API mirrors the Swift API. Modules, types and methods keep their
//! Swift names, with modules and methods in snake case. Types are grouped into
//! submodules by concern: `ImageStore` is in `containerization::image`, and
//! `LinuxContainer` is in `containerization::container`. A nested Swift type,
//! such as `LinuxContainer.Configuration`, is in a module named after its
//! parent: `container::linux_container::Configuration`. If the parent has the
//! same name as its submodule, its nested types are in that submodule: `Image`
//! and `Image.Description` are both in `containerization::image`.
//!
//! Swift's `async` methods are bound as `async fn`s, which work with any
//! executor. [`task::block_on`] waits for one synchronously. See [`task`] for
//! laziness and cancellation.
//!
//! Fallible calls return [`Error`]. An error thrown by Swift is
//! [`Error::Swift`], which contains an [`error::SwiftError`] with a variant for
//! each bound Swift error type.
//!
//! ```no_run
//! use containerization_framework as cfw;
//! use cfw::containerization as cz;
//! use cfw::task::BlockOn;
//! # fn main() -> Result<(), cfw::Error> {
//! let store = cz::image::ImageStore::new("/path/to/store".as_ref())?;
//! let kernel = cz::vm::Kernel::new("/path/to/vmlinux", cz::vm::SystemPlatform::LINUX_ARM);
//! let mut manager = cz::container::ContainerManager::with_initfs_reference(
//!   &kernel,
//!   cfw::versions::INIT_IMAGE,
//!   &store,
//!   Default::default(),
//! )
//! .block_on()?;
//! let image = store.get("docker.io/library/alpine:3", true).block_on()?;
//! let options = cz::container::container_manager::CreateOptions {
//!   networking: false,
//!   ..Default::default()
//! };
//! let container = manager
//!   .create("demo", &image, options, |config| {
//!     config.process.arguments = vec!["/bin/sleep".into(), "infinity".into()];
//!     Ok(())
//!   })
//!   .block_on()?;
//! container.create().block_on()?;
//! container.start().block_on()?;
//! let process = container
//!   .exec("ls", cz::process::LinuxProcessConfiguration::new(&["/bin/ls", "/"]))
//!   .block_on()?;
//! process.start().block_on()?;
//! let status = process.wait(None).block_on()?;
//! process.delete().block_on()?;
//! container.stop().block_on()?;
//! manager.delete("demo")?;
//! # let _ = status;
//! # Ok(())
//! # }
//! ```
//!
//! In async code, await the futures instead:
//!
//! ```no_run
//! # use containerization_framework as cfw;
//! # async fn run(container: cfw::containerization::container::LinuxContainer) -> Result<(), cfw::Error> {
//! container.create().await?;
//! container.start().await?;
//! let status = container.wait(None).await?;
//! # let _ = status;
//! # Ok(())
//! # }
//! ```
//!
//! # Requirements
//!
//! macOS 26 on Apple silicon, and Xcode 26 to build. The build script compiles
//! the bundled Swift package, and fetches Containerization and its dependencies
//! from the network on the first build.
//!
//! **To create a container, a binary must be codesigned with the
//! `com.apple.security.virtualization` entitlement.** Rebuilding the binary
//! discards its signature, so sign it after every build, passing this crate's
//! `containerization.entitlements` to `codesign --entitlements`.
//!
//! The crate compiles on other platforms, where every call into Swift returns
//! [`Error::Unavailable`]. Constructors implemented in Rust work on every
//! platform.
//!
//! [Containerization]: https://github.com/apple/containerization

#![warn(missing_debug_implementations)]

/// Defines an enum that mirrors a Swift enum with `String` raw values.
macro_rules! raw_values {
  ($(#[$meta:meta])* $name:ident { $($case:ident = $raw:literal),* $(,)? }) => {
    raw_values!(@enum $(#[$meta])* $name { $($case = $raw),* });

    impl $name {
      /// Every variant, in the order of the bridge's list of raw values.
      #[cfg(all(test, target_os = "macos"))]
      pub(crate) const ALL: &[Self] = &[$(Self::$case),*];
    }
  };
  (@enum $(#[$meta:meta])* $name:ident { $($case:ident = $raw:literal),* $(,)? }) => {
    $(#[$meta])*
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
    pub enum $name {
      $(#[doc = concat!("`", $raw, "`.")] $case),*
    }

    impl $name {
      /// `rawValue`.
      pub fn raw_value(self) -> &'static str {
        match self {
          $(Self::$case => $raw),*
        }
      }

      /// `init?(rawValue:)`.
      pub fn from_raw_value(raw_value: &str) -> Option<Self> {
        match raw_value {
          $($raw => Some(Self::$case),)*
          _ => None,
        }
      }

      /// Converts a raw value returned by Swift. Panics if no variant matches.
      /// Not every enum uses it.
      #[allow(dead_code)]
      pub(crate) fn from_swift(raw_value: &str) -> Self {
        Self::from_raw_value(raw_value)
          .unwrap_or_else(|| panic!("Swift's {} has a case Rust lacks: {raw_value:?}", stringify!($name)))
      }
    }

    /// Returns [`Self::raw_value`].
    impl AsRef<str> for $name {
      fn as_ref(&self) -> &str {
        self.raw_value()
      }
    }

    /// Like [`Self::from_raw_value`], but returns an error for an unknown raw
    /// value.
    impl std::str::FromStr for $name {
      type Err = $crate::Error;

      fn from_str(raw_value: &str) -> Result<Self, Self::Err> {
        Self::from_raw_value(raw_value).ok_or_else(|| {
          $crate::Error::failed(
            concat!("parse a raw value of ", stringify!($name)),
            format!("{raw_value:?} is not one of Swift's cases"),
          )
        })
      }
    }
  };
}

/// Implements `Debug` for an opaque Swift handle by printing only the type's
/// name. A type with a lifetime includes it, as in
/// `opaque_debug!(ArchiveEntryReader<'_>)`.
macro_rules! opaque_debug {
  ($(#[$meta:meta])* $name:ident $(<$lifetime:lifetime>)?) => {
    $(#[$meta])*
    impl std::fmt::Debug for $name $(<$lifetime>)? {
      fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct(stringify!($name)).finish_non_exhaustive()
      }
    }
  };
}

/// Implements `From` in both directions between a fieldless enum and its bridge
/// counterpart, as in
/// `same_variants!(Mode, ffi::VmnetMode { Shared, Host, Bridged })`. A variant
/// with a different name in the bridge is written `Rust => Bridge`.
macro_rules! same_variants {
  ($rust:ty, $bridge:ty { $($variant:ident $(=> $renamed:ident)?),* $(,)? }) => {
    impl From<$rust> for $bridge {
      fn from(value: $rust) -> Self {
        type Rust = $rust;

        match value {
          $(Rust::$variant => same_variants!(@bridge $variant $($renamed)?)),*
        }
      }
    }

    impl From<$bridge> for $rust {
      fn from(value: $bridge) -> Self {
        type Bridge = $bridge;

        match value {
          $(same_variants!(@pattern $variant $($renamed)?) => Self::$variant),*
        }
      }
    }
  };
  (@bridge $variant:ident) => { Self::$variant };
  (@bridge $variant:ident $renamed:ident) => { Self::$renamed };
  (@pattern $variant:ident) => { Bridge::$variant };
  (@pattern $variant:ident $renamed:ident) => { Bridge::$renamed };
}

pub mod cloud_hypervisor;
pub mod containerization;
pub mod containerization_archive;
pub mod containerization_error;
pub mod containerization_ext4;
pub mod containerization_extras;
pub mod containerization_io;
pub mod containerization_oci;
pub mod containerization_os;
pub mod containerization_test_support;
pub mod task;
pub mod versions;

pub mod error;
mod platform;

// The bridge functions mirror the parameter lists of the Swift methods.
#[cfg(target_os = "macos")]
#[allow(clippy::too_many_arguments)]
mod bridge;

pub use crate::error::Error;

// Compiles the README's examples as doctests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
