#![cfg(feature = "integration")]

//! ContainerizationOS: `Terminal`, `CapabilityName`, `CapabilitySet`,
//! `KeychainQuery`, `Sysctl`, `ProcNetSnmp` and `File`.

use containerization_framework as cfw;
use std::io::IsTerminal;
use std::io::Read;
use std::mem::ManuallyDrop;
use std::os::fd::FromRawFd;
use std::os::unix::fs::MetadataExt;
use std::os::unix::fs::PermissionsExt;

const SECURITY_DOMAIN: &str = "dev.reflective.containerization-framework.tests.os";

#[test]
fn parses_capability_names_as_swift_does() {
  let parse = cfw::containerization_os::linux::CapabilityName::parse;

  assert_eq!(
    parse("CAP_CHOWN").expect("a full name"),
    cfw::containerization_os::linux::CapabilityName::Chown
  );
  assert_eq!(
    parse("net_raw").expect("a name without its prefix"),
    cfw::containerization_os::linux::CapabilityName::NetRaw
  );
  assert_eq!(
    parse("cap_sys_admin").expect("a lowercase name"),
    cfw::containerization_os::linux::CapabilityName::SysAdmin
  );

  let error = parse("CAP_NOPE").expect_err("an unknown name");
  let cfw::Error::Swift { error: thrown, .. } = &error else {
    panic!("Swift should have thrown, not {error:?}");
  };
  assert_eq!(
    *thrown,
    cfw::error::SwiftError::CapabilityParsing(
      cfw::containerization_os::linux::CapabilityParsingError::InvalidCapabilityName("CAP_NOPE".to_string())
    )
  );
}

#[test]
fn describes_capability_names() {
  let name = cfw::containerization_os::linux::CapabilityName::CheckpointRestore;

  assert_eq!(name.to_string(), "CAP_CHECKPOINT_RESTORE");
  assert_eq!(name.cap_value(), 40);
  assert_eq!(cfw::containerization_os::linux::CapabilityName::ALL_CASES.len(), 41);
}

#[test]
fn parses_capability_sets_as_swift_does() {
  let parse = cfw::containerization_os::linux::CapabilitySet::parse;

  assert_eq!(
    parse("BOUNDING").expect("an uppercase set"),
    cfw::containerization_os::linux::CapabilitySet::Bounding
  );
  assert_eq!(
    parse("ambient").expect("a lowercase set"),
    cfw::containerization_os::linux::CapabilitySet::Ambient
  );
  assert_eq!(
    cfw::containerization_os::linux::CapabilitySet::Permitted.to_string(),
    "permitted"
  );

  let error = parse("everything").expect_err("an unknown set");
  let cfw::Error::Swift { error: thrown, .. } = &error else {
    panic!("Swift should have thrown, not {error:?}");
  };
  assert_eq!(
    *thrown,
    cfw::error::SwiftError::CapabilityParsing(
      cfw::containerization_os::linux::CapabilityParsingError::InvalidCapabilitySet("everything".to_string())
    )
  );
}

#[test]
fn creates_a_pty_of_the_size_asked_for() {
  let (parent, child) = cfw::containerization_os::Terminal::create(Some(cfw::containerization_os::terminal::Size {
    width: 80,
    height: 24,
  }))
  .expect("a pty");

  assert_eq!(
    child.size().expect("the child's size"),
    cfw::containerization_os::terminal::Size { width: 80, height: 24 }
  );

  parent.close().expect("the parent should close");
  child.close().expect("the child should close");
}

#[test]
fn creates_a_pty_of_swifts_default_size() {
  let (parent, child) = cfw::containerization_os::Terminal::create(None).expect("a pty");

  assert_eq!(
    child.size().expect("the child's size"),
    cfw::containerization_os::terminal::Size { width: 120, height: 40 }
  );

  parent.close().expect("the parent should close");
  child.close().expect("the child should close");
}

#[test]
fn resizes_a_pty() {
  let (parent, child) = cfw::containerization_os::Terminal::create(None).expect("a pty");
  let (other_parent, other_child) =
    cfw::containerization_os::Terminal::create(Some(cfw::containerization_os::terminal::Size {
      width: 33,
      height: 11,
    }))
    .expect("another pty");

  parent
    .resize(cfw::containerization_os::terminal::Size { width: 100, height: 30 })
    .expect("a resize to a size");
  let resized = child.size().expect("the size after a resize");
  parent
    .resize_width_height(90, 20)
    .expect("a resize to a width and height");
  let resized_to_width_and_height = child.size().expect("the size after a width and height");
  child
    .resize_from(&other_child)
    .expect("a resize from another pty");
  let resized_from = child.size().expect("the size after resizing from another");

  for terminal in [parent, child, other_parent, other_child] {
    terminal.close().expect("the terminal should close");
  }
  assert_eq!(
    resized,
    cfw::containerization_os::terminal::Size { width: 100, height: 30 }
  );
  assert_eq!(
    resized_to_width_and_height,
    cfw::containerization_os::terminal::Size { width: 90, height: 20 }
  );
  assert_eq!(
    resized_from,
    cfw::containerization_os::terminal::Size { width: 33, height: 11 }
  );
}

