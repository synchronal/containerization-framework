//! `Sysctl`.

use crate::error::Error;
use crate::platform;
use crate::platform::ffi;

/// `Sysctl.byName(_:)`, which reads the integer sysctl `name`, such as
/// `hw.memsize`.
pub fn by_name(name: &str) -> Result<i64, Error> {
  platform::get(ffi::cz_sysctl_by_name(name), format!("read the sysctl {name}")).map(|result| result.integer())
}
