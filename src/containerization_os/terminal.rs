//! `Terminal` and its nested types.

use crate::error;
use crate::platform;
use crate::platform::ffi;
use std::fmt;
use std::os::fd::RawFd;

/// `Terminal.Error`. Its [`fmt::Display`] is Swift's `description`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Error {
  NotAPty,
}

impl fmt::Display for Error {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::NotAPty => formatter.write_str("the provided fd is not a pty"),
    }
  }
}

impl std::error::Error for Error {}

/// `Terminal.Size`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Size {
  pub width: u16,
  pub height: u16,
}

/// `Terminal`. As in Swift, dropping it doesn't close its descriptor. Call
/// [`Terminal::close`] instead.
pub struct Terminal {
  pub(crate) handle: ffi::CzTerminal,
}

opaque_debug!(Terminal);

// Swift's `Terminal` is `Sendable`.
unsafe impl Send for Terminal {}
unsafe impl Sync for Terminal {}

impl Terminal {
  /// `Terminal(descriptor:setInitState:)`. Swift's `setInitState` defaults to
  /// `true`.
  pub fn new(descriptor: RawFd, set_init_state: bool) -> Result<Self, error::Error> {
    platform::get(
      ffi::cz_terminal_new(descriptor, set_init_state),
      format!("open descriptor {descriptor} as a terminal"),
    )
    .map(|result| Self {
      handle: result.terminal(),
    })
  }

  /// `Terminal.current`, which returns the first of stderr, stdout and stdin
  /// that is a terminal.
  pub fn current() -> Result<Self, error::Error> {
    platform::get(ffi::cz_terminal_current(), "find the current terminal").map(|result| Self {
      handle: result.terminal(),
    })
  }

  /// `Terminal.create(initialSize:)`, which opens a new pty and returns its
  /// parent and child. Swift's `initialSize` defaults to `nil`, which means 120
  /// columns by 40 rows.
  pub fn create(initial_size: Option<Size>) -> Result<(Self, Self), error::Error> {
    let size = initial_size.unwrap_or(Size { width: 0, height: 0 });

    platform::get(
      ffi::cz_terminal_create(initial_size.is_some(), size.width, size.height),
      "create a pty",
    )
    .map(|result| {
      (
        Self {
          handle: result.parent_terminal(),
        },
        Self {
          handle: result.child_terminal(),
        },
      )
    })
  }

  /// `Terminal.handle`'s descriptor, which the terminal doesn't own.
  pub fn handle(&self) -> RawFd {
    self.handle.handle()
  }

  /// `Terminal.write(_:)`.
  pub fn write(&self, data: &[u8]) -> Result<(), error::Error> {
    platform::get(self.handle.write(data.to_vec()), "write to a terminal").map(drop)
  }

  /// `Terminal.size`, the terminal's current window size.
  pub fn size(&self) -> Result<Size, error::Error> {
    platform::get(self.handle.size(), "read a terminal's size").map(|result| Size {
      width: result.terminal_size_width(),
      height: result.terminal_size_height(),
    })
  }

  /// `Terminal.resize(from:)`, which resizes this terminal to `pty`'s size.
  pub fn resize_from(&self, pty: &Terminal) -> Result<(), error::Error> {
    platform::get(
      self.handle.resize_from(pty.handle.duplicate()),
      "resize a terminal from another",
    )
    .map(drop)
  }

  /// `Terminal.resize(size:)`.
  pub fn resize(&self, size: Size) -> Result<(), error::Error> {
    platform::get(self.handle.resize_size(size.width, size.height), "resize a terminal").map(drop)
  }

  /// `Terminal.resize(width:height:)`.
  pub fn resize_width_height(&self, width: u16, height: u16) -> Result<(), error::Error> {
    platform::get(self.handle.resize(width, height), "resize a terminal").map(drop)
  }

  /// `Terminal.setraw()`, which puts the terminal in raw mode.
  pub fn setraw(&self) -> Result<(), error::Error> {
    platform::get(self.handle.setraw(), "put a terminal in raw mode").map(drop)
  }

  /// `Terminal.enableEcho()`. Swift documents it as showing typed characters,
  /// but it turns off echo, canonical mode and `ICRNL`, so the terminal
  /// neither echoes nor edits lines.
  pub fn enable_echo(&self) -> Result<(), error::Error> {
    platform::get(self.handle.enable_echo(), "enable a terminal's echo").map(drop)
  }

  /// `Terminal.disableEcho()`, which stops the terminal from echoing typed
  /// characters.
  pub fn disable_echo(&self) -> Result<(), error::Error> {
    platform::get(self.handle.disable_echo(), "disable a terminal's echo").map(drop)
  }

  /// `Terminal.close()`, which closes the terminal's descriptor.
  pub fn close(&self) -> Result<(), error::Error> {
    platform::get(self.handle.close(), "close a terminal").map(drop)
  }

  /// `Terminal.reset()`, which restores the terminal's initial attributes if it
  /// was created with `set_init_state`, and otherwise does nothing.
  pub fn reset(&self) -> Result<(), error::Error> {
    platform::get(self.handle.reset(), "reset a terminal").map(drop)
  }

  /// `Terminal.tryReset()`, which calls [`Terminal::reset`] and ignores its
  /// error.
  pub fn try_reset(&self) {
    self.handle.try_reset();
  }
}

/// Clones share the same descriptor, like copies of the Swift struct.
impl Clone for Terminal {
  fn clone(&self) -> Self {
    Self {
      handle: self.handle.duplicate(),
    }
  }
}
