use crate::error::Error;
use crate::platform;
use crate::platform::ffi;
use std::time::SystemTime;

/// `FileTimestamps`. [`Default`] uses Swift's `init()`, which sets every date
/// to now.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FileTimestamps {
  pub access: SystemTime,
  pub modification: SystemTime,
  pub creation: SystemTime,
  pub now: SystemTime,
}

impl FileTimestamps {
  /// `FileTimestamps(access:modification:creation:)`. A missing date is now.
  pub fn new(access: Option<SystemTime>, modification: Option<SystemTime>, creation: Option<SystemTime>) -> Self {
    let now = SystemTime::now();

    Self {
      access: access.unwrap_or(now),
      modification: modification.unwrap_or(now),
      creation: creation.unwrap_or(now),
      now,
    }
  }

  /// `FileTimestamps.accessLo`, the low 32 bits of `access`'s seconds since
  /// 1970, as an ext4 inode stores them.
  pub fn access_lo(&self) -> Result<u32, Error> {
    self.field(0)
  }

  /// `FileTimestamps.accessHi`, `access`'s ext4 extra field: two bits
  /// counting how often the seconds wrapped, and 30 bits of nanoseconds.
  pub fn access_hi(&self) -> Result<u32, Error> {
    self.field(1)
  }

  /// `FileTimestamps.modificationLo`, the low 32 bits of `modification`'s
  /// seconds since 1970, as an ext4 inode stores them.
  pub fn modification_lo(&self) -> Result<u32, Error> {
    self.field(2)
  }

  /// `FileTimestamps.modificationHi`, `modification`'s ext4 extra field: two
  /// bits counting how often the seconds wrapped, and 30 bits of
  /// nanoseconds.
  pub fn modification_hi(&self) -> Result<u32, Error> {
    self.field(3)
  }

  /// `FileTimestamps.creationLo`, the low 32 bits of `creation`'s seconds
  /// since 1970, as an ext4 inode stores them.
  pub fn creation_lo(&self) -> Result<u32, Error> {
    self.field(4)
  }

  /// `FileTimestamps.creationHi`, `creation`'s ext4 extra field: two bits
  /// counting how often the seconds wrapped, and 30 bits of nanoseconds.
  pub fn creation_hi(&self) -> Result<u32, Error> {
    self.field(5)
  }

  /// `FileTimestamps.nowLo`, the low 32 bits of `now`'s seconds since 1970,
  /// as an ext4 inode stores them.
  pub fn now_lo(&self) -> Result<u32, Error> {
    self.field(6)
  }

  /// `FileTimestamps.nowHi`, `now`'s ext4 extra field: two bits counting how
  /// often the seconds wrapped, and 30 bits of nanoseconds.
  pub fn now_hi(&self) -> Result<u32, Error> {
    self.field(7)
  }

  /// The field at `index` in the order `cz_file_timestamps_fields` lists them.
  fn field(&self, index: usize) -> Result<u32, Error> {
    platform::get(
      ffi::cz_file_timestamps_fields(
        platform::seconds(self.access),
        platform::seconds(self.modification),
        platform::seconds(self.creation),
        platform::seconds(self.now),
      ),
      "read a file's timestamps",
    )
    .map(|result| result.file_timestamps_fields()[index])
  }
}

impl Default for FileTimestamps {
  fn default() -> Self {
    Self::new(None, None, None)
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::time::Duration;

  #[test]
  fn takes_missing_dates_as_now() {
    let access = SystemTime::UNIX_EPOCH + Duration::from_secs(7);
    let timestamps = FileTimestamps::new(Some(access), None, None);

    assert_eq!(timestamps.access, access);
    assert_eq!(timestamps.modification, timestamps.now);
    assert_eq!(timestamps.creation, timestamps.now);
  }
}
