#![cfg(feature = "integration")]

//! `RegistryClient`, `Authentication` and `KeychainHelper`.
//!
//! The client connects to the registry that the suite's image is pulled from.
//! That registry rejects anonymous writes and doesn't list its catalog, so
//! neither is tested.

mod support;

use cfw::task::BlockOn;
use containerization_framework as cfw;

/// [`support::store::IMAGE`]'s repository and tag.
const NAME: &str = "library/alpine";
const TAG: &str = "3";

#[test]
fn resolve_and_fetch_index() {
  let client = cfw::containerization_oci::client::RegistryClient::new(support::store::IMAGE, Default::default())
    .expect("a client for the suite's registry");
  let directory = tempfile::tempdir().expect("a temporary directory");

  client
    .ping()
    .block_on()
    .expect("the registry should answer");
  let descriptor = client
    .resolve(NAME, TAG)
    .block_on()
    .expect("the tag should resolve");
  let data = client
    .fetch_data(NAME, &descriptor)
    .block_on()
    .expect("the index should fetch");
  let (size, digest) = client
    .fetch_blob(NAME, &descriptor, &directory.path().join("index"), None)
    .block_on()
    .expect("the index should fetch into a file");

  assert_eq!(data.len() as i64, descriptor.size);
  assert_eq!(
    cfw::containerization_oci::content::ContentWriter::new(directory.path())
      .expect("a writer")
      .write(&data)
      .expect("the data should write")
      .1,
    descriptor.digest
  );
  assert_eq!((size, digest), (descriptor.size, descriptor.digest.clone()));
  assert_eq!(
    std::fs::read(directory.path().join("index")).expect("the fetched file"),
    data
  );
  client
    .referrers(NAME, &descriptor.digest, None)
    .block_on()
    .expect("the referrers, or none");
}

#[test]
fn client_with_host() {
  let client = cfw::containerization_oci::client::RegistryClient::with_host(
    "registry-1.docker.io",
    cfw::containerization_oci::client::registry_client::WithHostOptions {
      retry_options: Some(cfw::containerization_oci::client::RetryOptions::new(1, 1_000_000)),
      ..Default::default()
    },
  )
  .expect("a client for the host");

  assert!(client.resolve(NAME, TAG).block_on().is_ok());
}

#[test]
fn list_tags() {
  let client = cfw::containerization_oci::client::RegistryClient::new(support::store::IMAGE, Default::default())
    .expect("a client for the suite's registry");

  let tags = client
    .tags(
      NAME,
      cfw::containerization_oci::client::RegistryClient::DEFAULT_MAX_LIST_ENTRIES,
    )
    .block_on()
    .expect("the tags should list");
  assert!(tags.iter().any(|tag| tag == TAG), "{TAG} should be listed: {tags:?}");

  let error = client
    .tags(NAME, 1)
    .block_on()
    .expect_err("more tags than the limit should fail");
  assert!(error.to_string().contains("exceeded 1 entries"), "{error}");
}

#[test]
fn malformed_reference() {
  let error = cfw::containerization_oci::client::RegistryClient::new("Not A Reference", Default::default())
    .expect_err("a malformed reference");

  assert!(error.to_string().contains("Not A Reference"), "{error}");
}

/// Separate from any domain that a real tool saves credentials under.
const SECURITY_DOMAIN: &str = "dev.reflective.containerization-framework.tests";

#[test]
fn basic_token() {
  let auth = cfw::containerization_oci::client::Authentication::basic("user", "password").expect("an authentication");

  assert_eq!(
    auth.token().block_on().expect("a token"),
    "Basic dXNlcjpwYXNzd29yZA==",
    "base64 of `user:password`"
  );
  assert_eq!(
    auth.clone().token().block_on().expect("a copy's token"),
    auth.token().block_on().expect("a token")
  );
}

/// Writes to the login keychain under a test-only security domain, and deletes
/// the credentials afterward.
#[test]
fn credential_lifecycle() {
  let helper = cfw::containerization_oci::client::KeychainHelper::new(SECURITY_DOMAIN, None);
  let hostname = "registry.example.test";

  helper
    .save(hostname, "user", "password")
    .expect("the credentials should save");
  let looked_up = helper.lookup(hostname);
  let listed = helper.list();
  helper
    .delete(hostname)
    .expect("the credentials should delete");

  assert_eq!(
    looked_up
      .expect("the saved credentials")
      .token()
      .block_on()
      .expect("a token"),
    "Basic dXNlcjpwYXNzd29yZA=="
  );
  let listed = listed.expect("the saved registries");
  let info = listed
    .iter()
    .find(|info| info.hostname == hostname)
    .unwrap_or_else(|| panic!("{hostname} should be listed: {listed:?}"));
  assert_eq!(info.username, "user");
  assert!(info.created_date <= info.modified_date, "{info:?}");
  assert!(helper.lookup(hostname).is_err(), "deleted credentials should be gone");
}