#[test]
fn writes_to_a_pty() {
  let (parent, child) = cfw::containerization_os::Terminal::create(None).expect("a pty");

  parent.write(b"hello\n").expect("a write to the parent");
  // The terminal owns the descriptor and closes it, so the file must not.
  let mut reader = ManuallyDrop::new(unsafe { std::fs::File::from_raw_fd(child.handle()) });
  let mut line = [0; 6];
  reader.read_exact(&mut line).expect("the line on the child");

  parent.close().expect("the parent should close");
  child.close().expect("the child should close");
  assert_eq!(&line, b"hello\n");
}

/// The echo and canonical-mode flags of the terminal on `descriptor`.
fn echo_and_canonical(descriptor: i32) -> libc::tcflag_t {
  let mut attributes = std::mem::MaybeUninit::<libc::termios>::uninit();
  // SAFETY: `tcgetattr` fills the struct when it returns 0.
  let returned = unsafe { libc::tcgetattr(descriptor, attributes.as_mut_ptr()) };
  assert_eq!(returned, 0, "{}", std::io::Error::last_os_error());

  unsafe { attributes.assume_init() }.c_lflag & (libc::ECHO | libc::ICANON)
}

#[test]
fn changes_and_resets_a_ptys_modes() {
  let (parent, child) = cfw::containerization_os::Terminal::create(None).expect("a pty");
  let terminal = cfw::containerization_os::Terminal::new(child.handle(), true).expect("a terminal on the child");
  let modes = || echo_and_canonical(child.handle());

  assert_eq!(modes(), libc::ECHO | libc::ICANON, "a new pty echoes and edits lines");
  terminal.setraw().expect("raw mode");
  assert_eq!(modes(), 0, "raw mode neither echoes nor edits lines");
  terminal.reset().expect("a reset to the initial state");
  assert_eq!(modes(), libc::ECHO | libc::ICANON);
  terminal.disable_echo().expect("echo off");
  assert_eq!(modes(), libc::ICANON, "only echo is off");
  terminal.reset().expect("a reset to the initial state");
  terminal.enable_echo().expect("Swift's enableEcho");
  assert_eq!(modes(), 0, "Swift's enableEcho turns echo and line editing off");
  terminal.try_reset();
  assert_eq!(modes(), libc::ECHO | libc::ICANON);
  assert_eq!(terminal.handle(), child.handle());
  assert_eq!(terminal.clone().handle(), child.handle());

  parent.close().expect("the parent should close");
  child.close().expect("the child should close");
  assert!(terminal.size().is_err(), "the closed descriptor has no size");
}

#[test]
fn needs_a_pty_to_save_its_state() {
  let directory = tempfile::tempdir().expect("a temporary directory");
  let file = std::fs::File::create(directory.path().join("plain")).expect("a file");
  let descriptor = std::os::fd::AsRawFd::as_raw_fd(&file);

  assert!(cfw::containerization_os::Terminal::new(descriptor, true).is_err());
  assert!(cfw::containerization_os::Terminal::new(descriptor, false).is_ok());
}

#[test]
fn finds_the_current_terminal_on_stdio() {
  let on_a_terminal =
    std::io::stderr().is_terminal() || std::io::stdout().is_terminal() || std::io::stdin().is_terminal();

  assert_eq!(cfw::containerization_os::Terminal::current().is_ok(), on_a_terminal);
}

#[test]
fn reads_sysctls_by_name() {
  let memory = cfw::containerization_os::sysctl::by_name("hw.memsize").expect("the host's memory");

  assert!(memory > 0, "{memory}");
  assert!(cfw::containerization_os::sysctl::by_name("no.such.sysctl").is_err());
}

