//! Accessors for values passed between Rust and Swift: the getters Swift reads
//! Rust value types through, the setters it populates them with, and the
//! `CzResult` readers that convert Swift results to Rust values.
//!
//! The files are grouped by the public module each type is in, not by the
//! bridge module that declares it. `images.rs` covers Containerization's and
//! OCI's image types, `container/` the rest of the `containerization`
//! module, `spec/` the OCI runtime spec, `client.rs` the OCI client's errors,
//! and `os.rs` all of `containerization_os`, including the `binfmt::Entry`
//! that `bridge/vm.rs` declares. `error.rs` converts a thrown error to a
//! `SwiftError`, using the reader for each error type in its module's file.
//!
//! Getters return references where possible, so the only copy is the one
//! Swift makes. Swift calls each getter by the `swift_name` declared in its
//! bridge module's `ffi`, which is the Rust name in camel case.
//!
//! Types that swift-bridge can't return are exposed as a set of getters:
//!
//! - An optional nested value has `has_x` and `x`.
//! - A list has `x_len` and `x_at`.
//! - A list of records has a length and one indexed getter per field, named in
//!   the singular, such as `rlimits_len` and `rlimit_type_at`.
//! - A map has a length and indexed getters for the key and value, such as
//!   `annotations_len`, `annotation_key_at` and `annotation_value_at`.
//! - An enum has a getter for its kind, and getters for its associated values.
//!
//! Swift only passes an index below the length.
//!
//! Swift never constructs a Rust value. To return a configuration, it clears
//! and refills one that Rust passed in. If a Rust function returned a new value
//! to Swift, swift-bridge's glue would contain a redundant cast.
//!
//! Getters that only return a field are declared with `getters!`, and the rest
//! are written out. `container/mod.rs` has macros for the accessors that the
//! container, pod and VM configurations share.

