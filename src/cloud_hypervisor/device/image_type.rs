//! `CloudHypervisor.ImageType`.

raw_values!(
  /// `CloudHypervisor.ImageType`, the on-disk format of a
  /// [`super::DiskConfig`]'s backing file. If the type is unset,
  /// cloud-hypervisor treats the format as unknown and rejects writes to the
  /// disk.
  ImageType {
    Raw = "Raw",
    Qcow2 = "Qcow2",
    FixedVhd = "FixedVhd",
    Vhdx = "Vhdx",
    Unknown = "Unknown",
  }
);
