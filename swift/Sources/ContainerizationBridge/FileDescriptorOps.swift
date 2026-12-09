//===----------------------------------------------------------------------===//
// ContainerizationOS: `FileDescriptorOps`.
//
// Rust passes each descriptor as its number and keeps it, so Swift wraps it
// without closing it. A descriptor Swift opens crosses back as an `Int32`,
// which Rust owns. A `FilePermissions?` crosses as a flag and its raw value.
//===----------------------------------------------------------------------===//

import ContainerizationOS
import SystemPackage

func fileDescriptorOpsEntryType(fd: Int32, name: RustStr) -> CzResult {
  CzResult { absent(try FileDescriptorOps.entryType(FileDescriptor(rawValue: fd), try component(name))) }
}

func fileDescriptorOpsOpenDirectory(fd: Int32, name: RustStr) -> CzResult {
  CzResult { try FileDescriptorOps.openDirectory(FileDescriptor(rawValue: fd), try component(name)).rawValue }
}

func fileDescriptorOpsMakeDirectory(fd: Int32, name: RustStr, hasPermissions: Bool, permissions: UInt16) -> CzResult {
  CzResult {
    try FileDescriptorOps.makeDirectory(
      FileDescriptor(rawValue: fd),
      try component(name),
      permissions: lentPermissions(hasPermissions, permissions)
    )
  }
}

func fileDescriptorOpsUnlink(fd: Int32, name: RustStr) -> CzResult {
  CzResult { try FileDescriptorOps.unlink(FileDescriptor(rawValue: fd), try component(name)) }
}

func fileDescriptorOpsStatusOf(fd: Int32) -> CzResult {
  CzResult { try FileDescriptorOps.status(of: FileDescriptor(rawValue: fd)) }
}

func fileDescriptorOpsStatus(fd: Int32, name: RustStr) -> CzResult {
  CzResult { absent(try FileDescriptorOps.status(FileDescriptor(rawValue: fd), try component(name))) }
}

func fileDescriptorOpsStatusRelativePath(fd: Int32, relativePath: RustStr, symlinks: FileDescriptorOpsSymlinkPolicy)
  -> CzResult
{
  let relativePath = FilePath(relativePath.toString())

  return CzResult {
    absent(
      try FileDescriptorOps.status(
        FileDescriptor(rawValue: fd),
        relativePath: relativePath,
        symlinks: symlinks.policy
      )
    )
  }
}

func fileDescriptorOpsOpenFile(fd: Int32, name: RustStr) -> CzResult {
  CzResult { try FileDescriptorOps.openFile(FileDescriptor(rawValue: fd), try component(name)).rawValue }
}

func fileDescriptorOpsOpenFileRelativePath(fd: Int32, relativePath: RustStr, symlinks: FileDescriptorOpsSymlinkPolicy)
  -> CzResult
{
  let relativePath = FilePath(relativePath.toString())

  return CzResult {
    try FileDescriptorOps.openFile(
      FileDescriptor(rawValue: fd),
      relativePath: relativePath,
      symlinks: symlinks.policy
    ).rawValue
  }
}

func fileDescriptorOpsCreateFile(fd: Int32, name: RustStr, hasPermissions: Bool, permissions: UInt16) -> CzResult {
  CzResult {
    try FileDescriptorOps.createFile(
      FileDescriptor(rawValue: fd),
      try component(name),
      permissions: lentPermissions(hasPermissions, permissions)
    ).rawValue
  }
}

func fileDescriptorOpsMakeSymlink(fd: Int32, name: RustStr, target: RustStr) -> CzResult {
  let target = target.toString()

  return CzResult {
    try FileDescriptorOps.makeSymlink(FileDescriptor(rawValue: fd), try component(name), target: target)
  }
}

func fileDescriptorOpsReadSymlink(fd: Int32, name: RustStr) -> CzResult {
  CzResult { try FileDescriptorOps.readSymlink(FileDescriptor(rawValue: fd), try component(name)) }
}

func fileDescriptorOpsUnlinkRecursive(fd: Int32, filename: RustStr) -> CzResult {
  CzResult { try FileDescriptorOps.unlinkRecursive(FileDescriptor(rawValue: fd), filename: try component(filename)) }
}

/// `body` runs on this thread, once for each entry, and says whether it threw.
func fileDescriptorOpsEnumerate(fd: Int32, body: RustEnumerate) -> CzResult {
  CzResult {
    try FileDescriptorOps.enumerate(FileDescriptor(rawValue: fd)) { path, type, parent in
      if body.call(path.string.intoRustString(), type.kind, parent.rawValue) {
        throw BridgeError.bodyFailed
      }
    }
  }
}

