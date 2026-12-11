#![cfg(feature = "integration")]

//! A pod of containers sharing one VM, and a volume.

mod support;

use cfw::task::BlockOn;
use containerization_framework as cfw;

/// Runs a `/bin/sh` script in `container`, returning its exit code and what
/// it wrote to stdout.
fn sh(pod: &cfw::containerization::container::LinuxPod, container: &str, id: &str, script: &str) -> (i32, String) {
  let script = script.to_string();

  support::container::captured(&format!("{id} in {container}"), |stdout| {
    pod
      .exec_in_container(container, id, move |process| {
        process.arguments = vec!["/bin/sh".into(), "-c".into(), script];
        process.stdout = Some(stdout);
        Ok(())
      })
      .block_on()
  })
}

#[test]
fn reads_back_the_longest_nbd_timeout() {
  let vmm = support::store::vmm();
  let volume = cfw::containerization::container::linux_pod::PodVolume {
    name: "remote".to_string(),
    source: cfw::containerization::container::linux_pod::pod_volume::Source::Nbd {
      url: "nbd://localhost:10809/remote".to_string(),
      timeout: Some(std::time::Duration::MAX),
      read_only: false,
    },
    format: "ext4".to_string(),
  };
  let configured = volume.clone();

  let pod =
    cfw::containerization::container::LinuxPod::new("cfw-test-nbd-pod", &vmm, support::vm(), move |configuration| {
      configuration.volumes = vec![configured];
      Ok(())
    })
    .expect("a pod should be made");

  assert_eq!(pod.config().volumes, [volume]);
}

#[test]
fn shares_a_host_directory_as_a_read_only_volume() {
  let directory = tempfile::tempdir().expect("a temporary directory");
  let shared = directory.path().join("shared");
  std::fs::create_dir(&shared).expect("the shared directory");
  std::fs::write(shared.join("greeting"), "hello\n").expect("the shared file");
  let vmm = support::store::vmm();
  let volume = cfw::containerization::container::linux_pod::PodVolume {
    name: "host".to_string(),
    source: cfw::containerization::container::linux_pod::pod_volume::Source::Virtiofs {
      path: shared.clone(),
      read_only: true,
    },
    format: "virtiofs".to_string(),
  };
  let configured = volume.clone();

  let pod = cfw::containerization::container::LinuxPod::new(
    "cfw-test-virtiofs-pod",
    &vmm,
    support::vm(),
    move |configuration| {
      configuration.volumes = vec![configured];
      Ok(())
    },
  )
  .expect("a pod should be made");

  assert_eq!(pod.config().volumes, [volume]);

  let rootfs = support::store::unpack(&directory.path().join("reader.ext4"));
  pod
    .add_container("reader", rootfs, |configuration| {
      support::container::keep_alive_in_pod(configuration)?;
      configuration
        .mounts
        .push(cfw::containerization::container::Mount::shared_mount(
          "host",
          "/host",
          Default::default(),
        ));
      Ok(())
    })
    .block_on()
    .expect("the reader should be added");

  pod.create().block_on().expect("the pod should create");
  pod
    .start_container("reader")
    .block_on()
    .expect("the reader should start");

  assert_eq!(
    sh(&pod, "reader", "read", "cat /host/greeting"),
    (0, "hello\n".to_string()),
    "the container sees the host's file"
  );
  assert_ne!(
    sh(&pod, "reader", "write", "echo bye > /host/greeting").0,
    0,
    "a read-only volume refuses a write"
  );

  pod
    .stop_container("reader")
    .block_on()
    .expect("the reader should stop");
  pod.stop().block_on().expect("the pod should stop");
  assert_eq!(
    std::fs::read_to_string(shared.join("greeting")).expect("the shared file"),
    "hello\n"
  );
}

/// Runs busybox `sh` scripts in the pod's VM root rather than in a container,
/// as upstream's `PodRootProcessTests` does. The VM root has no dynamic
/// loader, so busybox runs through the loader in `container`'s rootfs, and
/// `$B` runs a busybox applet.
struct RootShell {
  agent: cfw::containerization::vm::Vminitd,
  loader: String,
  busybox: String,
}

