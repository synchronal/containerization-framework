use crate::platform::ffi;

/// `VirtiofsLayout`, the way a VM exposes virtiofs devices to its guest.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum VirtiofsLayout {
  /// One device, tagged `virtiofs`, with a subdirectory per share.
  Unified,
  /// One device per share.
  PerTag,
}

same_variants!(VirtiofsLayout, ffi::VirtiofsLayoutKind { Unified, PerTag });
