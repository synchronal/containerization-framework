#![cfg(feature = "integration")]

//! `NBDServer`, serving a file over a Unix socket and over TCP.

use containerization_framework as cfw;
use std::io::Read;

/// A 1 MiB file to serve, in a temporary directory.
fn disk() -> (tempfile::TempDir, std::path::PathBuf) {
  let directory = tempfile::tempdir().expect("a temporary directory");
  let path = directory.path().join("disk.img");

  std::fs::File::create(&path)
    .and_then(|file| file.set_len(1024 * 1024))
    .expect("the disk should be made");

  (directory, path)
}

/// Reads the first eight bytes of the server's NBD handshake.
fn greeting(mut connection: impl Read) -> [u8; 8] {
  let mut magic = [0; 8];

  connection
    .read_exact(&mut magic)
    .expect("the server should greet a client");

  magic
}

#[test]
fn serve_unix_socket() {
  let (_directory, disk) = disk();
  // A Unix socket's path must fit in 104 bytes, and a path in the temporary
  // directory may be longer.
  let socket = std::path::PathBuf::from(format!("/tmp/cfw-nbd-{}.sock", std::process::id()));

  let server = cfw::containerization_test_support::NBDServer::new(&disk, &socket).expect("the server should start");

  assert_eq!(server.url(), format!("nbd+unix:///?socket={}", socket.display()));
  assert_eq!(
    greeting(std::os::unix::net::UnixStream::connect(&socket).expect("the server listens on its socket")),
    *b"NBDMAGIC"
  );

  server.stop();
  assert!(!socket.exists(), "stopping the server removes its socket");
}

#[test]
fn serve_tcp() {
  let (_directory, disk) = disk();

  let server = cfw::containerization_test_support::NBDServer::with_port(&disk, 0).expect("the server should start");
  let url = server.url();
  let port: u16 = url
    .strip_prefix("nbd://127.0.0.1:")
    .unwrap_or_else(|| panic!("a TCP server's URL: {url}"))
    .parse()
    .expect("the URL ends with a port");

  assert_ne!(port, 0, "the URL names the port the server bound");
  assert_eq!(
    greeting(std::net::TcpStream::connect(("127.0.0.1", port)).expect("the server listens on its port")),
    *b"NBDMAGIC"
  );

  server.stop();
}