impl RootShell {
  fn new(pod: &cfw::containerization::container::LinuxPod, container: &str) -> Self {
    let rootfs = format!("/run/container/{container}/rootfs");
    Self {
      agent: pod
        .with_virtual_machine_instance(|instance| instance.dial_agent().block_on())
        .block_on()
        .expect("the pod's guest agent should answer"),
      loader: format!("{rootfs}/lib/ld-musl-aarch64.so.1"),
      busybox: format!("{rootfs}/bin/busybox"),
    }
  }

  /// Returns the script's exit code.
  fn run(
    &self,
    id: &str,
    script: &str,
    capabilities: &[cfw::containerization_os::linux::CapabilityName],
    resources: Option<cfw::containerization_oci::runtime::LinuxResources>,
  ) -> i32 {
    let process = cfw::containerization_oci::runtime::Process {
      args: support::strings(&[&self.loader, &self.busybox, "sh", "-c", script]),
      env: vec![format!("B={} {}", self.loader, self.busybox)],
      capabilities: (!capabilities.is_empty()).then(|| {
        cfw::containerization::process::LinuxCapabilities::with_capabilities(capabilities.to_vec())
          .to_oci()
          .expect("OCI capabilities")
      }),
      ..Default::default()
    };
    let spec = cfw::containerization_oci::runtime::Spec {
      process: Some(process),
      linux: resources.map(|resources| cfw::containerization_oci::runtime::Linux {
        resources: Some(resources),
        ..Default::default()
      }),
      ..Default::default()
    };

    self
      .agent
      .create_process(id, None, None, None, None, None, &spec, None)
      .block_on()
      .unwrap_or_else(|error| panic!("{id} should be created: {error}"));
    self
      .agent
      .start_process(id, None)
      .block_on()
      .unwrap_or_else(|error| panic!("{id} should start: {error}"));
    let status = self
      .agent
      .wait_process(id, None, None)
      .block_on()
      .unwrap_or_else(|error| panic!("{id} should exit: {error}"));
    self
      .agent
      .delete_process(id, None)
      .block_on()
      .unwrap_or_else(|error| panic!("{id} should be deleted: {error}"));
    status.exit_code
  }
}

