//! `EXT4.Formatter`, the options structs its methods take, and the [`Error`]
//! it throws.

use super::JournalConfig;
use crate::containerization_archive;
use crate::containerization_ext4;
use crate::containerization_extras;
use crate::error;
use crate::platform;
use crate::platform::ffi;
use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;
use std::path::PathBuf;

/// `EXT4.Formatter.Error`. Its [`fmt::Display`] is Swift's `description`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Error {
  NotDirectory(PathBuf),
  NotFile(PathBuf),
  NotFound(PathBuf),
  AlreadyExists(PathBuf),
  UnsupportedFiletype,
  MaximumLinksExceeded(PathBuf),
  /// The size.
  FileTooBig(u64),
  InvalidLink(PathBuf),
  /// The name.
  InvalidName(String),
  NoSpaceForTrailingDEntry,
  InsufficientSpaceForGroupDescriptorBlocks,
  CannotCreateHardlinksToDirTarget(PathBuf),
  CannotTruncateFile(PathBuf),
  CannotCreateSparseFile(PathBuf),
  /// The size.
  CannotResizeFS(u64),
  /// The message.
  InternalInconsistency(String),
  /// The size.
  InvalidBlockSize(u32),
  /// The size.
  JournalTooSmall(u64),
  /// The size.
  JournalTooLarge(u64),
}

/// `EXT4.MinJournalBlocks`, which Swift's description of
/// [`Error::JournalTooSmall`] names.
const MIN_JOURNAL_BLOCKS: u32 = 1024;

impl fmt::Display for Error {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::NotDirectory(path) => write!(formatter, "{} is not a directory", path.display()),
      Self::NotFile(path) => write!(formatter, "{} is not a file", path.display()),
      Self::NotFound(path) => write!(formatter, "{} not found", path.display()),
      Self::AlreadyExists(path) => write!(formatter, "{} already exists", path.display()),
      Self::UnsupportedFiletype => formatter.write_str("file type not supported"),
      Self::MaximumLinksExceeded(path) => write!(formatter, "maximum links exceeded for path: {}", path.display()),
      Self::FileTooBig(size) => write!(formatter, "{size} exceeds max file size (128 GiB)"),
      Self::InvalidLink(path) => write!(formatter, "'{}' is an invalid link", path.display()),
      Self::InvalidName(name) => write!(formatter, "'{name}' is an invalid name"),
      Self::NoSpaceForTrailingDEntry => formatter.write_str("not enough space for trailing dentry"),
      Self::InsufficientSpaceForGroupDescriptorBlocks => {
        formatter.write_str("not enough space for group descriptor blocks")
      }
      Self::CannotCreateHardlinksToDirTarget(path) => {
        write!(
          formatter,
          "cannot create hard links to directory target: {}",
          path.display()
        )
      }
      Self::CannotTruncateFile(path) => write!(formatter, "cannot truncate file: {}", path.display()),
      Self::CannotCreateSparseFile(path) => write!(formatter, "cannot create sparse file at {}", path.display()),
      Self::CannotResizeFS(size) => write!(formatter, "cannot set filesystem size to {size} bytes"),
      Self::InternalInconsistency(message) => write!(formatter, "internal inconsistency: {message}"),
      Self::InvalidBlockSize(size) => {
        write!(formatter, "invalid block size {size}: must be 1024, 2048, or 4096")
      }
      Self::JournalTooSmall(size) => write!(
        formatter,
        "requested journal size {size} bytes is too small; minimum is {MIN_JOURNAL_BLOCKS} blocks (JBD2_MIN_JOURNAL_BLOCKS)"
      ),
      Self::JournalTooLarge(size) => write!(formatter, "requested journal size {size} bytes is too large"),
    }
  }
}

impl std::error::Error for Error {}

/// `EXT4.Formatter(_:blockSize:minDiskSize:journal:)`'s defaulted arguments.
/// [`Default`] uses Swift's defaults: 4096-byte blocks, a 256 KiB minimum
/// disk size, and no journal.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FormatterOptions {
  pub block_size: u32,
  pub min_disk_size: u64,
  pub journal: Option<JournalConfig>,
}

impl Default for FormatterOptions {
  fn default() -> Self {
    Self {
      block_size: 4096,
      min_disk_size: 256 * 1024,
      journal: None,
    }
  }
}

/// `EXT4.Formatter.create(path:link:mode:ts:buf:uid:gid:xattrs:recursion:)`'s
/// defaulted arguments. [`Default`] uses Swift's defaults: timestamps of now,
/// no recursion, and every other argument `nil`. Swift's `buf` is a
/// `ReadableStream`; here it is the file's bytes, which Swift reads through an
/// `InputStream`. Swift's `fileBuffer` is a raw scratch buffer, and is left
/// out.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CreateOptions<'a> {
  pub link: Option<PathBuf>,
  pub ts: containerization_ext4::FileTimestamps,
  pub buf: Option<&'a [u8]>,
  pub uid: Option<u32>,
  pub gid: Option<u32>,
  pub xattrs: Option<BTreeMap<String, Vec<u8>>>,
  pub recursion: bool,
}

/// `EXT4.Formatter.unpack(source:format:compression:progress:)`'s defaulted
/// arguments. [`Default`] uses Swift's defaults: the restricted pax format,
/// gzip compression, and no progress handler.
pub struct UnpackOptions {
  pub format: containerization_archive::Format,
  pub compression: containerization_archive::Filter,
  pub progress: Option<containerization_extras::ProgressHandler>,
}

