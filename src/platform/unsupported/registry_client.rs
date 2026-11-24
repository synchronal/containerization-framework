//! Stand-ins for `RegistryClient.swift`.

use super::CzAuthentication;
use super::CzOutcome;
use super::CzTask;
use crate::containerization_oci;
use crate::platform;
use crate::task::Completion;
use std::convert::Infallible;

taken!(registry_client -> CzRegistryClient);

handles!(CzRegistryClient);

failing!(
  cz_registry_client_new(&str, bool, CzAuthentication),
  cz_registry_client_with_host(
    &str,
    Option<String>,
    Option<u16>,
    CzAuthentication,
    Option<String>,
    bool,
    isize,
    u64,
    usize,
  ),
);

uninhabited!(CzRegistryClient {
  fn ping(Completion) -> CzTask;
  fn resolve(&str, &str, Completion) -> CzTask;
  fn fetch_data(&str, containerization_oci::image::Descriptor, Completion) -> CzTask;
  fn fetch_blob(&str, containerization_oci::image::Descriptor, &str, platform::Progress, Completion) -> CzTask;
  fn catalog(Option<String>, isize, Completion) -> CzTask;
  fn tags(&str, isize, Completion) -> CzTask;
  fn referrers(&str, &str, Option<String>, Completion) -> CzTask;
});
