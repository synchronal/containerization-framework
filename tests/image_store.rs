#![cfg(feature = "integration")]

//! `ImageStore` and `Image`, over the suite's store.

mod support;

use cfw::task::BlockOn;
use containerization_framework as cfw;
use std::path::Path;

#[test]
fn gets_lists_tags_and_deletes_images() {
  let store = support::store::image_store();
  let image = support::store::image(&store);
  let tag = "containerization-framework/test-tag:image-store";

  assert_eq!(image.reference(), support::store::IMAGE);
  assert!(
    store
      .list()
      .block_on()
      .expect("the store's images")
      .iter()
      .any(|listed| listed.reference() == support::store::IMAGE)
  );

  let tagged = store
    .tag(support::store::IMAGE, tag)
    .block_on()
    .expect("a new tag");
  assert_eq!(tagged.digest(), image.digest(), "a tag names the same image");
  assert_eq!(
    store
      .get(tag, false)
      .block_on()
      .expect("the tag")
      .reference(),
    tag
  );

  store
    .delete(tag, false)
    .block_on()
    .expect("the tag should delete");
  assert!(
    store.get(tag, false).block_on().is_err(),
    "a deleted tag should be gone"
  );
  assert!(
    store.get(support::store::IMAGE, false).block_on().is_ok(),
    "and the image it named should not"
  );
}

#[test]
fn shares_a_content_store() {
  let directory = tempfile::tempdir().expect("a temporary directory");
  let content_store = support::store::content_store();
  let store =
    cfw::containerization::image::ImageStore::with_content_store(&directory.path().join("images"), &content_store)
      .expect("an image store sharing the suite's content store");

  assert_eq!(store.path(), directory.path().join("images"));
  assert!(
    store.get(support::store::IMAGE, false).block_on().is_err(),
    "a new image store has no references"
  );

  let image = store
    .pull(support::store::IMAGE, Default::default())
    .block_on()
    .expect("the image should pull");
  for digest in image
    .referenced_digests()
    .block_on()
    .expect("the image's digests")
  {
    assert!(
      content_store
        .get(&digest)
        .block_on()
        .expect("a lookup")
        .is_some(),
      "{digest} should be in the shared content store"
    );
  }
}

/// The blobs are already in the shared content store, so only the index is
/// fetched from the registry.
#[test]
fn pulls_one_platform_and_reports_its_progress() {
  let directory = tempfile::tempdir().expect("a temporary directory");
  let content_store = support::store::content_store();
  let store =
    cfw::containerization::image::ImageStore::with_content_store(&directory.path().join("images"), &content_store)
      .expect("an image store sharing the suite's content store");
  let platform = cfw::containerization_oci::image::Platform::current().expect("the current platform");
  let (events, handler) = support::recorded();

  let image = store
    .pull(
      support::store::IMAGE,
      cfw::containerization::image::image_store::PullOptions {
        platform: Some(platform.clone()),
        progress: Some(handler),
        ..Default::default()
      },
    )
    .block_on()
    .expect("the image should pull");

  let events = events.lock().expect("the recording");
  let (items, total) = support::item_totals(&events);
  assert!(total > 0, "{events:?}");
  assert_eq!(items, total, "every blob counted should be fetched: {events:?}");
  assert!(
    image.manifest(&platform).block_on().is_ok(),
    "the platform asked for should be pulled"
  );
}

#[test]
fn saves_an_image_that_another_store_loads() {
  let store = support::store::image_store();
  let image = support::store::image(&store);
  let platform = cfw::containerization_oci::image::Platform::current().expect("the current platform");
  let layout = tempfile::tempdir().expect("a temporary directory");
  let directory = tempfile::tempdir().expect("a temporary directory");

  store
    .save(&[support::store::IMAGE], layout.path(), Some(&platform))
    .block_on()
    .expect("the image should save");
  let loaded = cfw::containerization::image::ImageStore::new(directory.path())
    .expect("a new image store should open")
    .load(layout.path(), None)
    .block_on()
    .expect("the layout should load");

  assert_eq!(loaded.len(), 1);
  assert_eq!(loaded[0].reference(), support::store::IMAGE);
  assert_eq!(
    loaded[0]
      .manifest(&platform)
      .block_on()
      .expect("the loaded image's manifest")
      .layers,
    image
      .manifest(&platform)
      .block_on()
      .expect("the saved image's manifest")
      .layers,
  );
}

