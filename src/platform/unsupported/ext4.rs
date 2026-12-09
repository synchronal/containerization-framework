//! Stand-ins for `Ext4.swift`: `EXT4.EXT4Reader`, `EXT4.Formatter` and the
//! values they read and write.

use super::CzArchiveReader;
use super::CzImage;
use super::CzResult;
use super::CzTask;
use crate::containerization::image;
use crate::containerization_ext4::ext4;
use crate::containerization_oci;
use crate::platform;
use crate::task::Completion;
use std::convert::Infallible;

taken!(
  ext4_reader -> CzExt4Reader,
  ext4_formatter -> CzExt4Formatter,
  scanned_size -> i64,
  scanned_items -> isize,
  inode_number -> u32,
  inode -> ext4::Inode,
  compressed_name_id -> u8,
  compressed_name_str -> String,
  file_timestamps_fields -> [u32; 8],
);

handles!(CzExt4Reader, CzExt4Formatter);

failing!(
  cz_ext4_reader_new(&str),
  cz_ext4_reader_read_inline_extended_attributes(Vec<u8>),
  cz_ext4_reader_read_block_extended_attributes(Vec<u8>),
  cz_ext4_file_xattrs_state_read(Vec<u8>, usize, usize),
  cz_ext4_inode_root(),
  cz_ext4_extended_attribute_compress_name(&str),
  cz_ext4_extended_attribute_decompress_name(isize, &str),
  cz_ext4_formatter_new(&str, ext4::formatter::FormatterOptions),
  cz_ext4_formatter_scan_archive_headers(&str, &str, &str),
  cz_file_timestamps_fields(f64, f64, f64, f64),
);

pub(crate) fn cz_ext4_unpack(
  _unpacker: image::EXT4Unpacker,
  image: CzImage,
  _platform: containerization_oci::image::Platform,
  _at: &str,
  _progress: platform::Progress,
  _completion: Completion,
) -> CzTask {
  match image.0 {}
}

uninhabited!(CzExt4Reader {
  fn super_block() -> Vec<u8>;
  fn exists(&str, bool) -> bool;
  fn stat(&str, bool) -> CzResult;
  fn list_directory(&str) -> CzResult;
  fn read_file(&str, u64, Option<usize>, bool) -> CzResult;
  fn export(&str) -> CzResult;
});

uninhabited!(CzExt4Formatter {
  fn link(&str, &str) -> CzResult;
  fn unlink(&str, bool) -> CzResult;
  fn create(
    &str,
    Option<String>,
    u16,
    f64,
    f64,
    f64,
    f64,
    bool,
    Vec<u8>,
    Option<u32>,
    Option<u32>,
    bool,
    Vec<String>,
    Vec<u64>,
    Vec<u8>,
    bool,
  ) -> CzResult;
  fn close() -> CzResult;
  fn unpack(&str, &str, &str, platform::Progress, Completion) -> CzTask;
  fn unpack_reader(CzArchiveReader, platform::Progress, Completion) -> CzTask;
});
