//! `SystemPlatform`, and its nested `SystemPlatform.OS` and
//! `SystemPlatform.Architecture`.

use crate::containerization_oci;
use crate::error::Error;
use crate::platform;
use crate::platform::ffi;
use std::borrow::Cow;

/// `SystemPlatform.OS`. Like Swift's, it preserves a raw value that
/// [`Self::ALL_CASES`] lacks.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct OS(Cow<'static, str>);

impl OS {
  /// `OS.linux`.
  pub const LINUX: Self = Self(Cow::Borrowed("linux"));
  /// `OS.darwin`.
  pub const DARWIN: Self = Self(Cow::Borrowed("darwin"));
  /// `allCases`.
  pub const ALL_CASES: &[Self] = &[Self::LINUX, Self::DARWIN];

  /// `OS(rawValue:)`.
  pub fn new(raw_value: impl Into<Cow<'static, str>>) -> Self {
    Self(raw_value.into())
  }

  /// `rawValue`.
  pub fn raw_value(&self) -> &str {
    &self.0
  }
}

/// The `rawValue`, as [`OS::raw_value`] returns it.
impl AsRef<str> for OS {
  fn as_ref(&self) -> &str {
    self.raw_value()
  }
}

/// `SystemPlatform.Architecture`. Like Swift's, it preserves a raw value that
/// [`Self::ALL_CASES`] lacks.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Architecture(Cow<'static, str>);

impl Architecture {
  /// `Architecture.arm64`.
  pub const ARM64: Self = Self(Cow::Borrowed("arm64"));
  /// `Architecture.amd64`.
  pub const AMD64: Self = Self(Cow::Borrowed("amd64"));
  /// `allCases`.
  pub const ALL_CASES: &[Self] = &[Self::ARM64, Self::AMD64];

  /// `Architecture(rawValue:)`.
  pub fn new(raw_value: impl Into<Cow<'static, str>>) -> Self {
    Self(raw_value.into())
  }

  /// `rawValue`.
  pub fn raw_value(&self) -> &str {
    &self.0
  }
}

/// The `rawValue`, as [`Architecture::raw_value`] returns it.
impl AsRef<str> for Architecture {
  fn as_ref(&self) -> &str {
    self.raw_value()
  }
}

/// `SystemPlatform`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SystemPlatform {
  pub os: OS,
  pub architecture: Architecture,
}

impl SystemPlatform {
  /// `SystemPlatform.linuxArm`.
  pub const LINUX_ARM: Self = Self {
    os: OS::LINUX,
    architecture: Architecture::ARM64,
  };

  /// `SystemPlatform.linuxAmd`.
  pub const LINUX_AMD: Self = Self {
    os: OS::LINUX,
    architecture: Architecture::AMD64,
  };

  /// `SystemPlatform.linuxHost`. Returns [`Self::LINUX_ARM`] on an arm64
  /// host and [`Self::LINUX_AMD`] on an x86_64 host.
  pub fn linux_host() -> Result<Self, Error> {
    platform::get(ffi::cz_system_platform_linux_host(), "read the host's Linux platform")
      .map(|result| result.system_platform())
  }

  /// `SystemPlatform.ociPlatform()`.
  pub fn oci_platform(&self) -> Result<containerization_oci::image::Platform, Error> {
    platform::get(
      ffi::cz_system_platform_oci_platform(self.clone()),
      "convert a system platform to OCI's",
    )
    .map(|result| result.platform())
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn equals_the_known_value_with_the_same_raw_value() {
    assert_eq!(OS::new("linux"), OS::LINUX);
    assert_eq!(Architecture::new(String::from("amd64")), Architecture::AMD64);
    assert_ne!(OS::new("Linux"), OS::LINUX, "raw values are case sensitive");
  }

  #[test]
  fn preserves_an_unrecognized_raw_value() {
    let os = OS::new("windows");

    assert_eq!(os.raw_value(), "windows");
    assert!(!OS::ALL_CASES.contains(&os));
    assert_eq!(Architecture::new("riscv64").as_ref(), "riscv64");
  }
}
