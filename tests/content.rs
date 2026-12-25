#![cfg(feature = "integration")]

//! `LocalContentStore`, `Content`, `ContentWriter` and `ParsedDigest`.

mod support;

use cfw::task::BlockOn;
use containerization_framework as cfw;

/// A well-formed digest that matches no blob in the suite's store.
const ABSENT: &str = "0000000000000000000000000000000000000000000000000000000000000000";

#[test]
fn get_image_blobs() {
  let image = support::store::image(&support::store::image_store());
  let store = support::store::content_store();

  let digests = image
    .referenced_digests()
    .block_on()
    .expect("a pulled image's digests");

  assert!(digests.len() > 1, "an image is more than its index: {digests:?}");
  assert_eq!(
    format!("sha256:{}", digests[0]),
    image.digest(),
    "the image's own digest leads"
  );

  for digest in &digests {
    let content = store
      .get(digest)
      .block_on()
      .expect("a lookup")
      .unwrap_or_else(|| panic!("a pulled image's blob {digest} should be in the store"));

    assert!(content.path().is_file(), "{}", content.path().display());
    assert_eq!(content.digest().expect("a digest"), format!("sha256:{digest}"));
    assert_eq!(
      content.size().expect("a size"),
      content.data().expect("the blob's bytes").len() as u64
    );
  }
}

#[test]
fn read_range() {
  let image = support::store::image(&support::store::image_store());
  let content = image
    .get_content(&image.digest())
    .block_on()
    .expect("the image's index");
  let whole = content.data().expect("the index's bytes");

  assert_eq!(
    content.data_offset_length(1, 4).expect("a read"),
    Some(whole[1..5].to_vec())
  );
}

#[test]
fn length_overflow() {
  let image = support::store::image(&support::store::image_store());
  let content = image
    .get_content(&image.digest())
    .block_on()
    .expect("the image's index");

  let error = content
    .data_offset_length(0, usize::MAX)
    .expect_err("a length above Int.max");

  assert!(error.to_string().contains("length"), "{error}");
}

#[test]
fn get_absent_blob() {
  assert!(
    support::store::content_store()
      .get(ABSENT)
      .block_on()
      .expect("a lookup")
      .is_none()
  );
}

#[test]
fn copy_blob() {
  let image = support::store::image(&support::store::image_store());
  let store = support::store::content_store();
  let directory = tempfile::tempdir().expect("a temporary directory");
  let copied = directory.path().join("index");
  let absent = directory.path().join("absent");

  assert!(
    store
      .copy(&image.digest(), &copied)
      .block_on()
      .expect("the index should copy"),
    "the store has the image's index"
  );
  assert_eq!(
    std::fs::read(&copied).expect("the copy should be readable"),
    store
      .get(&image.digest())
      .block_on()
      .expect("a lookup")
      .expect("the image's index")
      .data()
      .expect("the index's bytes")
  );

  assert!(
    !store.copy(ABSENT, &absent).block_on().expect("a lookup"),
    "the store has nothing to copy"
  );
  assert!(!absent.exists(), "nothing is written for a blob the store lacks");
}

/// Creates a temporary directory that contains the file `blob`, outside any
/// ingest directory, and a new content store.
fn blob_and_store(contents: &str) -> (tempfile::TempDir, cfw::containerization_oci::content::LocalContentStore) {
  let directory = tempfile::tempdir().expect("a temporary directory");
  std::fs::write(directory.path().join("blob"), contents).expect("the blob should write");
  let store = cfw::containerization_oci::content::LocalContentStore::new(&directory.path().join("content"))
    .expect("a new content store should open");

  (directory, store)
}

#[test]
fn ingest_blob() {
  let (directory, store) = blob_and_store("ingested");
  let blob = directory.path().join("blob");
  let (written, writer_saw) = std::sync::mpsc::channel();

  let ingested = store
    .ingest(move |ingest_directory| {
      let created = cfw::containerization_oci::content::ContentWriter::new(ingest_directory)?.create(&blob)?;
      written.send(created).expect("the test is listening");
      Ok(())
    })
    .block_on()
    .expect("the ingest should complete");
  let (size, digest) = writer_saw.recv().expect("the body ran");

  assert_eq!(size, "ingested".len() as i64);
  assert!(digest.starts_with("sha256:"), "{digest}");
  assert_eq!(ingested, [digest.trim_start_matches("sha256:")]);

  let content = store
    .get(&digest)
    .block_on()
    .expect("a lookup")
    .expect("the ingested blob should be in the store");
  assert_eq!(content.data().expect("the blob's bytes"), b"ingested");
}

#[test]
fn ingest_error() {
  let (directory, store) = blob_and_store("abandoned");
  let blob = directory.path().join("blob");
  let (written, writer_saw) = std::sync::mpsc::channel();

  let error = store
    .ingest(move |ingest_directory| {
      let (_, digest) = cfw::containerization_oci::content::ContentWriter::new(ingest_directory)?.create(&blob)?;
      written.send(digest).expect("the test is listening");
      Err(cfw::Error::failed("finish the body", "it gave up"))
    })
    .block_on()
    .expect_err("a failed body");
  let digest = writer_saw.recv().expect("the body ran");

  assert_eq!(error.action(), "finish the body");
  assert!(store.get(&digest).block_on().expect("a lookup").is_none());
}

