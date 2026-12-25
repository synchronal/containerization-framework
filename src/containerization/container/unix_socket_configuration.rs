//! `UnixSocketConfiguration`, its nested `UnixSocketConfiguration.Direction`,
//! and the [`UnixSocketConfigurationOptions`] for its initializer.

use crate::error::Error;
use crate::platform;
use crate::platform::ffi;
use std::fmt;
use std::path::Path;
use std::path::PathBuf;

/// `UnixSocketConfiguration.Direction`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Direction {
  Into,
  OutOf,
}

same_variants!(Direction, ffi::SocketDirection { Into, OutOf });

/// The defaulted arguments of
/// `UnixSocketConfiguration(source:destination:permissions:direction:)`.
/// [`Default`] uses Swift's defaults: no permissions, and
/// [`Direction::Into`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UnixSocketConfigurationOptions {
  /// The socket's file mode, as a raw value.
  pub permissions: Option<u16>,
  pub direction: Direction,
}

impl Default for UnixSocketConfigurationOptions {
  fn default() -> Self {
    Self {
      permissions: None,
      direction: Direction::Into,
    }
  }
}

/// `UnixSocketConfiguration`.
///
/// This type wraps the Swift value, because Swift assigns each configuration a
/// read-only `id` at initialization and stops a relay by that `id`.
pub struct UnixSocketConfiguration {
  pub(crate) handle: ffi::CzUnixSocketConfiguration,
}

// `UnixSocketConfiguration` is `Sendable` in Swift. The setters take
// `&mut self` because the Swift properties are `var`s of a struct.
unsafe impl Send for UnixSocketConfiguration {}
unsafe impl Sync for UnixSocketConfiguration {}

impl UnixSocketConfiguration {
  /// `UnixSocketConfiguration(source:destination:permissions:direction:)`.
  pub fn new(source: &Path, destination: &Path, options: UnixSocketConfigurationOptions) -> Result<Self, Error> {
    let source = platform::path(source)?;
    let destination = platform::path(destination)?;
    let result = platform::get(
      ffi::cz_unix_socket_configuration_new(source, destination, options.permissions, options.direction.into()),
      format!("configure a socket relay from {source} to {destination}"),
    )?;

    Ok(Self {
      handle: result.unix_socket_configuration(),
    })
  }

  /// `UnixSocketConfiguration.id`.
  pub fn id(&self) -> String {
    self.handle.id()
  }

  /// `UnixSocketConfiguration.source`.
  pub fn source(&self) -> PathBuf {
    PathBuf::from(self.handle.source())
  }

  /// Sets `UnixSocketConfiguration.source`. It fails if the path isn't UTF-8,
  /// which Swift's `String` requires.
  pub fn set_source(&mut self, source: &Path) -> Result<(), Error> {
    self.handle.set_source(platform::path(source)?);
    Ok(())
  }

  /// `UnixSocketConfiguration.destination`.
  pub fn destination(&self) -> PathBuf {
    PathBuf::from(self.handle.destination())
  }

  /// Sets `UnixSocketConfiguration.destination`. It fails if the path isn't
  /// UTF-8, which Swift's `String` requires.
  pub fn set_destination(&mut self, destination: &Path) -> Result<(), Error> {
    self.handle.set_destination(platform::path(destination)?);
    Ok(())
  }

  /// `UnixSocketConfiguration.permissions`, as the mode's raw value.
  pub fn permissions(&self) -> Option<u16> {
    self.handle.permissions()
  }

  /// Sets `UnixSocketConfiguration.permissions` to a mode's raw value.
  pub fn set_permissions(&mut self, permissions: Option<u16>) {
    self.handle.set_permissions(permissions);
  }

  /// `UnixSocketConfiguration.direction`.
  pub fn direction(&self) -> Direction {
    self.handle.direction().into()
  }

  /// Sets `UnixSocketConfiguration.direction`.
  pub fn set_direction(&mut self, direction: Direction) {
    self.handle.set_direction(direction.into());
  }
}

/// Clones keep the `id`, like copies of the Swift struct.
impl Clone for UnixSocketConfiguration {
  fn clone(&self) -> Self {
    Self {
      handle: self.handle.duplicate(),
    }
  }
}

impl fmt::Debug for UnixSocketConfiguration {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("UnixSocketConfiguration")
      .field("id", &self.id())
      .field("source", &self.source())
      .field("destination", &self.destination())
      .field("permissions", &self.permissions())
      .field("direction", &self.direction())
      .finish()
  }
}

/// Compares the five public fields. They include `id`, so a configuration
/// equals only its unmodified clones. Swift's type isn't `Equatable`. This impl
/// lets [`super::linux_container::Configuration`] and
/// [`super::linux_pod::ContainerConfiguration`], which contain sockets, derive
/// `PartialEq` and `Eq`.
impl PartialEq for UnixSocketConfiguration {
  fn eq(&self, other: &Self) -> bool {
    self.id() == other.id()
      && self.source() == other.source()
      && self.destination() == other.destination()
      && self.permissions() == other.permissions()
      && self.direction() == other.direction()
  }
}

impl Eq for UnixSocketConfiguration {}
