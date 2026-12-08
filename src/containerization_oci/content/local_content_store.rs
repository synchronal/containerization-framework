use super::Content;
use crate::error::Error;
use crate::platform;
use crate::platform::ffi;
use std::path::Path;
use std::path::PathBuf;

/// `LocalContentStore`.
pub struct LocalContentStore {
  pub(crate) handle: ffi::CzLocalContentStore,
}

opaque_debug!(LocalContentStore);

// Swift's `LocalContentStore` is an actor.
unsafe impl Send for LocalContentStore {}
unsafe impl Sync for LocalContentStore {}

impl LocalContentStore {
  /// `LocalContentStore(path:)`.
  pub fn new(path: &Path) -> Result<Self, Error> {
    let result = platform::get(
      ffi::cz_local_content_store_new(platform::path(path)?),
      format!("open the content store at {}", path.display()),
    )?;

    Ok(Self {
      handle: result.local_content_store(),
    })
  }

  /// `LocalContentStore.get(digest:)`.
  pub async fn get(&self, digest: &str) -> Result<Option<Content>, Error> {
    platform::awaiting(
      |completion| self.handle.get(digest, completion),
      format!("get {digest}"),
    )
    .map(|result| {
      let handle = result.content();

      handle.is_some().then_some(Content { handle })
    })
    .await
  }

  /// `LocalContentStore.copy(digest:to:)`: copies the content to `to`, and
  /// returns `false` if the store doesn't have it. The copy holds the lock
  /// that deletions take, so a deletion can't remove the content while it is
  /// copied.
  pub async fn copy(&self, digest: &str, to: &Path) -> Result<bool, Error> {
    let destination = platform::path(to)?;

    platform::awaiting(
      |completion| self.handle.copy(digest, destination, completion),
      format!("copy {digest} to {}", to.display()),
    )
    .map(|result| result.boolean())
    .await
  }

  /// `LocalContentStore.delete(digests:)`: the digests deleted, and the bytes
  /// freed.
  pub async fn delete(&self, digests: &[&str]) -> Result<(Vec<String>, u64), Error> {
    let digests = digests.iter().map(|digest| digest.to_string()).collect();

    platform::awaiting(
      |completion| self.handle.delete_digests(digests, completion),
      "delete content",
    )
    .map(|result| (result.strings(), result.uint64()))
    .await
  }

  /// `LocalContentStore.delete(keeping:)`: the digests deleted, and the bytes
  /// freed.
  pub async fn delete_keeping(&self, keeping: &[&str]) -> Result<(Vec<String>, u64), Error> {
    let keeping = keeping.iter().map(|digest| digest.to_string()).collect();

    platform::awaiting(
      |completion| self.handle.delete_keeping(keeping, completion),
      "delete content",
    )
    .map(|result| (result.strings(), result.uint64()))
    .await
  }

  /// `LocalContentStore.ingest(_:)`: the digests ingested.
  ///
  /// `body` runs on another thread, as Swift's closure does, with the ingest
  /// directory. If it returns an error, nothing it wrote reaches the store, and
  /// the method fails with that error. It may block on a future, as Swift's
  /// `async` closure may await.
  pub async fn ingest(
    &self,
    body: impl FnOnce(&Path) -> Result<(), Error> + Send + 'static,
  ) -> Result<Vec<String>, Error> {
    platform::ingesting(
      body,
      |body, completion| self.handle.ingest(body, completion),
      "ingest content",
    )
    .map(|result| result.strings())
    .await
  }

  /// `LocalContentStore.newIngestSession()`: the session's id, and the
  /// directory to write its content into.
  pub async fn new_ingest_session(&self) -> Result<(String, PathBuf), Error> {
    platform::awaiting(
      |completion| self.handle.new_ingest_session(completion),
      "start an ingest session",
    )
    .map(|result| {
      (
        result.ingest_session_id(),
        PathBuf::from(result.ingest_session_directory()),
      )
    })
    .await
  }

  /// `LocalContentStore.completeIngestSession(_:)`: the digests ingested.
  pub async fn complete_ingest_session(&self, id: &str) -> Result<Vec<String>, Error> {
    platform::awaiting(
      |completion| self.handle.complete_ingest_session(id, completion),
      format!("complete ingest session {id}"),
    )
    .map(|result| result.strings())
    .await
  }

  /// `LocalContentStore.cancelIngestSession(_:)`.
  pub async fn cancel_ingest_session(&self, id: &str) -> Result<(), Error> {
    platform::awaiting(
      |completion| self.handle.cancel_ingest_session(id, completion),
      format!("cancel ingest session {id}"),
    )
    .map(drop)
    .await
  }

  /// `LocalContentStore.totalAllocatedSize()`.
  pub async fn total_allocated_size(&self) -> Result<u64, Error> {
    platform::awaiting(
      |completion| self.handle.total_allocated_size(completion),
      "size the content store",
    )
    .map(|result| result.uint64())
    .await
  }
}
