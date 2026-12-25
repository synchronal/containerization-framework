//! `Binfmt` and its nested `Entry`. Swift's `mounted()`, `mount()`,
//! `register(binaryPath:)` and `deregister()` are available only on Linux, so
//! they aren't bound.

use crate::error::Error;
use crate::platform;
use crate::platform::ffi;

/// `Binfmt.path`.
pub const PATH: &str = "/proc/sys/fs/binfmt_misc";

/// `Binfmt.Entry`, registered in the guest by
/// [`crate::containerization::vm::Vminitd::setup_emulator`].
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Entry {
  pub name: String,
  pub r#type: String,
  pub offset: String,
  pub magic: String,
  pub mask: String,
  pub flags: String,
}

/// `Binfmt.Entry(name:type:offset:magic:mask:flags:)`'s defaulted arguments.
/// [`Default`] uses Swift's defaults: type `M`, an empty offset, and flags
/// `CF`.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct EntryOptions {
  pub r#type: String,
  pub offset: String,
  pub flags: String,
}

impl Default for EntryOptions {
  fn default() -> Self {
    Self {
      r#type: "M".to_string(),
      offset: String::new(),
      flags: "CF".to_string(),
    }
  }
}

impl Entry {
  /// `Binfmt.Entry(name:type:offset:magic:mask:flags:)`.
  pub fn new(name: &str, magic: &str, mask: &str, options: EntryOptions) -> Self {
    Self {
      name: name.to_string(),
      r#type: options.r#type,
      offset: options.offset,
      magic: magic.to_string(),
      mask: mask.to_string(),
      flags: options.flags,
    }
  }

  /// `Binfmt.Entry.amd64()`, the entry for amd64 ELF binaries. Its `magic` and
  /// `mask` are escape sequences that the kernel decodes, not raw bytes.
  pub fn amd64() -> Result<Self, Error> {
    platform::get(ffi::cz_binfmt_entry_amd64(), "make the amd64 binfmt entry").map(|result| result.binfmt_entry())
  }
}
