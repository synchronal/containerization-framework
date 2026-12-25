//! The Swift bridge on macOS, stubs for it on other platforms, and the
//! conversion of bridge failures to `Error`s. The public wrappers call through
//! this module, so they contain no platform-specific code.
//!
//! Only Swift calls the closures' `call` methods, so each method allows dead
//! code on other platforms. That also covers the items it calls.

// Bridge functions mirror Swift's parameter lists.
#[cfg(not(target_os = "macos"))]
#[allow(clippy::too_many_arguments)]
pub(crate) mod unsupported;

#[cfg(target_os = "macos")]
pub(crate) use crate::bridge::ffi;

#[cfg(not(target_os = "macos"))]
pub(crate) use self::unsupported as ffi;

use crate::containerization::container;
use crate::containerization::process;
use crate::containerization::vm;
use crate::containerization_extras;
use crate::containerization_os::file_descriptor_ops;
use crate::error::Error;
use crate::task;
use std::any::Any;
use std::collections::BTreeMap;
use std::os::fd::BorrowedFd;
use std::os::fd::FromRawFd;
use std::os::fd::OwnedFd;
use std::panic::AssertUnwindSafe;
use std::path::Path;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::PoisonError;
use std::time::Duration;
use std::time::SystemTime;

/// A panic in a Rust closure that Swift called. A panic can't unwind through
/// Swift frames, so it is stored and resumed on the thread that called Swift.
#[derive(Clone, Default)]
pub(crate) struct Panic(Arc<Mutex<Option<Box<dyn Any + Send>>>>);

impl Panic {
  /// Returns the result of `body`, or `None` if it panicked. Only the first
  /// panic is stored.
  pub(crate) fn catch<R>(&self, body: impl FnOnce() -> R) -> Option<R> {
    std::panic::catch_unwind(AssertUnwindSafe(body))
      .map_err(|payload| {
        self
          .0
          .lock()
          .unwrap_or_else(PoisonError::into_inner)
          .get_or_insert(payload);
      })
      .ok()
  }

  pub(crate) fn caught(&self) -> bool {
    self
      .0
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .is_some()
  }

  /// Resumes the panic stored by `catch`, if any.
  pub(crate) fn resume(&self) {
    if let Some(payload) = self.0.lock().unwrap_or_else(PoisonError::into_inner).take() {
      std::panic::resume_unwind(payload);
    }
  }
}

/// An optional `ProgressHandler` passed to Swift. It isn't called again after
/// it panics.
pub(crate) struct Progress {
  pub(crate) handler: Option<containerization_extras::ProgressHandler>,
  pub(crate) panic: Panic,
}

impl Progress {
  #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
  pub(crate) fn is_some(&self) -> bool {
    self.handler.is_some()
  }

  /// Reports one batch of events, each a kind and the value at the same index.
  #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
  pub(crate) fn call(&self, kinds: Vec<ffi::ProgressEventKind>, values: Vec<i64>) {
    let Some(handler) = &self.handler else {
      return;
    };
    if self.panic.caught() {
      return;
    }
    let events: Vec<containerization_extras::ProgressEvent> = kinds
      .into_iter()
      .zip(values)
      .map(|(kind, value)| containerization_extras::ProgressEvent::from_kind(kind, value))
      .collect();

    self.panic.catch(|| handler(&events));
  }
}

/// Starts a Swift call that reports progress to `handler`. A panic in the
/// handler is resumed before the call's result is read.
pub(crate) fn progressing<'a, T: 'a>(
  handler: Option<containerization_extras::ProgressHandler>,
  call: impl FnOnce(Progress) -> task::Call<'a, T>,
) -> task::Call<'a, T> {
  let panic = Panic::default();
  let started = call(Progress {
    handler,
    panic: panic.clone(),
  });

  started.before(move || panic.resume())
}

type OnMetadataBody = Box<dyn FnMut(vm::vminitd::CopyMetadata) + Send>;

/// `Vminitd.copy`'s `onMetadata` closure. Without a body it does nothing, like
/// Swift's default. A body that panics is dropped, which disconnects any
/// channel it sends on and unblocks the receiver.
pub(crate) struct OnMetadata {
  body: Mutex<Option<OnMetadataBody>>,
  panic: Panic,
}

impl OnMetadata {
  fn new(body: Option<OnMetadataBody>) -> Self {
    Self {
      body: Mutex::new(body),
      panic: Panic::default(),
    }
  }

