//===----------------------------------------------------------------------===//
// ContainerizationOS: `Terminal`, `CapabilityName`, `CapabilitySet`,
// `KeychainQuery`, `Sysctl`, `ProcNetSnmp` and `File`.
//
// `CapabilityName` and `CapabilitySet` cross as their `description`s.
//===----------------------------------------------------------------------===//

import ContainerizationOS
import Foundation

/// For a unit test: `CapabilityName.allCases`' descriptions.
func capabilityNameDescriptions() -> RustVec<RustString> {
  rustStrings(CapabilityName.allCases.map(\.description))
}

/// For a unit test: `CapabilityName.allCases`' `capValue`s.
func capabilityNameCapValues() -> RustVec<UInt32> {
  rustVec(CapabilityName.allCases.map(\.capValue))
}

/// For a unit test: each `CapabilitySet`'s description, in the order of Rust's
/// `ALL`.
func capabilitySetDescriptions() -> RustVec<RustString> {
  rustStrings(
    [ContainerizationOS.CapabilitySet.bounding, .effective, .inheritable, .permitted, .ambient].map(\.description))
}

func parseCapabilityName(rawValue: RustStr) -> CzResult {
  let rawValue = rawValue.toString()

  return CzResult { try CapabilityName(rawValue: rawValue).description }
}

func parseCapabilitySet(rawValue: RustStr) -> CzResult {
  let rawValue = rawValue.toString()

  // Qualified: the bridge has a `CapabilitySet` of its own.
  return CzResult { try ContainerizationOS.CapabilitySet(rawValue: rawValue).description }
}

func newTerminal(descriptor: Int32, setInitState: Bool) -> CzResult {
  CzResult { CzTerminal(try Terminal(descriptor: descriptor, setInitState: setInitState)) }
}

func currentTerminal() -> CzResult {
  CzResult { CzTerminal(try Terminal.current) }
}

func createTerminal(hasInitialSize: Bool, width: UInt16, height: UInt16) -> CzResult {
  let initialSize = hasInitialSize ? Terminal.Size(width: width, height: height) : nil

  return CzResult { try Terminal.create(initialSize: initialSize) }
}

/// A `Terminal`.
final class CzTerminal: Sendable {
  let terminal: Terminal

  init(_ terminal: Terminal) {
    self.terminal = terminal
  }

  /// A copy of the terminal, for a call to take.
  func duplicate() -> CzTerminal {
    CzTerminal(terminal)
  }

  func handle() -> Int32 {
    terminal.handle.fileDescriptor
  }

  func write(data: RustVec<UInt8>) -> CzResult {
    let data = Data(data)

    return CzResult { try terminal.write(data) }
  }

  func size() -> CzResult {
    CzResult { try terminal.size }
  }

  func resizeFrom(pty: CzTerminal) -> CzResult {
    CzResult { try terminal.resize(from: pty.terminal) }
  }

  func resizeSize(width: UInt16, height: UInt16) -> CzResult {
    CzResult { try terminal.resize(size: Terminal.Size(width: width, height: height)) }
  }

  func resize(width: UInt16, height: UInt16) -> CzResult {
    CzResult { try terminal.resize(width: width, height: height) }
  }

  func setraw() -> CzResult {
    CzResult { try terminal.setraw() }
  }

  func enableEcho() -> CzResult {
    CzResult { try terminal.enableEcho() }
  }

  func disableEcho() -> CzResult {
    CzResult { try terminal.disableEcho() }
  }

  func close() -> CzResult {
    CzResult { try terminal.close() }
  }

  func reset() -> CzResult {
    CzResult { try terminal.reset() }
  }

  func tryReset() {
    terminal.tryReset()
  }
}

func keychainQuerySave(
  securityDomain: RustStr,
  accessGroup: RustString?,
  hostname: RustStr,
  username: RustStr,
  password: RustStr
) -> CzResult {
  let securityDomain = securityDomain.toString()
  let accessGroup = accessGroup?.toString()
  let hostname = hostname.toString()
  let username = username.toString()
  let password = password.toString()

  return CzResult {
    try KeychainQuery().save(
      securityDomain: securityDomain,
      accessGroup: accessGroup,
      hostname: hostname,
      username: username,
      password: password
    )
  }
}

func keychainQueryDelete(securityDomain: RustStr, accessGroup: RustString?, hostname: RustStr) -> CzResult {
  let securityDomain = securityDomain.toString()
  let accessGroup = accessGroup?.toString()
  let hostname = hostname.toString()

  return CzResult {
    try KeychainQuery().delete(securityDomain: securityDomain, accessGroup: accessGroup, hostname: hostname)
  }
}

