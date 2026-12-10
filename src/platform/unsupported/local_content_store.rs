//! Stand-ins for `LocalContentStore.swift`: `LocalContentStore` and
//! `Content`.

use super::CzResult;
use super::CzTask;
use crate::platform;
use crate::task::Completion;
use std::convert::Infallible;

taken!(
  local_content_store -> CzLocalContentStore,
  content -> CzContent,
  ingest_session_id -> String,
  ingest_session_directory -> String,
);

handles!(CzLocalContentStore, CzContent);

failing!(cz_local_content_store_new(&str), cz_local_content_open(&str));

uninhabited!(CzLocalContentStore {
  fn get(&str, Completion) -> CzTask;
  fn copy(&str, &str, Completion) -> CzTask;
  fn duplicate() -> CzLocalContentStore;
  fn new_ingest_session(Completion) -> CzTask;
  fn complete_ingest_session(&str, Completion) -> CzTask;
  fn cancel_ingest_session(&str, Completion) -> CzTask;
  fn delete_digests(Vec<String>, Completion) -> CzTask;
  fn delete_keeping(Vec<String>, Completion) -> CzTask;
  fn total_allocated_size(Completion) -> CzTask;
  fn ingest(platform::Ingest, Completion) -> CzTask;
});

uninhabited!(CzContent {
  fn is_some() -> bool;
  fn path() -> String;
  fn digest() -> CzResult;
  fn size() -> CzResult;
  fn data() -> CzResult;
  fn data_offset_length(u64, usize) -> CzResult;
});