impl Default for UnpackOptions {
  fn default() -> Self {
    Self {
      format: containerization_archive::Format::PaxRestricted,
      compression: containerization_archive::Filter::Gzip,
      progress: None,
    }
  }
}

/// Leaves out the progress handler, which is a closure.
impl fmt::Debug for UnpackOptions {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("UnpackOptions")
      .field("format", &self.format)
      .field("compression", &self.compression)
      .finish_non_exhaustive()
  }
}

/// `EXT4.Formatter`.
pub struct Formatter {
  handle: ffi::CzExt4Formatter,
}

opaque_debug!(Formatter);

// Swift's `Formatter` is a class that isn't `Sendable`; Rust's isn't `Sync`,
// so one call runs at a time.
unsafe impl Send for Formatter {}

impl Formatter {
  /// `EXT4.Formatter(_:blockSize:minDiskSize:journal:)`.
  pub fn new(device_path: &Path, options: FormatterOptions) -> Result<Self, error::Error> {
    platform::outcome(
      ffi::cz_ext4_formatter_new(platform::path(device_path)?, options),
      format!("format {}", device_path.display()),
    )
    .map(|outcome| Self {
      handle: outcome.ext4_formatter(),
    })
  }

  /// `EXT4.Formatter.link(link:target:)`.
  pub fn link(&self, link: &Path, target: &Path) -> Result<(), error::Error> {
    platform::outcome(
      self
        .handle
        .link(platform::path(link)?, platform::path(target)?),
      format!("link {} to {}", link.display(), target.display()),
    )
    .map(drop)
  }

  /// `EXT4.Formatter.unlink(path:directoryWhiteout:)`. Swift's
  /// `directoryWhiteout` defaults to `false`.
  pub fn unlink(&self, path: &Path, directory_whiteout: bool) -> Result<(), error::Error> {
    platform::outcome(
      self
        .handle
        .unlink(platform::path(path)?, directory_whiteout),
      format!("unlink {}", path.display()),
    )
    .map(drop)
  }

  /// `EXT4.Formatter.create(path:link:mode:ts:buf:uid:gid:xattrs:recursion:)`.
  pub fn create(&self, path: &Path, mode: u16, options: CreateOptions<'_>) -> Result<(), error::Error> {
    let (xattr_names, xattr_lengths, xattr_values) = options
      .xattrs
      .as_ref()
      .map(platform::xattrs)
      .unwrap_or_default();

    platform::outcome(
      self.handle.create(
        platform::path(path)?,
        options
          .link
          .as_deref()
          .map(platform::path)
          .transpose()?
          .map(str::to_string),
        mode,
        platform::seconds(options.ts.access),
        platform::seconds(options.ts.modification),
        platform::seconds(options.ts.creation),
        platform::seconds(options.ts.now),
        options.buf.is_some(),
        options.buf.unwrap_or_default().to_vec(),
        options.uid,
        options.gid,
        options.xattrs.is_some(),
        xattr_names,
        xattr_lengths,
        xattr_values,
        options.recursion,
      ),
      format!("create {}", path.display()),
    )
    .map(drop)
  }

  /// `EXT4.Formatter.close()`.
  pub fn close(&self) -> Result<(), error::Error> {
    platform::outcome(self.handle.close(), "close a filesystem").map(drop)
  }

  /// `EXT4.Formatter.unpack(source:format:compression:progress:)`.
  ///
  /// The future borrows the formatter, which isn't `Sendable` in Swift, so
  /// the future isn't `Send`. Dropping the future after its first poll and
  /// before it finishes cancels Swift's call and blocks until Swift returns.
  pub async fn unpack(&self, source: &Path, options: UnpackOptions) -> Result<(), error::Error> {
    let path = platform::path(source)?;

    platform::progressing(options.progress, |progress| {
      platform::awaiting(
        |completion| {
          self.handle.unpack(
            path,
            options.format.raw_value(),
            options.compression.raw_value(),
            progress,
            completion,
          )
        },
        format!("unpack {}", source.display()),
      )
    })
    .map(drop)
    .borrowing()
    .await
  }

  /// `EXT4.Formatter.unpack(reader:progress:)`. Swift's `progress` defaults
  /// to `nil`.
  ///
  /// The future borrows the formatter and the reader, neither of which is
  /// `Sendable` in Swift, so the future isn't `Send`. Dropping the future
  /// after its first poll and before it finishes cancels Swift's call and
  /// blocks until Swift returns.
  pub async fn unpack_reader(
    &self,
    reader: &containerization_archive::ArchiveReader,
    progress: Option<containerization_extras::ProgressHandler>,
  ) -> Result<(), error::Error> {
    platform::progressing(progress, |progress| {
      platform::awaiting(
        |completion| {
          self
            .handle
            .unpack_reader(reader.handle.duplicate(), progress, completion)
        },
        "unpack an archive",
      )
    })
    .map(drop)
    .borrowing()
    .await
  }

  /// `EXT4.Formatter.scanArchiveHeaders(format:filter:file:)`. It returns the
  /// total size of the regular files that aren't hard links, and the number
  /// of entries that have a path.
  pub fn scan_archive_headers(
    format: containerization_archive::Format,
    filter: containerization_archive::Filter,
    file: &Path,
  ) -> Result<(i64, isize), error::Error> {
    platform::outcome(
      ffi::cz_ext4_formatter_scan_archive_headers(format.raw_value(), filter.raw_value(), platform::path(file)?),
      format!("scan the archive {}", file.display()),
    )
    .map(|outcome| (outcome.scanned_size(), outcome.scanned_items()))
  }
}
