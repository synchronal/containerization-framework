//! `ReadStream`, the stream its `dataStream` becomes, and the [`Error`] it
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

/// `ReadStream`. Swift's `stream`, of NIO `ByteBuffer`s, is left out: it reads
/// the same bytes as `dataStream`.
pub struct ReadStream {
  handle: ffi::CzReadStream,
}

opaque_debug!(ReadStream);

// Swift's `ReadStream` is a class that isn't `Sendable`; Rust's isn't `Sync`,
// so one call runs at a time.
unsafe impl Send for ReadStream {}

impl ReadStream {
  /// `ReadStream.bufferSize`, the default size of each chunk read: 1 MiB.
  pub const BUFFER_SIZE: usize = 1024 * 1024;

  /// `ReadStream()`, which reads nothing.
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

  fn opened(outcome: ffi::CzOutcome, action: impl Into<String>) -> Result<Self, error::Error> {
    platform::outcome(outcome, action).map(|outcome| Self {
      handle: outcome.read_stream(),
    })
  }

  /// `ReadStream.reset()`.
  pub fn reset(&self) -> Result<(), error::Error> {
    platform::outcome(self.handle.reset(), "reset a read stream").map(drop)
  }

  /// `ReadStream.dataStream`. Like Swift's, it reads the whole source when it
  /// is made, and the source can be read once until a [`ReadStream::reset`].
  pub fn data_stream(&self) -> DataStream<'_> {
    DataStream {
      handle: self.handle.data_stream(),
      next: None,
      stream: PhantomData,
    }
  }
}

/// `ReadStream.dataStream`'s `AsyncStream<Data>`, as a [`Stream`] of chunks.
/// For blocking use, [`Self::blocking_iter`] returns an iterator.
///
/// The stream has at most one Swift `next` call in flight. If a pending
/// `StreamExt::next` future is dropped, the call stays in flight and the next
/// poll returns its chunk, so nothing is lost. Dropping the stream cancels
/// the call.
pub struct DataStream<'a> {
  handle: ffi::CzDataStream,
  next: Option<task::Call<'static, Option<Vec<u8>>>>,
  stream: PhantomData<&'a ReadStream>,
}

opaque_debug!(DataStream<'_>);

impl DataStream<'_> {
  /// An iterator that blocks the calling thread until each chunk arrives,
  /// using [`task::block_on`].
  pub fn blocking_iter(&mut self) -> impl Iterator<Item = Vec<u8>> + '_ {
    std::iter::from_fn(move || task::block_on(std::future::poll_fn(|context| Pin::new(&mut *self).poll_next(context))))
  }
}

/// Swift's stream can't throw, so this one yields chunks rather than
/// `Result`s. It panics only if the bridge fails to run Swift's `next`, which
/// is a bug in this crate. Panicking keeps that bug from looking like the end
/// of the stream.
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
      .map(|outcome| outcome.is_some().then(|| outcome.bytes()))
    });
    let chunk = std::task::ready!(Pin::new(next).poll(context));

    this.next = None;
    Poll::Ready(chunk.unwrap_or_else(|error| panic!("{error}")))
  }
}