/// Declares getters that return a field unchanged, one entry per field. An
/// entry names the kind of field, the field, and any getter names that differ
/// from the field's.
///
/// - `copy x: T;` returns a `Copy` field by value.
/// - `str x;` returns a `String` as `&str`. `str x => name;` renames the
///   getter.
/// - `optional_str x;` returns an `Option<String>` as `Option<&str>`.
/// - `borrow x: T;` returns a `&T`.
/// - `present x: T => has_x;` exposes an `Option<T>` as `has_x` and `x`. Swift
///   calls `x` only when `has_x` is true.
/// - `list x: T => x_len, x_at;` exposes a `Vec<T>` as its length and the
///   element at an index. `T` is `str` for a `Vec<String>`.
/// - `optional_list x: T => has_x, x_len, x_at;` exposes an `Option<Vec<T>>`
///   the same way, with a length of zero for `None`.
/// - `map x => x_len, key_at, value_at;` exposes a `BTreeMap<String, String>`
///   as its length and the key and value at an index.
/// - `optional_map x => has_x, x_len, key_at, value_at;` exposes an
///   `Option<BTreeMap<String, String>>` the same way.
///
/// Doc comments on an entry are applied to its main getter.
macro_rules! getters {
  () => {};
  ($(#[$attr:meta])* copy $field:ident: $type:ty; $($rest:tt)*) => {
    $(#[$attr])*
    pub(crate) fn $field(&self) -> $type {
      self.$field
    }

    getters! { $($rest)* }
  };
  ($(#[$attr:meta])* str $field:ident; $($rest:tt)*) => {
    getters! { $(#[$attr])* str $field => $field; $($rest)* }
  };
  ($(#[$attr:meta])* str $field:ident => $name:ident; $($rest:tt)*) => {
    $(#[$attr])*
    pub(crate) fn $name(&self) -> &str {
      &self.$field
    }

    getters! { $($rest)* }
  };
  ($(#[$attr:meta])* optional_str $field:ident; $($rest:tt)*) => {
    $(#[$attr])*
    pub(crate) fn $field(&self) -> Option<&str> {
      self.$field.as_deref()
    }

    getters! { $($rest)* }
  };
  ($(#[$attr:meta])* borrow $field:ident: $type:ty; $($rest:tt)*) => {
    $(#[$attr])*
    pub(crate) fn $field(&self) -> &$type {
      &self.$field
    }

    getters! { $($rest)* }
  };
  ($(#[$attr:meta])* present $field:ident: $type:ty => $has:ident; $($rest:tt)*) => {
    pub(crate) fn $has(&self) -> bool {
      self.$field.is_some()
    }

    #[doc = concat!("Swift calls this only when [`Self::", stringify!($has), "`] is true.")]
    $(#[$attr])*
    pub(crate) fn $field(&self) -> &$type {
      $crate::bridge::accessors::present(&self.$field)
    }

    getters! { $($rest)* }
  };
  ($(#[$attr:meta])* list $field:ident: $type:ty => $len:ident, $at:ident; $($rest:tt)*) => {
    pub(crate) fn $len(&self) -> usize {
      self.$field.len()
    }

    $(#[$attr])*
    pub(crate) fn $at(&self, index: usize) -> &$type {
      &self.$field[index]
    }

    getters! { $($rest)* }
  };
  (
    $(#[$attr:meta])* optional_list $field:ident: $type:ty => $has:ident, $len:ident, $at:ident;
    $($rest:tt)*
  ) => {
    pub(crate) fn $has(&self) -> bool {
      self.$field.is_some()
    }

    pub(crate) fn $len(&self) -> usize {
      self.$field.as_ref().map_or(0, Vec::len)
    }

    $(#[$attr])*
    pub(crate) fn $at(&self, index: usize) -> &$type {
      &$crate::bridge::accessors::present(&self.$field)[index]
    }

    getters! { $($rest)* }
  };
  ($(#[$attr:meta])* map $field:ident => $len:ident, $key_at:ident, $value_at:ident; $($rest:tt)*) => {
    pub(crate) fn $len(&self) -> usize {
      self.$field.len()
    }

    $(#[$attr])*
    pub(crate) fn $key_at(&self, index: usize) -> &str {
      $crate::bridge::accessors::entry_at(&self.$field, index).0
    }

    pub(crate) fn $value_at(&self, index: usize) -> &str {
      $crate::bridge::accessors::entry_at(&self.$field, index).1
    }

    getters! { $($rest)* }
  };
  (
    $(#[$attr:meta])* optional_map $field:ident => $has:ident, $len:ident, $key_at:ident, $value_at:ident;
    $($rest:tt)*
  ) => {
    pub(crate) fn $has(&self) -> bool {
      self.$field.is_some()
    }

    pub(crate) fn $len(&self) -> usize {
      self.$field.as_ref().map_or(0, ::std::collections::BTreeMap::len)
    }

    $(#[$attr])*
    pub(crate) fn $key_at(&self, index: usize) -> &str {
      $crate::bridge::accessors::entry_at($crate::bridge::accessors::present(&self.$field), index).0
    }

    pub(crate) fn $value_at(&self, index: usize) -> &str {
      $crate::bridge::accessors::entry_at($crate::bridge::accessors::present(&self.$field), index).1
    }

    getters! { $($rest)* }
  };
}

mod addresses;
mod archive;
mod client;
mod cloud_hypervisor;
mod container;
mod error;
#[macro_use]
mod ext4;
mod images;
mod io;
mod os;
mod spec;

use crate::bridge::ffi;
use std::collections::BTreeMap;
use std::path::Path;

/// Returns `None` if `path` isn't UTF-8, which Swift's `String` requires. Swift
/// then throws an error that includes [`lossy_path`].
fn path(path: &Path) -> Option<String> {
  path.to_str().map(str::to_string)
}

/// Converts `path` lossily, for the error Swift throws when [`path()`] returns
/// `None`.
fn lossy_path(path: &Path) -> String {
  path.display().to_string()
}

/// Unwraps an optional field. Swift reads one only when its `has_` getter
/// returns true.
fn present<T>(value: &Option<T>) -> &T {
  value
    .as_ref()
    .unwrap_or_else(|| unreachable!("Swift asks for an optional field only after its `has_` getter"))
}

fn entry_at<T>(map: &BTreeMap<String, T>, index: usize) -> (&str, &T) {
  map
    .iter()
    .nth(index)
    .map(|(key, value)| (key.as_str(), value))
    .unwrap_or_else(|| unreachable!("Swift asks for an entry only below the length"))
}

/// Converts the values of a fixed set of fields to an array. Panics if Swift
/// returns a different number of values, naming the fields as `what`.
fn fixed<T, const N: usize>(values: Vec<T>, what: &str) -> [T; N] {
  let count = values.len();

  values
    .try_into()
    .unwrap_or_else(|_| unreachable!("Swift sends {N} values for {what}, not {count}"))
}

/// Returns each variant's raw value, in the order of `all`, for tests that
/// compare them with Swift's.
#[cfg(test)]
fn raw_values<T: Copy>(all: &[T], raw_value: fn(T) -> &'static str) -> Vec<&'static str> {
  all.iter().map(|case| raw_value(*case)).collect()
}

impl ffi::CzResult {
  /// Reads the result with `read`, or returns `None` for `Absent`.
  fn optional<T>(&self, read: impl FnOnce(&Self) -> T) -> Option<T> {
    self.is_some().then(|| read(self))
  }

  /// Reads each element of a list with `read`.
  fn list<T>(&self, read: impl Fn(&Self) -> T) -> Vec<T> {
    (0..self.len()).map(|index| read(&self.at(index))).collect()
  }

  /// Reads a `[String: String]`.
  fn map(&self) -> BTreeMap<String, String> {
    self.map_keys().into_iter().zip(self.map_values()).collect()
  }

  /// Reads a `[String: T]`, converting each value with `read`.
  fn map_of<T>(&self, read: impl Fn(&Self) -> T) -> BTreeMap<String, T> {
    self
      .entry_keys()
      .into_iter()
      .zip(self.entry_values().list(read))
      .collect()
  }

  pub(crate) fn optional_text(&self) -> Option<String> {
    self.optional(Self::text)
  }

  pub(crate) fn optional_int32(&self) -> Option<i32> {
    self.optional(Self::int32)
  }

  pub(crate) fn int32_map(&self) -> BTreeMap<String, i32> {
    self.map_of(Self::int32)
  }
}
