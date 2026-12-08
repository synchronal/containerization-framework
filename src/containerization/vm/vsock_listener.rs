use crate::error::Error;
use crate::platform;
use crate::platform::ffi;
use crate::task;
use futures_core::Stream;
use std::fmt;
use std::future::Future;
use std::os::fd::FromRawFd;
use std::os::fd::OwnedFd;
use std::pin::Pin;
use std::sync::Mutex;
use std::sync::PoisonError;
use std::task::Context;
use std::task::Poll;
use std::task::Waker;

/// `VsockListener`, made by [`super::VZVirtualMachineInstance::listen`].
/// Swift's listener is an `AsyncSequence` of connections. This one is a
/// [`Stream`] of connection descriptors that ends when [`Self::finish`] is
/// called. `&VsockListener` also implements `Stream`, so one task can wait for
/// connections while another finishes the listener, as in Swift. For blocking
/// use, [`Self::blocking_iter`] returns an iterator.
///
/// The listener has at most one Swift `next` call in flight. If a pending
/// `StreamExt::next` future is dropped, the call stays in flight and the next
/// poll returns its connection, so nothing is lost. Poll it from one task at
/// a time: concurrent pollers share the in-flight call, and only the last one
/// to poll is woken.
pub struct VsockListener {
  handle: ffi::CzVsockListener,
  next: Mutex<Option<task::Call<'static, Option<OwnedFd>>>>,
}

// Swift's `VsockListener` is `Sendable`, and the mutex keeps one `next` in
// flight at a time.
unsafe impl Send for VsockListener {}
unsafe impl Sync for VsockListener {}

impl VsockListener {
  pub(crate) fn holding(handle: ffi::CzVsockListener) -> Self {
    Self {
      handle,
      next: Mutex::new(None),
    }
  }

  /// `VsockListener.port`.
  pub fn port(&self) -> u32 {
    self.handle.port()
  }

  /// `VsockListener.finish()`. Calling it again does nothing, as in Swift.
  pub fn finish(&self) -> Result<(), Error> {
    platform::get(
      self.handle.finish(),
      format!("stop listening on vsock port {}", self.port()),
    )
    .map(drop)
  }

  /// An iterator that blocks the calling thread until each connection
  /// arrives, using [`task::block_on`]. It ends when [`Self::finish`] is
  /// called, which another thread may do.
  pub fn blocking_iter(&self) -> impl Iterator<Item = OwnedFd> + '_ {
    std::iter::from_fn(move || task::block_on(std::future::poll_fn(|context| self.poll_connection(context))))
  }

  /// Swift's sequence can't throw, so the stream yields descriptors rather
  /// than `Result`s. It panics only if the bridge fails to run Swift's
  /// `next`, which is a bug in this crate. Panicking keeps that bug from
  /// looking like the end of the stream.
  fn poll_connection(&self, context: &mut Context<'_>) -> Poll<Option<OwnedFd>> {
    let mut next = self.next.lock().unwrap_or_else(PoisonError::into_inner);
    let call = next.get_or_insert_with(|| {
      platform::awaiting(
        |completion| self.handle.next(completion),
        format!("accept a connection on vsock port {}", self.port()),
      )
      .map(|result| {
        result
          .optional_int32()
          // SAFETY: Swift's handle for a connection doesn't close its
          // descriptor, and forgets it once it crosses.
          .map(|descriptor| unsafe { OwnedFd::from_raw_fd(descriptor) })
      })
    });
    let connection = std::task::ready!(Pin::new(call).poll(context));

    *next = None;
    Poll::Ready(connection.unwrap_or_else(|error| panic!("{error}")))
  }
}

impl Stream for &VsockListener {
  type Item = OwnedFd;

  fn poll_next(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Option<OwnedFd>> {
    self.poll_connection(context)
  }
}

impl Stream for VsockListener {
  type Item = OwnedFd;

  fn poll_next(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Option<OwnedFd>> {
    self.poll_connection(context)
  }
}

/// Closes the connection that a pending `next` call already received, and
/// cancels one that is still waiting. Connections that Swift accepted but no
/// `next` call took stay open, as they do in Swift.
impl Drop for VsockListener {
  fn drop(&mut self) {
    let next = self
      .next
      .get_mut()
      .unwrap_or_else(PoisonError::into_inner)
      .take();

    if let Some(mut call) = next {
      let _ = Pin::new(&mut call).poll(&mut Context::from_waker(Waker::noop()));
    }
  }
}

impl fmt::Debug for VsockListener {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("VsockListener")
      .field("port", &self.port())
      .finish_non_exhaustive()
  }
}
