//! `ArchiveWriterConfiguration`, as Swift reads it, and the errors
//! `containerization_archive` throws, as Rust reads them.

use crate::bridge::ffi;
use crate::containerization_archive;
use crate::containerization_archive::options;

impl ffi::CzOutcome {
  /// The `ArchiveError` an outcome holds.
  pub(crate) fn archive_error(&self) -> containerization_archive::ArchiveError {
    type ArchiveError = containerization_archive::ArchiveError;
    type Case = ffi::ArchiveErrorCase;
    let payload = self.archive_error_payload();
    let code = || payload.at(0).int32();
    let text = |index| payload.at(index).text();

    match self.archive_error_case() {
      Case::UnableToCreateArchive => ArchiveError::UnableToCreateArchive,
      Case::NoUnderlyingArchive => ArchiveError::NoUnderlyingArchive,
      Case::NoArchiveInCallback => ArchiveError::NoArchiveInCallback,
      Case::NoDelegateConfigured => ArchiveError::NoDelegateConfigured,
      Case::DelegateFreedBeforeCallback => ArchiveError::DelegateFreedBeforeCallback,
      Case::UnableToSetFormat => {
        ArchiveError::UnableToSetFormat(code(), containerization_archive::Format::from_swift(&text(1)))
      }
      Case::UnableToAddFilter => {
        ArchiveError::UnableToAddFilter(code(), containerization_archive::Filter::from_swift(&text(1)))
      }
      Case::UnableToWriteEntryHeader => ArchiveError::UnableToWriteEntryHeader(code()),
      Case::UnableToWriteData => ArchiveError::UnableToWriteData(payload.at(0).integer()),
      Case::UnableToCloseArchive => ArchiveError::UnableToCloseArchive(code()),
      Case::UnableToOpenArchive => ArchiveError::UnableToOpenArchive(code()),
      Case::UnableToSetOption => ArchiveError::UnableToSetOption(code()),
      Case::FailedToSetLocale => ArchiveError::FailedToSetLocale {
        locales: payload.at(0).strings(),
      },
      Case::FailedToGetProperty => ArchiveError::FailedToGetProperty(text(0), text(1)),
      Case::FailedToDetectFilter => ArchiveError::FailedToDetectFilter,
      Case::FailedToDetectFormat => ArchiveError::FailedToDetectFormat,
      Case::FailedToExtractArchive => ArchiveError::FailedToExtractArchive(text(0)),
      Case::FailedToCreateArchive => ArchiveError::FailedToCreateArchive(text(0)),
      Case::InvalidBaseAddressArchiveWrite => ArchiveError::InvalidBaseAddressArchiveWrite,
    }
  }

  /// The `LibArchiveError` an outcome holds.
  pub(crate) fn lib_archive_error(&self) -> containerization_archive::LibArchiveError {
    containerization_archive::LibArchiveError {
      source: self.lib_archive_error_source().archive_error(),
      description: self.lib_archive_error_description(),
    }
  }
}

impl containerization_archive::ArchiveWriterConfiguration {
  pub(crate) fn format(&self) -> &str {
    self.format.raw_value()
  }

  pub(crate) fn filter(&self) -> &str {
    self.filter.raw_value()
  }

  pub(crate) fn options_len(&self) -> usize {
    self.options.len()
  }

  pub(crate) fn option_kind_at(&self, index: usize) -> ffi::ArchiveOptionKind {
    match self.options[index] {
      containerization_archive::Options::CompressionLevel(_) => ffi::ArchiveOptionKind::CompressionLevel,
      containerization_archive::Options::Compression(options::Compression::Store) => {
        ffi::ArchiveOptionKind::CompressionStore
      }
      containerization_archive::Options::Compression(options::Compression::Deflate) => {
        ffi::ArchiveOptionKind::CompressionDeflate
      }
      containerization_archive::Options::Xattrformat(_) => ffi::ArchiveOptionKind::Xattrformat,
    }
  }

  pub(crate) fn option_compression_level_at(&self, index: usize) -> u32 {
    match self.options[index] {
      containerization_archive::Options::CompressionLevel(level) => level,
      _ => unreachable!("Swift asks for a level only of a compression level"),
    }
  }

  pub(crate) fn option_xattr_format_at(&self, index: usize) -> &str {
    match self.options[index] {
      containerization_archive::Options::Xattrformat(format) => format.raw_value(),
      _ => unreachable!("Swift asks for a format only of an extended attribute format"),
    }
  }

  getters! {
    list locales: str => locales_len, locales_at;
  }
}

#[cfg(test)]
mod tests {
  use crate::bridge::accessors::raw_values;
  use crate::bridge::ffi;
  use crate::containerization_archive;
  use crate::containerization_archive::options;

  /// Checks each enum's raw values, in Rust's order, against Swift's.
  #[test]
  fn copies_swifts_raw_values() {
    let copies = [
      (
        "Format",
        raw_values(
          containerization_archive::Format::ALL,
          containerization_archive::Format::raw_value,
        ),
      ),
      (
        "Filter",
        raw_values(
          containerization_archive::Filter::ALL,
          containerization_archive::Filter::raw_value,
        ),
      ),
      (
        "XattrFormat",
        raw_values(options::XattrFormat::ALL, options::XattrFormat::raw_value),
      ),
      (
        "URLFileResourceType",
        raw_values(
          containerization_archive::URLFileResourceType::ALL,
          containerization_archive::URLFileResourceType::raw_value,
        ),
      ),
    ];

    for (name, copy) in copies {
      assert_eq!(ffi::cz_archive_raw_values(name), copy, "{name}");
    }
  }

  #[test]
  fn copies_swifts_default_locales() {
    assert_eq!(
      ffi::cz_archive_default_locales(),
      containerization_archive::ArchiveWriterConfiguration::DEFAULT_LOCALES
    );
  }

  #[test]
  fn lib_archive_error_display_matches_swift() {
    let configuration = containerization_archive::ArchiveWriterConfiguration::new(
      containerization_archive::Format::Pax,
      containerization_archive::Filter::None,
    );
    let outcome = ffi::cz_archive_writer_with_file(configuration, "/nowhere/archive.tar");
    let message = outcome.error().expect("a thrown error");
    let error = outcome.thrown().swift_error();

    assert!(
      matches!(
        &error,
        crate::error::SwiftError::LibArchive(containerization_archive::LibArchiveError {
          source: containerization_archive::ArchiveError::UnableToOpenArchive(_),
          ..
        })
      ),
      "{error:?}"
    );
    assert_eq!(error.to_string(), message);
  }
}
