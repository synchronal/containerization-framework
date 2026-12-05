//! Stand-ins for `NBDServer.swift`.

use super::CzResult;
use std::convert::Infallible;

taken!(nbd_server -> CzNbdServer);

handles!(CzNbdServer);

failing!(cz_nbd_server_new(&str, &str), cz_nbd_server_with_port(&str, u16));

uninhabited!(CzNbdServer {
  fn url() -> String;
  fn stop();
});
