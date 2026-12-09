#![cfg(feature = "integration")]

//! `EXT4Unpacker` and `EXT4.Formatter`, and `EXT4.EXT4Reader` reading back
//! what they wrote.

mod support;

use cfw::task::BlockOn;
use containerization_framework as cfw;
use std::collections::BTreeMap;
use std::path::Path;

const CAPACITY_IN_BYTES: u64 = 512 * 1024 * 1024;

#[test]
fn unpacks_an_image_and_reports_its_progress() {
  let directory = tempfile::tempdir().expect("a temporary directory");
  let at = directory.path().join("rootfs.ext4");
  let image = support::store::image(&support::store::image_store());
  let platform = cfw::containerization_oci::image::Platform::current().expect("the current platform");
  let (events, handler) = support::recorded();

  let mount = cfw::containerization::image::EXT4Unpacker::new(CAPACITY_IN_BYTES, None)
    .unpack(&image, &platform, &at, Some(handler))
    .block_on()
    .expect("the image should unpack");

  assert_eq!(mount.r#type, "ext4");
  assert!(mount.source.ends_with("/rootfs.ext4"), "{}", mount.source);
  assert!(
    std::fs::metadata(&at).expect("the filesystem's file").len() >= CAPACITY_IN_BYTES,
    "the filesystem holds at least its capacity"
  );

  let events = events.lock().expect("the recording");
  let (unpacked, total) = support::item_totals(&events);

  assert!(total > 0, "{events:?}");
  assert_eq!(unpacked, total, "every item counted is unpacked");
}

/// Swift awaits the progress handler, so a handler may call back into Swift.
/// With more unpacks at once than Swift has pool threads, every pool thread
/// may be inside a handler at the same time, and the calls they make still
/// have to finish.
#[test]
fn unpacks_with_handlers_that_call_back_into_swift_while_the_pool_is_full() {
  let store = std::sync::Arc::new(support::store::image_store());
  let image = std::sync::Arc::new(support::store::image(&store));
  let unpacks = 2
    * std::thread::available_parallelism()
      .expect("the number of cores")
      .get();
  let directory = tempfile::tempdir().expect("a temporary directory");
  let (finished, finishes) = std::sync::mpsc::channel();

  for index in 0..unpacks {
    let store = std::sync::Arc::clone(&store);
    let image = std::sync::Arc::clone(&image);
    let at = directory.path().join(format!("rootfs-{index}.ext4"));
    let finished = finished.clone();

    std::thread::spawn(move || {
      let platform = cfw::containerization_oci::image::Platform::current().expect("the current platform");
      let handler: cfw::containerization_extras::ProgressHandler = Box::new(move |_| {
        store
          .get(support::store::IMAGE, false)
          .block_on()
          .expect("the image from inside the handler");
      });
      let unpacked = cfw::containerization::image::EXT4Unpacker::new(CAPACITY_IN_BYTES, None)
        .unpack(&image, &platform, &at, Some(handler))
        .block_on()
        .map(drop);

      finished.send(unpacked).expect("the test is listening");
    });
  }

  for _ in 0..unpacks {
    finishes
      .recv_timeout(std::time::Duration::from_secs(120))
      .expect("every unpack should finish without hanging")
      .expect("the image should unpack");
  }
}

#[test]
fn finishes_unpacking_then_resumes_a_panic_in_its_progress_handler() {
  let directory = tempfile::tempdir().expect("a temporary directory");
  let at = directory.path().join("panics.ext4");
  let image = support::store::image(&support::store::image_store());
  let platform = cfw::containerization_oci::image::Platform::current().expect("the current platform");
  let calls = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
  let counted = std::sync::Arc::clone(&calls);
  let handler: cfw::containerization_extras::ProgressHandler = Box::new(move |_| {
    counted.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    panic!("the handler gave up");
  });

  let panicked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
    cfw::containerization::image::EXT4Unpacker::new(CAPACITY_IN_BYTES, None)
      .unpack(&image, &platform, &at, Some(handler))
      .block_on()
  }))
  .expect_err("the handler's panic should reach the caller");

  assert_eq!(panicked.downcast_ref::<&str>(), Some(&"the handler gave up"));
  assert_eq!(
    calls.load(std::sync::atomic::Ordering::SeqCst),
    1,
    "a handler that panicked isn't called again"
  );
}

