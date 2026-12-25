//! `Authentication`, and the [`Error`] it throws.

use crate::error;
use crate::platform;
use crate::platform::ffi;
use std::fmt;

/// `BasicAuthentication.Error`. The Swift type isn't
/// `CustomStringConvertible`, so [`fmt::Display`] matches the default string
/// that Swift prints for the case.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Error {
  InvalidCredentials,
}

impl fmt::Display for Error {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::InvalidCredentials => formatter.write_str("invalidCredentials"),
    }
  }
}

impl std::error::Error for Error {}

/// `Authentication`, created by [`Authentication::basic`] or returned by
/// [`super::KeychainHelper::lookup`]. In Swift, it is a protocol whose
/// conforming types keep their credentials internal, so this type is an opaque
/// handle and the credentials aren't readable.
pub struct Authentication {
  pub(crate) handle: ffi::CzAuthentication,
}

opaque_debug!(
  /// Omits the credentials, which aren't readable.
  Authentication
);

// Swift's `Authentication` is `Sendable`.
unsafe impl Send for Authentication {}
unsafe impl Sync for Authentication {}

impl Authentication {
  /// `BasicAuthentication(username:password:)`.
  pub fn basic(username: &str, password: &str) -> Result<Self, error::Error> {
    platform::get(
      ffi::cz_basic_authentication(username, password),
      "make a basic authentication",
    )
    .map(|result| Self {
      handle: result.authentication(),
    })
  }

  /// `Authentication.token()`.
  pub async fn token(&self) -> Result<String, error::Error> {
    platform::awaiting(
      |completion| self.handle.token(completion),
      "make an authentication token",
    )
    .map(|result| result.text())
    .await
  }

  /// Encodes an `Authentication?` as a bridge handle.
  pub(crate) fn crossing(auth: Option<&Self>) -> Result<ffi::CzAuthentication, error::Error> {
    match auth {
      Some(auth) => Ok(auth.handle.duplicate()),
      None => {
        platform::get(ffi::cz_no_authentication(), "pass no authentication").map(|result| result.authentication())
      }
    }
  }
}

/// Copies the Swift value. Its conforming type, `BasicAuthentication`, is a
/// struct, so the clone has the same credentials.
impl Clone for Authentication {
  fn clone(&self) -> Self {
    Self {
      handle: self.handle.duplicate(),
    }
  }
}