func keychainQueryGet(securityDomain: RustStr, accessGroup: RustString?, hostname: RustStr) -> CzResult {
  let securityDomain = securityDomain.toString()
  let accessGroup = accessGroup?.toString()
  let hostname = hostname.toString()

  return CzResult {
    absent(try KeychainQuery().get(securityDomain: securityDomain, accessGroup: accessGroup, hostname: hostname))
  }
}

func keychainQueryList(securityDomain: RustStr, accessGroup: RustString?) -> CzResult {
  let securityDomain = securityDomain.toString()
  let accessGroup = accessGroup?.toString()

  return CzResult { try KeychainQuery().list(securityDomain: securityDomain, accessGroup: accessGroup) }
}

func keychainQueryExists(securityDomain: RustStr, accessGroup: RustString?, hostname: RustStr) -> CzResult {
  let securityDomain = securityDomain.toString()
  let accessGroup = accessGroup?.toString()
  let hostname = hostname.toString()

  return CzResult {
    try KeychainQuery().exists(securityDomain: securityDomain, accessGroup: accessGroup, hostname: hostname)
  }
}

func sysctlByName(name: RustStr) -> CzResult {
  let name = name.toString()

  return CzResult { try Sysctl.byName(name) }
}

func procNetSnmp(snmp: RustStr, netstat: RustString?, snmp6: RustString?) -> CzResult {
  let snmp = snmp.toString()
  let netstat = netstat?.toString()
  let snmp6 = snmp6?.toString()

  return CzResult { ProcNetSnmp(snmp: snmp, netstat: netstat, snmp6: snmp6) }
}

func readProcNetSnmp(pid: Int32?) -> CzResult {
  CzResult { try ProcNetSnmp.read(pid: pid) }
}

func fileInfoAt(path: RustStr) -> CzResult {
  let path = path.toString()

  return CzResult { CzFileInfo(try File.info(path)) }
}

/// A `FileInfo`.
final class CzFileInfo: Sendable {
  let info: FileInfo

  init(_ info: FileInfo) {
    self.info = info
  }

  func mode() -> UInt16 { info.mode }
  func uid() -> Int64 { Int64(info.uid) }
  func gid() -> Int64 { Int64(info.gid) }
  func dev() -> Int64 { Int64(info.dev) }
  func ino() -> Int64 { Int64(info.ino) }
  func size() -> Int64 { Int64(info.size) }
  func path() -> String { info.path }
  func isDirectory() -> Bool { info.isDirectory }
  func isPipe() -> Bool { info.isPipe }
  func isSocket() -> Bool { info.isSocket }
  func isLink() -> Bool { info.isLink }
  func isRegularFile() -> Bool { info.isRegularFile }
  func isBlock() -> Bool { info.isBlock }
  func isChar() -> Bool { info.isChar }
}

extension CzResult {
  func terminal() -> CzTerminal { taken() }
  func fileInfo() -> CzFileInfo { taken() }

  func parentTerminal() -> CzTerminal {
    CzTerminal((taken() as (parent: Terminal, child: Terminal)).parent)
  }

  func childTerminal() -> CzTerminal {
    CzTerminal((taken() as (parent: Terminal, child: Terminal)).child)
  }

  func terminalSizeWidth() -> UInt16 {
    (taken() as Terminal.Size).width
  }

  func terminalSizeHeight() -> UInt16 {
    (taken() as Terminal.Size).height
  }

  // A `KeychainQueryResult`, field by field: Rust builds its own.

  func keychainQueryResultUsername() -> String {
    (taken() as KeychainQueryResult).username
  }

  func keychainQueryResultPassword() -> String {
    (taken() as KeychainQueryResult).password
  }

  func keychainQueryResultModifiedDate() -> Double {
    (taken() as KeychainQueryResult).modifiedDate.timeIntervalSince1970
  }

  func keychainQueryResultCreatedDate() -> Double {
    (taken() as KeychainQueryResult).createdDate.timeIntervalSince1970
  }

  /// The held `ProcNetSnmp`'s `tcp`, `udp`, `icmp`, `ip`, `udp6`, `icmp6` and
  /// `ip6` counters. The last three may be `Absent`.
  func procNetSnmpCounters() -> CzResult {
    let snmp: ProcNetSnmp = taken()

    return CzResult.holding([
      snmp.tcp, snmp.udp, snmp.icmp, snmp.ip, absent(snmp.udp6), absent(snmp.icmp6), absent(snmp.ip6),
    ])
  }