#[test]
fn unpacks_with_a_journal() {
  let directory = tempfile::tempdir().expect("a temporary directory");
  let at = directory.path().join("journaled.ext4");
  let image = support::store::image(&support::store::image_store());
  let platform = cfw::containerization_oci::image::Platform::current().expect("the current platform");
  let journal = cfw::containerization_ext4::ext4::JournalConfig {
    size: None,
    default_mode: Some(cfw::containerization_ext4::ext4::journal_config::JournalMode::Ordered),
  };

  cfw::containerization::image::EXT4Unpacker::new(CAPACITY_IN_BYTES, Some(journal))
    .unpack(&image, &platform, &at, None)
    .block_on()
    .expect("the image should unpack");

  let super_block = cfw::containerization_ext4::ext4::EXT4Reader::new(&at)
    .expect("the filesystem should read")
    .super_block();

  assert_ne!(super_block.journal_inum, 0, "the filesystem has a journal");
}

#[test]
fn exports_an_unpacked_filesystem_as_a_tar() {
  let directory = tempfile::tempdir().expect("a temporary directory");
  let at = directory.path().join("rootfs.ext4");
  let archive = directory.path().join("rootfs.tar");
  support::store::unpack(&at);

  cfw::containerization_ext4::ext4::EXT4Reader::new(&at)
    .expect("the unpacked filesystem should read")
    .export(&archive)
    .expect("the filesystem should export");

  let listing = std::process::Command::new("tar")
    .arg("-tf")
    .arg(&archive)
    .output()
    .expect("tar should run");

  assert!(listing.status.success(), "{}", String::from_utf8_lossy(&listing.stderr));
  assert!(
    String::from_utf8_lossy(&listing.stdout)
      .lines()
      .any(|path| path.trim_start_matches("./") == "etc/os-release"),
    "the archive should hold the image's files"
  );
}

#[test]
fn says_which_block_device_it_could_not_read() {
  let error = cfw::containerization_ext4::ext4::EXT4Reader::new("/nowhere/rootfs.ext4".as_ref())
    .expect_err("a filesystem that doesn't exist");

  let cfw::Error::Swift { error: thrown, .. } = &error else {
    panic!("Swift should have thrown, not {error:?}");
  };
  assert_eq!(
    *thrown,
    cfw::error::SwiftError::EXT4(cfw::containerization_ext4::ext4::Error::NotFound(
      "/nowhere/rootfs.ext4".to_string()
    ))
  );
}

#[test]
fn unpacks_an_archive_into_a_filesystem() {
  let directory = tempfile::tempdir().expect("a temporary directory");
  let archive = archive(directory.path());
  let at = directory.path().join("unpacked.ext4");

  cfw::containerization::image::EXT4Unpacker::new(64 * 1024 * 1024, None)
    .unpack_archive(&archive, cfw::containerization_archive::Filter::Gzip, &at)
    .block_on()
    .expect("the archive should unpack");

  assert_unpacked(&at);
}

#[test]
fn splits_timestamps_into_ext4_fields() {
  let date = |milliseconds| std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_millis(milliseconds);
  let timestamps = cfw::containerization_ext4::FileTimestamps {
    access: date(1_500),
    modification: date(2_250),
    creation: date((1 << 32) * 1_000),
    now: date(7_000),
  };
  let fields = [
    timestamps.access_lo(),
    timestamps.access_hi(),
    timestamps.modification_lo(),
    timestamps.modification_hi(),
    timestamps.creation_lo(),
    timestamps.creation_hi(),
    timestamps.now_lo(),
    timestamps.now_hi(),
  ]
  .map(|field| field.expect("a field"));

  // The high field holds the nanoseconds above two bits counting how often
  // the seconds wrapped.
  assert_eq!(fields, [1, 500_000_000 << 2, 2, 250_000_000 << 2, 0, 1, 7, 0]);
}

fn mode(flag: cfw::containerization_ext4::ext4::FileModeFlag, perm: u16) -> u16 {
  cfw::containerization_ext4::ext4::Inode::mode(flag, perm)
}

