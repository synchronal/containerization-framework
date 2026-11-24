#![cfg(feature = "integration")]

//! Awaiting Swift's async calls as Rust futures, rather than blocking on them.
//!
//! These show that a future needs no particular executor, that it does
//! nothing until it is polled, that it can be awaited on another thread, and
//! that dropping one after it has started cancels Swift's call without
//! leaving what it used unusable.

mod support;

use cfw::task::BlockOn;
use containerization_framework as cfw;
use futures::FutureExt;
use support::container::Container;

#[test]
fn awaits_a_process_from_start_to_exit() {
  let booted = Container::boot("cfw-test-task-awaited");

  let code = futures::executor::block_on(async {
    let process = booted
      .container()
      .exec(
        "three",
        cfw::containerization::process::LinuxProcessConfiguration::new(&["/bin/sh", "-c", "exit 3"]),
      )
      .await?;
    process.start().await?;
    let status = process.wait(None).await?;
    process.delete().await?;

    Ok::<_, cfw::Error>(status.exit_code)
  })
  .expect("the process should run");

  assert_eq!(code, 3);
}

#[test]
fn does_nothing_until_polled() {
  let booted = Container::boot("cfw-test-task-unpolled");

  drop(booted.container().stop());

  assert_eq!(
    booted.exec("true", &["/bin/true"]),
    0,
    "a stop that was never polled shouldn't have stopped the container"
  );
}

#[test]
fn awaits_a_future_on_another_thread() {
  let booted = Container::boot("cfw-test-task-moved");
  let future = booted.container().exec(
    "true",
    cfw::containerization::process::LinuxProcessConfiguration::new(&["/bin/true"]),
  );

  let process = std::thread::scope(|scope| {
    scope
      .spawn(move || futures::executor::block_on(future))
      .join()
      .expect("the thread should finish")
  })
  .expect("the process should be made");

  assert_eq!(support::container::finish(&process, "true"), 0);
}

#[test]
fn leaves_a_process_usable_after_dropping_its_wait() {
  let booted = Container::boot("cfw-test-task-dropped-wait");
  let process = booted
    .container()
    .exec(
      "sleep",
      cfw::containerization::process::LinuxProcessConfiguration::new(&["/bin/sleep", "600"]),
    )
    .block_on()
    .expect("the process should be made");
  process
    .start()
    .block_on()
    .expect("the process should start");

  assert!(
    process.wait(None).now_or_never().is_none(),
    "a sleeping process shouldn't have exited"
  );

  process
    .kill(cfw::containerization::process::Signal::KILL)
    .block_on()
    .expect("the process should be signalled");
  let status = process
    .wait(None)
    .block_on()
    .expect("the process should be waited for again");
  let _ = process.delete().block_on();

  assert_ne!(status.exit_code, 0, "a killed process doesn't exit cleanly");
}

#[test]
fn waits_for_swift_when_a_started_create_is_dropped() {
  let name = "cfw-test-task-dropped-create";
  let store = support::store::image_store();
  let image = support::store::image(&store);
  let mut manager = support::store::manager(&store);
  let options = || cfw::containerization::container::container_manager::CreateOptions {
    rootfs_size_in_bytes: support::TEST_ROOTFS_SIZE_IN_BYTES,
    networking: false,
    vm: support::vm(),
    ..Default::default()
  };
  let _ = manager.delete(name);

  // One poll starts Swift's call, and dropping the future then waits for it,
  // so the borrow of `manager` ends only once Swift has returned.
  assert!(
    manager
      .create(name, &image, options(), support::container::keep_alive)
      .now_or_never()
      .is_none(),
    "a create shouldn't finish on its first poll"
  );
  let _ = manager.delete(name);

  let container = manager
    .create(name, &image, options(), support::container::keep_alive)
    .block_on()
    .expect("the manager should create the container again");

  assert_eq!(container.id(), name);
  manager
    .delete(name)
    .expect("the container should be deleted");
}
