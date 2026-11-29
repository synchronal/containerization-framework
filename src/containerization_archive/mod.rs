//! Containerization's `ContainerizationArchive` module: archives read and
//! written through libarchive.
//!
//! Each type wraps the Swift type of the same name, and its methods are the
//! Swift methods written in snake case. `Options`' nested types are in
//! [`options`], and `ArchiveReader`'s iterators are in [`archive_reader`].

mod archive_entry_reader;
mod archive_error;
pub mod archive_reader;
pub mod archive_writer;
mod archive_writer_configuration;
mod archive_writer_transaction;
mod filter;
mod format;
mod lib_archive_error;
pub mod options;
mod write_entry;

pub use self::archive_entry_reader::ArchiveEntryReader;
pub use self::archive_error::ArchiveError;
pub use self::archive_reader::ArchiveReader;
pub use self::archive_writer::ArchiveWriter;
pub use self::archive_writer_configuration::ArchiveWriterConfiguration;
pub use self::archive_writer_transaction::ArchiveWriterTransaction;
pub use self::filter::Filter;
pub use self::format::Format;
pub use self::lib_archive_error::LibArchiveError;
pub use self::options::Options;
pub use self::write_entry::URLFileResourceType;
pub use self::write_entry::WriteEntry;