/// A filesystem holding a directory, a file with an extended attribute, a
/// hard link to it, and a symlink to it.
fn format(at: &Path) {
  let formatter = cfw::containerization_ext4::ext4::Formatter::new(at, Default::default()).expect("a formatter");
  formatter
    .create(
      "/etc".as_ref(),
      mode(cfw::containerization_ext4::ext4::FileModeFlag::S_IFDIR, 0o755),
      Default::default(),
    )
    .expect("a directory");
  formatter
    .create(
      "/etc/hello.txt".as_ref(),
      mode(cfw::containerization_ext4::ext4::FileModeFlag::S_IFREG, 0o644),
      cfw::containerization_ext4::ext4::formatter::CreateOptions {
        buf: Some(b"hello, ext4"),
        uid: Some(1000),
        gid: Some(1000),
        xattrs: Some(BTreeMap::from([("user.note".to_string(), b"hi".to_vec())])),
        ..Default::default()
      },
    )
    .expect("a file");
  formatter
    .link("/etc/again.txt".as_ref(), "/etc/hello.txt".as_ref())
    .expect("a hard link");
  formatter
    .create(
      "/hello".as_ref(),
      mode(cfw::containerization_ext4::ext4::FileModeFlag::S_IFLNK, 0o777),
      cfw::containerization_ext4::ext4::formatter::CreateOptions {
        link: Some("etc/hello.txt".into()),
        ..Default::default()
      },
    )
    .expect("a symlink");
  formatter.close().expect("the filesystem should close");
}

/// A [`support::archive::tree`], archived as a gzipped tar.
fn archive(directory: &Path) -> std::path::PathBuf {
  support::archive::archive_tree(
    directory,
    "root.tar.gz",
    cfw::containerization_archive::Format::PaxRestricted,
    cfw::containerization_archive::Filter::Gzip,
    Default::default(),
  )
}

/// What `archive` holds, read back from a filesystem it was unpacked into.
fn assert_unpacked(at: &Path) {
  let reader = cfw::containerization_ext4::ext4::EXT4Reader::new(at).expect("the filesystem should read");

  assert_eq!(
    reader
      .read_file("/a.txt".as_ref(), Default::default())
      .expect("a file"),
    b"alpha"
  );
  assert_eq!(
    reader
      .read_file("/sub/b.txt".as_ref(), Default::default())
      .expect("a file in the subdirectory"),
    b"bravo"
  );
  assert_eq!(
    reader
      .read_file("/link".as_ref(), Default::default())
      .expect("the symlink's target"),
    b"alpha"
  );
}

#[test]
fn formats_a_filesystem_and_reads_it_back() {
  let directory = tempfile::tempdir().expect("a temporary directory");
  let at = directory.path().join("formatted.ext4");
  format(&at);

  let reader = cfw::containerization_ext4::ext4::EXT4Reader::new(&at).expect("the filesystem should read");
  let super_block = reader.super_block();

  assert_eq!(super_block.magic, cfw::containerization_ext4::ext4::SUPER_BLOCK_MAGIC);
  assert_eq!(super_block.block_size(), 4096);
  assert_eq!(
    reader
      .list_directory("/etc".as_ref())
      .expect("the directory's entries"),
    ["again.txt", "hello.txt"]
  );
  assert_eq!(
    reader
      .read_file("/etc/hello.txt".as_ref(), Default::default())
      .expect("the file"),
    b"hello, ext4"
  );
  assert_eq!(
    reader
      .read_file(
        "/etc/hello.txt".as_ref(),
        cfw::containerization_ext4::ext4::ext4_reader::ReadFileOptions {
          offset: 7,
          count: Some(3),
          ..Default::default()
        },
      )
      .expect("part of the file"),
    b"ext"
  );
  assert_eq!(
    reader
      .read_file("/hello".as_ref(), Default::default())
      .expect("the symlink's target"),
    b"hello, ext4"
  );
}

#[test]
fn stats_files_links_and_symlinks() {
  let directory = tempfile::tempdir().expect("a temporary directory");
  let at = directory.path().join("formatted.ext4");
  format(&at);
  let reader = cfw::containerization_ext4::ext4::EXT4Reader::new(&at).expect("the filesystem should read");

  let (number, inode) = reader
    .stat("/etc/hello.txt".as_ref(), true)
    .expect("the file's inode");
  let (again, _) = reader
    .stat("/etc/again.txt".as_ref(), true)
    .expect("the hard link's inode");
  let (_, link) = reader
    .stat("/hello".as_ref(), false)
    .expect("the symlink's inode");

  assert_eq!(
    inode.mode,
    mode(cfw::containerization_ext4::ext4::FileModeFlag::S_IFREG, 0o644)
  );
  assert_eq!((inode.uid, inode.gid), (1000, 1000));
  assert_eq!(inode.size_low, 11);
  assert_eq!(inode.links_count, 2);
  assert_eq!(again, number, "a hard link shares its target's inode");
  assert_eq!(
    link.mode & mode(cfw::containerization_ext4::ext4::FileModeFlag::TYPE_MASK, 0),
    mode(cfw::containerization_ext4::ext4::FileModeFlag::S_IFLNK, 0)
  );
  assert!(
    reader
      .exists("/hello".as_ref(), false)
      .expect("the path is UTF-8")
  );
  assert!(
    !reader
      .exists("/nowhere".as_ref(), true)
      .expect("the path is UTF-8")
  );
  assert_eq!(
    cfw::containerization_ext4::ext4::EXT4Reader::read_inline_extended_attributes(&inode.inline_xattrs)
      .expect("the file's inline extended attributes")
      .len(),
    2,
    "the file's attribute, and the empty `system.data` Swift adds beside it"
  );
  assert_eq!(
    cfw::containerization_ext4::ext4::FileXattrsState::read(&inode.inline_xattrs, 4, 4)
      .expect("the entries after the inline header")
      .len(),
    2,
    "the same attributes, read past the header as readInlineExtendedAttributes does"
  );
}

