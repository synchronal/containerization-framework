//! Getters Swift reads ContainerizationEXT4's options through, and readers for
//! what it returns and throws.

use crate::bridge::ffi;
use crate::containerization_ext4;
use crate::containerization_ext4::ext4;
use crate::containerization_ext4::ext4::file_xattrs_state;
use crate::containerization_ext4::ext4::formatter;
use crate::containerization_ext4::ext4::journal_config;
use crate::platform;
use std::path::PathBuf;

/// The getters for an options value's `journal`, which the formatter's and
/// the unpacker's options share.
macro_rules! journal_getters {
  () => {
    pub(crate) fn has_journal(&self) -> bool {
      self.journal.is_some()
    }

    pub(crate) fn journal_size(&self) -> Option<u64> {
      self.journal.and_then(|journal| journal.size)
    }

    pub(crate) fn has_journal_mode(&self) -> bool {
      self
        .journal
        .and_then(|journal| journal.default_mode)
        .is_some()
    }

    /// Swift calls this only when [`Self::has_journal_mode`] is true.
    pub(crate) fn journal_mode(&self) -> $crate::bridge::ffi::JournalModeKind {
      $crate::bridge::accessors::ext4::journal_mode(self.journal)
    }
  };
}

impl formatter::FormatterOptions {
  getters! {
    copy block_size: u32;
    copy min_disk_size: u64;
  }

  journal_getters!();
}

/// The kind of a journal's default mode, which [`journal_getters`] reads.
pub(super) fn journal_mode(journal: Option<journal_config::JournalConfig>) -> ffi::JournalModeKind {
  match journal
    .and_then(|journal| journal.default_mode)
    .unwrap_or_else(|| unreachable!("Swift asks for the mode only after `has_journal_mode`"))
  {
    journal_config::JournalMode::Writeback => ffi::JournalModeKind::Writeback,
    journal_config::JournalMode::Ordered => ffi::JournalModeKind::Ordered,
    journal_config::JournalMode::Journal => ffi::JournalModeKind::Journal,
  }
}

impl ffi::CzOutcome {
  /// The `Inode` an outcome holds, alone or with its number.
  pub(crate) fn inode(&self) -> ext4::Inode {
    platform::from_bytes(&self.inode_bytes())
  }

  /// The `EXT4.Error` an outcome holds.
  pub(crate) fn ext4_error(&self) -> ext4::Error {
    type Case = ffi::EXT4ErrorCase;
    let payload = self.ext4_error_payload();
    let number = || payload.at(0).number() as u32;

    match self.ext4_error_case() {
      Case::NotFound => ext4::Error::NotFound(payload.at(0).text()),
      Case::CouldNotReadSuperBlock => ext4::Error::CouldNotReadSuperBlock(
        payload.at(0).text(),
        payload.at(1).number(),
        payload.at(2).integer() as isize,
      ),
      Case::InvalidSuperBlock => ext4::Error::InvalidSuperBlock,
      Case::DeepExtentsUnimplemented => ext4::Error::DeepExtentsUnimplemented,
      Case::InvalidExtents => ext4::Error::InvalidExtents,
      Case::InvalidXattrEntry => ext4::Error::InvalidXattrEntry,
      Case::CouldNotReadBlock => ext4::Error::CouldNotReadBlock(number()),
      Case::InvalidPathEncoding => ext4::Error::InvalidPathEncoding(payload.at(0).text()),
      Case::CouldNotReadInode => ext4::Error::CouldNotReadInode(number()),
      Case::CouldNotReadGroup => ext4::Error::CouldNotReadGroup(number()),
    }
  }

  /// The `EXT4.PathIOError` an outcome holds.
  pub(crate) fn path_io_error(&self) -> ext4::PathIOError {
    type Case = ffi::PathIOErrorCase;
    let path = self.path_io_error_path();

    match self.path_io_error_case() {
      Case::NotFound => ext4::PathIOError::NotFound(path),
      Case::NotAFile => ext4::PathIOError::NotAFile(path),
      Case::IsDirectory => ext4::PathIOError::IsDirectory(path),
      Case::NotADirectory => ext4::PathIOError::NotADirectory(path),
      Case::SymlinkLoop => ext4::PathIOError::SymlinkLoop(path),
      Case::InvalidPath => ext4::PathIOError::InvalidPath(path),
    }
  }

  /// The `EXT4.Formatter.Error` an outcome holds.
  pub(crate) fn formatter_error(&self) -> formatter::Error {
    type Case = ffi::FormatterErrorCase;
    let payload = self.formatter_error_payload();
    let path = || PathBuf::from(payload.at(0).text());
    let size = || payload.at(0).number();

    match self.formatter_error_case() {
      Case::NotDirectory => formatter::Error::NotDirectory(path()),
      Case::NotFile => formatter::Error::NotFile(path()),
      Case::NotFound => formatter::Error::NotFound(path()),
      Case::AlreadyExists => formatter::Error::AlreadyExists(path()),
      Case::UnsupportedFiletype => formatter::Error::UnsupportedFiletype,
      Case::MaximumLinksExceeded => formatter::Error::MaximumLinksExceeded(path()),
      Case::FileTooBig => formatter::Error::FileTooBig(size()),
      Case::InvalidLink => formatter::Error::InvalidLink(path()),
      Case::InvalidName => formatter::Error::InvalidName(payload.at(0).text()),
      Case::NoSpaceForTrailingDEntry => formatter::Error::NoSpaceForTrailingDEntry,
      Case::InsufficientSpaceForGroupDescriptorBlocks => formatter::Error::InsufficientSpaceForGroupDescriptorBlocks,
      Case::CannotCreateHardlinksToDirTarget => formatter::Error::CannotCreateHardlinksToDirTarget(path()),
      Case::CannotTruncateFile => formatter::Error::CannotTruncateFile(path()),
      Case::CannotCreateSparseFile => formatter::Error::CannotCreateSparseFile(path()),
      Case::CannotResizeFS => formatter::Error::CannotResizeFS(size()),
      Case::InternalInconsistency => formatter::Error::InternalInconsistency(payload.at(0).text()),
      Case::InvalidBlockSize => formatter::Error::InvalidBlockSize(size() as u32),
      Case::JournalTooSmall => formatter::Error::JournalTooSmall(size()),
      Case::JournalTooLarge => formatter::Error::JournalTooLarge(size()),
    }
  }

