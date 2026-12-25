use crate::error::Error;
use crate::platform;
use crate::platform::ffi;

/// `EXT4.ExtendedAttribute`. The Swift fields are internal, so this type
/// exposes no data. It isn't comparable, like the Swift type.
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

  /// `compressName(_:)`. Returns the id of the longest known prefix of `name`,
  /// and the remaining suffix.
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

/// Reads an `[EXT4.ExtendedAttribute]`. Only its length is available, because
/// the Swift fields are internal.
pub(super) fn attributes(result: ffi::CzResult, action: &str) -> Result<Vec<ExtendedAttribute>, Error> {
  platform::get(result, action).map(|result| {
    (0..result.len())
      .map(|_| ExtendedAttribute { _private: () })
      .collect()
  })
}
