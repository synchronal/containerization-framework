//! `EXT4.FileXattrsState`, and the [`Error`] it throws.

use super::ExtendedAttribute;
use crate::error;
use crate::platform::ffi;
use std::fmt;

/// `EXT4.FileXattrsState.Error`. Its [`fmt::Display`] is Swift's
/// `description`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Error {
  /// The inode.
  InsufficientSpace(isize),
  MalformedXattrBuffer,
  /// The string.
  ConvertAsciiString(String),
  NonAsciiXattrName,
  MissingXAttrHeader,
  /// The attribute.
  InvalidXAttr(String),
}

impl fmt::Display for Error {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::InsufficientSpace(inode) => write!(formatter, "cannot fit xattr for inode {inode}"),
      Self::MalformedXattrBuffer => formatter.write_str("malformed extended attribute buffer"),
      Self::ConvertAsciiString(text) => {
        write!(formatter, "cannot convert string {text} to a list of ASCII characters")
      }
      Self::NonAsciiXattrName => formatter.write_str("extended attribute name contains non-ASCII bytes"),
      Self::MissingXAttrHeader => formatter.write_str("missing header for extended attribute entry"),
      Self::InvalidXAttr(text) => write!(formatter, "invalid extended attribute {text}"),
    }
  }
}

impl std::error::Error for Error {}

/// `EXT4.FileXattrsState`. Swift's initializer is internal and nothing public
/// returns one, so only its static `read` is bound.
#[derive(Debug)]
pub struct FileXattrsState {
  _private: (),
}

impl FileXattrsState {
  /// `EXT4.FileXattrsState.read(buffer:start:offset:)`. It returns the
  /// attributes whose entries begin at `start`, with value offsets counted
  /// from `offset`.
  pub fn read(buffer: &[u8], start: usize, offset: usize) -> Result<Vec<ExtendedAttribute>, error::Error> {
    super::extended_attribute::attributes(
      ffi::cz_ext4_file_xattrs_state_read(buffer.to_vec(), start, offset),
      "read extended attributes",
    )
  }
}
