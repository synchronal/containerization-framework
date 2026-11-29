//! `RegistryClient`, the [`Error`] it throws, and the options its inits take:
//! [`RegistryClientReferenceOptions`] for the reference init and
//! [`RegistryClientOptions`] for the host init. [`CatalogOptions`] holds
//! `catalog`'s defaulted arguments.
//!
//! Neither init takes Swift's `tlsConfiguration` or `logger`, which are
//! swift-nio and swift-log types.

use super::Authentication;
use super::RetryOptions;
use crate::containerization_extras;
use crate::containerization_oci::image;
use crate::error;
use crate::platform;
use crate::platform::ffi;
use std::fmt;
use std::path::Path;

/// `RegistryClient.Error`. Its [`fmt::Display`] is Swift's `description`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Error {
  /// The registry answered a request with an unexpected status.
  InvalidStatus {
    url: String,
    status: HTTPResponseStatus,
    reason: Option<String>,
  },
  /// The registry asked for credentials to be exchanged in a way that could
  /// disclose them to a party other than the registry itself.
  InsecureCredentialExchange { message: String },
}

impl fmt::Display for Error {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::InvalidStatus { url, status, reason } => write!(
        formatter,
        "HTTP request to {url} failed with response: {status}. Reason: {}",
        reason.as_deref().unwrap_or("Unknown")
      ),
      Self::InsecureCredentialExchange { message } => {
        write!(formatter, "refusing insecure credential exchange: {message}")
      }
    }
  }
}

impl std::error::Error for Error {}

/// swift-nio's `HTTPResponseStatus`, which [`Error::InvalidStatus`] carries.
/// Its [`fmt::Display`] is Swift's `description`.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct HTTPResponseStatus {
  pub code: usize,
  pub reason_phrase: String,
}

impl fmt::Display for HTTPResponseStatus {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(formatter, "{} {}", self.code, self.reason_phrase)
  }
}

/// The defaulted arguments of `RegistryClient(reference:...)`. [`Default`]
/// uses Swift's defaults: not insecure, and no `auth`.
#[derive(Clone, Debug, Default)]
pub struct RegistryClientReferenceOptions {
  pub insecure: bool,
  pub auth: Option<Authentication>,
}

/// The defaulted arguments of `RegistryClient(host:...)`. [`Default`] uses
/// Swift's defaults: the `https` scheme, a 4 MiB buffer, and every other
/// argument `nil`.
#[derive(Clone, Debug)]
pub struct RegistryClientOptions {
  pub scheme: Option<String>,
  pub port: Option<u16>,
  pub authentication: Option<Authentication>,
  pub client_id: Option<String>,
  pub retry_options: Option<RetryOptions>,
  pub buffer_size: usize,
}

impl Default for RegistryClientOptions {
  fn default() -> Self {
    Self {
      scheme: Some("https".to_string()),
      port: None,
      authentication: None,
      client_id: None,
      retry_options: None,
      buffer_size: 4 * 1024 * 1024,
    }
  }
}

/// `RegistryClient.catalog(prefix:maxEntries:)`'s defaulted arguments.
/// [`Default`] uses Swift's defaults: no prefix, and
/// [`RegistryClient::DEFAULT_MAX_LIST_ENTRIES`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CatalogOptions<'a> {
  /// Only repositories with this prefix are returned. `None` or an empty
  /// prefix returns every repository.
  pub prefix: Option<&'a str>,
  /// The most entries to fetch from the registry, counted before the prefix
  /// filter. The call fails if the registry returns more.
  pub max_entries: isize,
}

impl Default for CatalogOptions<'_> {
  fn default() -> Self {
    Self {
      prefix: None,
      max_entries: RegistryClient::DEFAULT_MAX_LIST_ENTRIES,
    }
  }
}

/// `RegistryClient`. Every method talks to the registry.
pub struct RegistryClient {
  handle: ffi::CzRegistryClient,
}

opaque_debug!(RegistryClient);

// Swift's `RegistryClient` is `Sendable`.
unsafe impl Send for RegistryClient {}
unsafe impl Sync for RegistryClient {}

impl RegistryClient {
  /// `RegistryClient.defaultMaxListEntries`, the default limit on the entries
  /// [`Self::tags`] and [`Self::catalog`] collect.
  pub const DEFAULT_MAX_LIST_ENTRIES: isize = 10_000;

