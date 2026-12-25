//! The kernel and init image releases that are compatible with this crate.
//!
//! Containerization doesn't provide defaults for either. It pulls the init
//! image from a reference supplied by the caller, and never downloads a kernel.

/// The init image that Apple publishes for the Containerization release pinned
/// in `swift/Package.swift`.
///
/// Its `vminitd` and the library share a protocol, so an init image from
/// another release fails at runtime, not at build time.
pub const INIT_IMAGE: &str = concat!(
  "ghcr.io/apple/containerization/vminit:",
  env!("CFW_CONTAINERIZATION_VERSION")
);

/// The Kata Containers static build for arm64. Containerization's Makefile
/// downloads its kernel from the same archive.
pub const KERNEL_ARCHIVE_URL: &str =
  "https://github.com/kata-containers/kata-containers/releases/download/3.17.0/kata-static-3.17.0-arm64.tar.xz";

/// The SHA256 digest of the archive at [`KERNEL_ARCHIVE_URL`], pinned as
/// `KATA_SHA256` in Containerization's Makefile.
pub const KERNEL_ARCHIVE_SHA256: &str = "647c7612e6edf789d5e14698c48c99d8bac15ad139ffaa1c8bb7d229f748d181";

/// The path of the kernel in the archive at [`KERNEL_ARCHIVE_URL`]. It is a
/// symlink to the versioned kernel in the same directory.
pub const KERNEL_IN_ARCHIVE: &str = "opt/kata/share/kata-containers/vmlinux.container";

#[cfg(test)]
mod tests {
  #[test]
  fn init_image() {
    assert_eq!(super::INIT_IMAGE, "ghcr.io/apple/containerization/vminit:0.61.0");
  }

  /// Fails when a Containerization update changes the kernel, which only its
  /// Makefile pins.
  #[cfg(target_os = "macos")]
  #[test]
  fn kernel_matches_makefile() {
    let makefile = std::path::Path::new(env!("CFW_CONTAINERIZATION_CHECKOUT")).join("Makefile");
    let makefile = std::fs::read_to_string(&makefile)
      .unwrap_or_else(|error| panic!("{} should be readable: {error}", makefile.display()));
    let pinned = |name: &str| {
      makefile
        .lines()
        .find_map(|line| line.strip_prefix(&format!("{name} := ")))
        .unwrap_or_else(|| panic!("Containerization's Makefile should pin {name}"))
        .trim()
    };

    assert_eq!(pinned("KATA_BINARY_PACKAGE"), super::KERNEL_ARCHIVE_URL);
    assert_eq!(pinned("KATA_SHA256"), super::KERNEL_ARCHIVE_SHA256);
  }

  /// The setup script for the integration tests has its own copy of the pin.
  #[test]
  fn kernel_matches_setup_script() {
    let script = include_str!("../bin/dev/prepare-integration");

    assert!(
      script.contains(&format!("url=\"{}\"", super::KERNEL_ARCHIVE_URL)),
      "bin/dev/prepare-integration should download KERNEL_ARCHIVE_URL"
    );
    assert!(
      script.contains(&format!("sha256=\"{}\"", super::KERNEL_ARCHIVE_SHA256)),
      "bin/dev/prepare-integration should check the archive against KERNEL_ARCHIVE_SHA256"
    );
    assert!(
      script.contains(&format!("kernel_in_archive=\"{}\"", super::KERNEL_IN_ARCHIVE)),
      "bin/dev/prepare-integration should take KERNEL_IN_ARCHIVE from the archive"
    );
  }
}