#[test]
fn runs_processes_in_its_vms_root() {
  let directory = tempfile::tempdir().expect("a temporary directory");
  let vmm = support::store::vmm();
  let nameserver = "192.0.2.53";
  let pod =
    cfw::containerization::container::LinuxPod::new("cfw-test-root-pod", &vmm, support::vm(), |configuration| {
      configuration.dns = Some(cfw::containerization::network::DNS {
        nameservers: vec![nameserver.to_string()],
        ..Default::default()
      });
      Ok(())
    })
    .expect("a pod should be made");
  let rootfs = support::store::unpack(&directory.path().join("sleeper.ext4"));
  pod
    .add_container("sleeper", rootfs, support::container::keep_alive_in_pod)
    .block_on()
    .expect("the sleeper should be added");
  pod.create().block_on().expect("the pod should create");
  pod
    .start_container("sleeper")
    .block_on()
    .expect("the sleeper should start");
  let shell = RootShell::new(&pod, "sleeper");

  assert_eq!(
    shell.run(
      "root-dns",
      &format!("$B grep -qx 'nameserver {nameserver}' /etc/resolv.conf"),
      &[],
      None,
    ),
    0,
    "the VM root's resolv.conf names the pod's nameserver"
  );

  assert_eq!(
    shell.run(
      "root-namespaces",
      r#"
      c=$($B pidof sleep) || exit 10
      for n in cgroup ipc mnt pid uts net; do
        [ "$($B readlink /proc/self/ns/$n)" = "$($B readlink /proc/1/ns/$n)" ] || exit 11
      done
      [ "$($B readlink /proc/$c/ns/mnt)" != "$($B readlink /proc/self/ns/mnt)" ] || exit 12
      [ -f /proc/$c/root/etc/alpine-release ] || exit 13
      "#,
      &[cfw::containerization_os::linux::CapabilityName::SysPtrace],
      None,
    ),
    0,
    "10: no container process; 11: not in PID 1's namespaces; 12: shares the container's mount namespace; 13: can't read the container's root"
  );

  let mountpoint = "/run/root-process-probe";
  let mount = format!("$B mount -t tmpfs tmpfs {mountpoint}");
  shell
    .agent
    .mkdir(mountpoint, true, 0o755)
    .block_on()
    .expect("the agent should make the mountpoint");
  let unmounted = shell
    .agent
    .stat("/", mountpoint)
    .block_on()
    .expect("the mountpoint's metadata")
    .dev;
  assert_ne!(
    shell.run("root-unprivileged", &mount, &[], None),
    0,
    "a root process without CAP_SYS_ADMIN can't mount"
  );
  assert_eq!(
    shell.run(
      "root-privileged",
      &mount,
      &[cfw::containerization_os::linux::CapabilityName::SysAdmin],
      None,
    ),
    0,
    "a root process with CAP_SYS_ADMIN can mount"
  );
  assert_ne!(
    shell
      .agent
      .stat("/", mountpoint)
      .block_on()
      .expect("the mountpoint's metadata")
      .dev,
    unmounted,
    "the agent sees the root process's mount"
  );
  shell
    .agent
    .umount(mountpoint, 0)
    .block_on()
    .expect("the agent should unmount it");

  let limit: i64 = 64 * 1024 * 1024;
  assert_eq!(
    shell.run(
      "root-limited",
      &format!(
        r#"
        [ "$($B cat /proc/self/cgroup)" = "0::/vminitd-root/root-limited" ] || exit 10
        [ "$($B cat /sys/fs/cgroup/vminitd-root/root-limited/memory.max)" = "{limit}" ] || exit 11
        "#
      ),
      &[],
      Some(cfw::containerization_oci::runtime::LinuxResources {
        memory: Some(cfw::containerization_oci::runtime::LinuxMemory {
          limit: Some(limit),
          ..Default::default()
        }),
        ..Default::default()
      }),
    ),
    0,
    "10: not in its own cgroup; 11: the wrong memory limit"
  );

  shell
    .agent
    .close()
    .block_on()
    .expect("the agent's connection should close");
  pod.stop().block_on().expect("the pod should stop");
}

/// VZ can't add a container to a running pod, so the guest's mount table
/// shows the attached volume rather than a container that mounts it.
#[test]
fn attaches_a_volume_while_running() {
  let directory = tempfile::tempdir().expect("a temporary directory");
  let vmm = support::store::vmm();
  let tmpfs = |name: &str, size_bytes: Option<u64>| cfw::containerization::container::linux_pod::PodVolume {
    name: name.to_string(),
    source: cfw::containerization::container::linux_pod::pod_volume::Source::Tmpfs { size_bytes },
    format: "tmpfs".to_string(),
  };
  let declared = tmpfs("declared", None);
  let pod =
    cfw::containerization::container::LinuxPod::new("cfw-test-attach-pod", &vmm, support::vm(), move |configuration| {
      configuration.volumes = vec![declared];
      Ok(())
    })
    .expect("a pod should be made");
  let rootfs = support::store::unpack(&directory.path().join("sleeper.ext4"));
  pod
    .add_container("sleeper", rootfs, support::container::keep_alive_in_pod)
    .block_on()
    .expect("the sleeper should be added");

  let error = pod
    .attach_volume(tmpfs("early", None))
    .block_on()
    .expect_err("a pod that isn't created attaches nothing");
  assert!(
    error.is_code(cfw::containerization_error::Code::InvalidState),
    "{error}"
  );

  pod.create().block_on().expect("the pod should create");
  pod
    .start_container("sleeper")
    .block_on()
    .expect("the sleeper should start");
  pod
    .attach_volume(tmpfs("attached", Some(64 * 1024 * 1024)))
    .block_on()
    .expect("a running pod attaches a tmpfs volume");

  let shell = RootShell::new(&pod, "sleeper");
  assert_eq!(
    shell.run(
      "attached-mount",
      "$B grep ' /run/volumes/attached tmpfs ' /proc/mounts | $B grep -q 'size=65536k'",
      &[],
      None,
    ),
    0,
    "the guest mounts the attached tmpfs at its size"
  );
  shell
    .agent
    .close()
    .block_on()
    .expect("the agent's connection should close");

  for name in ["declared", "attached"] {
    let error = pod
      .attach_volume(tmpfs(name, None))
      .block_on()
      .expect_err("a pod refuses a volume name it has");
    assert!(
      error.is_code(cfw::containerization_error::Code::InvalidArgument),
      "{name}: {error}"
    );
  }

  let error = pod
    .attach_volume(cfw::containerization::container::linux_pod::PodVolume {
      name: "shared".to_string(),
      source: cfw::containerization::container::linux_pod::pod_volume::Source::Virtiofs {
        path: directory.path().to_path_buf(),
        read_only: true,
      },
      format: "virtiofs".to_string(),
    })
    .block_on()
    .expect_err("a virtiofs volume can't be attached to a running pod");
  assert!(error.is_code(cfw::containerization_error::Code::Unsupported), "{error}");

  pod.stop().block_on().expect("the pod should stop");
}