#[test]
fn reentrant_ingest() {
  let (_directory, store) = blob_and_store("unused");
  let (found, body_saw) = std::sync::mpsc::channel();

  store
    .ingest(move |_| {
      let store = support::store::image_store();
      found
        .send(support::store::image(&store).reference())
        .expect("the test is listening");
      Ok(())
    })
    .block_on()
    .expect("the ingest should complete");

  assert_eq!(body_saw.recv().expect("the body ran"), support::store::IMAGE);
}

#[test]
fn ingest_panic() {
  let (_directory, store) = blob_and_store("unused");

  let panicked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
    store.ingest(|_| panic!("the body gave up")).block_on()
  }))
  .expect_err("the body's panic should reach the caller");

  assert_eq!(panicked.downcast_ref::<&str>(), Some(&"the body gave up"));
}

#[test]
fn complete_session() {
  let (_directory, store) = blob_and_store("unused");

  let (id, ingest_directory) = store
    .new_ingest_session()
    .block_on()
    .expect("a new session");
  assert!(ingest_directory.is_dir(), "{}", ingest_directory.display());
  let (size, digest) = cfw::containerization_oci::content::ContentWriter::new(&ingest_directory)
    .expect("a writer into the session")
    .write(b"written")
    .expect("the data should write");
  let ingested = store
    .complete_ingest_session(&id)
    .block_on()
    .expect("the session should complete");

  assert_eq!(size, "written".len() as i64);
  assert_eq!(ingested, [digest.trim_start_matches("sha256:")]);
  assert_eq!(
    store
      .get(&digest)
      .block_on()
      .expect("a lookup")
      .expect("the ingested blob should be in the store")
      .data()
      .expect("the blob's bytes"),
    b"written"
  );
  assert!(
    store.complete_ingest_session(&id).block_on().is_err(),
    "a completed session is over"
  );
}

#[test]
fn cancel_session() {
  let (_directory, store) = blob_and_store("unused");

  let (id, ingest_directory) = store
    .new_ingest_session()
    .block_on()
    .expect("a new session");
  let (_, digest) = cfw::containerization_oci::content::ContentWriter::new(&ingest_directory)
    .expect("a writer into the session")
    .write(b"cancelled")
    .expect("the data should write");
  store
    .cancel_ingest_session(&id)
    .block_on()
    .expect("the session should cancel");

  assert!(!ingest_directory.exists(), "{}", ingest_directory.display());
  assert!(store.get(&digest).block_on().expect("a lookup").is_none());
}

#[test]
fn copy_and_open_file() {
  let (directory, _store) = blob_and_store("copied");
  let destination = directory.path().join("copy");

  let (size, digest) =
    cfw::containerization_oci::content::ContentWriter::copy(&directory.path().join("blob"), &destination)
      .expect("the blob should copy");
  let content = cfw::containerization_oci::content::Content::open(&destination).expect("the copy as content");

  assert_eq!(size, "copied".len() as i64);
  assert_eq!(content.path(), destination);
  assert_eq!(content.digest().expect("a digest"), digest);
  assert_eq!(content.data().expect("the copy's bytes"), b"copied");
  assert!(
    cfw::containerization_oci::content::ContentWriter::copy(&directory.path().join("blob"), &destination).is_err(),
    "a copy refuses to overwrite"
  );
}

#[test]
fn open_missing_file() {
  let error = cfw::containerization_oci::content::Content::open("/nowhere/at/all".as_ref())
    .expect_err("a file that doesn't exist");

  assert!(error.to_string().contains("/nowhere/at/all"), "{error}");
  assert!(error.is_code(cfw::containerization_error::Code::NotFound), "{error}");
}

#[test]
fn writer_missing_directory() {
  let error = cfw::containerization_oci::content::ContentWriter::new("/nowhere/at/all".as_ref())
    .expect_err("a directory that doesn't exist");

  assert!(error.to_string().contains("/nowhere/at/all"), "{error}");
}

#[test]
fn get_malformed_digest() {
  let error = support::store::content_store()
    .get("not-a-digest")
    .block_on()
    .expect_err("a malformed digest");

  assert!(error.to_string().contains("not-a-digest"), "{error}");
}

#[test]
fn parse_digest() {
  let encoded = "0123456789abcdef".repeat(4);
  let digest =
    cfw::containerization_oci::content::ParsedDigest::parse(&format!("sha256:{encoded}")).expect("a valid digest");

  assert_eq!(digest.encoded(), encoded);
  assert_eq!(
    digest.description().expect("a description"),
    format!("sha256:{encoded}")
  );
  assert_eq!(
    cfw::containerization_oci::content::ParsedDigest::parse_path_component(&encoded).expect("the hex digits alone"),
    digest
  );
  assert!(
    cfw::containerization_oci::content::ParsedDigest::parse(&encoded).is_err(),
    "parse needs the prefix"
  );
  assert!(cfw::containerization_oci::content::ParsedDigest::is_valid(&encoded).expect("an answer"));
  assert!(
    !cfw::containerization_oci::content::ParsedDigest::is_valid(&encoded.to_uppercase()).expect("an answer"),
    "uppercase hex is rejected"
  );
}

#[test]
fn digest_path() {
  let directory = tempfile::tempdir().expect("a temporary directory");
  // The path is not canonicalized, because Swift's `resolvingSymlinksInPath`
  // drops macOS's `/private` prefix, which `canonicalize` adds.
  let root = directory.path();
  let encoded = "f".repeat(64);
  let digest =
    cfw::containerization_oci::content::ParsedDigest::parse_path_component(&encoded).expect("a valid digest");

  assert_eq!(digest.path(root).expect("a path"), root.join(&encoded));
}