#[test]
fn refuses_a_count_swifts_int_cannot_hold() {
  let directory = tempfile::tempdir().expect("a temporary directory");
  let at = directory.path().join("formatted.ext4");
  format(&at);
  let reader = cfw::containerization_ext4::ext4::EXT4Reader::new(&at).expect("the filesystem should read");

  let error = reader
    .read_file(
      "/etc/hello.txt".as_ref(),
      cfw::containerization_ext4::ext4::ext4_reader::ReadFileOptions {
        count: Some(usize::MAX),
        ..Default::default()
      },
    )
    .expect_err("a count above Int.max");

  assert!(error.to_string().contains("count"), "{error}");
}

#[test]
fn says_which_path_it_could_not_read() {
  let directory = tempfile::tempdir().expect("a temporary directory");
  let at = directory.path().join("formatted.ext4");
  format(&at);
  let reader = cfw::containerization_ext4::ext4::EXT4Reader::new(&at).expect("the filesystem should read");

  let error = reader
    .read_file("/nowhere.txt".as_ref(), Default::default())
    .expect_err("a file that doesn't exist");

  assert!(error.to_string().contains("/nowhere.txt"), "{error}");
  assert!(
    matches!(
      &error,
      cfw::Error::Swift {
        error: cfw::error::SwiftError::PathIO(cfw::containerization_ext4::ext4::PathIOError::NotFound(_)),
        ..
      }
    ),
    "{error:?}"
  );
}

#[test]
fn unlinks_a_file() {
  let directory = tempfile::tempdir().expect("a temporary directory");
  let at = directory.path().join("unlinked.ext4");
  let formatter = cfw::containerization_ext4::ext4::Formatter::new(&at, Default::default()).expect("a formatter");
  formatter
    .create(
      "/gone.txt".as_ref(),
      mode(cfw::containerization_ext4::ext4::FileModeFlag::S_IFREG, 0o644),
      cfw::containerization_ext4::ext4::formatter::CreateOptions {
        buf: Some(b"soon gone"),
        ..Default::default()
      },
    )
    .expect("a file");
  formatter
    .unlink("/gone.txt".as_ref(), false)
    .expect("the file should unlink");
  formatter.close().expect("the filesystem should close");

  let reader = cfw::containerization_ext4::ext4::EXT4Reader::new(&at).expect("the filesystem should read");

  assert!(
    !reader
      .exists("/gone.txt".as_ref(), true)
      .expect("the path is UTF-8")
  );
}

#[test]
fn rejects_a_block_size_it_cannot_format() {
  let directory = tempfile::tempdir().expect("a temporary directory");
  let options = cfw::containerization_ext4::ext4::formatter::FormatterOptions {
    block_size: 3000,
    ..Default::default()
  };

  let error = cfw::containerization_ext4::ext4::Formatter::new(&directory.path().join("bad.ext4"), options)
    .expect_err("a block size that isn't a power of two");

  let cfw::Error::Swift { error: thrown, .. } = &error else {
    panic!("Swift should have thrown, not {error:?}");
  };
  assert_eq!(
    *thrown,
    cfw::error::SwiftError::Formatter(cfw::containerization_ext4::ext4::formatter::Error::InvalidBlockSize(
      3000
    ))
  );
}

