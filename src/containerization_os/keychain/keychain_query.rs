//! `KeychainQuery`, its result, and the [`Error`] it throws.

use super::RegistryInfo;
use crate::error;
use crate::error::SwiftQuoted;
use crate::platform;
use crate::platform::ffi;
use std::fmt;
use std::time::SystemTime;

/// `KeychainQuery.Error`. Swift's type isn't `CustomStringConvertible`, so
/// its [`fmt::Display`] is the case as Swift prints it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Error {
  /// The Security framework's `OSStatus`.
  UnhandledError {
    status: i32,
  },
  UnexpectedDataFetched,
  KeyNotPresent {
    key: String,
  },
  InvalidPasswordConversion,
}

impl fmt::Display for Error {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::UnhandledError { status } => write!(formatter, "unhandledError(status: {status})"),
      Self::UnexpectedDataFetched => formatter.write_str("unexpectedDataFetched"),
      Self::KeyNotPresent { key } => write!(formatter, "keyNotPresent(key: {})", SwiftQuoted(key)),
      Self::InvalidPasswordConversion => formatter.write_str("invalidPasswordConversion"),
    }
  }
}

impl std::error::Error for Error {}

/// `KeychainQueryResult`.
#[derive(Clone, Eq, Hash, PartialEq)]
pub struct KeychainQueryResult {
  pub username: String,
  pub password: String,
  pub modified_date: SystemTime,
  pub created_date: SystemTime,
}

/// Leaves out the password.
impl fmt::Debug for KeychainQueryResult {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("KeychainQueryResult")
      .field("username", &self.username)
      .field("modified_date", &self.modified_date)
      .field("created_date", &self.created_date)
      .finish_non_exhaustive()
  }
}

/// `KeychainQuery`, which reads and writes internet passwords in the macOS
/// keychain.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct KeychainQuery;

impl KeychainQuery {
  /// `KeychainQuery()`.
  pub fn new() -> Self {
    Self
  }

  /// `KeychainQuery.save(securityDomain:accessGroup:hostname:username:password:)`,
  /// which replaces any entry for `hostname`. Swift's `accessGroup` defaults
  /// to `nil`.
  pub fn save(
    &self,
    security_domain: &str,
    access_group: Option<&str>,
    hostname: &str,
    username: &str,
    password: &str,
  ) -> Result<(), error::Error> {
    platform::outcome(
      ffi::cz_keychain_query_save(
        security_domain,
        access_group.map(str::to_string),
        hostname,
        username,
        password,
      ),
      format!("save {hostname} to the keychain"),
    )
    .map(drop)
  }

  /// `KeychainQuery.delete(securityDomain:accessGroup:hostname:)`, which
  /// succeeds when there is no entry. Swift's `accessGroup` defaults to
  /// `nil`.
  pub fn delete(&self, security_domain: &str, access_group: Option<&str>, hostname: &str) -> Result<(), error::Error> {
    platform::outcome(
      ffi::cz_keychain_query_delete(security_domain, access_group.map(str::to_string), hostname),
      format!("delete {hostname} from the keychain"),
    )
    .map(drop)
  }

  /// `KeychainQuery.get(securityDomain:accessGroup:hostname:)`, which is
  /// `None` when there is no entry. Swift's `accessGroup` defaults to `nil`.
  pub fn get(
    &self,
    security_domain: &str,
    access_group: Option<&str>,
    hostname: &str,
  ) -> Result<Option<KeychainQueryResult>, error::Error> {
    platform::outcome(
      ffi::cz_keychain_query_get(security_domain, access_group.map(str::to_string), hostname),
      format!("read {hostname} from the keychain"),
    )
    .and_then(|outcome| {
      outcome
        .is_some()
        .then(|| outcome.keychain_query_result())
        .transpose()
    })
  }

  /// `KeychainQuery.list(securityDomain:accessGroup:)`, the entries for
  /// `security_domain`. Swift's `accessGroup` defaults to `nil`.
  pub fn list(&self, security_domain: &str, access_group: Option<&str>) -> Result<Vec<RegistryInfo>, error::Error> {
    platform::outcome(
      ffi::cz_keychain_query_list(security_domain, access_group.map(str::to_string)),
      format!("list the keychain's entries for {security_domain}"),
    )
    .and_then(|outcome| outcome.registry_infos())
  }

  /// `KeychainQuery.exists(securityDomain:accessGroup:hostname:)`. Swift's
  /// `accessGroup` defaults to `nil`.
  pub fn exists(
    &self,
    security_domain: &str,
    access_group: Option<&str>,
    hostname: &str,
  ) -> Result<bool, error::Error> {
    platform::outcome(
      ffi::cz_keychain_query_exists(security_domain, access_group.map(str::to_string), hostname),
      format!("look for {hostname} in the keychain"),
    )
    .map(|outcome| outcome.boolean())
  }
}