/// How many bytes the file at `path` takes up on the host's disk.
fn allocated_bytes(path: &std::path::Path) -> u64 {
  use std::os::unix::fs::MetadataExt;

  std::fs::metadata(path)
    .expect("the disk image's metadata")
    .blocks()
    * 512
}

#[test]
fn trims_a_disk_image_volume() {
  let directory = tempfile::tempdir().expect("a temporary directory");
  let vmm = support::store::vmm();
  let disk = directory.path().join("data.ext4");
  cfw::containerization_ext4::ext4::Formatter::new(
    &disk,
    cfw::containerization_ext4::ext4::formatter::FormatterOptions {
      min_disk_size: 256 * 1024 * 1024,
      ..Default::default()
    },
  )
  .expect("a formatter")
  .close()
  .expect("the disk image should be formatted");
  let volumes = vec![
    cfw::containerization::container::linux_pod::PodVolume {
      name: "data".to_string(),
      source: cfw::containerization::container::linux_pod::pod_volume::Source::DiskImage {
        path: disk.clone(),
        read_only: false,
      },
      format: "ext4".to_string(),
    },
    cfw::containerization::container::linux_pod::PodVolume {
      name: "scratch".to_string(),
      source: cfw::containerization::container::linux_pod::pod_volume::Source::Tmpfs { size_bytes: None },
      format: "tmpfs".to_string(),
    },
  ];
  let pod =
    cfw::containerization::container::LinuxPod::new("cfw-test-trim-pod", &vmm, support::vm(), move |configuration| {
      configuration.volumes = volumes;
      Ok(())
    })
    .expect("a pod should be made");
  let rootfs = support::store::unpack(&directory.path().join("writer.ext4"));

  // The writer writes and deletes 64 MiB and then exits, so no container is
  // running during the trim.
  pod
    .add_container("writer", rootfs, |configuration| {
      configuration.process.arguments = vec![
        "/bin/sh".to_string(),
        "-c".to_string(),
        "dd if=/dev/zero of=/data/blob bs=1M count=64 && sync && rm /data/blob && sync".to_string(),
      ];
      configuration.cpus = support::TEST_CPUS;
      configuration.memory_in_bytes = support::TEST_MEMORY_IN_BYTES;
      configuration
        .mounts
        .push(cfw::containerization::container::Mount::shared_mount(
          "data",
          "/data",
          Default::default(),
        ));
      Ok(())
    })
    .block_on()
    .expect("the writer should be added");
  pod.create().block_on().expect("the pod should create");
  pod
    .start_container("writer")
    .block_on()
    .expect("the writer should start");
  assert_eq!(
    pod
      .wait_container("writer", None)
      .block_on()
      .expect("the writer should exit")
      .exit_code,
    0
  );

  let before = allocated_bytes(&disk);
  pod
    .filesystem_operation_with_volume("data", cfw::containerization::vm::FilesystemOperation::Trim)
    .block_on()
    .expect("a disk image volume trims");
  let after = allocated_bytes(&disk);
  assert!(
    after + 4096 < before,
    "the trim should free the deleted 64 MiB, but the allocation went from {before} to {after} bytes"
  );

  // Without a container ID, the path is in the guest itself, where the pod
  // mounts its volumes under /run/volumes.
  let agent = pod
    .with_virtual_machine_instance(|instance| instance.dial_agent().block_on())
    .block_on()
    .expect("the pod's guest agent should answer");
  agent
    .filesystem_operation(
      cfw::containerization::vm::FilesystemOperation::Trim,
      "/run/volumes/data",
      None,
    )
    .block_on()
    .expect("the agent trims the volume at its mount point");
  agent
    .filesystem_operation(
      cfw::containerization::vm::FilesystemOperation::Trim,
      "run/volumes/data",
      None,
    )
    .block_on()
    .expect_err("the agent refuses a relative path without a container");
  agent
    .close()
    .block_on()
    .expect("the agent's connection should close");

  let error = pod
    .filesystem_operation_with_volume("missing", cfw::containerization::vm::FilesystemOperation::Trim)
    .block_on()
    .expect_err("a pod has no volume by that name");
  assert!(error.is_code(cfw::containerization_error::Code::NotFound), "{error}");

  let error = pod
    .filesystem_operation_with_volume("scratch", cfw::containerization::vm::FilesystemOperation::Trim)
    .block_on()
    .expect_err("Swift refuses a tmpfs volume");
  assert!(error.is_code(cfw::containerization_error::Code::Unsupported), "{error}");

  pod.stop().block_on().expect("the pod should stop");
}

