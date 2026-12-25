//! Futures for Swift's `async` methods.
//!
//! Swift's `async` methods are bound as `async fn`s. The futures are lazy: the
//! Swift call starts on the first poll. Swift runs the call on its own threads
//! and wakes the future on completion, so the futures work with any executor.
//! [`block_on`] and [`BlockOn::block_on`] wait synchronously, without an async
//! runtime.
//!
//! Dropping a future after its first poll cancels the Swift call. Cancellation
//! in Swift is cooperative, so the call may continue running after the drop,
//! and the crate doesn't undo a partially completed operation.
//!
//! For some methods, such as
//! [`crate::containerization::container::ContainerManager::create`], the drop
//! also blocks until the Swift call returns, because the call needs exclusive
//! access to a value it borrows. Those methods document this.

use crate::error::Error;
use crate::platform::ffi;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::Condvar;
use std::sync::Mutex;
use std::sync::MutexGuard;
use std::sync::PoisonError;
use std::task::Context;
use std::task::Poll;
use std::task::Wake;
use std::task::Waker;

/// Blocks the calling thread until `future` completes, and returns its output.
///
/// Don't call this in a closure that Swift runs on its cooperative thread pool,
/// such as a configuration closure. It can deadlock by exhausting the pool.
pub fn block_on<F: Future>(future: F) -> F::Output {
  let mut future = std::pin::pin!(future);
  let waker = Waker::from(Arc::new(Unpark(std::thread::current())));
  let mut context = Context::from_waker(&waker);

  loop {
    if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
      return output;
    }
    std::thread::park();
  }
}

/// Wakes the thread that [`block_on`] parked.
struct Unpark(std::thread::Thread);

impl Wake for Unpark {
  fn wake(self: Arc<Self>) {
    self.0.unpark();
  }

  fn wake_by_ref(self: &Arc<Self>) {
    self.0.unpark();
  }
}

/// Adds [`block_on`] to every future as a method, as in
/// `container.start().block_on()`.
pub trait BlockOn: Future + Sized {
  /// Calls [`block_on`] with this future.
  fn block_on(self) -> Self::Output {
    block_on(self)
  }
}

impl<F: Future> BlockOn for F {}

/// An in-flight Swift call. Swift runs it in a detached task, which is
/// cancelled if the `Call` is dropped before the task finishes.
#[must_use = "Swift has started the call, and dropping it cancels the call"]
pub(crate) struct Call<'a, T> {
  state: State<'a, T>,
  borrowed: bool,
}

type Read<'a, T> = Box<dyn FnOnce(ffi::CzResult) -> Result<T, Error> + Send + 'a>;

enum State<'a, T> {
  /// The call is running, or has finished with its result unread. `swift` is
  /// `None` until Swift returns the task's handle.
  Running {
    shared: Arc<Shared>,
    swift: Option<Handle>,
    read: Read<'a, T>,
  },
  /// The result has been read.
  Finished,
}

/// State shared by a [`Call`] and its [`Completion`].
#[derive(Default)]
struct Shared {
  slot: Mutex<Slot>,
  finished: Condvar,
}

impl Shared {
  fn slot(&self) -> MutexGuard<'_, Slot> {
    self.slot.lock().unwrap_or_else(PoisonError::into_inner)
  }

  /// Blocks until the Swift call finishes.
  fn wait(&self) {
    drop(
      self
        .finished
        .wait_while(self.slot(), |slot| !slot.done)
        .unwrap_or_else(PoisonError::into_inner),
    );
  }
}

#[derive(Default)]
struct Slot {
  /// Whether Swift has called or released the completion.
  done: bool,
  result: Option<SwiftResult>,
  waker: Option<Waker>,
}

/// The result of a Swift call. It is read on one thread at a time.
struct SwiftResult(ffi::CzResult);

// SAFETY: Swift's `CzResult` is `Sendable`.
unsafe impl Send for SwiftResult {}

/// A handle that cancels the call's Swift task.
struct Handle(ffi::CzTask);

