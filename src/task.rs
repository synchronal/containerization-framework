//! Waiting for the futures that Swift's `async` methods become.
//!
//! Each method that binds a Swift `async` method is an `async fn`. Like any
//! Rust future, it does nothing until it is polled, and Swift's call starts on
//! the first poll. Swift runs the call on its own threads and wakes the future
//! when the call finishes, so any executor can drive it, and the crate needs
//! no async runtime. [`block_on`], or [`BlockOn::block_on`] on the future,
//! waits for it on the calling thread instead.
//!
//! Dropping a future after its first poll and before it finishes cancels
//! Swift's call. Swift's cancellation is cooperative, so the call may go on
//! for a while, and a call cancelled partway leaves whatever Swift leaves. A
//! few calls are safe only while Rust's borrow keeps everything else away from
//! what they use, such as
//! [`crate::containerization::container::ContainerManager::create`]. Dropping
//! one of those futures then blocks until Swift's call returns, so that
//! nothing else can use the borrowed value while Swift still does. Their docs
//! say so.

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

/// Blocks the calling thread until `future` finishes, and returns its output.
///
/// Calling it on a thread of an async runtime blocks that thread, as any
/// blocking call does. Calling it inside a closure that Swift calls on its own
/// threads, such as a configuration closure, can leave Swift with no thread to
/// run the call on, so those closures' docs say not to.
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

/// [`block_on`] as a method of every future, as in
/// `container.start().block_on()`.
pub trait BlockOn: Future + Sized {
  /// Blocks the calling thread until this future finishes, and returns its
  /// output, as [`block_on`] does.
  fn block_on(self) -> Self::Output {
    block_on(self)
  }
}

impl<F: Future> BlockOn for F {}

/// A Swift call that has started, which the `async fn` that started it
/// awaits. Swift runs the call in a task of its own, which it cancels if the
/// call is dropped before it finishes.
#[must_use = "Swift has started the call, and dropping it cancels the call"]
pub(crate) struct Call<'a, T> {
  state: State<'a, T>,
  borrowed: bool,
}

type Read<'a, T> = Box<dyn FnOnce(ffi::CzOutcome) -> Result<T, Error> + Send + 'a>;

enum State<'a, T> {
  /// Swift is running the call, or has finished it and the outcome hasn't
  /// been read. `swift` is `None` until Swift returns its handle.
  Running {
    shared: Arc<Shared>,
    swift: Option<Handle>,
    read: Read<'a, T>,
  },
  /// The outcome has been read.
  Finished,
}

/// What a call and its completion share.
#[derive(Default)]
struct Shared {
  slot: Mutex<Slot>,
  finished: Condvar,
}

impl Shared {
  fn slot(&self) -> MutexGuard<'_, Slot> {
    self.slot.lock().unwrap_or_else(PoisonError::into_inner)
  }

  /// Blocks until Swift has finished.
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
  /// Whether Swift has called the completion, or released it without calling
  /// it.
  done: bool,
  outcome: Option<Outcome>,
  waker: Option<Waker>,
}

/// Swift's outcome, which Rust reads on one thread at a time.
struct Outcome(ffi::CzOutcome);

// SAFETY: Swift's `CzOutcome` is `Sendable`.
unsafe impl Send for Outcome {}

/// Swift's handle on the call's task, for cancelling it.
struct Handle(ffi::CzTask);

// SAFETY: Swift's `CzTask` is `Sendable`.
unsafe impl Send for Handle {}

/// Rust's side of a Swift call's completion. Swift calls it once, from the
/// call's task, with the call's outcome.
pub(crate) struct Completion(Arc<Shared>);

impl Completion {
  pub(crate) fn call(&self, outcome: ffi::CzOutcome) {
    self.finish(Some(Outcome(outcome)));
  }

  fn finish(&self, outcome: Option<Outcome>) {
    let waker = {
      let mut slot = self.0.slot();
      if slot.done {
        return;
      }
      slot.done = true;
      slot.outcome = outcome;
      slot.waker.take()
    };

    self.0.finished.notify_all();
    if let Some(waker) = waker {
      waker.wake();
    }
  }
}

/// Swift releases the completion once it has called it. If it never did, the
/// call finishes without an outcome rather than waiting forever.
impl Drop for Completion {
  fn drop(&mut self) {
    self.finish(None);
  }
}

impl<'a, T> Call<'a, T> {
  /// Starts a Swift call. `start` hands Swift the completion and returns
  /// Swift's handle on its task, and `read` reads the outcome Swift hands the
  /// completion.
  pub(crate) fn start(
    start: impl FnOnce(Completion) -> ffi::CzTask,
    read: impl FnOnce(ffi::CzOutcome) -> Result<T, Error> + Send + 'a,
  ) -> Self {
    let (mut call, completion) = Self::new(read);
    let handle = Handle(start(completion));

    if let State::Running { swift, .. } = &mut call.state {
      *swift = Some(handle);
    }
    call
  }

