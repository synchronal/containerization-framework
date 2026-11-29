use super::Filter;
use super::Format;
use std::fmt;

/// `ArchiveError`. Its [`fmt::Display`] is Swift's `description`, except
/// that [`ArchiveError::FailedToGetProperty`] names the resource key by its
/// `rawValue`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ArchiveError {
  UnableToCreateArchive,
  NoUnderlyingArchive,
  NoArchiveInCallback,
  NoDelegateConfigured,
  DelegateFreedBeforeCallback,
  /// libarchive's code, and the format.
  UnableToSetFormat(i32, Format),
  /// libarchive's code, and the filter.
  UnableToAddFilter(i32, Filter),
  /// libarchive's code.
  UnableToWriteEntryHeader(i32),
  /// libarchive's code.
  UnableToWriteData(i64),
  /// libarchive's code.
  UnableToCloseArchive(i32),
  /// libarchive's code.
  UnableToOpenArchive(i32),
  /// libarchive's code.
  UnableToSetOption(i32),
  FailedToSetLocale {
    locales: Vec<String>,
  },
  /// The path, and the `rawValue` of the `URLResourceKey` that couldn't be
  /// read.
  FailedToGetProperty(String, String),
  FailedToDetectFilter,
  FailedToDetectFormat,
  /// Why the archive couldn't be extracted.
  FailedToExtractArchive(String),
  /// Why the archive couldn't be created.
  FailedToCreateArchive(String),
  InvalidBaseAddressArchiveWrite,
}

impl fmt::Display for ArchiveError {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::UnableToCreateArchive => formatter.write_str("unable to create an archive."),
      Self::NoUnderlyingArchive => formatter.write_str("no underlying archive was provided."),
      Self::NoArchiveInCallback => formatter.write_str("no archive was provided in the callback."),
      Self::NoDelegateConfigured => formatter.write_str("no delegate was configured."),
      Self::DelegateFreedBeforeCallback => {
        formatter.write_str("the delegate was freed before the callback was invoked.")
      }
      Self::UnableToSetFormat(code, format) => write!(
        formatter,
        "unable to set the archive format {}, code {code}",
        format.raw_value()
      ),
      Self::UnableToAddFilter(code, filter) => write!(
        formatter,
        "unable to set the archive filter {}, code {code}",
        filter.raw_value()
      ),
      Self::UnableToWriteEntryHeader(code) => {
        write!(
          formatter,
          "unable to write the entry header to the archive, code {code}"
        )
      }
      Self::UnableToWriteData(code) => write!(formatter, "unable to write data to the archive, code {code}"),
      Self::UnableToCloseArchive(code) => write!(formatter, "unable to close the archive, code {code}"),
      Self::UnableToOpenArchive(code) => write!(formatter, "unable to open the archive, code {code}"),
      Self::UnableToSetOption(_) => formatter.write_str("unable to set an option on the archive."),
      Self::FailedToSetLocale { locales } => write!(formatter, "failed to set locale to {locales:?}"),
      Self::FailedToGetProperty(path, key) => {
        write!(formatter, "failed to read property {key} from file at path {path}")
      }
      Self::FailedToDetectFilter => formatter.write_str("failed to detect filter from archive."),
      Self::FailedToDetectFormat => formatter.write_str("failed to detect format from archive."),
      Self::FailedToExtractArchive(reason) => write!(formatter, "failed to extract archive: {reason}"),
      Self::FailedToCreateArchive(reason) => write!(formatter, "failed to create archive: {reason}"),
      Self::InvalidBaseAddressArchiveWrite => {
        formatter.write_str("got an invalid base address for pointer when writing data to archive")
      }
    }
  }
}

impl std::error::Error for ArchiveError {}