// SAFETY: Swift's `CzTask` is `Sendable`.
unsafe impl Send for Handle {}

/// The completion handler of a Swift call. The call's task invokes it once,
/// with the result.
pub(crate) struct Completion(Arc<Shared>);

impl Completion {
  pub(crate) fn call(&self, result: ffi::CzResult) {
    self.finish(Some(SwiftResult(result)));
  }

  fn finish(&self, result: Option<SwiftResult>) {
    let waker = {
      let mut slot = self.0.slot();
      if slot.done {
        return;
      }
      slot.done = true;
      slot.result = result;
      slot.waker.take()
    };

    self.0.finished.notify_all();
    if let Some(waker) = waker {
      waker.wake();
    }
  }
}

/// If Swift releases the completion without calling it, the call finishes
/// without a result instead of waiting forever.
impl Drop for Completion {
  fn drop(&mut self) {
    self.finish(None);
  }
}

impl<'a, T> Call<'a, T> {
  /// Starts a Swift call. `start` passes the completion to Swift and returns
  /// the task's handle. `read` converts the result passed to the completion.
  pub(crate) fn start(
    start: impl FnOnce(Completion) -> ffi::CzTask,
    read: impl FnOnce(ffi::CzResult) -> Result<T, Error> + Send + 'a,
  ) -> Self {
    let (mut call, completion) = Self::new(read);
    let handle = Handle(start(completion));

    if let State::Running { swift, .. } = &mut call.state {
      *swift = Some(handle);
    }
    call
  }

  /// Creates a call that hasn't started, and its completion.
  fn new(read: impl FnOnce(ffi::CzResult) -> Result<T, Error> + Send + 'a) -> (Self, Completion) {
    let shared = Arc::new(Shared::default());
    let completion = Completion(Arc::clone(&shared));
    let call = Self {
      state: State::Running {
        shared,
        swift: None,
        read: Box::new(read),
      },
      borrowed: false,
    };

    (call, completion)
  }

  /// Makes dropping an unfinished call block until Swift returns, for a call
  /// that uses borrowed values.
  pub(crate) fn borrowing(mut self) -> Self {
    self.borrowed = true;
    self
  }

