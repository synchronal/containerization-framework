//! Stand-ins for `Extras.swift`: `ProgressEvent` and `ProxyUtils`.

use super::CzResult;
use super::ProgressEventKind;

failing!(
  cz_progress_event_event(ProgressEventKind, i64),
  cz_proxy_from_environment(Option<String>, &str, bool, Vec<String>, Vec<String>),
);