#[test]
fn parses_network_protocol_counters() {
  let snmp = "Ip: Forwarding InReceives InHdrErrors InAddrErrors InUnknownProtos InDiscards OutRequests OutDiscards OutNoRoutes FragFails\n\
              Ip: 1 100 1 2 3 4 90 5 6 7\n\
              Icmp: InMsgs InErrors OutMsgs OutErrors\n\
              Icmp: 10 1 9 2\n\
              Tcp: RtoAlgorithm MaxConn InSegs OutSegs InErrs\n\
              Tcp: 1 -1 600 500 3\n\
              Udp: InDatagrams NoPorts InErrors OutDatagrams RcvbufErrors SndbufErrors\n\
              Udp: 300 1 5 250 2 4\n";
  let netstat = "IpExt: InNoRoutes InOctets OutOctets\nIpExt: 8 4000 3000\n";
  let snmp6 = "Ip6InReceives 50\nIp6InOctets 1000\nIp6OutRequests 40\nUdp6InDatagrams 60\nIcmp6InMsgs 6\n";

  let counters = cfw::containerization_os::linux::ProcNetSnmp::new(
    snmp,
    cfw::containerization_os::linux::proc_net_snmp::ProcNetSnmpOptions {
      netstat: Some(netstat),
      snmp6: Some(snmp6),
    },
  )
  .expect("the counters should parse");

  assert_eq!(
    counters.udp,
    cfw::containerization_os::linux::proc_net_snmp::Counters {
      received_packets: 300,
      transmitted_packets: 250,
      received_bytes: None,
      transmitted_bytes: None,
      received_drops: Some(3),
      transmitted_drops: Some(4),
      received_errors: Some(3),
      transmitted_errors: None,
    },
    "UDP's receive errors leave out the buffer errors it counts as drops"
  );
  assert_eq!(counters.tcp.received_packets, 600);
  assert_eq!(counters.icmp.received_drops, None, "ICMP has no drop counter");
  assert_eq!(counters.ip.received_bytes, Some(4000));
  assert_eq!(counters.ip.received_drops, Some(12));
  let ip6 = counters.ip6.expect("snmp6 was given");
  assert_eq!((ip6.received_packets, ip6.received_bytes), (50, Some(1000)));
  assert_eq!(counters.udp6.expect("snmp6 was given").received_packets, 60);

  let without_ipv6 =
    cfw::containerization_os::linux::ProcNetSnmp::new(snmp, Default::default()).expect("the counters should parse");
  assert_eq!(without_ipv6.ip6, None);
  assert_eq!(
    without_ipv6.ip.received_bytes,
    Some(0),
    "Swift reads IP's bytes as zero without netstat"
  );
}

#[test]
fn reads_no_network_protocol_counters_on_a_host_without_proc() {
  assert!(cfw::containerization_os::linux::ProcNetSnmp::read(None).is_err());
}

#[test]
fn reads_file_info() {
  let directory = tempfile::tempdir().expect("a temporary directory");
  let path = directory.path().join("file");
  std::fs::write(&path, b"hello").expect("a file");
  std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o640)).expect("its permissions");
  let metadata = std::fs::metadata(&path).expect("its metadata");

  let info = cfw::containerization_os::file::info(&path).expect("the file's info");

  assert_eq!(info.path(), path.display().to_string());
  assert_eq!(info.size(), 5);
  assert_eq!(info.mode() & 0o777, 0o640);
  assert_eq!(info.uid(), i64::from(metadata.uid()));
  assert_eq!(info.gid(), i64::from(metadata.gid()));
  assert_eq!(info.ino(), metadata.ino() as i64);
  assert_eq!(info.dev(), metadata.dev() as i64);
  assert!(info.is_regular_file());
  assert!(!info.is_directory());
  assert!(!info.is_link());
  assert!(!info.is_pipe());
  assert!(!info.is_socket());
  assert!(!info.is_block());
  assert!(!info.is_char());
}

#[test]
fn reads_file_info_without_following_symlinks() {
  let directory = tempfile::tempdir().expect("a temporary directory");
  std::fs::write(directory.path().join("file"), b"hello").expect("a file");
  std::os::unix::fs::symlink("file", directory.path().join("link")).expect("a symlink");

  let link = cfw::containerization_os::file::info(&directory.path().join("link")).expect("the link's info");
  let dir = cfw::containerization_os::file::info(directory.path()).expect("the directory's info");
  let null = cfw::containerization_os::file::info(std::path::Path::new("/dev/null")).expect("/dev/null's info");

  assert!(link.is_link());
  assert!(!link.is_regular_file());
  assert!(dir.is_directory());
  assert!(null.is_char());
  assert!(cfw::containerization_os::file::info(&directory.path().join("missing")).is_err());
}

/// Writes to the login keychain, under a domain of its own, and removes what
/// it wrote.
#[test]
fn saves_gets_lists_and_deletes_keychain_entries() {
  let query = cfw::containerization_os::keychain::KeychainQuery::new();
  let hostname = "os.example.test";

  query
    .save(SECURITY_DOMAIN, None, hostname, "user", "password")
    .expect("the entry should save");
  let exists = query.exists(SECURITY_DOMAIN, None, hostname);
  let got = query.get(SECURITY_DOMAIN, None, hostname);
  let listed = query.list(SECURITY_DOMAIN, None);
  query
    .delete(SECURITY_DOMAIN, None, hostname)
    .expect("the entry should delete");

  assert!(exists.expect("whether the entry exists"));
  let got = got.expect("the entry").expect("a saved entry");
  assert_eq!(got.username, "user");
  assert_eq!(got.password, "password");
  assert!(got.created_date <= got.modified_date, "{got:?}");
  assert!(!format!("{got:?}").contains("password\""), "{got:?}");
  let listed = listed.expect("the saved entries");
  assert_eq!(
    listed
      .iter()
      .map(|info| info.hostname.as_str())
      .collect::<Vec<_>>(),
    [hostname]
  );
  assert!(
    !query
      .exists(SECURITY_DOMAIN, None, hostname)
      .expect("whether the deleted entry exists")
  );
  assert!(
    query
      .get(SECURITY_DOMAIN, None, hostname)
      .expect("the deleted entry")
      .is_none()
  );
  query
    .delete(SECURITY_DOMAIN, None, hostname)
    .expect("deleting a missing entry succeeds");
}
