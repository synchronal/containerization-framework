use std::time::SystemTime;

/// `RegistryInfo`, returned by
/// [`crate::containerization_oci::client::KeychainHelper::list`].
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct RegistryInfo {
  pub hostname: String,
  pub username: String,
  pub modified_date: SystemTime,
  pub created_date: SystemTime,
}