  /// `RegistryClient(reference:insecure:auth:)`, which retries a request that
  /// fails or that a server error answers.
  pub fn new(reference: &str, options: RegistryClientReferenceOptions) -> Result<Self, error::Error> {
    platform::outcome(
      ffi::cz_registry_client_new(
        reference,
        options.insecure,
        Authentication::crossing(options.auth.as_ref())?,
      ),
      format!("make a registry client for {reference}"),
    )
    .map(|outcome| Self {
      handle: outcome.registry_client(),
    })
  }

  /// `RegistryClient(host:scheme:port:authentication:clientID:retryOptions:bufferSize:)`.
  /// Rust has no overloading, and the suffix names the argument label that
  /// tells it apart from [`Self::new`].
  pub fn with_host(host: &str, options: RegistryClientOptions) -> Result<Self, error::Error> {
    platform::outcome(
      ffi::cz_registry_client_with_host(
        host,
        options.scheme,
        options.port,
        Authentication::crossing(options.authentication.as_ref())?,
        options.client_id,
        options.retry_options.is_some(),
        options
          .retry_options
          .map_or(0, |retry_options| retry_options.max_retries),
        options
          .retry_options
          .map_or(0, |retry_options| retry_options.retry_interval),
        options.buffer_size,
      ),
      format!("make a registry client for {host}"),
    )
    .map(|outcome| Self {
      handle: outcome.registry_client(),
    })
  }

  /// `RegistryClient.ping()`.
  pub async fn ping(&self) -> Result<(), error::Error> {
    platform::awaiting(|completion| self.handle.ping(completion), "ping the registry")
      .map(drop)
      .await
  }

  /// `RegistryClient.resolve(name:tag:)`.
  pub async fn resolve(&self, name: &str, tag: &str) -> Result<image::Descriptor, error::Error> {
    platform::awaiting(
      |completion| self.handle.resolve(name, tag, completion),
      format!("resolve {name}:{tag}"),
    )
    .map(|outcome| outcome.descriptor())
    .await
  }

  /// `RegistryClient.fetchData(name:descriptor:)`.
  pub async fn fetch_data(&self, name: &str, descriptor: &image::Descriptor) -> Result<Vec<u8>, error::Error> {
    platform::awaiting(
      |completion| self.handle.fetch_data(name, descriptor.clone(), completion),
      format!("fetch {} from {name}", descriptor.digest),
    )
    .map(|outcome| outcome.bytes())
    .await
  }

  /// `RegistryClient.fetchBlob(name:descriptor:into:progress:)`: the size,
  /// and the digest as its `digestString`.
  pub async fn fetch_blob(
    &self,
    name: &str,
    descriptor: &image::Descriptor,
    into: &Path,
    progress: Option<containerization_extras::ProgressHandler>,
  ) -> Result<(i64, String), error::Error> {
    let path = platform::path(into)?;

    platform::progressing(progress, |progress| {
      platform::awaiting(
        |completion| {
          self
            .handle
            .fetch_blob(name, descriptor.clone(), path, progress, completion)
        },
        format!("fetch {} from {name} into {}", descriptor.digest, into.display()),
      )
    })
    .map(|outcome| (outcome.written_size(), outcome.written_digest()))
    .await
  }

  /// `RegistryClient.catalog(prefix:maxEntries:)`.
  pub async fn catalog(&self, options: CatalogOptions<'_>) -> Result<Vec<String>, error::Error> {
    platform::awaiting(
      |completion| {
        self
          .handle
          .catalog(options.prefix.map(str::to_string), options.max_entries, completion)
      },
      "list the registry's repositories",
    )
    .map(|outcome| outcome.strings())
    .await
  }

  /// `RegistryClient.tags(name:maxEntries:)`. Swift's `maxEntries` defaults
  /// to [`Self::DEFAULT_MAX_LIST_ENTRIES`].
  pub async fn tags(&self, name: &str, max_entries: isize) -> Result<Vec<String>, error::Error> {
    platform::awaiting(
      |completion| self.handle.tags(name, max_entries, completion),
      format!("list the tags of {name}"),
    )
    .map(|outcome| outcome.strings())
    .await
  }

  /// `RegistryClient.referrers(name:digest:artifactType:)`. Swift's
  /// `artifactType` defaults to `nil`.
  pub async fn referrers(
    &self,
    name: &str,
    digest: &str,
    artifact_type: Option<&str>,
  ) -> Result<image::Index, error::Error> {
    platform::awaiting(
      |completion| {
        self
          .handle
          .referrers(name, digest, artifact_type.map(str::to_string), completion)
      },
      format!("list what refers to {digest} in {name}"),
    )
    .map(|outcome| outcome.index())
    .await
  }
}
