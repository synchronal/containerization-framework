//! A small directory tree, and archives of it.

use containerization_framework as cfw;
use std::path::Path;

/// Creates a directory at `root` that contains two files, one of them in a
/// subdirectory, and a symlink to the first.
pub fn tree(root: &Path) {
  std::fs::create_dir_all(root.join("sub")).expect("the archived directory");
  std::fs::write(root.join("a.txt"), b"alpha").expect("a file");
  std::fs::write(root.join("sub").join("b.txt"), b"bravo").expect("a file in the subdirectory");
  std::os::unix::fs::symlink("a.txt", root.join("link")).expect("a symlink");
}

/// Creates a [`tree`] in `directory`, and archives it to the file `name` beside
/// it.
pub fn archive_tree(
  directory: &Path,
  name: &str,
  format: cfw::containerization_archive::Format,
  filter: cfw::containerization_archive::Filter,
  options: cfw::containerization_archive::archive_writer::ArchiveWriterOptions,
) -> std::path::PathBuf {
  let root = directory.join("root");
  let archive = directory.join(name);
  tree(&root);

  let mut writer =
    cfw::containerization_archive::ArchiveWriter::with_file(format, filter, options, &archive).expect("a writer");
  writer
    .archive_directory(&root)
    .expect("the directory should archive");
  writer.finish_encoding().expect("the archive should finish");

  archive
}