  /// The held `ProcNetSnmp.Counters`' `UInt64` fields, in Swift's order.
  func procNetSnmpCountersNumbers() -> RustVec<UInt64> {
    let counters: ProcNetSnmp.Counters = taken()

    return rustVec([counters.receivedPackets, counters.transmittedPackets])
  }

  /// The held `ProcNetSnmp.Counters`' `UInt64?` fields, in Swift's order,
  /// each a `UInt64` or `Absent`.
  func procNetSnmpCountersOptionalNumbers() -> CzResult {
    let counters: ProcNetSnmp.Counters = taken()
    let numbers = [
      counters.receivedBytes, counters.transmittedBytes, counters.receivedDrops, counters.transmittedDrops,
      counters.receivedErrors, counters.transmittedErrors,
    ]

    return CzResult.holding(numbers.map { absent($0) })
  }

  /// A `Stat`'s unsigned fields, in Swift's order.
  func statUnsigned() -> RustVec<UInt64> {
    let stat: ContainerizationOS.Stat = taken()
    return rustVec([
      stat.dev, stat.ino, UInt64(stat.mode), stat.nlink, UInt64(stat.uid), UInt64(stat.gid), stat.rdev,
    ])
  }

  /// A `Stat`'s signed fields, in Swift's order, with each `TimeSpec` as its
  /// seconds and nanoseconds.
  func statSigned() -> RustVec<Int64> {
    let stat: ContainerizationOS.Stat = taken()
    return rustVec([
      stat.size, stat.blksize, stat.blocks,
      stat.atime.seconds, Int64(stat.atime.nanoseconds),
      stat.mtime.seconds, Int64(stat.mtime.nanoseconds),
      stat.ctime.seconds, Int64(stat.ctime.nanoseconds),
    ])
  }
}

/// For a unit test: `Binfmt.path`.
func binfmtPath() -> String {
  Binfmt.path
}

/// For a unit test: `Binfmt.Entry.amd64()`'s fields, in Swift's order.
func binfmtEntryAmd64() -> RustVec<RustString> {
  let entry = Binfmt.Entry.amd64()

  return rustStrings([entry.name, entry.type, entry.offset, entry.magic, entry.mask, entry.flags])
}

extension CzResult {
  // A `KeychainQuery.Error`: its case, and a list of what the case carries.

  func keychainQueryErrorKind() -> KeychainQueryErrorKind {
    switch taken() as KeychainQuery.Error {
    case .unhandledError: .UnhandledError
    case .unexpectedDataFetched: .UnexpectedDataFetched
    case .keyNotPresent: .KeyNotPresent
    case .invalidPasswordConversion: .InvalidPasswordConversion
    }
  }

  func keychainQueryErrorPayload() -> CzResult {
    switch taken() as KeychainQuery.Error {
    case .unhandledError(let status): .holding([status] as [Any])
    case .keyNotPresent(let key): .holding([key] as [Any])
    case .unexpectedDataFetched, .invalidPasswordConversion: .holding([] as [Any])
    }
  }

  func fileErrorNumber() -> Int32 {
    switch taken() as File.Error {
    case .errno(let number): number
    }
  }

  // A `CapabilityParsingError`: its case, and the value it carries.

  func capabilityParsingErrorKind() -> CapabilityParsingErrorKind {
    switch taken() as CapabilityParsingError {
    case .invalidCapabilitySet: .InvalidCapabilitySet
    case .invalidCapabilityName: .InvalidCapabilityName
    }
  }

  func capabilityParsingErrorValue() -> String {
    switch taken() as CapabilityParsingError {
    case .invalidCapabilitySet(let value), .invalidCapabilityName(let value): value
    }
  }

  func unixTypeErrorName() -> String {
    switch taken() as UnixType.Error {
    case .nameTooLong(let name): name
    }
  }

  // A `SocketError`: its case, and a list of what the case carries.

  func socketErrorKind() -> SocketErrorKind {
    switch taken() as SocketError {
    case .closed: .Closed
    case .acceptStreamExists: .AcceptStreamExists
    case .invalidOperationOnSocket: .InvalidOperationOnSocket
    case .missingBaseAddress: .MissingBaseAddress
    case .withErrno: .WithErrno
    case .invalidFileDescriptor: .InvalidFileDescriptor
    }
  }

  func socketErrorPayload() -> CzResult {
    switch taken() as SocketError {
    case .invalidOperationOnSocket(let operation): .holding([operation] as [Any])
    case .withErrno(let message, let errno): .holding([message, errno] as [Any])
    case .closed, .acceptStreamExists, .missingBaseAddress, .invalidFileDescriptor: .holding([] as [Any])
    }
  }
}
