//! `ProxyUtils`.

use crate::error::Error;
use crate::platform;
use crate::platform::ffi;
use std::collections::BTreeMap;

/// `ProxyUtils.proxyFromEnvironment(scheme:host:env:)`. Returns the URL of the
/// proxy for `host`, or `None` for a direct connection. If `env` is `None`,
/// Swift reads the process environment, which is its default.
pub fn proxy_from_environment(
  scheme: Option<&str>,
  host: &str,
  env: Option<&BTreeMap<String, String>>,
) -> Result<Option<String>, Error> {
  let (keys, values) = env
    .into_iter()
    .flatten()
    .map(|(key, value)| (key.clone(), value.clone()))
    .unzip();

  platform::get(
    ffi::cz_proxy_from_environment(scheme.map(str::to_string), host, env.is_some(), keys, values),
    format!("find the proxy for {host}"),
  )
  .map(|result| result.is_some().then(|| result.text()))
}
