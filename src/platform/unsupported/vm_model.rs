//! Stubs for `Model/VMModel.swift`: the `AttachedFilesystem` readers.

use super::CzResult;
use crate::containerization::vm;
use std::collections::BTreeMap;

taken!(
  attached_filesystem -> vm::AttachedFilesystem,
  attached_filesystems_by_id -> BTreeMap<String, Vec<vm::AttachedFilesystem>>,
);
