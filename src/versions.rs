//! The releases this crate is built to run with.
//!
//! Containerization's Swift API names neither a kernel nor an init image. It
//! pulls an init image from the reference a caller gives it, but never
//! fetches a kernel. These constants say which releases to use.

/// The init image Apple publishes for the Containerization release this
/// crate builds against, which `swift/Package.swift` pins.
///
/// Its `vminitd` shares a protocol with the library, so an init image from
/// another release fails at runtime rather than at build time.
pub const INIT_IMAGE: &str = concat!(
  "ghcr.io/apple/containerization/vminit:",
  env!("CFW_CONTAINERIZATION_VERSION")
);

/// The archive of Kata Containers' static build for arm64, whose kernel
/// Containerization's Makefile uses.
pub const KERNEL_ARCHIVE_URL: &str =
  "https://github.com/kata-containers/kata-containers/releases/download/3.17.0/kata-static-3.17.0-arm64.tar.xz";

/// The SHA256 digest of the archive at [`KERNEL_ARCHIVE_URL`], which
/// Containerization's Makefile pins as `KATA_SHA256`.
pub const KERNEL_ARCHIVE_SHA256: &str = "647c7612e6edf789d5e14698c48c99d8bac15ad139ffaa1c8bb7d229f748d181";

/// The kernel's path in [`KERNEL_ARCHIVE_URL`]. It is a symlink to the
/// versioned kernel in the same directory.
pub const KERNEL_IN_ARCHIVE: &str = "opt/kata/share/kata-containers/vmlinux.container";

#[cfg(test)]
mod tests {
  #[test]
  fn names_the_init_image_for_the_pinned_release() {
    assert_eq!(super::INIT_IMAGE, "ghcr.io/apple/containerization/vminit:0.61.0");
  }

  /// Containerization's Makefile is the kernel's only pin, so a Containerization
  /// update that moves it fails here.
  #[cfg(target_os = "macos")]
  #[test]
  fn downloads_the_kernel_containerizations_makefile_pins() {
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

  /// The integration suites' setup script downloads the kernel itself, so it
  /// keeps its own copy of the pin.
  #[test]
  fn integration_setup_downloads_the_same_kernel() {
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
