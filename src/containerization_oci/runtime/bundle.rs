use super::Spec;
use crate::error::Error;
use crate::platform;
use crate::platform::ffi;
use std::fmt;
use std::hash::Hash;
use std::hash::Hasher;
use std::path::Path;
use std::path::PathBuf;

/// `Bundle`, an OCI bundle on disk. The path is the Swift type's only stored
/// property, so [`PartialEq`] and [`Hash`] use the path.
pub struct Bundle {
  handle: ffi::CzBundle,
  path: PathBuf,
}

// Swift's `Bundle` is `Sendable`.
unsafe impl Send for Bundle {}
unsafe impl Sync for Bundle {}

impl Bundle {
  /// `Bundle.create(path:spec:)`, which writes `spec` as `config.json`.
  pub fn create(path: &Path, spec: &Spec) -> Result<Self, Error> {
    Self::at(
      ffi::cz_bundle_create(platform::path(path)?, spec.clone()),
      format!("create a bundle at {}", path.display()),
    )
  }

  /// The `Bundle.create(path:spec:)` overload for `Data`, which writes `spec`
  /// as `config.json` without validating it.
  pub fn create_from_data(path: &Path, spec: &[u8]) -> Result<Self, Error> {
    Self::at(
      ffi::cz_bundle_create_from_data(platform::path(path)?, spec.to_vec()),
      format!("create a bundle at {}", path.display()),
    )
  }

  /// `Bundle.load(path:)`, which fails if `path` doesn't exist.
  pub fn load(path: &Path) -> Result<Self, Error> {
    Self::at(
      ffi::cz_bundle_load(platform::path(path)?),
      format!("load the bundle at {}", path.display()),
    )
  }

  fn at(result: ffi::CzResult, action: String) -> Result<Self, Error> {
    platform::get(result, action).map(|result| Self::new(result.bundle()))
  }

  fn new(handle: ffi::CzBundle) -> Self {
    let path = PathBuf::from(handle.path());

    Self { handle, path }
  }

  /// `Bundle.path`.
  pub fn path(&self) -> &Path {
    &self.path
  }

  /// `Bundle.configPath`.
  pub fn config_path(&self) -> PathBuf {
    PathBuf::from(self.handle.config_path())
  }

  /// `Bundle.rootfsPath`.
  pub fn rootfs_path(&self) -> PathBuf {
    PathBuf::from(self.handle.rootfs_path())
  }

  /// `Bundle.delete()`.
  pub fn delete(&self) -> Result<(), Error> {
    platform::get(
      self.handle.delete(),
      format!("delete the bundle at {}", self.path.display()),
    )
    .map(drop)
  }

  /// `Bundle.loadConfig()`.
  pub fn load_config(&self) -> Result<Spec, Error> {
    platform::get(
      self.handle.load_config(),
      format!("load the config of the bundle at {}", self.path.display()),
    )
    .map(|result| result.spec())
  }
}

/// Clones refer to the same bundle, like copies of the Swift struct.
impl Clone for Bundle {
  fn clone(&self) -> Self {
    Self {
      handle: self.handle.duplicate(),
      path: self.path.clone(),
    }
  }
}

impl fmt::Debug for Bundle {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("Bundle")
      .field("path", &self.path)
      .finish()
  }
}

impl PartialEq for Bundle {
  fn eq(&self, other: &Self) -> bool {
    self.path == other.path
  }
}

impl Eq for Bundle {}

impl Hash for Bundle {
  fn hash<H: Hasher>(&self, state: &mut H) {
    self.path.hash(state);
  }
}