  #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
  pub(crate) fn call(&self, is_archive: bool, total_size: u64) {
    let mut body = self.body.lock().unwrap_or_else(PoisonError::into_inner);
    let Some(on_metadata) = body.as_mut() else {
      return;
    };
    let metadata = vm::vminitd::CopyMetadata { is_archive, total_size };

    if self.panic.catch(|| on_metadata(metadata)).is_none() {
      *body = None;
    }
  }
}

/// Like [`awaiting`], for `Vminitd.copy`, with `body` as its `onMetadata`. A
/// panic in `body` is resumed before the call's result is read.
pub(crate) fn copying(
  body: Option<OnMetadataBody>,
  call: impl FnOnce(OnMetadata, task::Completion) -> ffi::CzTask,
  action: impl Into<String>,
) -> task::Call<'static, ffi::CzResult> {
  let on_metadata = OnMetadata::new(body);
  let panic = on_metadata.panic.clone();

  awaiting(|completion| call(on_metadata, completion), action).before(move || panic.resume())
}

type Configuring<T> = Box<dyn FnOnce(&mut T) -> Result<(), Error> + Send>;

/// An `(inout T) throws -> Void` closure. Swift calls it once with a populated
/// value, and throws if the closure returns an error or panics.
pub(crate) struct Configure<T> {
  configure: Mutex<Option<Configuring<T>>>,
  thrown: Thrown,
}

impl<T> Configure<T> {
  pub(crate) fn new(configure: impl FnOnce(&mut T) -> Result<(), Error> + Send + 'static) -> Self {
    Self {
      configure: Mutex::new(Some(Box::new(configure))),
      thrown: Thrown::default(),
    }
  }

  /// Runs the closure on `value` and returns whether it failed. The error or
  /// panic is stored in `thrown`. Later calls do nothing.
  #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
  pub(crate) fn call(&self, value: &mut T) -> bool {
    let configure = self
      .configure
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .take();

    configure.is_some_and(|configure| self.thrown.threw(|| configure(value)))
  }
}

/// An `(inout LinuxContainer.Configuration) throws -> Void`.
pub(crate) type ConfigureContainer = Configure<container::linux_container::Configuration>;

/// An `(inout LinuxProcessConfiguration) throws -> Void`.
pub(crate) type ConfigureProcess = Configure<process::LinuxProcessConfiguration>;

/// An `(inout LinuxPod.Configuration) throws -> Void`.
pub(crate) type ConfigurePod = Configure<container::linux_pod::Configuration>;

/// An `(inout LinuxPod.ContainerConfiguration) throws -> Void`.
pub(crate) type ConfigurePodContainer = Configure<container::linux_pod::ContainerConfiguration>;

/// Starts a throwing async Swift call. `action` describes the call in its
/// error.
pub(crate) fn awaiting(
  call: impl FnOnce(task::Completion) -> ffi::CzTask,
  action: impl Into<String>,
) -> task::Call<'static, ffi::CzResult> {
  let action = action.into();

  task::Call::start(call, move |returned| get(returned, action))
}

/// Like [`awaiting`], for a call that returns a descriptor, read with
/// [`owned_fd`].
pub(crate) fn awaiting_fd(
  call: impl FnOnce(task::Completion) -> ffi::CzTask,
  action: impl Into<String>,
) -> task::Call<'static, OwnedFd> {
  let action = action.into();

  task::Call::start(call, move |returned| owned_fd(returned, action))
}

/// Like [`awaiting`], for a call that takes a configuration closure. Errors are
/// read with [`Thrown::get`]. The closure is `'static` because Swift can retain
/// it after the call is dropped, until the Swift task ends.
pub(crate) fn configured<T>(
  configure: impl FnOnce(&mut T) -> Result<(), Error> + Send + 'static,
  call: impl FnOnce(Configure<T>, task::Completion) -> ffi::CzTask,
  action: impl Into<String>,
) -> task::Call<'static, ffi::CzResult> {
  let configure = Configure::new(configure);
  let thrown = configure.thrown.clone();
  let action = action.into();

  task::Call::start(
    |completion| call(configure, completion),
    move |returned| thrown.get(returned, action),
  )
}

type IngestBody = Box<dyn FnOnce(&Path) -> Result<(), Error> + Send>;

/// `LocalContentStore.ingest(_:)`'s body. Swift calls it once with the ingest
/// directory, outside the cooperative pool.
pub(crate) struct Ingest {
  body: Mutex<Option<IngestBody>>,
  thrown: Thrown,
}

