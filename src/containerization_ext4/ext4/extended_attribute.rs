use crate::error::Error;
use crate::platform;
use crate::platform::ffi;

/// `EXT4.ExtendedAttribute`. Swift's fields are internal, so it holds nothing
/// Rust can read, and like Swift's it isn't comparable.
#[derive(Clone, Copy, Debug)]
pub struct ExtendedAttribute {
  _private: (),
}

impl ExtendedAttribute {
  /// `prefixMap`, sorted by its keys.
  pub const PREFIX_MAP: &[(isize, &str)] = &[
    (1, "user."),
    (2, "system.posix_acl_access"),
    (3, "system.posix_acl_default"),
    (4, "trusted."),
    (6, "security."),
    (7, "system."),
    (8, "system.richacl"),
  ];

  /// `compressName(_:)`. It returns the id of the name's longest known prefix
  /// and the rest of the name.
  pub fn compress_name(name: &str) -> Result<(u8, String), Error> {
    platform::get(
      ffi::cz_ext4_extended_attribute_compress_name(name),
      format!("compress the extended attribute name {name}"),
    )
    .map(|result| (result.compressed_name_id(), result.compressed_name_str()))
  }

  /// `decompressName(id:suffix:)`.
  pub fn decompress_name(id: isize, suffix: &str) -> Result<String, Error> {
    platform::get(
      ffi::cz_ext4_extended_attribute_decompress_name(id, suffix),
      format!("decompress the extended attribute name {suffix}"),
    )
    .map(|result| result.text())
  }
}

/// The `[EXT4.ExtendedAttribute]` a result holds, which Rust can only count.
pub(super) fn attributes(result: ffi::CzResult, action: &str) -> Result<Vec<ExtendedAttribute>, Error> {
  platform::get(result, action).map(|result| {
    (0..result.len())
      .map(|_| ExtendedAttribute { _private: () })
      .collect()
  })
}