  /// Chains a fallible conversion of the call's value.
  pub(crate) fn and_then<U>(mut self, next: impl FnOnce(T) -> Result<U, Error> + Send + 'a) -> Call<'a, U>
  where
    T: 'a,
  {
    let state = match std::mem::replace(&mut self.state, State::Finished) {
      State::Running { shared, swift, read } => State::Running {
        shared,
        swift,
        read: Box::new(move |result| read(result).and_then(next)),
      },
      State::Finished => State::Finished,
    };

    Call {
      state,
      borrowed: self.borrowed,
    }
  }

  /// Chains an infallible conversion of the call's value.
  pub(crate) fn map<U>(self, next: impl FnOnce(T) -> U + Send + 'a) -> Call<'a, U>
  where
    T: 'a,
  {
    self.and_then(|value| Ok(next(value)))
  }

  /// Runs `first` before the result is read.
  pub(crate) fn before(mut self, first: impl FnOnce() + Send + 'a) -> Self
  where
    T: 'a,
  {
    self.state = match std::mem::replace(&mut self.state, State::Finished) {
      State::Running { shared, swift, read } => State::Running {
        shared,
        swift,
        read: Box::new(move |result| {
          first();
          read(result)
        }),
      },
      State::Finished => State::Finished,
    };
    self
  }
}

impl<T> Future for Call<'_, T> {
  type Output = Result<T, Error>;

  fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Self::Output> {
    let result = {
      let State::Running { shared, .. } = &self.state else {
        panic!("a Swift call was polled after it finished");
      };
      let mut slot = shared.slot();
      if !slot.done {
        if !slot
          .waker
          .as_ref()
          .is_some_and(|waker| waker.will_wake(context.waker()))
        {
          slot.waker = Some(context.waker().clone());
        }
        return Poll::Pending;
      }
      slot.result.take()
    };

    let State::Running { read, .. } = std::mem::replace(&mut self.state, State::Finished) else {
      unreachable!("the state was running a moment ago");
    };

    Poll::Ready(match result {
      Some(SwiftResult(result)) => read(result),
      None => Err(Error::failed(
        "finish a Swift call",
        "Swift ended the call without a result",
      )),
    })
  }
}

/// Cancels an unfinished Swift task. A borrowing call then waits for it to
/// finish.
impl<T> Drop for Call<'_, T> {
  fn drop(&mut self) {
    let State::Running { shared, swift, .. } = &self.state else {
      return;
    };
    if shared.slot().done {
      return;
    }

    if let Some(Handle(swift)) = swift {
      swift.cancel();
    }
    if self.borrowed {
      shared.wait();
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::sync::atomic::AtomicBool;
  use std::sync::atomic::AtomicUsize;
  use std::sync::atomic::Ordering;
  use std::time::Duration;

  #[derive(Default)]
  struct Count(AtomicUsize);

  impl Wake for Count {
    fn wake(self: Arc<Self>) {
      self.0.fetch_add(1, Ordering::SeqCst);
    }
  }

  fn unread() -> (Call<'static, ()>, Completion) {
    Call::new(|_| Ok(()))
  }

  fn without_result(result: Result<(), Error>) -> bool {
    matches!(result, Err(Error::Failed { message, .. }) if message == "Swift ended the call without a result")
  }

  #[test]
  fn wakes_on_completion() {
    let (mut call, completion) = unread();
    let count = Arc::new(Count::default());
    let waker = Waker::from(Arc::clone(&count));
    let mut context = Context::from_waker(&waker);

    assert!(Pin::new(&mut call).poll(&mut context).is_pending());
    assert_eq!(count.0.load(Ordering::SeqCst), 0);

    std::thread::spawn(move || drop(completion)).join().unwrap();

    assert_eq!(count.0.load(Ordering::SeqCst), 1);
    match Pin::new(&mut call).poll(&mut context) {
      Poll::Ready(result) => assert!(without_result(result)),
      Poll::Pending => panic!("the call should have finished"),
    }
  }

  #[test]
  fn block_on_call() {
    let (call, completion) = unread();
    let finisher = std::thread::spawn(move || {
      std::thread::sleep(Duration::from_millis(50));
      drop(completion);
    });

    assert!(without_result(call.block_on()));
    finisher.join().unwrap();
  }

  #[test]
  fn block_on_future() {
    assert_eq!(block_on(async { 1 + 1 }), 2);
    assert_eq!(std::future::ready("ready").block_on(), "ready");
  }

  #[test]
  fn missing_result_skips_map() {
    let (call, completion) = unread();
    let call = call.map(|()| panic!("nothing follows a missing result"));

    drop(completion);

    assert!(without_result(call.block_on()));
  }

  #[test]
  fn drop_does_not_block() {
    let (call, completion) = unread();

    drop(call);
    drop(completion);
  }

  #[test]
  fn borrowing_drop_blocks() {
    let (call, completion) = unread();
    let call = call.borrowing();
    let finished = Arc::new(AtomicBool::new(false));
    let finisher = {
      let finished = Arc::clone(&finished);
      std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(50));
        finished.store(true, Ordering::SeqCst);
        drop(completion);
      })
    };

    drop(call);

    assert!(finished.load(Ordering::SeqCst));
    finisher.join().unwrap();
  }

  #[test]
  fn send_with_non_send_output() {
    fn sendable<F: Future + Send>(_: &F) {}

    let (call, _completion) = unread();
    let call = call.map(|()| std::rc::Rc::new(()));

    sendable(&call);
  }

  #[cfg(not(target_os = "macos"))]
  #[test]
  fn unavailable_off_macos() {
    let result = crate::containerization::vm::VZVirtualMachineInstance::install_rosetta().block_on();

    assert!(matches!(result, Err(Error::Unavailable { .. })), "{result:?}");
  }
}
