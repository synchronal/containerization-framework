#![cfg(feature = "integration")]

//! Containerization's configuration types, tested without a VM: kernel command
//! lines, mounts and their cloud-hypervisor disks, sockets, DNS, hosts, exit
//! statuses, resource limits, capabilities, process configurations, signals and
//! system platforms.

mod support;

use containerization_framework as cfw;
use std::collections::BTreeMap;
use std::time::Duration;
use std::time::SystemTime;
use support::strings;

#[test]
fn edit_kernel_command_line() {
  let mut command_line = cfw::containerization::vm::kernel::CommandLine::new(false, 0, Vec::new());

  command_line.add_debug().expect("debug");
  command_line.add_panic(3).expect("a panic level");
  command_line
    .set_agent_log_level(cfw::containerization::vm::kernel::LogLevel::Warning)
    .expect("a log level");

  assert_eq!(
    command_line.kernel_args,
    ["console=hvc0", "tsc=reliable", "panic=0", "debug", "panic=3"]
  );
  assert_eq!(command_line.init_args, ["--log-level", "warning"]);
}

#[test]
fn kernel_arguments() {
  let mut kernel =
    cfw::containerization::vm::Kernel::new("/vmlinux", cfw::containerization::vm::SystemPlatform::LINUX_ARM);
  kernel.command_line.init_args = strings(&["--debug"]);

  assert_eq!(kernel.kernel_args(), ["console=hvc0", "tsc=reliable", "panic=0"]);
  assert_eq!(kernel.init_args(), ["--debug"]);
}

#[test]
fn clone_mount() {
  let directory = tempfile::tempdir().expect("a temporary directory");
  let source = directory.path().join("disk.img");
  let copy = directory.path().join("copy.img");
  std::fs::write(&source, b"blocks").expect("a file");

  let mount = cfw::containerization::container::Mount::block(
    "ext4",
    source.to_str().unwrap(),
    "/data",
    cfw::containerization::container::mount::MountOptions {
      options: &["ro"],
      ..Default::default()
    },
  );
  let cloned = mount.clone_to(copy.to_str().unwrap()).expect("a copy");

  assert_eq!(std::fs::read(&copy).expect("the copy"), b"blocks");
  assert_eq!(
    cloned,
    cfw::containerization::container::Mount {
      source: copy.to_str().unwrap().to_string(),
      ..mount
    }
  );
}

#[test]
fn clone_shared_mount_subpath() {
  let directory = tempfile::tempdir().expect("a temporary directory");
  let source = directory.path().join("volume");
  std::fs::write(&source, b"volume").expect("a file");

  for (index, subpath) in [None, Some("data/cache")].into_iter().enumerate() {
    let mount = cfw::containerization::container::Mount::shared_mount(
      source.to_str().unwrap(),
      "/cache",
      cfw::containerization::container::mount::SharedMountOptions {
        subpath,
        ..Default::default()
      },
    );
    let copy = directory.path().join(format!("copy-{index}"));

    let cloned = mount.clone_to(copy.to_str().unwrap()).expect("a copy");

    assert_eq!(
      cloned.runtime_options,
      cfw::containerization::container::mount::RuntimeOptions::Shared(subpath.map(str::to_string))
    );
  }
}

#[test]
fn clone_missing_mount() {
  let mount = cfw::containerization::container::Mount::block("ext4", "/nowhere/disk.img", "/data", Default::default());

  let error = mount
    .clone_to("/nowhere/copy.img")
    .expect_err("a missing source");

  assert!(error.to_string().contains("/nowhere/disk.img"), "{error}");
}

#[test]
fn tag_hash_resolves_symlinks() {
  let directory = tempfile::tempdir().expect("a temporary directory");
  let shared = directory.path().join("shared");
  let link = directory.path().join("link");
  std::fs::create_dir(&shared).expect("a directory");
  std::os::unix::fs::symlink(&shared, &link).expect("a symlink");

  let hash = |path: &std::path::Path| {
    cfw::containerization::container::Mount::share(path.to_str().unwrap(), "/shared", Default::default())
      .tag_hash()
      .expect("a hash")
  };

  assert_eq!(hash(&shared).len(), 36);
  assert_eq!(hash(&shared), hash(&link));
}

