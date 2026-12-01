//! The nested types of `Com_Apple_Containerization_Sandbox_V3_CopyRequest`,
//! the generated protobuf message that `Vminitd.copy` sends. The message
//! itself isn't bound.

use crate::platform::ffi;

/// `CopyRequest.Direction`, which [`super::Vminitd::copy`] takes. Swift's
/// `UNRECOGNIZED` case isn't bound, because the guest refuses it.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum Direction {
  /// Copies from the host into the guest.
  #[default]
  CopyIn,
  /// Copies from the guest to the host.
  CopyOut,
}

same_variants!(Direction, ffi::CopyDirection { CopyIn, CopyOut });
