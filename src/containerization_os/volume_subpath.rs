//! `VolumeSubpath`, which encodes the subpath of a subpath mount as a mount
//! option for the guest.
//!
//! A subpath mount binds a path within a volume rather than the whole volume,
//! like Kubernetes' `subPath`. For example, if a volume contains `foo/bar` and
//! is mounted at `/mnt` with the subpath `foo`, the container sees only `bar`
//! in `/mnt`.
//!
//! Swift's `VolumeSubpath.open(beneath:subpath:)` is available only on Linux,
//! so it isn't bound.

use crate::containerization::strings;
use crate::platform;
use crate::platform::ffi;
use std::fmt;
use std::io;

/// `VolumeSubpath.Error`. Its [`fmt::Display`] is Swift's `description`, except
/// that [`Error::Resolve`] formats its `errno` with [`io::Error`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Error {
  /// The subpath is not a relative path of ordinary components.
  Invalid { subpath: String, reason: String },
  /// A mount has no subpath option.
  Missing { options: Vec<String> },
  /// A mount with a subpath option is not a non-recursive bind mount.
  NotBind,
  /// The subpath cannot be opened or created beneath the volume.
  Resolve { subpath: String, errno: i32 },
}

impl fmt::Display for Error {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::Invalid { subpath, reason } => write!(formatter, "invalid subpath '{subpath}': {reason}"),
      Self::Missing { options } => write!(formatter, "no subpath option in {options:?}"),
      Self::NotBind => formatter.write_str("a subpath needs a non-recursive bind mount"),
      Self::Resolve { subpath, errno } => write!(
        formatter,
        "subpath '{subpath}': cannot be opened: {}",
        io::Error::from_raw_os_error(*errno)
      ),
    }
  }
}

impl std::error::Error for Error {}

/// `VolumeSubpath.toMountOption(_:)`, which encodes `subpath` as a mount
/// option.
pub fn to_mount_option(subpath: &str) -> Result<String, crate::error::Error> {
  platform::get(
    ffi::cz_volume_subpath_to_mount_option(subpath),
    "make a subpath mount option",
  )
  .map(|result| result.text())
}

/// `VolumeSubpath.isSubpathMount(options:)`. Returns whether `options` contain
/// a subpath option. It fails with [`Error::NotBind`] if they do but the mount
/// isn't a non-recursive bind, because only a bind mount has a source directory
/// in which to resolve the subpath.
pub fn is_subpath_mount(options: &[&str]) -> Result<bool, crate::error::Error> {
  platform::get(
    ffi::cz_volume_subpath_is_subpath_mount(strings(options)),
    "check the mount options for a subpath",
  )
  .map(|result| result.boolean())
}

/// `VolumeSubpath.extract(from:)`. Returns the subpath in `options` and the
/// remaining options in order. It fails with [`Error::Missing`] if there is no
/// subpath, and with [`Error::Invalid`] if there is more than one.
pub fn extract(options: &[&str]) -> Result<(String, Vec<String>), crate::error::Error> {
  platform::get(
    ffi::cz_volume_subpath_extract(strings(options)),
    "take the subpath from the mount options",
  )
  .map(|result| result.volume_subpath_extracted())
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn display_matches_swift() {
    assert_eq!(
      Error::Invalid {
        subpath: "/abs".into(),
        reason: "it is absolute".into()
      }
      .to_string(),
      "invalid subpath '/abs': it is absolute"
    );
    assert_eq!(
      Error::Missing {
        options: vec!["bind".into(), "ro".into()]
      }
      .to_string(),
      r#"no subpath option in ["bind", "ro"]"#
    );
    assert_eq!(Error::NotBind.to_string(), "a subpath needs a non-recursive bind mount");
  }

  #[test]
  fn encodes_mount_option() {
    assert_eq!(
      to_mount_option("data/cache").expect("an option"),
      "x-containerization.subpath=data/cache"
    );
  }
}
