use super::ExitStatus;
use super::Signal;
use crate::containerization_os::terminal;
use crate::error::Error;
use crate::platform;
use crate::platform::ffi;

/// `LinuxProcess`. [`crate::containerization::container::LinuxContainer::exec`],
/// [`crate::containerization::container::LinuxContainer::exec_with`] and
/// [`crate::containerization::container::LinuxPod::exec_in_container`] make
/// one.
pub struct LinuxProcess {
  pub(crate) handle: ffi::CzLinuxProcess,
}

opaque_debug!(LinuxProcess);

// Swift's `LinuxProcess` is `Sendable`.
unsafe impl Send for LinuxProcess {}
unsafe impl Sync for LinuxProcess {}

impl LinuxProcess {
  /// `LinuxProcess.id`.
  pub fn id(&self) -> String {
    self.handle.id()
  }

  /// `LinuxProcess.owningContainer`.
  pub fn owning_container(&self) -> Option<String> {
    self.handle.owning_container()
  }

  /// `LinuxProcess.pid`.
  pub fn pid(&self) -> i32 {
    self.handle.pid()
  }

  /// `LinuxProcess.start()`.
  pub async fn start(&self) -> Result<(), Error> {
    platform::awaiting(
      |completion| self.handle.start(completion),
      format!("start {}", self.id()),
    )
    .map(drop)
    .await
  }

  /// `LinuxProcess.kill(_:)`.
  pub async fn kill(&self, signal: Signal) -> Result<(), Error> {
    platform::awaiting(
      |completion| self.handle.kill(signal.raw_value, completion),
      format!("signal {}", self.id()),
    )
    .map(drop)
    .await
  }

  /// `LinuxProcess.resize(to:)`.
  pub async fn resize(&self, to: terminal::Size) -> Result<(), Error> {
    platform::awaiting(
      |completion| self.handle.resize(to.width, to.height, completion),
      format!("resize {}", self.id()),
    )
    .map(drop)
    .await
  }

  /// `LinuxProcess.closeStdin()`.
  pub async fn close_stdin(&self) -> Result<(), Error> {
    platform::awaiting(
      |completion| self.handle.close_stdin(completion),
      format!("close {}'s stdin", self.id()),
    )
    .map(drop)
    .await
  }

  /// `LinuxProcess.wait(timeoutInSeconds:)`. Swift's `timeoutInSeconds`
  /// defaults to `nil`.
  pub async fn wait(&self, timeout_in_seconds: Option<i64>) -> Result<ExitStatus, Error> {
    platform::awaiting(
      |completion| self.handle.wait(timeout_in_seconds, completion),
      format!("wait for {}", self.id()),
    )
    .and_then(|outcome| ExitStatus::from_outcome(&outcome))
    .await
  }

  /// `LinuxProcess.delete()`.
  pub async fn delete(&self) -> Result<(), Error> {
    platform::awaiting(
      |completion| self.handle.delete(completion),
      format!("delete {}", self.id()),
    )
    .map(drop)
    .await
  }
}