#[test]
fn socket_configuration() {
  let socket = cfw::containerization::container::UnixSocketConfiguration::new(
    std::path::Path::new("/guest.sock"),
    std::path::Path::new("/host.sock"),
    cfw::containerization::container::unix_socket_configuration::UnixSocketConfigurationOptions {
      permissions: Some(0o600),
      direction: cfw::containerization::container::unix_socket_configuration::Direction::OutOf,
    },
  )
  .expect("a socket configuration");

  assert_eq!(socket.permissions(), Some(0o600));
  assert_eq!(
    socket.direction(),
    cfw::containerization::container::unix_socket_configuration::Direction::OutOf
  );
}

#[test]
fn shared_and_block_mounts() {
  let shared = cfw::containerization::container::Mount::shared_mount(
    "cache",
    "/cache",
    cfw::containerization::container::mount::SharedMountOptions {
      options: &["ro"],
      ..Default::default()
    },
  );

  assert_eq!(shared.r#type, "none");
  assert_eq!(shared.source, "cache");
  assert_eq!(
    shared.runtime_options,
    cfw::containerization::container::mount::RuntimeOptions::Shared(None)
  );
  assert!(!shared.is_block());
  assert!(cfw::containerization::container::Mount::block("ext4", "/disk.img", "/data", Default::default()).is_block());
}

#[test]
fn cloud_hypervisor_disk() {
  let disk = |options: &[&str], runtime_options: &[&str]| {
    cfw::containerization::container::Mount::block(
      "ext4",
      "/disk.img",
      "/data",
      cfw::containerization::container::mount::MountOptions {
        options,
        runtime_options,
      },
    )
    .ch_disk_config("vda")
    .expect("the disk config")
    .expect("a block mount is a disk")
  };

  assert_eq!(
    disk(&["ro"], &[]),
    cfw::cloud_hypervisor::device::DiskConfig {
      readonly: Some(true),
      id: Some("vda".to_string()),
      image_type: Some(cfw::cloud_hypervisor::device::ImageType::Raw),
      ..cfw::cloud_hypervisor::device::DiskConfig::new("/disk.img")
    }
  );
  assert_eq!(disk(&[], &[]).readonly, Some(false));
  assert_eq!(disk(&[], &["directio"]).direct, Some(true));
  assert_eq!(
    disk(&[], &["directio=1"]).direct,
    None,
    "only the bare flag asks for direct I/O"
  );
  assert_eq!(
    cfw::containerization::container::Mount::share("/shared", "/shared", Default::default())
      .ch_disk_config("vda")
      .expect("the disk config"),
    None,
    "a share is not a disk"
  );
}

#[test]
fn render_and_validate_dns() {
  let dns = cfw::containerization::network::DNS {
    nameservers: strings(&["1.1.1.1", "2606:4700:4700::1111"]),
    domain: Some("example.com".into()),
    search_domains: strings(&["example.com", "internal"]),
    options: strings(&["ndots:2"]),
  };

  dns.validate().expect("valid nameservers");
  assert_eq!(
    dns.resolv_conf().expect("resolv.conf"),
    "nameserver 1.1.1.1\nnameserver 2606:4700:4700::1111\ndomain example.com\nsearch example.com internal\noptions ndots:2\n"
  );

  let invalid = cfw::containerization::network::DNS {
    nameservers: strings(&["dns.example.com"]),
    ..Default::default()
  };
  let error = invalid.validate().expect_err("a hostname as a nameserver");
  assert!(error.to_string().contains("dns.example.com"), "{error}");
}

#[test]
fn render_hosts() {
  let hosts = cfw::containerization::network::Hosts {
    entries: vec![
      cfw::containerization::network::hosts::Entry::local_host_ipv4(Some("loopback")).expect("an entry"),
      cfw::containerization::network::hosts::Entry::new("192.168.64.2", &["db", "db.local"]),
    ],
    comment: Some("made by a test".into()),
  };

  assert_eq!(
    hosts.hosts_file().expect("a hosts file"),
    "# made by a test\n127.0.0.1 localhost # loopback \n192.168.64.2 db db.local\n"
  );
  assert_eq!(hosts.entries[1].rendered().expect("a line"), "192.168.64.2 db db.local");
}

#[test]
fn default_hosts_entries() {
  let entry = cfw::containerization::network::hosts::Entry::ipv6_all_routers(Some("routers")).expect("an entry");
  assert_eq!(entry.comment.as_deref(), Some("routers"));

  let entries = [
    cfw::containerization::network::hosts::Entry::local_host_ipv4(None),
    cfw::containerization::network::hosts::Entry::local_host_ipv6(None),
    cfw::containerization::network::hosts::Entry::ipv6_local_net(None),
    cfw::containerization::network::hosts::Entry::ipv6_multicast_prefix(None),
    cfw::containerization::network::hosts::Entry::ipv6_all_nodes(None),
    cfw::containerization::network::hosts::Entry::ipv6_all_routers(None),
  ]
  .into_iter()
  .collect::<Result<Vec<_>, _>>()
  .expect("entries");

  assert_eq!(entries, cfw::containerization::network::Hosts::default().entries);
}

#[test]
fn exit_status_date() {
  let before = SystemTime::now();
  let status = cfw::containerization::process::ExitStatus::new(3).expect("an exit status");

  assert_eq!(status.exit_code, 3);
  assert!(status.exited_at >= before - Duration::from_secs(1), "{status:?}");
  assert!(
    status.exited_at <= SystemTime::now() + Duration::from_secs(1),
    "{status:?}"
  );
}

#[test]
fn parse_rlimit_kind() {
  let kind = cfw::containerization::process::linux_rlimit::Kind::parse("RLIMIT_NOFILE").expect("a kind");

  assert_eq!(kind, cfw::containerization::process::linux_rlimit::Kind::OpenFiles);
  assert_eq!(kind.to_string(), "RLIMIT_NOFILE");

  let error =
    cfw::containerization::process::linux_rlimit::Kind::parse("nofile").expect_err("a name without its prefix");
  assert!(error.to_string().contains("nofile"), "{error}");
}

#[test]
fn capability_sets() {
  let chown = cfw::containerization_os::linux::CapabilityName::Chown;
  let capabilities = cfw::containerization::process::LinuxCapabilities::with_capabilities(vec![chown]);

  assert_eq!(
    capabilities,
    cfw::containerization::process::LinuxCapabilities {
      bounding: vec![chown],
      effective: vec![chown],
      permitted: vec![chown],
      ..Default::default()
    }
  );

  let all = cfw::containerization::process::LinuxCapabilities::all_capabilities();
  assert_eq!(all.ambient, cfw::containerization_os::linux::CapabilityName::ALL_CASES);
}

#[test]
fn process_from_image() {
  let config = cfw::containerization_oci::image::ImageConfig {
    user: Some("nobody".into()),
    env: Some(strings(&["PATH=/bin", "LANG=C"])),
    entrypoint: Some(strings(&["/bin/sh", "-c"])),
    cmd: Some(strings(&["echo hello"])),
    working_dir: Some("/srv".into()),
    ..Default::default()
  };

  let process =
    cfw::containerization::process::LinuxProcessConfiguration::from_image_config(&config).expect("a process");

  assert_eq!(process.arguments, ["/bin/sh", "-c", "echo hello"]);
  assert_eq!(process.environment_variables, ["PATH=/bin", "LANG=C"]);
  assert_eq!(process.working_directory, "/srv");
  assert_eq!(process.user.username, "nobody");
  assert_eq!(
    process.capabilities,
    cfw::containerization::process::LinuxCapabilities::default_oci_capabilities()
  );
}

#[test]
fn canonically_equivalent_labels() {
  let config = cfw::containerization_oci::image::ImageConfig {
    labels: Some(BTreeMap::from([
      ("caf\u{e9}".to_string(), "composed".to_string()),
      ("cafe\u{301}".to_string(), "decomposed".to_string()),
    ])),
    ..Default::default()
  };

  cfw::containerization::process::LinuxProcessConfiguration::from_image_config(&config).expect("a process");
}

#[test]
fn process_from_empty_image() {
  let process = cfw::containerization::process::LinuxProcessConfiguration::from_image_config(&Default::default())
    .expect("a process");

  assert!(process.arguments.is_empty());
  assert!(process.environment_variables.is_empty(), "Swift drops the default PATH");
  assert_eq!(process.working_directory, "/");
  assert_eq!(process.user, cfw::containerization_oci::runtime::User::default());
}

#[test]
fn process_terminal_io() {
  let (parent, _child) = cfw::containerization_os::Terminal::create(None).expect("a pty");
  let mut process = cfw::containerization::process::LinuxProcessConfiguration {
    stderr: Some(2),
    ..cfw::containerization::process::LinuxProcessConfiguration::new(&["/bin/sh"])
  };

  process.set_terminal_io(&parent).expect("a terminal");

  assert!(process.terminal);
  assert_eq!(
    process.environment_variables,
    [
      format!(
        "PATH={}",
        cfw::containerization::process::LinuxProcessConfiguration::DEFAULT_PATH
      ),
      "TERM=xterm".to_string(),
    ]
  );
  assert_eq!(process.stdin, Some(parent.handle()));
  assert_eq!(process.stdout, Some(parent.handle()));
  assert_eq!(process.stderr, Some(2), "Swift leaves stderr alone");
  assert_eq!(process.arguments, ["/bin/sh"]);
}

#[test]
fn parse_signal() {
  let parse = |name| cfw::containerization::process::Signal::parse(name, None);

  assert_eq!(
    parse("SIGTERM").expect("a name"),
    cfw::containerization::process::Signal::TERM
  );
  assert_eq!(
    parse("kill").expect("a name"),
    cfw::containerization::process::Signal::KILL
  );
  assert_eq!(
    parse("10").expect("a number"),
    cfw::containerization::process::signal::linux::USR1
  );
  assert_eq!(
    parse("RTMIN+1").expect("a real-time signal"),
    cfw::containerization::process::signal::linux::rtmin(1)
  );

  let error = parse("SIGNOPE").expect_err("an unknown signal");
  let cfw::Error::Swift { error: thrown, .. } = &error else {
    panic!("Swift should have thrown, not {error:?}");
  };
  assert_eq!(
    *thrown,
    cfw::error::SwiftError::Signal(cfw::containerization::process::SignalError::InvalidSignal(
      "SIGNOPE".to_string()
    ))
  );
  assert!(parse("65").is_err(), "a number Linux lacks");
}

#[test]
fn parse_signal_with_map() {
  let darwin = cfw::containerization::process::Signal::platform().expect("the host's signals");

  assert_eq!(
    cfw::containerization::process::Signal::parse("USR1", Some(&darwin)).expect("a name"),
    cfw::containerization::process::signal::darwin::USR1
  );
  assert!(cfw::containerization::process::Signal::parse("USR1", Some(&BTreeMap::new())).is_err());
}

#[test]
fn signal_names() {
  let linux = cfw::containerization::process::Signal::linux().expect("Linux's signals");
  assert_eq!(linux.get("STKFLT"), Some(&16));

  let platform = cfw::containerization::process::Signal::platform().expect("the host's signals");
  assert_eq!(platform.get("INFO"), Some(&29));

  assert_eq!(
    cfw::containerization::process::Signal::TERM
      .platform_name()
      .expect("a name")
      .as_deref(),
    Some("TERM")
  );
  assert_eq!(
    cfw::containerization::process::Signal::platform_name_of(1000).expect("no name"),
    None
  );
}

#[test]
fn host_signal_to_linux() {
  assert_eq!(
    cfw::containerization::process::signal::darwin::USR1
      .linux_signal()
      .expect("a signal"),
    Some(cfw::containerization::process::signal::linux::USR1)
  );
  assert_eq!(
    cfw::containerization::process::signal::darwin::INFO
      .linux_signal()
      .expect("no signal"),
    None,
    "Linux has no INFO"
  );
  assert_eq!(
    cfw::containerization::process::Signal::from(15),
    cfw::containerization::process::Signal::TERM
  );
}

#[test]
fn system_platform() {
  let platform = cfw::containerization::vm::SystemPlatform::LINUX_AMD;

  assert_eq!(platform.os.raw_value(), "linux");
  assert_eq!(platform.architecture.raw_value(), "amd64");
  assert_eq!(
    platform.oci_platform().expect("a platform"),
    support::platform("linux/amd64")
  );
}