func fileDescriptorOpsGetCanonicalPath(fd: Int32) -> CzResult {
  CzResult { try FileDescriptorOps.getCanonicalPath(FileDescriptor(rawValue: fd)).string }
}

/// `completion` runs on this thread, at most once, and says whether it threw.
func fileDescriptorOpsMkdir(
  fd: Int32,
  relativePath: RustStr,
  hasPermissions: Bool,
  permissions: UInt16,
  makeIntermediates: Bool,
  completion: RustWithDescriptor
) -> CzResult {
  let relativePath = FilePath(relativePath.toString())

  return CzResult {
    try FileDescriptorOps.mkdir(
      FileDescriptor(rawValue: fd),
      relativePath,
      permissions: lentPermissions(hasPermissions, permissions),
      makeIntermediates: makeIntermediates
    ) { directory in
      if completion.call(directory.rawValue) {
        throw BridgeError.bodyFailed
      }
    }
  }
}

/// For a unit test: `FileDescriptorOps.maximumSymlinksFollowed`.
func fileDescriptorOpsMaximumSymlinksFollowed() -> UInt {
  UInt(FileDescriptorOps.maximumSymlinksFollowed)
}

/// The one path component Rust passed as `name`.
private func component(_ name: RustStr) throws -> FilePath.Component {
  let name = name.toString()
  guard let component = FilePath.Component(name) else {
    throw BridgeError.malformed("path component", name)
  }
  return component
}

/// The `FilePermissions?` Rust passed as a flag and a raw value.
private func lentPermissions(_ hasPermissions: Bool, _ permissions: UInt16) -> FilePermissions? {
  hasPermissions ? FilePermissions(rawValue: permissions) : nil
}

extension FileDescriptorOps.EntryType {
  fileprivate var kind: FileDescriptorOpsEntryType {
    switch self {
    case .regular: .Regular
    case .directory: .Directory
    case .symlink: .Symlink
    case .other: .Other
    }
  }
}

extension FileDescriptorOpsSymlinkPolicy {
  fileprivate var policy: FileDescriptorOps.SymlinkPolicy {
    switch self {
    case .Refuse: .refuse
    case .FollowBeneath: .followBeneath
    }
  }
}

extension CzResult {
  func entryType() -> FileDescriptorOpsEntryType {
    (taken() as FileDescriptorOps.EntryType).kind
  }

  // A held `FileStatus`, field by field: Rust builds its own.

  func statusType() -> FileDescriptorOpsEntryType {
    (taken() as FileDescriptorOps.FileStatus).type.kind
  }

  func statusPermissions() -> UInt16 {
    (taken() as FileDescriptorOps.FileStatus).permissions.rawValue
  }

  func statusSize() -> Int64 {
    (taken() as FileDescriptorOps.FileStatus).size
  }

  func statusUserId() -> UInt32 {
    (taken() as FileDescriptorOps.FileStatus).userID
  }

  func statusGroupId() -> UInt32 {
    (taken() as FileDescriptorOps.FileStatus).groupID
  }

  func statusModificationSeconds() -> Int64 {
    (taken() as FileDescriptorOps.FileStatus).modificationSeconds
  }

  func statusModificationNanoseconds() -> Int64 {
    Int64((taken() as FileDescriptorOps.FileStatus).modificationNanoseconds)
  }

  // A `FileDescriptorOps.Error`: its case, and what the case carries.

  func fileDescriptorOpsErrorKind() -> FileDescriptorOpsErrorKind {
    switch taken() as FileDescriptorOps.Error {
    case .invalidRelativePath: .InvalidRelativePath
    case .invalidPathComponent: .InvalidPathComponent
    case .cannotFollowSymlink: .CannotFollowSymlink
    case .notFound: .NotFound
    case .alreadyExists: .AlreadyExists
    case .conflict: .Conflict
    case .systemError: .SystemError
    }
  }

  /// A `conflict`'s entry type.
  func fileDescriptorOpsErrorEntryType() -> FileDescriptorOpsEntryType {
    guard case .conflict(let type) = taken() as FileDescriptorOps.Error else {
      preconditionFailure("Rust asks for the entry type only of a conflict")
    }
    return type.kind
  }

  /// A `systemError`'s operation.
  func fileDescriptorOpsErrorOperation() -> String {
    guard case .systemError(let operation, _) = taken() as FileDescriptorOps.Error else {
      preconditionFailure("Rust asks for the operation only of a system error")
    }
    return operation
  }

  /// A `systemError`'s `errno`.
  func fileDescriptorOpsErrorNumber() -> Int32 {
    guard case .systemError(_, let number) = taken() as FileDescriptorOps.Error else {
      preconditionFailure("Rust asks for the number only of a system error")
    }
    return number
  }
}