/// Swift looks the image up before it reaches the registry, so nothing is
/// sent.
#[test]
fn says_which_image_it_could_not_push() {
  let reference = "example.test/containerization-framework/never-pulled:latest";
  let error = support::store::image_store()
    .push(
      reference,
      cfw::containerization::image::image_store::PushOptions {
        auth: Some(
          cfw::containerization_oci::client::Authentication::basic("user", "password").expect("an authentication"),
        ),
        ..Default::default()
      },
    )
    .block_on()
    .expect_err("an image the store doesn't hold");

  assert!(error.to_string().contains(reference), "{error}");
  assert!(error.is_code(cfw::containerization_error::Code::NotFound), "{error}");
}

#[test]
fn pushes_to_one_registry_at_a_time() {
  let error = support::store::image_store()
    .push_references(
      &["a.example.test/image:latest", "b.example.test/image:latest"],
      Default::default(),
    )
    .block_on()
    .expect_err("references to two registries");

  assert!(
    error.is_code(cfw::containerization_error::Code::InvalidArgument),
    "{error}"
  );
}

/// Opening it makes its directory, if it isn't there yet.
#[test]
fn opens_the_default_store() {
  let store = cfw::containerization::image::ImageStore::default_store().expect("the default store");

  assert!(
    store
      .path()
      .ends_with("Application Support/com.apple.containerization"),
    "{}",
    store.path().display()
  );
}

const INDEX: &str = "application/vnd.oci.image.index.v1+json";
const MANIFEST: &str = "application/vnd.oci.image.manifest.v1+json";
const CONFIG: &str = "application/vnd.oci.image.config.v1+json";
const LAYER: &str = "application/vnd.oci.image.layer.v1.tar";

/// Writes a one-layer linux/arm64 image's blobs into `directory` with a
/// `ContentWriter`, returning its index's descriptor. Nothing unpacks the
/// layer, so it needn't be a tar.
fn write_image(directory: &Path) -> Result<cfw::containerization_oci::image::Descriptor, cfw::Error> {
  write_sparse_image(directory, &["arm64"], &[])
}

