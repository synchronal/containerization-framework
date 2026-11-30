//! `Authentication`, and the [`Error`] it throws.

use crate::error;
use crate::platform;
use crate::platform::ffi;
use std::fmt;

/// `BasicAuthentication.Error`. Swift's type isn't `CustomStringConvertible`,
/// so its [`fmt::Display`] is the case as Swift prints it.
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

/// An `Authentication`: a `BasicAuthentication`, or what
/// [`super::KeychainHelper::lookup`] returned. Swift's is a protocol, and its
/// conforming types keep their credentials internal, so Rust holds Swift's
/// value and can't read them.
pub struct Authentication {
  pub(crate) handle: ffi::CzAuthentication,
}

opaque_debug!(
  /// Without the credentials, which Rust can't read.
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

  /// An `Authentication?`, as it crosses to Swift.
  pub(crate) fn crossing(auth: Option<&Self>) -> Result<ffi::CzAuthentication, error::Error> {
    match auth {
      Some(auth) => Ok(auth.handle.duplicate()),
      None => {
        platform::get(ffi::cz_no_authentication(), "pass no authentication").map(|result| result.authentication())
      }
    }
  }
}

/// Swift's conforming type, `BasicAuthentication`, is a struct, so a copy
/// holds the same credentials.
impl Clone for Authentication {
  fn clone(&self) -> Self {
    Self {
      handle: self.handle.duplicate(),
    }
  }
}
