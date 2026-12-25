//! `CloudHypervisor.DiskConfig`.

use super::ImageType;

/// `CloudHypervisor.DiskConfig`, a virtio-blk disk.
/// [`crate::containerization::container::Mount::ch_disk_config`] returns one
/// for a block mount.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DiskConfig {
  /// The path of the disk image file.
  pub path: String,
  pub readonly: Option<bool>,
  /// Whether cloud-hypervisor opens the image with `O_DIRECT`.
  pub direct: Option<bool>,
  pub iommu: Option<bool>,
  pub id: Option<String>,
  pub pci_segment: Option<u16>,
  pub image_type: Option<ImageType>,
}

impl DiskConfig {
  /// `CloudHypervisor.DiskConfig(path:)`, with every other argument `nil`,
  /// which is Swift's default.
  pub fn new(path: impl Into<String>) -> Self {
    Self {
      path: path.into(),
      readonly: None,
      direct: None,
      iommu: None,
      id: None,
      pci_segment: None,
      image_type: None,
    }
  }
}