impl Ingest {
  /// Runs the body on `directory` and returns whether it failed. Later calls
  /// do nothing.
  #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
  pub(crate) fn call(&self, directory: String) -> bool {
    let body = self
      .body
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .take();

    body.is_some_and(|body| self.thrown.threw(|| body(Path::new(&directory))))
  }
}

/// Like [`awaiting`], for `LocalContentStore.ingest(_:)`, with `body` as its
/// closure. Errors are read with [`Thrown::get`].
pub(crate) fn ingesting(
  body: impl FnOnce(&Path) -> Result<(), Error> + Send + 'static,
  call: impl FnOnce(Ingest, task::Completion) -> ffi::CzTask,
  action: impl Into<String>,
) -> task::Call<'static, ffi::CzResult> {
  let body = Ingest {
    body: Mutex::new(Some(Box::new(body))),
    thrown: Thrown::default(),
  };
  let thrown = body.thrown.clone();
  let action = action.into();

  task::Call::start(
    |completion| call(body, completion),
    move |returned| thrown.get(returned, action),
  )
}

/// Runs a throwing Swift call that takes a `(FileDescriptor) throws -> Void`
/// closure. Errors are read with [`Thrown::get`].
pub(crate) fn with_descriptor(
  body: impl FnOnce(BorrowedFd<'_>) -> Result<(), Error> + 'static,
  call: impl FnOnce(WithDescriptor) -> ffi::CzResult,
  action: impl Into<String>,
) -> Result<ffi::CzResult, Error> {
  let body = WithDescriptor::new(body);
  let thrown = body.thrown.clone();
  let returned = call(body);

  thrown.get(returned, action)
}

/// Runs `FileDescriptorOps.enumerate(_:_:)` with `body` as its closure. Errors
/// are read with [`Thrown::get`].
pub(crate) fn enumerating(
  body: impl FnMut(&Path, file_descriptor_ops::EntryType, BorrowedFd<'_>) -> Result<(), Error> + 'static,
  call: impl FnOnce(Enumerate) -> ffi::CzResult,
  action: impl Into<String>,
) -> Result<ffi::CzResult, Error> {
  let body = Enumerate::new(body);
  let thrown = body.thrown.clone();
  let returned = call(body);

  thrown.get(returned, action)
}

/// Reads the descriptor that a Swift call returned. Every bridge call read this
/// way transfers ownership of its descriptor, so the caller is the only owner.
pub(crate) fn owned_fd(result: ffi::CzResult, action: impl Into<String>) -> Result<OwnedFd, Error> {
  // SAFETY: Swift either opened the descriptor for the caller, or read it from
  // a `FileHandle` that doesn't close it and is released after the call.
  // Nothing else owns the descriptor.
  get(result, action).map(|result| unsafe { OwnedFd::from_raw_fd(result.int32()) })
}

/// Runs `call` with a closure that captures the value Swift passes to it.
/// Returns the result of `call`, and the value if Swift called the closure.
pub(crate) fn filled<T: Default + Send + 'static, R>(call: impl FnOnce(Configure<T>) -> R) -> (R, Option<T>) {
  let filled = Arc::new(Mutex::new(None));
  let slot = Arc::clone(&filled);
  let receive = Configure::new(move |value| {
    *slot.lock().unwrap_or_else(PoisonError::into_inner) = Some(std::mem::take(value));
    Ok(())
  });

  let returned = call(receive);

  (returned, filled.lock().unwrap_or_else(PoisonError::into_inner).take())
}

/// Runs a throwing Swift call and returns the process configuration that it
/// populated.
pub(crate) fn filled_process(
  call: impl FnOnce(ConfigureProcess) -> ffi::CzResult,
  action: impl Into<String>,
) -> Result<process::LinuxProcessConfiguration, Error> {
  let (returned, process) = filled(call);

  get(returned, action)?;
  Ok(process.expect("Swift hands back the configuration it fills"))
}

/// The error or panic of a Rust closure that Swift called, stored for the
/// thread that called Swift.
#[derive(Clone, Default)]
pub(crate) struct Thrown {
  error: Arc<Mutex<Option<Error>>>,
  panic: Panic,
}

impl Thrown {
  /// Runs `body` and returns whether it failed. The error or panic is stored.
  pub(crate) fn threw(&self, body: impl FnOnce() -> Result<(), Error>) -> bool {
    match self.panic.catch(body) {
      Some(Ok(())) => false,
      Some(Err(error)) => {
        *self.error.lock().unwrap_or_else(PoisonError::into_inner) = Some(error);
        true
      }
      None => true,
    }
  }

  /// Like [`get`], for a call that ran the closure. A panic in the closure is
  /// resumed here. An error from the closure is returned unchanged, in place of
  /// the one Swift rethrows.
  pub(crate) fn get(&self, returned: ffi::CzResult, action: impl Into<String>) -> Result<ffi::CzResult, Error> {
    self.panic.resume();
    if let Some(error) = self
      .error
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .take()
    {
      return Err(error);
    }

    get(returned, action)
  }
}

type DirectoryBody = Box<dyn FnOnce(BorrowedFd<'_>) -> Result<(), Error>>;

/// A `(FileDescriptor) throws -> Void` closure. Swift calls it at most once,
/// with a directory that stays open for the duration of the call.
pub(crate) struct WithDescriptor {
  body: Mutex<Option<DirectoryBody>>,
  thrown: Thrown,
}

impl WithDescriptor {
  fn new(body: impl FnOnce(BorrowedFd<'_>) -> Result<(), Error> + 'static) -> Self {
    Self {
      body: Mutex::new(Some(Box::new(body))),
      thrown: Thrown::default(),
    }
  }

  /// Runs the closure on `descriptor` and returns whether it failed. Later
  /// calls do nothing.
  #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
  pub(crate) fn call(&self, descriptor: i32) -> bool {
    let body = self
      .body
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .take();

    // SAFETY: Swift keeps the descriptor open until the call returns.
    body.is_some_and(|body| {
      self
        .thrown
        .threw(|| body(unsafe { BorrowedFd::borrow_raw(descriptor) }))
    })
  }
}

type EnumerateBody = Box<dyn FnMut(&Path, file_descriptor_ops::EntryType, BorrowedFd<'_>) -> Result<(), Error>>;

/// `FileDescriptorOps.enumerate(_:_:)`'s body. Swift calls it once per entry.
/// The entry's parent directory stays open for the duration of the call.
pub(crate) struct Enumerate {
  body: Mutex<EnumerateBody>,
  thrown: Thrown,
}

impl Enumerate {
  fn new(
    body: impl FnMut(&Path, file_descriptor_ops::EntryType, BorrowedFd<'_>) -> Result<(), Error> + 'static,
  ) -> Self {
    Self {
      body: Mutex::new(Box::new(body)),
      thrown: Thrown::default(),
    }
  }

  /// Runs the closure on one entry and returns whether it failed.
  #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
  pub(crate) fn call(&self, path: String, entry_type: ffi::FileDescriptorOpsEntryType, parent: i32) -> bool {
    let mut body = self.body.lock().unwrap_or_else(PoisonError::into_inner);

    // SAFETY: Swift keeps the descriptor open until the call returns.
    self.thrown.threw(|| {
      body(Path::new(&path), entry_type.into(), unsafe {
        BorrowedFd::borrow_raw(parent)
      })
    })
  }
}

/// Returns `result`, or its error if the Swift call failed. `action` describes
/// the call in the error.
pub(crate) fn get(result: ffi::CzResult, action: impl Into<String>) -> Result<ffi::CzResult, Error> {
  match result.error() {
    Some(message) => Err(error(&result, action, message)),
    None => Ok(result),
  }
}

#[cfg(target_os = "macos")]
fn error(result: &ffi::CzResult, action: impl Into<String>, message: String) -> Error {
  let thrown = result.thrown();
  if thrown.is_some() {
    Error::Swift {
      action: action.into(),
      error: thrown.swift_error(),
    }
  } else {
    Error::failed(action, message)
  }
}

/// Off macOS every bridge call fails without attempting anything.
#[cfg(not(target_os = "macos"))]
fn error(_result: &ffi::CzResult, action: impl Into<String>, message: String) -> Error {
  Error::unavailable(action, message)
}

/// Converts a path to the UTF-8 that Swift's `String` requires. A path that
/// isn't UTF-8 fails here, before Swift is called.
pub(crate) fn path(path: &Path) -> Result<&str, Error> {
  path.to_str().ok_or_else(|| {
    Error::failed(
      format!("pass the path {} to Swift", path.display()),
      "the path isn't UTF-8, which Swift's String requires",
    )
  })
}

/// Converts a Swift `Date`, passed as seconds since 1970, to a `SystemTime`.
/// Earlier dates are negative. A date outside `SystemTime`'s range is an error.
pub(crate) fn system_time(seconds: f64) -> Result<SystemTime, Error> {
  let duration = |seconds: f64| Duration::try_from_secs_f64(seconds).ok();
  let time = if seconds < 0.0 {
    duration(-seconds).and_then(|before| SystemTime::UNIX_EPOCH.checked_sub(before))
  } else {
    duration(seconds).and_then(|after| SystemTime::UNIX_EPOCH.checked_add(after))
  };

  time.ok_or_else(|| {
    Error::failed(
      "read a Swift Date as a SystemTime",
      format!("{seconds} seconds from 1970 is outside SystemTime's range"),
    )
  })
}

/// A struct that Swift returns as raw bytes, with the same memory layout as its
/// Swift counterpart.
///
/// # Safety
///
/// The type must be `repr(C)`, and every bit pattern must be a valid value.
pub(crate) unsafe trait Plain: Copy {}

/// Reads a value from its raw bytes. Panics if the Swift and Rust types differ
/// in size.
pub(crate) fn from_bytes<T: Plain>(bytes: &[u8]) -> T {
  assert_eq!(
    bytes.len(),
    std::mem::size_of::<T>(),
    "Swift's {} is a different size from Rust's",
    std::any::type_name::<T>()
  );

  // SAFETY: Every bit pattern of a `Plain` type is valid, and the read doesn't
  // require alignment.
  unsafe { bytes.as_ptr().cast::<T>().read_unaligned() }
}

/// Converts a `SystemTime` to seconds since 1970, as Swift's `Date` takes them.
pub(crate) fn seconds(time: SystemTime) -> f64 {
  match time.duration_since(SystemTime::UNIX_EPOCH) {
    Ok(after) => after.as_secs_f64(),
    Err(before) => -before.duration().as_secs_f64(),
  }
}

/// Flattens extended attributes for the bridge into their names, the length of
/// each value, and the concatenated values.
pub(crate) fn xattrs(xattrs: &BTreeMap<String, Vec<u8>>) -> (Vec<String>, Vec<u64>, Vec<u8>) {
  (
    xattrs.keys().cloned().collect(),
    xattrs.values().map(|value| value.len() as u64).collect(),
    xattrs.values().flatten().copied().collect(),
  )
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn on_metadata_calls() {
    let (sender, received) = std::sync::mpsc::channel();
    let on_metadata = OnMetadata::new(Some(Box::new(move |metadata| sender.send(metadata).unwrap())));

    on_metadata.call(false, 12);
    on_metadata.call(true, 0);
    drop(on_metadata);

    let metadata: Vec<_> = received.iter().collect();
    assert_eq!(
      metadata,
      [
        vm::vminitd::CopyMetadata {
          is_archive: false,
          total_size: 12,
        },
        vm::vminitd::CopyMetadata {
          is_archive: true,
          total_size: 0,
        },
      ]
    );
  }

  #[test]
  fn on_metadata_panic() {
    let (sender, received) = std::sync::mpsc::channel::<()>();
    let on_metadata = OnMetadata::new(Some(Box::new(move |_| {
      let _sender = &sender;
      panic!("no thanks");
    })));

    on_metadata.call(false, 12);
    on_metadata.call(false, 12);

    assert_eq!(
      received.try_recv(),
      Err(std::sync::mpsc::TryRecvError::Disconnected),
      "the closure and its sender should be dropped"
    );
    let payload = std::panic::catch_unwind(AssertUnwindSafe(|| on_metadata.panic.resume())).unwrap_err();
    assert_eq!(payload.downcast_ref::<&str>(), Some(&"no thanks"));
  }

  #[test]
  fn dates_round_trip() {
    for seconds in [-86_400.5, 0.0, 1_700_000_000.25] {
      assert_eq!(super::seconds(system_time(seconds).unwrap()), seconds);
    }
  }

  #[test]
  fn date_out_of_range() {
    for seconds in [9.3e18, -9.3e18, f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
      assert!(matches!(system_time(seconds), Err(Error::Failed { .. })), "{seconds}");
    }
  }

  #[test]
  fn utf8_path() {
    assert_eq!(super::path(Path::new("/tmp/file")).unwrap(), "/tmp/file");
  }

  #[test]
  fn non_utf8_path() {
    use std::os::unix::ffi::OsStrExt;

    let path = Path::new(std::ffi::OsStr::from_bytes(b"/tmp/\xff"));

    assert!(matches!(super::path(path), Err(Error::Failed { .. })));
  }
}
