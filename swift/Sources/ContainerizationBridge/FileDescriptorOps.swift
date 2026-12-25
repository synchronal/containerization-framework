//===----------------------------------------------------------------------===//
// ContainerizationOS' `FileDescriptorOps`.
//
// Rust keeps ownership of every descriptor that it passes, so Swift doesn't
// close it. A descriptor that Swift opens is returned as an `Int32`, and Rust
// takes ownership. A `FilePermissions?` is passed as its raw value.
//===----------------------------------------------------------------------===//

import ContainerizationOS
import SystemPackage

func fileDescriptorOpsEntryType(fd: Int32, name: RustStr) -> CzResult {
  CzResult { absent(try FileDescriptorOps.entryType(FileDescriptor(rawValue: fd), try component(name))) }
}

func fileDescriptorOpsOpenDirectory(fd: Int32, name: RustStr) -> CzResult {
  CzResult { try FileDescriptorOps.openDirectory(FileDescriptor(rawValue: fd), try component(name)).rawValue }
}

func fileDescriptorOpsMakeDirectory(fd: Int32, name: RustStr, permissions: UInt16?) -> CzResult {
  CzResult {
    try FileDescriptorOps.makeDirectory(
      FileDescriptor(rawValue: fd),
      try component(name),
      permissions: permissions.map(FilePermissions.init(rawValue:))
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

func fileDescriptorOpsCreateFile(fd: Int32, name: RustStr, permissions: UInt16?) -> CzResult {
  CzResult {
    try FileDescriptorOps.createFile(
      FileDescriptor(rawValue: fd),
      try component(name),
      permissions: permissions.map(FilePermissions.init(rawValue:))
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

/// `body` runs on this thread, once for each entry, and returns whether it
/// failed.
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

/// `completion` runs on this thread, at most once, and returns whether it
/// failed.
func fileDescriptorOpsMkdir(
  fd: Int32,
  relativePath: RustStr,
  permissions: UInt16?,
  makeIntermediates: Bool,
  completion: RustWithDescriptor
) -> CzResult {
  let relativePath = FilePath(relativePath.toString())

  return CzResult {
    try FileDescriptorOps.mkdir(
      FileDescriptor(rawValue: fd),
      relativePath,
      permissions: permissions.map(FilePermissions.init(rawValue:)),
      makeIntermediates: makeIntermediates
    ) { directory in
      if completion.call(directory.rawValue) {
        throw BridgeError.bodyFailed
      }
    }
  }
}

/// Test only.
func fileDescriptorOpsMaximumSymlinksFollowed() -> UInt {
  UInt(FileDescriptorOps.maximumSymlinksFollowed)
}

/// Parses `name` as a single path component.
private func component(_ name: RustStr) throws -> FilePath.Component {
  let name = name.toString()
  guard let component = FilePath.Component(name) else {
    throw BridgeError.malformed("path component", name)
  }
  return component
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

  // `FileStatus`, field by field.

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

  // `FileDescriptorOps.Error`: the case and its associated values.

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

  /// The entry type of a `conflict`.
  func fileDescriptorOpsErrorEntryType() -> FileDescriptorOpsEntryType {
    guard case .conflict(let type) = taken() as FileDescriptorOps.Error else {
      preconditionFailure("Rust asks for the entry type only of a conflict")
    }
    return type.kind
  }

  /// The operation of a `systemError`.
  func fileDescriptorOpsErrorOperation() -> String {
    guard case .systemError(let operation, _) = taken() as FileDescriptorOps.Error else {
      preconditionFailure("Rust asks for the operation only of a system error")
    }
    return operation
  }

  /// The `errno` of a `systemError`.
  func fileDescriptorOpsErrorNumber() -> Int32 {
    guard case .systemError(_, let number) = taken() as FileDescriptorOps.Error else {
      preconditionFailure("Rust asks for the number only of a system error")
    }
    return number
  }
}