#[test]
fn formats_with_a_journal() {
  let directory = tempfile::tempdir().expect("a temporary directory");
  let at = directory.path().join("journaled.ext4");
  let options = cfw::containerization_ext4::ext4::formatter::FormatterOptions {
    min_disk_size: 64 * 1024 * 1024,
    journal: Some(cfw::containerization_ext4::ext4::JournalConfig {
      size: None,
      default_mode: Some(cfw::containerization_ext4::ext4::journal_config::JournalMode::Ordered),
    }),
    ..Default::default()
  };

  cfw::containerization_ext4::ext4::Formatter::new(&at, options)
    .expect("a formatter")
    .close()
    .expect("the filesystem should close");

  let super_block = cfw::containerization_ext4::ext4::EXT4Reader::new(&at)
    .expect("the filesystem should read")
    .super_block();

  assert_ne!(super_block.journal_inum, 0, "the filesystem has a journal");
}

#[test]
fn unpacks_an_archive_and_reports_its_progress() {
  let directory = tempfile::tempdir().expect("a temporary directory");
  let archive = archive(directory.path());
  let at = directory.path().join("unpacked.ext4");
  let (events, handler) = support::recorded();
  let (size, items) = cfw::containerization_ext4::ext4::Formatter::scan_archive_headers(
    cfw::containerization_archive::Format::PaxRestricted,
    cfw::containerization_archive::Filter::Gzip,
    &archive,
  )
  .expect("the archive's headers");

  let formatter = cfw::containerization_ext4::ext4::Formatter::new(&at, Default::default()).expect("a formatter");
  formatter
    .unpack(
      &archive,
      cfw::containerization_ext4::ext4::formatter::UnpackOptions {
        progress: Some(handler),
        ..Default::default()
      },
    )
    .block_on()
    .expect("the archive should unpack");
  formatter.close().expect("the filesystem should close");

  assert_eq!(size, 10, "the regular files' bytes");
  assert_unpacked(&at);

  let events = events.lock().expect("the recording");
  assert!(
    events.contains(&cfw::containerization_extras::ProgressEvent::AddTotalItems(items)),
    "{events:?}"
  );
  assert!(
    events.contains(&cfw::containerization_extras::ProgressEvent::AddTotalSize(size)),
    "{events:?}"
  );
}

#[test]
fn unpacks_an_archive_from_a_reader() {
  let directory = tempfile::tempdir().expect("a temporary directory");
  let archive = archive(directory.path());
  let at = directory.path().join("unpacked.ext4");
  let reader = cfw::containerization_archive::ArchiveReader::new(&archive).expect("the archive should open");

  let formatter = cfw::containerization_ext4::ext4::Formatter::new(&at, Default::default()).expect("a formatter");
  formatter
    .unpack_reader(&reader, None)
    .block_on()
    .expect("the archive should unpack");
  formatter.close().expect("the filesystem should close");

  assert_unpacked(&at);
}

#[test]
fn makes_a_root_inode() {
  let root = cfw::containerization_ext4::ext4::Inode::root().expect("a root inode");

  assert_eq!(
    root.mode,
    mode(cfw::containerization_ext4::ext4::FileModeFlag::S_IFDIR, 0o755)
  );
  assert_eq!(root.links_count, 2);
  assert_ne!(root.ctime, 0, "its times are set");
}

#[test]
fn compresses_extended_attribute_names() {
  assert_eq!(
    cfw::containerization_ext4::ext4::ExtendedAttribute::compress_name("user.mime_type").expect("a name"),
    (1, "mime_type".to_string())
  );
  assert_eq!(
    cfw::containerization_ext4::ext4::ExtendedAttribute::compress_name("system.posix_acl_access").expect("a name"),
    (2, String::new()),
    "the longest prefix wins"
  );
  assert_eq!(
    cfw::containerization_ext4::ext4::ExtendedAttribute::decompress_name(6, "selinux").expect("a name"),
    "security.selinux"
  );
  assert_eq!(
    cfw::containerization_ext4::ext4::ExtendedAttribute::decompress_name(5, "plain").expect("a name"),
    "plain"
  );
}

#[test]
fn rejects_extended_attributes_without_a_header() {
  let error = cfw::containerization_ext4::ext4::EXT4Reader::read_block_extended_attributes(&[0; 32])
    .expect_err("a buffer with no header");

  let cfw::Error::Swift { error: thrown, .. } = &error else {
    panic!("Swift should have thrown, not {error:?}");
  };
  assert_eq!(
    *thrown,
    cfw::error::SwiftError::FileXattrsState(
      cfw::containerization_ext4::ext4::file_xattrs_state::Error::MissingXAttrHeader
    )
  );
}