#[test]
fn stops_with_nothing_running() {
  let directory = tempfile::tempdir().expect("a temporary directory");
  let vmm = support::store::vmm();
  let pod = cfw::containerization::container::LinuxPod::new("cfw-test-stop-pod", &vmm, support::vm(), |_| Ok(()))
    .expect("a pod should be made");
  let rootfs = support::store::unpack(&directory.path().join("true.ext4"));

  pod
    .stop()
    .block_on()
    .expect("a pod that was never created stops");
  pod.stop().block_on().expect("and stops again");

  pod
    .add_container("true", rootfs, |configuration| {
      configuration.process.arguments = vec!["/bin/true".to_string()];
      configuration.cpus = support::TEST_CPUS;
      configuration.memory_in_bytes = support::TEST_MEMORY_IN_BYTES;
      Ok(())
    })
    .block_on()
    .expect("the container should be added");
  pod.create().block_on().expect("the pod should create");
  pod
    .start_container("true")
    .block_on()
    .expect("the container should start");
  assert_eq!(
    pod
      .wait_container("true", None)
      .block_on()
      .expect("the container should exit")
      .exit_code,
    0
  );

  pod.stop().block_on().expect("the pod should stop");
  pod.stop().block_on().expect("a stopped pod stops again");
}

#[test]
fn resumes_a_panic_in_a_containers_configuration_on_the_callers_thread() {
  let directory = tempfile::tempdir().expect("a temporary directory");
  let vmm = support::store::vmm();
  let pod = cfw::containerization::container::LinuxPod::new("cfw-test-panic-pod", &vmm, support::vm(), |_| Ok(()))
    .expect("a pod should be made");
  let rootfs = support::store::unpack(&directory.path().join("panics.ext4"));

  let panicked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
    pod
      .add_container("panics", rootfs, |_| panic!("the configuration gave up"))
      .block_on()
  }))
  .expect_err("the closure's panic should reach the caller");

  assert_eq!(panicked.downcast_ref::<&str>(), Some(&"the configuration gave up"));
  assert!(
    pod
      .list_containers()
      .block_on()
      .expect("the pod should list its containers")
      .is_empty()
  );
}