/// The same, with a one-layer linux manifest for each architecture in
/// `present`. The index also lists a linux manifest for each architecture in
/// `absent`, whose blob isn't written.
fn write_sparse_image(
  directory: &Path,
  present: &[&str],
  absent: &[&str],
) -> Result<cfw::containerization_oci::image::Descriptor, cfw::Error> {
  let writer = cfw::containerization_oci::content::ContentWriter::new(directory)?;
  let scratch = tempfile::tempdir().expect("a temporary directory");
  let blob = |name: &str, contents: &str| {
    let path = scratch.path().join(name);
    std::fs::write(&path, contents).expect("the blob should write");
    writer.create(&path)
  };
  let mut manifests = Vec::new();

  for architecture in present {
    let (config_size, config) = blob(
      "config",
      &format!(r#"{{"architecture":"{architecture}","os":"linux","rootfs":{{"type":"layers","diff_ids":[]}}}}"#),
    )?;
    let (layer_size, layer) = blob("layer", &format!("a layer for {architecture}"))?;
    let (manifest_size, manifest) = blob(
      "manifest",
      &format!(
        r#"{{"schemaVersion":2,"mediaType":"{MANIFEST}","config":{{"mediaType":"{CONFIG}","digest":"{config}","size":{config_size}}},"layers":[{{"mediaType":"{LAYER}","digest":"{layer}","size":{layer_size}}}]}}"#
      ),
    )?;
    manifests.push(format!(
      r#"{{"mediaType":"{MANIFEST}","digest":"{manifest}","size":{manifest_size},"platform":{{"architecture":"{architecture}","os":"linux"}}}}"#
    ));
  }
  for (number, architecture) in absent.iter().enumerate() {
    manifests.push(format!(
      r#"{{"mediaType":"{MANIFEST}","digest":"sha256:{:064x}","size":1,"platform":{{"architecture":"{architecture}","os":"linux"}}}}"#,
      number + 1
    ));
  }
  let (index_size, index) = blob(
    "index",
    &format!(
      r#"{{"schemaVersion":2,"mediaType":"{INDEX}","manifests":[{}]}}"#,
      manifests.join(",")
    ),
  )?;

  Ok(cfw::containerization_oci::image::Descriptor::new(
    INDEX, index, index_size,
  ))
}

#[test]
fn creates_an_image_from_ingested_blobs() {
  let directory = tempfile::tempdir().expect("a temporary directory");
  let (store, content_store) = new_stores(directory.path());
  let (written, writer_saw) = std::sync::mpsc::channel();
  let reference = "containerization-framework/test-created:latest";

  content_store
    .ingest(move |ingest_directory| {
      written
        .send(write_image(ingest_directory)?)
        .expect("the test is listening");
      Ok(())
    })
    .block_on()
    .expect("the image's blobs should ingest");
  let index = writer_saw.recv().expect("the body ran");

  let created = store
    .create(&cfw::containerization::image::Description::new(
      reference,
      index.clone(),
    ))
    .block_on()
    .expect("the image should be created");

  assert_eq!(created.reference(), reference);
  assert_eq!(created.digest(), index.digest);
  assert_eq!(
    store
      .get(reference, false)
      .block_on()
      .expect("the new tag")
      .digest(),
    index.digest
  );
}

/// Writes an OCI layout holding `index` once under each of `references`. Its
/// blobs must already be in the layout's `blobs/sha256`.
fn write_layout(layout: &Path, index: &cfw::containerization_oci::image::Descriptor, references: &[&str]) {
  let manifests: Vec<String> = references
    .iter()
    .map(|reference| {
      format!(
        r#"{{"mediaType":"{INDEX}","digest":"{}","size":{},"annotations":{{"io.containerd.image.name":"{reference}"}}}}"#,
        index.digest, index.size
      )
    })
    .collect();

  std::fs::write(layout.join("oci-layout"), r#"{"imageLayoutVersion":"1.0.0"}"#).expect("oci-layout");
  std::fs::write(
    layout.join("index.json"),
    format!(r#"{{"schemaVersion":2,"manifests":[{}]}}"#, manifests.join(",")),
  )
  .expect("index.json");
}

#[test]
fn loads_an_oci_layout_and_reports_its_progress() {
  let layout = tempfile::tempdir().expect("a temporary directory");
  let blobs = layout.path().join("blobs").join("sha256");
  let reference = "containerization-framework/test-loaded:latest";
  std::fs::create_dir_all(&blobs).expect("the layout's blob directory");

  let index = write_image(&blobs).expect("the image's blobs should write");
  write_layout(layout.path(), &index, &[reference]);

  let directory = tempfile::tempdir().expect("a temporary directory");
  let store = cfw::containerization::image::ImageStore::new(directory.path()).expect("a new image store should open");
  let (events, handler) = support::recorded();

  let loaded = store
    .load(layout.path(), Some(handler))
    .block_on()
    .expect("the layout should load");

  assert_eq!(loaded.len(), 1);
  assert_eq!(loaded[0].reference(), reference);
  assert_eq!(loaded[0].digest(), index.digest);
  assert!(
    events
      .lock()
      .expect("the recording")
      .contains(&cfw::containerization_extras::ProgressEvent::AddTotalItems(1)),
    "the index is counted before it's fetched"
  );
}

#[test]
fn loads_the_platforms_a_layout_holds_when_its_index_lists_more() {
  let layout = tempfile::tempdir().expect("a temporary directory");
  let blobs = layout.path().join("blobs").join("sha256");
  let reference = "containerization-framework/test-sparse:latest";
  std::fs::create_dir_all(&blobs).expect("the layout's blob directory");

  let index = write_sparse_image(&blobs, &["arm64"], &["amd64"]).expect("the image's blobs should write");
  write_layout(layout.path(), &index, &[reference]);

  let directory = tempfile::tempdir().expect("a temporary directory");
  let loaded = cfw::containerization::image::ImageStore::new(directory.path())
    .expect("a new image store should open")
    .load(layout.path(), None)
    .block_on()
    .expect("a layout missing one platform's manifest should load");

  assert_eq!(loaded.len(), 1);
  assert_eq!(
    loaded[0]
      .index()
      .block_on()
      .expect("the loaded image's index")
      .manifests
      .len(),
    2,
    "the index should be kept as it was"
  );
  let arm64 = support::platform("linux/arm64");
  assert!(
    loaded[0].manifest(&arm64).block_on().is_ok(),
    "the platform that was present should be usable"
  );
}

/// The references of the images `store` holds.
fn references(store: &cfw::containerization::image::ImageStore) -> Vec<String> {
  store
    .list()
    .block_on()
    .expect("the store's images")
    .iter()
    .map(|image| image.reference())
    .collect()
}

#[test]
fn loads_one_platform_of_a_layout_under_the_reference_it_is_given() {
  let layout = tempfile::tempdir().expect("a temporary directory");
  let blobs = layout.path().join("blobs").join("sha256");
  let reference = "containerization-framework/test-load-as:latest";
  std::fs::create_dir_all(&blobs).expect("the layout's blob directory");

  let index = write_sparse_image(&blobs, &["arm64", "amd64"], &[]).expect("the image's blobs should write");
  write_layout(
    layout.path(),
    &index,
    &["containerization-framework/test-layout-name:latest"],
  );

  let directory = tempfile::tempdir().expect("a temporary directory");
  let store = cfw::containerization::image::ImageStore::new(directory.path()).expect("a new image store should open");
  let arm64 = support::platform("linux/arm64");
  let (events, handler) = support::recorded();

  let image = store
    .load_as(
      layout.path(),
      reference,
      cfw::containerization::image::image_store::LoadAsOptions {
        platform: Some(arm64.clone()),
        progress: Some(handler),
      },
    )
    .block_on()
    .expect("the layout should load");

  assert_eq!(image.reference(), reference);
  assert_eq!(image.digest(), index.digest);
  assert_eq!(references(&store), [reference], "the layout's own name isn't stored");
  assert!(
    image.manifest(&arm64).block_on().is_ok(),
    "the platform asked for should be imported"
  );
  assert!(
    image
      .manifest(&support::platform("linux/amd64"))
      .block_on()
      .is_err(),
    "the other platform shouldn't be"
  );
  assert!(
    !events.lock().expect("the recording").is_empty(),
    "loading reports its progress"
  );
}

#[test]
fn refuses_to_load_a_layout_of_more_than_one_image_under_one_reference() {
  let layout = tempfile::tempdir().expect("a temporary directory");
  let blobs = layout.path().join("blobs").join("sha256");
  std::fs::create_dir_all(&blobs).expect("the layout's blob directory");

  let index = write_image(&blobs).expect("the image's blobs should write");
  write_layout(
    layout.path(),
    &index,
    &[
      "containerization-framework/test-first:latest",
      "containerization-framework/test-second:latest",
    ],
  );

  let directory = tempfile::tempdir().expect("a temporary directory");
  let store = cfw::containerization::image::ImageStore::new(directory.path()).expect("a new image store should open");

  let error = store
    .load_as(
      layout.path(),
      "containerization-framework/test-load-as:latest",
      Default::default(),
    )
    .block_on()
    .expect_err("a layout of two images");

  assert!(
    error.is_code(cfw::containerization_error::Code::InvalidArgument),
    "{error}"
  );
  assert!(references(&store).is_empty(), "nothing should be stored");
}

#[test]
fn loads_every_blob_from_the_layout_rather_than_its_content_store() {
  let layout = tempfile::tempdir().expect("a temporary directory");
  let blobs = layout.path().join("blobs").join("sha256");
  let named = "containerization-framework/test-layout-name:latest";
  let reference = "containerization-framework/test-load-as:latest";
  std::fs::create_dir_all(&blobs).expect("the layout's blob directory");

  let index = write_image(&blobs).expect("the image's blobs should write");
  write_layout(layout.path(), &index, &[named]);

  let directory = tempfile::tempdir().expect("a temporary directory");
  let store = cfw::containerization::image::ImageStore::new(directory.path()).expect("a new image store should open");
  let arm64 = support::platform("linux/arm64");
  let loaded = store
    .load(layout.path(), None)
    .block_on()
    .expect("the whole layout should load");
  let layer = loaded[0]
    .manifest(&arm64)
    .block_on()
    .expect("the loaded image's manifest")
    .layers[0]
    .digest
    .clone();

  // The store now holds the layer, and the layout no longer does.
  std::fs::remove_file(blobs.join(layer.trim_start_matches("sha256:"))).expect("the layer should be removable");
  assert!(
    store.load(layout.path(), None).block_on().is_ok(),
    "load takes a missing layer from the content store"
  );

  assert!(
    store
      .load_as(
        layout.path(),
        reference,
        cfw::containerization::image::image_store::LoadAsOptions {
          platform: Some(arm64),
          ..Default::default()
        },
      )
      .block_on()
      .is_err(),
    "load_as shouldn't take the layer from the content store"
  );
  assert_eq!(references(&store), [named]);
}

#[test]
fn makes_an_image_from_its_description() {
  let image = support::store::image(&support::store::image_store());
  let content_store = support::store::content_store();

  let made = cfw::containerization::image::Image::new(&image.description(), &content_store);

  assert_eq!(made.reference(), image.reference());
  assert_eq!(
    made
      .referenced_digests()
      .block_on()
      .expect("the made image's digests"),
    image
      .referenced_digests()
      .block_on()
      .expect("the image's digests")
  );
}

/// A new image store and content store, in `directory`.
fn new_stores(
  directory: &Path,
) -> (
  cfw::containerization::image::ImageStore,
  cfw::containerization_oci::content::LocalContentStore,
) {
  let content_store = cfw::containerization_oci::content::LocalContentStore::new(&directory.join("content"))
    .expect("a new content store should open");
  let store = cfw::containerization::image::ImageStore::with_content_store(&directory.join("images"), &content_store)
    .expect("a new image store should open");

  (store, content_store)
}

#[test]
fn creates_an_init_image_from_a_rootfs() {
  let directory = tempfile::tempdir().expect("a temporary directory");
  let (store, content_store) = new_stores(directory.path());
  let platform = support::platform("linux/arm64");
  let reference = "containerization-framework/test-init:latest";
  let labels = [("purpose".to_string(), "test".to_string())].into();

  let rootfs = directory.path().join("rootfs");
  std::fs::create_dir(&rootfs).expect("a rootfs directory");
  std::fs::write(rootfs.join("sbin-init"), "#!/bin/sh\n").expect("a file in the rootfs");
  let archive = directory.path().join("rootfs.tar.gz");
  let tarred = std::process::Command::new("tar")
    .arg("-czf")
    .arg(&archive)
    .arg("-C")
    .arg(&rootfs)
    .arg(".")
    .status()
    .expect("tar should run");
  assert!(tarred.success());

  let init_image =
    cfw::containerization::image::InitImage::create(reference, &archive, &platform, &labels, &store, &content_store)
      .block_on()
      .expect("the init image should be created");

  assert_eq!(init_image.name(), reference);
  let config = store
    .get(reference, false)
    .block_on()
    .expect("the new image")
    .config(&platform)
    .block_on()
    .expect("its config");
  assert_eq!(config.config.and_then(|config| config.labels), Some(labels));
  assert_eq!(
    cfw::containerization::image::InitImage::new(
      &store
        .get(reference, false)
        .block_on()
        .expect("the new image")
    )
    .name(),
    reference
  );
}

/// Nothing boots the kernel, so any file will do.
#[test]
fn creates_a_kernel_image_and_finds_its_kernel() {
  let directory = tempfile::tempdir().expect("a temporary directory");
  let (store, content_store) = new_stores(directory.path());
  let reference = "containerization-framework/test-kernel:latest";
  let binary = directory.path().join("vmlinux");
  std::fs::write(&binary, "a kernel").expect("a kernel file");
  let kernel = cfw::containerization::vm::Kernel::new(&binary, cfw::containerization::vm::SystemPlatform::LINUX_ARM);

  let kernel_image = cfw::containerization::image::KernelImage::create(
    reference,
    std::slice::from_ref(&kernel),
    &Default::default(),
    &store,
    &content_store,
  )
  .block_on()
  .expect("the kernel image should be created");
  let found = kernel_image
    .kernel(cfw::containerization::vm::SystemPlatform::LINUX_ARM)
    .block_on()
    .expect("the kernel for linux/arm64");

  assert_eq!(kernel_image.name(), reference);
  assert_eq!(found.platform, kernel.platform);
  assert_eq!(found.command_line, kernel.command_line);
  assert_eq!(
    std::fs::read(&found.path).expect("the stored kernel"),
    b"a kernel",
    "{}",
    found.path.display()
  );
  assert!(
    kernel_image
      .kernel(cfw::containerization::vm::SystemPlatform::LINUX_AMD)
      .block_on()
      .is_err(),
    "there is no linux/amd64 kernel"
  );
  assert_eq!(
    cfw::containerization::image::KernelImage::new(
      &store
        .get(reference, false)
        .block_on()
        .expect("the new image")
    )
    .name(),
    reference
  );
}

#[test]
fn says_which_image_it_could_not_get() {
  let error = support::store::image_store()
    .get("containerization-framework/never-pulled:latest", false)
    .block_on()
    .expect_err("an image the store doesn't hold");

  assert!(
    error
      .to_string()
      .contains("containerization-framework/never-pulled:latest"),
    "{error}"
  );
  assert!(error.is_code(cfw::containerization_error::Code::NotFound), "{error}");
}

#[test]
fn gets_an_image_or_none() {
  let store = support::store::image_store();
  let image = support::store::image(&store);

  assert_eq!(
    store
      .get_or_nil(support::store::IMAGE)
      .block_on()
      .expect("a lookup")
      .expect("the suite's image")
      .digest(),
    image.digest()
  );
  assert!(
    store
      .get_or_nil("containerization-framework/never-pulled:latest")
      .block_on()
      .expect("a lookup")
      .is_none(),
    "an image the store doesn't hold is none, not an error"
  );
}

#[test]
fn reads_an_images_platforms_from_the_store_or_the_registry() {
  let store = support::store::image_store();
  support::store::image(&store);
  let arm64 = support::platform("linux/arm64");

  let stored = store
    .platforms(support::store::IMAGE, Default::default())
    .block_on()
    .expect("the stored image's platforms");
  assert!(stored.contains(&arm64), "{stored:?}");

  let directory = tempfile::tempdir().expect("a temporary directory");
  let empty = cfw::containerization::image::ImageStore::new(directory.path()).expect("a new image store should open");
  let remote = empty
    .platforms(support::store::IMAGE, Default::default())
    .block_on()
    .expect("the registry's platforms");
  assert!(remote.contains(&arm64), "{remote:?}");
  assert!(
    empty
      .list()
      .block_on()
      .expect("the new store's images")
      .is_empty(),
    "reading platforms pulls nothing"
  );
}

#[test]
fn unpacks_an_init_image() {
  let store = support::store::image_store();
  let directory = tempfile::tempdir().expect("a temporary directory");
  let at = directory.path().join("initfs.ext4");

  let init_image = store
    .get_init_image(support::store::INITFS_REFERENCE, Default::default())
    .block_on()
    .expect("the init image");
  let mount = init_image
    .init_block(&at, cfw::containerization::vm::SystemPlatform::LINUX_ARM)
    .block_on()
    .expect("the init image should unpack");

  assert!(at.is_file(), "{}", at.display());
  assert!(mount.source.ends_with("/initfs.ext4"), "{}", mount.source);
  assert_eq!(mount.destination, "/");
}

#[test]
fn reads_a_pulled_images_index_manifest_and_config() {
  let store = support::store::image_store();
  let image = support::store::image(&store);
  let platform = support::platform("linux/arm64");

  let descriptor = image.descriptor();
  assert_eq!(descriptor.digest, image.digest());
  assert_eq!(image.description().descriptor, descriptor);

  let index = image.index().block_on().expect("the image's index");
  assert_eq!(index.schema_version, 2);
  let listed = index
    .manifests
    .iter()
    .find(|manifest| manifest.platform.as_ref() == Some(&platform))
    .expect("an arm64 manifest in the index");
  assert_eq!(
    &image
      .descriptor_for(&platform)
      .block_on()
      .expect("the arm64 descriptor"),
    listed
  );

  let manifest = image
    .manifest(&platform)
    .block_on()
    .expect("the arm64 manifest");
  assert!(!manifest.layers.is_empty());
  let content_store = support::store::content_store();
  for layer in &manifest.layers {
    assert!(
      content_store
        .get(&layer.digest)
        .block_on()
        .expect("a lookup")
        .is_some(),
      "{} should be in the content store",
      layer.digest
    );
  }

  let config = image
    .config(&platform)
    .block_on()
    .expect("the arm64 config");
  assert_eq!(config.architecture, "arm64");
  assert_eq!(config.os, "linux");
  assert_eq!(config.rootfs.r#type, "layers");
  assert_eq!(config.rootfs.diff_ids.len(), manifest.layers.len());
  let image_config = config.config.expect("alpine's config");
  assert!(
    image_config
      .env
      .expect("alpine's environment")
      .iter()
      .any(|variable| variable.starts_with("PATH="))
  );
}

#[test]
fn fails_for_a_platform_the_image_lacks() {
  let store = support::store::image_store();
  let image = support::store::image(&store);

  let error = image
    .descriptor_for(&support::platform("windows/amd64"))
    .block_on()
    .expect_err("no Windows manifest");
  assert!(error.is_code(cfw::containerization_error::Code::InvalidArgument));
}
