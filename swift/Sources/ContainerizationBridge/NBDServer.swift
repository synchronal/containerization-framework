//===----------------------------------------------------------------------===//
// `NBDServer`, from ContainerizationTestSupport.
//===----------------------------------------------------------------------===//

import ContainerizationTestSupport

func nbdServer(filePath: RustStr, socketPath: RustStr) -> CzResult {
  let filePath = filePath.toString()
  let socketPath = socketPath.toString()

  return CzResult { CzNbdServer(try NBDServer(filePath: filePath, socketPath: socketPath)) }
}

func nbdServer(filePath: RustStr, port: UInt16) -> CzResult {
  let filePath = filePath.toString()

  return CzResult { CzNbdServer(try NBDServer(filePath: filePath, port: Int(port))) }
}

final class CzNbdServer: Sendable {
  let server: NBDServer

  init(_ server: NBDServer) {
    self.server = server
  }

  func url() -> String {
    server.url
  }

  func stop() {
    server.stop()
  }
}

extension CzResult {
  func nbdServer() -> CzNbdServer { taken() }
}