#[test]
fn shares_a_volume_between_its_containers() {
  let directory = tempfile::tempdir().expect("a temporary directory");
  let vmm = support::store::vmm();
  let volume = cfw::containerization::container::linux_pod::PodVolume {
    name: "shared".to_string(),
    source: cfw::containerization::container::linux_pod::pod_volume::Source::Tmpfs { size_bytes: None },
    format: "tmpfs".to_string(),
  };
  let configured = volume.clone();

  let pod =
    cfw::containerization::container::LinuxPod::new("cfw-test-pod", &vmm, support::vm(), move |configuration| {
      configuration.hostname = Some("pod".to_string());
      configuration.volumes = vec![configured];
      Ok(())
    })
    .expect("a pod should be made");

  assert_eq!(pod.id(), "cfw-test-pod");
  assert_eq!(pod.vm(), support::vm());
  assert_eq!(pod.config().volumes, [volume]);
  assert_eq!(pod.config().hostname.as_deref(), Some("pod"));

  for name in ["writer", "reader"] {
    let rootfs = support::store::unpack(&directory.path().join(format!("{name}.ext4")));

    pod
      .add_container(name, rootfs, |configuration| {
        support::container::keep_alive_in_pod(configuration)?;
        configuration
          .mounts
          .push(cfw::containerization::container::Mount::shared_mount(
            "shared",
            "/shared",
            Default::default(),
          ));
        Ok(())
      })
      .block_on()
      .unwrap_or_else(|error| panic!("{name} should be added: {error}"));
  }

  pod.create().block_on().expect("the pod should create");
  pod
    .start_container("writer")
    .block_on()
    .expect("the writer should start");
  pod
    .start_container("reader")
    .block_on()
    .expect("the reader should start");

  let mut containers = pod
    .list_containers()
    .block_on()
    .expect("the pod should list its containers");
  containers.sort();
  assert_eq!(containers, ["reader", "writer"]);

  assert_eq!(sh(&pod, "writer", "write", "echo hello > /shared/greeting").0, 0);
  assert_eq!(
    sh(&pod, "reader", "read", "cat /shared/greeting"),
    (0, "hello\n".to_string()),
    "the reader sees what the writer wrote"
  );
  assert_eq!(
    sh(&pod, "reader", "hostname", "hostname"),
    (0, "pod\n".to_string()),
    "a container takes the pod's hostname"
  );

  let statistics = pod
    .statistics(cfw::containerization::container::linux_pod::StatisticsOptions {
      container_ids: Some(&["writer"]),
      categories: cfw::containerization::container::StatCategory::PROCESS,
    })
    .block_on()
    .expect("the pod should report statistics");
  let [writer] = statistics.as_slice() else {
    panic!("the pod should report the one container asked for, not {statistics:?}");
  };
  assert_eq!(writer.id, "writer");
  assert!(writer.process.is_some());

  pod
    .with_virtual_machine_instance(|instance| {
      assert_eq!(
        instance.state(),
        cfw::containerization::vm::VirtualMachineInstanceState::Running
      );
      Ok(())
    })
    .block_on()
    .expect("the pod's VM should be reachable");

  pod
    .stop_container("reader")
    .block_on()
    .expect("the reader should stop");
  pod.stop().block_on().expect("the pod should stop");
}

#[test]
fn writes_a_containers_unified_cgroup_files() {
  let directory = tempfile::tempdir().expect("a temporary directory");
  let vmm = support::store::vmm();
  let pod = cfw::containerization::container::LinuxPod::new("cfw-test-unified-pod", &vmm, support::vm(), |_| Ok(()))
    .expect("a pod should be made");
  let rootfs = support::store::unpack(&directory.path().join("unified.ext4"));

  pod
    .add_container("unified", rootfs, |configuration| {
      support::container::keep_alive_in_pod(configuration)?;
      configuration.unified = [("memory.oom.group".to_string(), "1".to_string())].into();
      Ok(())
    })
    .block_on()
    .expect("the container should be added");
  pod.create().block_on().expect("the pod should create");
  pod
    .start_container("unified")
    .block_on()
    .expect("the container should start");

  assert_eq!(
    sh(&pod, "unified", "oom-group", "cat /sys/fs/cgroup/memory.oom.group"),
    (0, "1\n".to_string())
  );

  pod.stop().block_on().expect("the pod should stop");
}
