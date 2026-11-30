use super::Spec;
use crate::error::Error;
use crate::platform;
use crate::platform::ffi;
use std::path::Path;
use std::path::PathBuf;

/// `Bundle`, an OCI bundle on disk. Every method but [`Bundle::path`] asks
/// Swift.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Bundle {
  path: PathBuf,
}

impl Bundle {
  /// `Bundle.create(path:spec:)`, which writes `spec` as `config.json`.
  pub fn create(path: &Path, spec: &Spec) -> Result<Self, Error> {
    Self::at(
      ffi::cz_bundle_create(platform::path(path)?, spec.clone()),
      format!("create a bundle at {}", path.display()),
    )
  }

  /// `Bundle.create(path:spec:)` with `Data`, which is written as
  /// `config.json` without checking that it is a valid spec.
  pub fn create_from_data(path: &Path, spec: &[u8]) -> Result<Self, Error> {
    Self::at(
      ffi::cz_bundle_create_from_data(platform::path(path)?, spec.to_vec()),
      format!("create a bundle at {}", path.display()),
    )
  }

  /// `Bundle.load(path:)`, which fails if nothing is at `path`.
  pub fn load(path: &Path) -> Result<Self, Error> {
    Self::at(
      ffi::cz_bundle_load(platform::path(path)?),
      format!("load the bundle at {}", path.display()),
    )
  }

  fn at(result: ffi::CzResult, action: String) -> Result<Self, Error> {
    platform::get(result, action).map(|result| Self {
      path: PathBuf::from(result.text()),
    })
  }

  /// `Bundle.path`.
  pub fn path(&self) -> &Path {
    &self.path
  }

  /// `Bundle.configPath`.
  pub fn config_path(&self) -> Result<PathBuf, Error> {
    platform::get(
      ffi::cz_bundle_config_path(platform::path(&self.path)?),
      "find a bundle's config",
    )
    .map(|result| PathBuf::from(result.text()))
  }

  /// `Bundle.rootfsPath`.
  pub fn rootfs_path(&self) -> Result<PathBuf, Error> {
    platform::get(
      ffi::cz_bundle_rootfs_path(platform::path(&self.path)?),
      "find a bundle's rootfs",
    )
    .map(|result| PathBuf::from(result.text()))
  }

  /// `Bundle.delete()`.
  pub fn delete(&self) -> Result<(), Error> {
    platform::get(
      ffi::cz_bundle_delete(platform::path(&self.path)?),
      format!("delete the bundle at {}", self.path.display()),
    )
    .map(drop)
  }

  /// `Bundle.loadConfig()`.
  pub fn load_config(&self) -> Result<Spec, Error> {
    platform::get(
      ffi::cz_bundle_load_config(platform::path(&self.path)?),
      format!("load the config of the bundle at {}", self.path.display()),
    )
    .map(|result| result.spec())
  }
}
