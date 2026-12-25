use crate::error::Error;
use crate::platform;
use crate::platform::ffi;
use std::path::Path;

/// `NBDServer`, a minimal network block device server for tests. It serves a
/// file as a block device over a Unix socket or TCP. Use [`Self::url`] as the
/// source of a block [`Mount`] or an NBD pod volume.
///
/// The Swift class has no `deinit`, so a server dropped without calling
/// [`Self::stop`] continues to run until the process exits.
///
/// [`Mount`]: crate::containerization::container::Mount
pub struct NBDServer {
  handle: ffi::CzNbdServer,
}

opaque_debug!(NBDServer);

// Swift's `NBDServer` is `Sendable`.
unsafe impl Send for NBDServer {}
unsafe impl Sync for NBDServer {}

impl NBDServer {
  /// `NBDServer(filePath:socketPath:logger:)`, which serves `file_path` on a
  /// Unix socket at `socket_path`, replacing any existing file.
  pub fn new(file_path: &Path, socket_path: &Path) -> Result<Self, Error> {
    Self::made(
      ffi::cz_nbd_server_new(platform::path(file_path)?, platform::path(socket_path)?),
      format!("serve {} on {}", file_path.display(), socket_path.display()),
    )
  }

  /// `NBDServer(filePath:port:logger:)`, which serves `file_path` over TCP on
  /// 127.0.0.1. Port 0 binds a free port, which is included in [`Self::url`].
  pub fn with_port(file_path: &Path, port: u16) -> Result<Self, Error> {
    Self::made(
      ffi::cz_nbd_server_with_port(platform::path(file_path)?, port),
      format!("serve {} on port {port}", file_path.display()),
    )
  }

  fn made(result: ffi::CzResult, action: String) -> Result<Self, Error> {
    platform::get(result, action).map(|result| Self {
      handle: result.nbd_server(),
    })
  }

  /// `NBDServer.url`: `nbd+unix:///?socket=<path>` for a Unix socket, or
  /// `nbd://127.0.0.1:<port>` for TCP.
  pub fn url(&self) -> String {
    self.handle.url()
  }

  /// `NBDServer.stop()`, which closes the server and removes its Unix
  /// socket. It blocks until the server has shut down.
  pub fn stop(&self) {
    self.handle.stop()
  }
}
