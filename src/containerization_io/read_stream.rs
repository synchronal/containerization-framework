//! `ReadStream`, the [`DataStream`] for its `dataStream`, and the [`Error`] it
//! throws.

use crate::error;
use crate::platform;
use crate::platform::ffi;
use crate::task;
use futures_core::Stream;
use std::fmt;
use std::future::Future;
use std::marker::PhantomData;
use std::path::Path;
use std::path::PathBuf;

/// `ReadStream.Error`. Its [`fmt::Display`] is Swift's `description`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Error {
  FailedToCreateStream,
  /// The path of the URL.
  NoSuchFileOrDirectory(PathBuf),
}

impl fmt::Display for Error {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::FailedToCreateStream => formatter.write_str("failed to create stream"),
      Self::NoSuchFileOrDirectory(path) => write!(formatter, "no such file or directory: {}", path.display()),
    }
  }
}

impl std::error::Error for Error {}
use std::pin::Pin;
use std::task::Context;
use std::task::Poll;

/// `ReadStream`. Swift's `stream`, a stream of NIO `ByteBuffer`s, isn't bound
/// because it yields the same bytes as `dataStream`.
pub struct ReadStream {
  handle: ffi::CzReadStream,
}

opaque_debug!(ReadStream);

// `ReadStream` isn't `Sendable` in Swift. Rust's `ReadStream` isn't `Sync`, so
// calls never overlap.
unsafe impl Send for ReadStream {}

impl ReadStream {
  /// `ReadStream.bufferSize`, the default size of each chunk read: 1 MiB.
  pub const BUFFER_SIZE: usize = 1024 * 1024;

  /// `ReadStream()`, an empty stream.
  pub fn new() -> Result<Self, error::Error> {
    Self::opened(ffi::cz_read_stream_new(), "make an empty read stream")
  }

  /// `ReadStream(url:bufferSize:)`. Swift's `bufferSize` defaults to
  /// [`ReadStream::BUFFER_SIZE`].
  pub fn with_url(url: &Path, buffer_size: usize) -> Result<Self, error::Error> {
    Self::opened(
      ffi::cz_read_stream_with_url(platform::path(url)?, buffer_size),
      format!("read {}", url.display()),
    )
  }

  /// `ReadStream(data:bufferSize:)`. Swift's `bufferSize` defaults to
  /// [`ReadStream::BUFFER_SIZE`].
  pub fn with_data(data: &[u8], buffer_size: usize) -> Result<Self, error::Error> {
    Self::opened(
      ffi::cz_read_stream_with_data(data.to_vec(), buffer_size),
      "read bytes as a stream",
    )
  }

  fn opened(result: ffi::CzResult, action: impl Into<String>) -> Result<Self, error::Error> {
    platform::get(result, action).map(|result| Self {
      handle: result.read_stream(),
    })
  }

  /// `ReadStream.reset()`.
  pub fn reset(&self) -> Result<(), error::Error> {
    platform::get(self.handle.reset(), "reset a read stream").map(drop)
  }

  /// `ReadStream.dataStream`. As in Swift, creating the stream reads the entire
  /// source. To read the source again, call [`ReadStream::reset`] first.
  pub fn data_stream(&self) -> DataStream<'_> {
    DataStream {
      handle: self.handle.data_stream(),
      next: None,
      stream: PhantomData,
    }
  }
}

/// The `AsyncStream<Data>` that `ReadStream.dataStream` returns, as a
/// [`Stream`] of chunks. [`Self::blocking_iter`] is the blocking equivalent.
///
/// At most one Swift `next` call is in flight. Dropping a pending
/// `StreamExt::next` future doesn't cancel the call: the next poll returns its
/// chunk, so no data is lost. Dropping the stream cancels the call.
pub struct DataStream<'a> {
  handle: ffi::CzDataStream,
  next: Option<task::Call<'static, Option<Vec<u8>>>>,
  stream: PhantomData<&'a ReadStream>,
}

opaque_debug!(DataStream<'_>);

impl DataStream<'_> {
  /// Returns an iterator that blocks the calling thread until each chunk
  /// arrives, using [`task::block_on`].
  pub fn blocking_iter(&mut self) -> impl Iterator<Item = Vec<u8>> + '_ {
    std::iter::from_fn(move || task::block_on(std::future::poll_fn(|context| Pin::new(&mut *self).poll_next(context))))
  }
}

/// Yields chunks rather than `Result`s, because the Swift stream can't throw.
/// It panics if the bridge fails to run Swift's `next`, which is a bug in this
/// crate, so that the failure can't be mistaken for the end of the stream.
impl Stream for DataStream<'_> {
  type Item = Vec<u8>;

  fn poll_next(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Option<Vec<u8>>> {
    let this = self.get_mut();
    let handle = &this.handle;
    let next = this.next.get_or_insert_with(|| {
      platform::awaiting(
        |completion| handle.next(completion),
        "read the next chunk of a data stream",
      )
      .map(|result| result.is_some().then(|| result.bytes()))
    });
    let chunk = std::task::ready!(Pin::new(next).poll(context));

    this.next = None;
    Poll::Ready(chunk.unwrap_or_else(|error| panic!("{error}")))
  }
}
