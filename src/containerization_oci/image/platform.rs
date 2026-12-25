use crate::error::Error;
use crate::platform;
use crate::platform::ffi;

/// `Platform`. A platform passed to Swift is constructed with
/// `Platform(arch:os:osVersion:osFeatures:variant:)`, which normalizes its
/// `architecture`: `aarch64` becomes `arm64`, for example.
///
/// `==` calls Swift's `==`, which treats an `arm64` platform with no variant as
/// `arm64/v8` and ignores `os_version` and `os_features`. It panics off macOS,
/// where Swift is unavailable.
#[derive(Clone, Debug)]
pub struct Platform {
  pub architecture: String,
  pub os: String,
  pub os_version: Option<String>,
  pub os_features: Option<Vec<String>>,
  pub variant: Option<String>,
}

impl PartialEq for Platform {
  fn eq(&self, other: &Self) -> bool {
    platform::get(
      ffi::cz_platform_equals(self.clone(), other.clone()),
      "compare two platforms",
    )
    .map(|result| result.boolean())
    .unwrap_or_else(|error| panic!("{error}"))
  }
}

/// Swift's `==` is an equivalence relation.
impl Eq for Platform {}

impl Platform {
  /// `Platform.current`.
  pub fn current() -> Result<Self, Error> {
    platform::get(ffi::cz_platform_current(), "read the current platform").map(|result| result.platform())
  }

  /// `Platform(from:)`, which parses a string such as `linux/arm64`.
  pub fn parse(platform: &str) -> Result<Self, Error> {
    platform::get(
      ffi::cz_platform_parse(platform),
      format!("parse {platform:?} as a platform"),
    )
    .map(|result| result.platform())
  }

  /// `Platform.description`, such as `linux/arm/v7`.
  pub fn description(&self) -> Result<String, Error> {
    platform::get(ffi::cz_platform_description(self.clone()), "describe a platform").map(|result| result.text())
  }

  /// `~=`. Returns whether an image for this platform runs on `other`.
  pub fn matches(&self, other: &Platform) -> Result<bool, Error> {
    platform::get(
      ffi::cz_platform_matches(self.clone(), other.clone()),
      "check whether one platform runs on another",
    )
    .map(|result| result.boolean())
  }
}

impl Platform {
  /// Encodes a `Platform?` as a presence flag and a value, because swift-bridge
  /// can't pass an `Option` of a Rust type. Swift ignores the value when the
  /// flag is false.
  pub(crate) fn crossing(platform: Option<&Self>) -> (bool, Self) {
    match platform {
      Some(platform) => (true, platform.clone()),
      None => (
        false,
        Self {
          architecture: String::new(),
          os: String::new(),
          os_version: None,
          os_features: None,
          variant: None,
        },
      ),
    }
  }
}
