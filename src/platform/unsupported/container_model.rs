//! Stubs for `Model/ContainerModel.swift`: the `Mount` and `ExitStatus`
//! readers.

use super::CzResult;
use crate::containerization::container;

taken!(
  mount -> container::Mount,
  optional_mount -> Option<container::Mount>,
  mounts -> Vec<container::Mount>,
  exit_code -> i32,
  exited_at -> f64,
);