  /// A call that Swift hasn't been asked to make, and the completion Swift
  /// would get.
  fn new(read: impl FnOnce(ffi::CzOutcome) -> Result<T, Error> + Send + 'a) -> (Self, Completion) {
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

  /// This call, for one that borrows what it uses, so that dropping it before
  /// it finishes waits for Swift.
  pub(crate) fn borrowing(mut self) -> Self {
    self.borrowed = true;
    self
  }

  /// This call, with `next` run on its value.
  pub(crate) fn and_then<U>(mut self, next: impl FnOnce(T) -> Result<U, Error> + Send + 'a) -> Call<'a, U>
  where
    T: 'a,
  {
    let state = match std::mem::replace(&mut self.state, State::Finished) {
      State::Running { shared, swift, read } => State::Running {
        shared,
        swift,
        read: Box::new(move |outcome| read(outcome).and_then(next)),
      },
      State::Finished => State::Finished,
    };

    Call {
      state,
      borrowed: self.borrowed,
    }
  }

  /// This call, with `next` run on its value.
  pub(crate) fn map<U>(self, next: impl FnOnce(T) -> U + Send + 'a) -> Call<'a, U>
  where
    T: 'a,
  {
    self.and_then(|value| Ok(next(value)))
  }

  /// This call, with `first` run before its outcome is read.
  pub(crate) fn before(mut self, first: impl FnOnce() + Send + 'a) -> Self
  where
    T: 'a,
  {
    self.state = match std::mem::replace(&mut self.state, State::Finished) {
      State::Running { shared, swift, read } => State::Running {
        shared,
        swift,
        read: Box::new(move |outcome| {
          first();
          read(outcome)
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
    let outcome = {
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
      slot.outcome.take()
    };

    let State::Running { read, .. } = std::mem::replace(&mut self.state, State::Finished) else {
      unreachable!("the state was running a moment ago");
    };

    Poll::Ready(match outcome {
      Some(Outcome(outcome)) => read(outcome),
      None => Err(Error::failed(
        "finish a Swift call",
        "Swift ended the call without an outcome",
      )),
    })
  }
}

/// Cancels Swift's task if it hasn't finished, and for a borrowing call, waits
/// for it.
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

  fn without_outcome(result: Result<(), Error>) -> bool {
    matches!(result, Err(Error::Failed { message, .. }) if message == "Swift ended the call without an outcome")
  }

  #[test]
  fn is_pending_until_swift_finishes_and_then_wakes() {
    let (mut call, completion) = unread();
    let count = Arc::new(Count::default());
    let waker = Waker::from(Arc::clone(&count));
    let mut context = Context::from_waker(&waker);

    assert!(Pin::new(&mut call).poll(&mut context).is_pending());
    assert_eq!(count.0.load(Ordering::SeqCst), 0);

    std::thread::spawn(move || drop(completion)).join().unwrap();

    assert_eq!(count.0.load(Ordering::SeqCst), 1);
    match Pin::new(&mut call).poll(&mut context) {
      Poll::Ready(result) => assert!(without_outcome(result)),
      Poll::Pending => panic!("the call should have finished"),
    }
  }

  #[test]
  fn blocks_on_a_call_until_swift_finishes_on_another_thread() {
    let (call, completion) = unread();
    let finisher = std::thread::spawn(move || {
      std::thread::sleep(Duration::from_millis(50));
      drop(completion);
    });

    assert!(without_outcome(call.block_on()));
    finisher.join().unwrap();
  }

  #[test]
  fn blocks_on_any_future() {
    assert_eq!(block_on(async { 1 + 1 }), 2);
    assert_eq!(std::future::ready("ready").block_on(), "ready");
  }

  #[test]
  fn skips_what_follows_when_swift_ends_without_an_outcome() {
    let (call, completion) = unread();
    let call = call.map(|()| panic!("nothing follows a missing outcome"));

    drop(completion);

    assert!(without_outcome(call.block_on()));
  }

  #[test]
  fn drops_without_waiting_when_it_borrows_nothing() {
    let (call, completion) = unread();

    drop(call);
    drop(completion);
  }

  #[test]
  fn waits_for_swift_when_a_borrowing_call_is_dropped() {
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
  fn is_send_whatever_it_returns() {
    fn sendable<F: Future + Send>(_: &F) {}

    let (call, _completion) = unread();
    let call = call.map(|()| std::rc::Rc::new(()));

    sendable(&call);
  }

  #[cfg(not(target_os = "macos"))]
  #[test]
  fn fails_off_macos() {
    let result = crate::containerization::vm::VZVirtualMachineInstance::install_rosetta().block_on();

    assert!(matches!(result, Err(Error::Unavailable { .. })), "{result:?}");
  }
}
