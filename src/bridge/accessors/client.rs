//! The errors `containerization_oci::client` throws, as Rust reads them.

use crate::bridge::ffi;
use crate::containerization_oci::client::keychain_helper;
use crate::containerization_oci::client::registry_client;

impl ffi::CzOutcome {
  /// The `KeychainHelper.Error` an outcome holds.
  pub(crate) fn keychain_helper_error(&self) -> keychain_helper::Error {
    match self.keychain_helper_error_case() {
      ffi::KeychainHelperErrorCase::KeyNotFound => keychain_helper::Error::KeyNotFound,
      ffi::KeychainHelperErrorCase::InvalidInput => keychain_helper::Error::InvalidInput,
      ffi::KeychainHelperErrorCase::QueryError => {
        keychain_helper::Error::QueryError(self.keychain_helper_error_message())
      }
    }
  }

  /// The `RegistryClient.Error` an outcome holds.
  pub(crate) fn registry_client_error(&self) -> registry_client::Error {
    let payload = self.registry_client_error_payload();

    match self.registry_client_error_case() {
      ffi::RegistryClientErrorCase::InvalidStatus => registry_client::Error::InvalidStatus {
        url: payload.at(0).text(),
        status: registry_client::HTTPResponseStatus {
          code: payload.at(1).number() as usize,
          reason_phrase: payload.at(2).text(),
        },
        reason: payload.at(3).optional(|reason| reason.text()),
      },
      ffi::RegistryClientErrorCase::InsecureCredentialExchange => registry_client::Error::InsecureCredentialExchange {
        message: payload.at(0).text(),
      },
    }
  }
}
