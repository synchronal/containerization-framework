use std::fmt;

/// `EXT4.Error`. Its [`fmt::Display`] is Swift's `description`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Error {
  /// The path.
  NotFound(String),
  /// The path, offset and size.
  CouldNotReadSuperBlock(String, u64, isize),
  InvalidSuperBlock,
  DeepExtentsUnimplemented,
  InvalidExtents,
  InvalidXattrEntry,
  /// The block.
  CouldNotReadBlock(u32),
  /// The path.
  InvalidPathEncoding(String),
  /// The inode.
  CouldNotReadInode(u32),
  /// The group.
  CouldNotReadGroup(u32),
}

impl fmt::Display for Error {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::NotFound(path) => write!(formatter, "file at path {path} not found"),
      Self::CouldNotReadSuperBlock(path, offset, size) => write!(
        formatter,
        "could not read {size} bytes of superblock from {path} at offset {offset}"
      ),
      Self::InvalidSuperBlock => formatter.write_str("not a valid EXT4 superblock"),
      Self::DeepExtentsUnimplemented => formatter.write_str("deep extents are not supported"),
      Self::InvalidExtents => formatter.write_str("extents invalid or corrupted"),
      Self::InvalidXattrEntry => formatter.write_str("invalid extended attribute entry"),
      Self::CouldNotReadBlock(block) => write!(formatter, "could not read block {block}"),
      Self::InvalidPathEncoding(path) => {
        write!(
          formatter,
          "path encoding for '{path}' is invalid, must be ascii or utf8"
        )
      }
      Self::CouldNotReadInode(inode) => write!(formatter, "could not read inode {inode}"),
      Self::CouldNotReadGroup(group) => write!(formatter, "could not read group descriptor {group}"),
    }
  }
}

impl std::error::Error for Error {}