  /// The `EXT4.FileXattrsState.Error` an outcome holds.
  pub(crate) fn file_xattrs_state_error(&self) -> file_xattrs_state::Error {
    type Case = ffi::FileXattrsStateErrorCase;
    let payload = self.file_xattrs_state_error_payload();

    match self.file_xattrs_state_error_case() {
      Case::InsufficientSpace => file_xattrs_state::Error::InsufficientSpace(payload.at(0).integer() as isize),
      Case::MalformedXattrBuffer => file_xattrs_state::Error::MalformedXattrBuffer,
      Case::ConvertAsciiString => file_xattrs_state::Error::ConvertAsciiString(payload.at(0).text()),
      Case::NonAsciiXattrName => file_xattrs_state::Error::NonAsciiXattrName,
      Case::MissingXAttrHeader => file_xattrs_state::Error::MissingXAttrHeader,
      Case::InvalidXAttr => file_xattrs_state::Error::InvalidXAttr(payload.at(0).text()),
    }
  }

  /// The `UnpackError` an outcome holds.
  pub(crate) fn unpack_error(&self) -> containerization_ext4::UnpackError {
    type Case = ffi::UnpackErrorCase;
    let payload = self.unpack_error_payload();

    match self.unpack_error_case() {
      Case::InvalidName => containerization_ext4::UnpackError::InvalidName(payload.at(0).text()),
      Case::CircularLinks => containerization_ext4::UnpackError::CircularLinks,
      Case::PathTraversal => containerization_ext4::UnpackError::PathTraversal(payload.at(0).text()),
    }
  }
}

#[cfg(test)]
mod tests {
  use crate::bridge::ffi;
  use crate::containerization_ext4::FileTimestamps;
  use crate::containerization_ext4::ext4;
  use std::mem::offset_of;
  use std::mem::size_of;
  use std::time::Duration;
  use std::time::SystemTime;

  #[test]
  fn copies_swifts_file_mode_flags() {
    assert_eq!(
      ffi::cz_ext4_file_mode_flags(),
      ext4::FileModeFlag::ALL
        .iter()
        .map(|flag| ext4::Inode::mode(*flag, 0))
        .collect::<Vec<_>>()
    );
  }

  #[test]
  fn copies_swifts_prefix_map() {
    let map = ext4::ExtendedAttribute::PREFIX_MAP;

    assert_eq!(
      ffi::cz_ext4_prefix_map_keys(),
      map.iter().map(|(key, _)| *key).collect::<Vec<_>>()
    );
    assert_eq!(
      ffi::cz_ext4_prefix_map_values(),
      map
        .iter()
        .map(|(_, value)| value.to_string())
        .collect::<Vec<_>>()
    );
  }

  #[test]
  fn copies_swifts_super_block_magic() {
    assert_eq!(ffi::cz_ext4_super_block_magic(), ext4::SUPER_BLOCK_MAGIC);
  }

  #[test]
  fn lays_out_super_blocks_and_inodes_as_swift_does() {
    assert_eq!(
      ffi::cz_ext4_layout(),
      [
        size_of::<ext4::SuperBlock>(),
        offset_of!(ext4::SuperBlock, magic),
        offset_of!(ext4::SuperBlock, mmp_block),
        offset_of!(ext4::SuperBlock, last_error_block),
        offset_of!(ext4::SuperBlock, reserved),
        offset_of!(ext4::SuperBlock, checksum),
        size_of::<ext4::Inode>(),
        offset_of!(ext4::Inode, block),
        offset_of!(ext4::Inode, projid),
        offset_of!(ext4::Inode, inline_xattrs),
      ]
      .map(|bytes| bytes as u64)
    );
  }

  #[test]
  fn reads_timestamps_as_swift_does() {
    let dates = [
      SystemTime::UNIX_EPOCH,
      SystemTime::UNIX_EPOCH + Duration::from_millis(1_700_000_000_250),
      SystemTime::UNIX_EPOCH + Duration::from_secs(0x1_2345_6789),
      SystemTime::UNIX_EPOCH - Duration::from_millis(86_400_500),
      SystemTime::UNIX_EPOCH + Duration::from_millis(100),
      SystemTime::UNIX_EPOCH - Duration::from_millis(86_400_100),
      SystemTime::UNIX_EPOCH - Duration::from_secs(0x1_0000_0000),
      SystemTime::UNIX_EPOCH + Duration::from_secs(0x4_0000_0000),
      SystemTime::UNIX_EPOCH - Duration::from_secs(62_135_769_600),
      SystemTime::UNIX_EPOCH - Duration::from_secs(62_135_769_599),
    ];

    for date in dates {
      let fs = FileTimestamps::fs(date);

      assert_eq!(
        ffi::cz_file_timestamps_access(crate::platform::seconds(date)),
        [fs as u32, (fs >> 32) as u32],
        "{date:?}"
      );
    }
  }
}
