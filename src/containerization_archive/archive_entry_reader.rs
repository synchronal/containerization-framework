use super::ArchiveReader;
use crate::platform::ffi;
use std::io;
use std::marker::PhantomData;

/// `ArchiveEntryReader`, which reads the data of the archive's current entry.
/// [`io::Read::read`] binds its `read(_:maxLength:)`.
pub struct ArchiveEntryReader<'a> {
  pub(crate) handle: ffi::CzArchiveEntryReader,
  pub(crate) reader: PhantomData<&'a ArchiveReader>,
}

opaque_debug!(ArchiveEntryReader<'_>);

impl io::Read for ArchiveEntryReader<'_> {
  /// `ArchiveEntryReader.read(_:maxLength:)`. Swift's `-1` is returned as an
  /// error.
  fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
    let read = self.handle.read(buf.len());
    if let Some(message) = read.error() {
      return Err(io::Error::other(message));
    }

    let bytes = read.bytes();
    buf[..bytes.len()].copy_from_slice(&bytes);
    Ok(bytes.len())
  }
}
