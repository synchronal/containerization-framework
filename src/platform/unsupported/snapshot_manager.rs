//! Stand-ins for `SnapshotManager.swift`: `SnapshotManager`, a
//! `SnapshotManager?` and the `[Image]` its `delete` keeps.

use super::CzImage;
use super::CzOutcome;
use super::CzTask;
use crate::containerization_oci;
use crate::platform;
use crate::task::Completion;
use std::convert::Infallible;

/// A `SnapshotManager?`, which is only ever `nil` here.
pub(crate) struct CzSnapshots;

pub(crate) fn cz_no_snapshots() -> CzSnapshots {
  CzSnapshots
}

/// An `[Image]`, which is only ever empty here, since no image exists.
pub(crate) struct CzImageList;

pub(crate) fn cz_image_list_new() -> CzImageList {
  CzImageList
}

impl CzImageList {
  pub(crate) fn push(&self, image: CzImage) {
    match image.0 {}
  }
}

taken!(snapshot_manager -> CzSnapshotManager);

handles!(CzSnapshotManager);

failing!(cz_snapshot_manager_new(&str, u64));

pub(crate) fn cz_snapshot_manager_key(
  image: CzImage,
  _has_platform: bool,
  _platform: containerization_oci::image::Platform,
  _completion: Completion,
) -> CzTask {
  match image.0 {}
}

uninhabited!(CzSnapshotManager {
  fn duplicate() -> CzSnapshotManager;
  fn path() -> String;
  fn unpack(CzImage, bool, containerization_oci::image::Platform, platform::Progress, Completion) -> CzTask;
  fn get(CzImage, bool, containerization_oci::image::Platform, Completion) -> CzTask;
  fn clone_to(CzImage, bool, containerization_oci::image::Platform, &str, Completion) -> CzTask;
  fn delete(CzImageList, Completion) -> CzTask;
  fn as_snapshots() -> CzSnapshots;
});
