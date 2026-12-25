//===----------------------------------------------------------------------===//
// ContainerizationEXT4's `EXT4.EXT4Reader`, `EXT4.Formatter` and the values
// they take and return, and Containerization's `EXT4Unpacker`.
//
// A `SuperBlock` or an `Inode` is returned as its bytes. An archive's format
// and filter are passed as their `rawValue`s.
//===----------------------------------------------------------------------===//

import Containerization
import ContainerizationArchive
import ContainerizationEXT4
import ContainerizationOCI
import Foundation
import SystemPackage

func openExt4Reader(blockDevice: RustStr) -> CzResult {
  let blockDevice = FilePath(blockDevice.toString())

  return CzResult { CzExt4Reader(try EXT4.EXT4Reader(blockDevice: blockDevice)) }
}

/// Unchecked: Rust's `Ext4Reader` isn't `Sync`, so calls never overlap.
final class CzExt4Reader: @unchecked Sendable {
  let reader: EXT4.EXT4Reader

  init(_ reader: EXT4.EXT4Reader) {
    self.reader = reader
  }

  func superBlock() -> RustVec<UInt8> {
    rustVec(memoryBytes(of: reader.superBlock))
  }

  func exists(path: RustStr, followSymlinks: Bool) -> Bool {
    reader.exists(FilePath(path.toString()), followSymlinks: followSymlinks)
  }

  /// Returns the inode number and the inode.
  func stat(path: RustStr, followSymlinks: Bool) -> CzResult {
    let path = FilePath(path.toString())

    return CzResult {
      // Rebuilt without labels to match the tuple type that `inodeNumber` and
      // `inodeBytes` cast to.
      let (number, inode) = try reader.stat(path, followSymlinks: followSymlinks)
      return (number, inode)
    }
  }

  func listDirectory(path: RustStr) -> CzResult {
    let path = FilePath(path.toString())

    return CzResult { try reader.listDirectory(path) }
  }

  func readFile(at: RustStr, offset: UInt64, count: UInt?, followSymlinks: Bool) -> CzResult {
    let at = FilePath(at.toString())

    return CzResult {
      let count = try count.map { try int($0, "count") }
      return try reader.readFile(at: at, offset: offset, count: count, followSymlinks: followSymlinks)
    }
  }

  func export(archive: RustStr) -> CzResult {
    let archive = FilePath(archive.toString())

    return CzResult { try reader.export(archive: archive) }
  }
}

func readInlineExtendedAttributes(buffer: RustVec<UInt8>) -> CzResult {
  let buffer = [UInt8](buffer)

  return CzResult { try EXT4.EXT4Reader.readInlineExtendedAttributes(from: buffer) }
}

func readBlockExtendedAttributes(buffer: RustVec<UInt8>) -> CzResult {
  let buffer = [UInt8](buffer)

  return CzResult { try EXT4.EXT4Reader.readBlockExtendedAttributes(from: buffer) }
}

func readFileXattrs(buffer: RustVec<UInt8>, start: UInt, offset: UInt) -> CzResult {
  let buffer = [UInt8](buffer)

  return CzResult {
    try EXT4.FileXattrsState.read(buffer: buffer, start: try int(start, "start"), offset: try int(offset, "offset"))
  }
}

func rootInode() -> CzResult {
  CzResult { EXT4.Inode.Root() }
}

func compressExtendedAttributeName(name: RustStr) -> CzResult {
  let name = name.toString()

  return CzResult {
    let compressed = EXT4.ExtendedAttribute.compressName(name)
    return (compressed.id, compressed.str)
  }
}

func decompressExtendedAttributeName(id: Int, suffix: RustStr) -> CzResult {
  let suffix = suffix.toString()

  return CzResult { EXT4.ExtendedAttribute.decompressName(id: id, suffix: suffix) }
}

func newExt4Formatter(devicePath: RustStr, options: RustFormatterOptions) -> CzResult {
  let devicePath = FilePath(devicePath.toString())
  var journal: EXT4.JournalConfig?
  if options.hasJournal() {
    let mode = options.hasJournalMode() ? EXT4.JournalConfig.JournalMode(options.journalMode()) : nil
    journal = EXT4.JournalConfig(size: options.journalSize(), defaultMode: mode)
  }
  let blockSize = options.blockSize()
  let minDiskSize = options.minDiskSize()

  return CzResult {
    CzExt4Formatter(
      try EXT4.Formatter(devicePath, blockSize: blockSize, minDiskSize: minDiskSize, journal: journal)
    )
  }
}

/// Returns the size and the number of items.
func scanArchiveHeaders(format: RustStr, filter: RustStr, file: RustStr) -> CzResult {
  let format = format.toString()
  let filter = filter.toString()
  let file = URL(filePath: file.toString())

  return CzResult {
    let totals = try EXT4.Formatter.scanArchiveHeaders(
      format: try archiveFormat(format),
      filter: try archiveFilter(filter),
      file: file
    )
    return (totals.size, totals.items)
  }
}

/// Unchecked: Rust's `Formatter` isn't `Sync`, so calls never overlap.
final class CzExt4Formatter: @unchecked Sendable {
  let formatter: EXT4.Formatter

  init(_ formatter: EXT4.Formatter) {
    self.formatter = formatter
  }

  func link(link: RustStr, target: RustStr) -> CzResult {
    let link = FilePath(link.toString())
    let target = FilePath(target.toString())

    return CzResult { try formatter.link(link: link, target: target) }
  }

  func unlink(path: RustStr, directoryWhiteout: Bool) -> CzResult {
    let path = FilePath(path.toString())

    return CzResult { try formatter.unlink(path: path, directoryWhiteout: directoryWhiteout) }
  }

  /// Dates are seconds since 1970. `buf` is ignored unless `hasBuf` is true,
  /// and the xattrs are ignored unless `hasXattrs` is true.
  func create(
    path: RustStr,
    link: RustString?,
    mode: UInt16,
    access: Double,
    modification: Double,
    creation: Double,
    now: Double,
    hasBuf: Bool,
    buf: RustVec<UInt8>,
    uid: UInt32?,
    gid: UInt32?,
    hasXattrs: Bool,
    xattrNames: RustVec<RustString>,
    xattrLengths: RustVec<UInt64>,
    xattrValues: RustVec<UInt8>,
    recursion: Bool
  ) -> CzResult {
    let path = FilePath(path.toString())
    let link = link.map { FilePath($0.toString()) }
    var ts = FileTimestamps(
      access: Date(timeIntervalSince1970: access),
      modification: Date(timeIntervalSince1970: modification),
      creation: Date(timeIntervalSince1970: creation)
    )
    ts.now = Date(timeIntervalSince1970: now)
    let stream = hasBuf ? InputStream(data: Data(buf)) : nil
    let xattrs = hasXattrs ? dataMap(names: xattrNames, lengths: xattrLengths, values: xattrValues) : nil

    return CzResult {
      stream?.open()
      defer { stream?.close() }

      return try formatter.create(
        path: path,
        link: link,
        mode: mode,
        ts: ts,
        buf: stream,
        uid: uid,
        gid: gid,
        xattrs: xattrs,
        recursion: recursion
      )
    }
  }

  func close() -> CzResult {
    CzResult { try formatter.close() }
  }

  /// Rust's future borrows the formatter until Swift returns, so nothing else
  /// uses it while the task runs.
  func unpack(
    source: RustStr,
    format: RustStr,
    compression: RustStr,
    progress: RustProgressHandler,
    completion: RustCompletion
  ) -> CzTask {
    // `EXT4.Formatter` isn't `Sendable`, but only the task below uses it.
    nonisolated(unsafe) let formatter = formatter
    let source = URL(filePath: source.toString())
    let format = format.toString()
    let compression = compression.toString()
    let progress = progressHandler(progress)

    return .preparing(completion) {
      let format = try archiveFormat(format)
      let filter = try archiveFilter(compression)

      return {
        try await formatter.unpack(source: source, format: format, compression: filter, progress: progress)
      }
    }
  }

  /// Rust's future borrows the formatter and the reader until Swift returns, so
  /// nothing else uses them while the task runs.
  func unpackReader(reader: CzArchiveReader, progress: RustProgressHandler, completion: RustCompletion) -> CzTask {
    // These classes aren't `Sendable`, but only the task below uses them.
    nonisolated(unsafe) let formatter = formatter
    nonisolated(unsafe) let reader = reader.reader
    let progress = progressHandler(progress)

    return .awaiting(completion) { try await formatter.unpack(reader: reader, progress: progress) }
  }
}

extension CzResult {
  func ext4Reader() -> CzExt4Reader { taken() }
  func ext4Formatter() -> CzExt4Formatter { taken() }

  func inodeNumber() -> UInt32 {
    (taken() as (EXT4.InodeNumber, EXT4.Inode)).0
  }

  /// The bytes of an `Inode`, either alone or paired with its number.
  func inodeBytes() -> RustVec<UInt8> {
    let inode = held((EXT4.InodeNumber, EXT4.Inode).self)?.1 ?? taken()
    return rustVec(memoryBytes(of: inode))
  }

  func compressedNameId() -> UInt8 {
    (taken() as (UInt8, String)).0
  }

  func compressedNameStr() -> String {
    (taken() as (UInt8, String)).1
  }

  func scannedSize() -> Int64 {
    (taken() as (Int64, Int)).0
  }

  func scannedItems() -> Int {
    (taken() as (Int64, Int)).1
  }
}

/// The in-memory representation of `value`.
private func memoryBytes<T>(of value: T) -> Data {
  withUnsafeBytes(of: value) { Data($0) }
}

func unpackExt4(
  unpacker: RustExt4Unpacker,
  image: CzImage,
  platform: RustPlatform,
  at: RustStr,
  progress: RustProgressHandler,
  completion: RustCompletion
) -> CzTask {
  // `EXT4Unpacker` isn't `Sendable`, but only the task below uses this value.
  nonisolated(unsafe) let unpacker = EXT4Unpacker(unpacker)
  let image = image.image
  let platform = Platform(platform)
  let at = URL(filePath: at.toString())
  let progress = progressHandler(progress)

  return .awaiting(completion) { try await unpacker.unpack(image, for: platform, at: at, progress: progress) }
}

// The `ext4` functions below are test only. They return Swift's values, which
// unit tests compare with Rust's copies.

func ext4FileModeFlags() -> RustVec<UInt16> {
  let flags: [EXT4.FileModeFlag] = [
    .S_IXOTH, .S_IWOTH, .S_IROTH, .S_IXGRP, .S_IWGRP, .S_IRGRP, .S_IXUSR, .S_IWUSR, .S_IRUSR, .S_ISVTX,
    .S_ISGID, .S_ISUID, .S_IFIFO, .S_IFCHR, .S_IFDIR, .S_IFBLK, .S_IFREG, .S_IFLNK, .S_IFSOCK, .TypeMask,
  ]
  return rustVec(flags.map { EXT4.Inode.Mode($0, 0) })
}

func ext4PrefixMapKeys() -> RustVec<Int> {
  rustVec(EXT4.ExtendedAttribute.prefixMap.keys.sorted())
}

func ext4PrefixMapValues() -> RustVec<RustString> {
  rustStrings(EXT4.ExtendedAttribute.prefixMap.sorted { $0.key < $1.key }.map(\.value))
}

func ext4SuperBlockMagic() -> UInt16 {
  EXT4.SuperBlockMagic
}

/// The sizes of `SuperBlock` and `Inode`, each followed by the offsets of the
/// fields that the Rust test checks.
func ext4Layout() -> RustVec<UInt64> {
  let superBlock: [PartialKeyPath<EXT4.SuperBlock>] = [
    \.magic, \.mmpBlock, \.lastErrorBlock, \.reserved, \.checksum,
  ]
  let inode: [PartialKeyPath<EXT4.Inode>] = [\.block, \.projid, \.inlineXattrs]
  let layout =
    [MemoryLayout<EXT4.SuperBlock>.size]
    + superBlock.map { MemoryLayout<EXT4.SuperBlock>.offset(of: $0) ?? -1 }
    + [MemoryLayout<EXT4.Inode>.size]
    + inode.map { MemoryLayout<EXT4.Inode>.offset(of: $0) ?? -1 }

  return rustVec(layout.map { UInt64(bitPattern: Int64($0)) })
}

func fileTimestampsFields(access: Double, modification: Double, creation: Double, now: Double) -> CzResult {
  var timestamps = FileTimestamps(
    access: Date(timeIntervalSince1970: access),
    modification: Date(timeIntervalSince1970: modification),
    creation: Date(timeIntervalSince1970: creation)
  )
  timestamps.now = Date(timeIntervalSince1970: now)

  return .holding(
    [
      timestamps.accessLo, timestamps.accessHi,
      timestamps.modificationLo, timestamps.modificationHi,
      timestamps.creationLo, timestamps.creationHi,
      timestamps.nowLo, timestamps.nowHi,
    ] as [Any]
  )
}

// Each error's case and its associated values. Unsigned integers are returned
// as `UInt64`, signed integers as `Int64`, and paths as strings.

extension CzResult {
  func ext4ErrorKind() -> EXT4ErrorKind {
    switch taken() as EXT4.Error {
    case .notFound: .NotFound
    case .couldNotReadSuperBlock: .CouldNotReadSuperBlock
    case .invalidSuperBlock: .InvalidSuperBlock
    case .deepExtentsUnimplemented: .DeepExtentsUnimplemented
    case .invalidExtents: .InvalidExtents
    case .invalidXattrEntry: .InvalidXattrEntry
    case .couldNotReadBlock: .CouldNotReadBlock
    case .invalidPathEncoding: .InvalidPathEncoding
    case .couldNotReadInode: .CouldNotReadInode
    case .couldNotReadGroup: .CouldNotReadGroup
    }
  }

  func ext4ErrorPayload() -> CzResult {
    switch taken() as EXT4.Error {
    case .notFound(let path), .invalidPathEncoding(let path): .holding([path] as [Any])
    case .couldNotReadSuperBlock(let path, let offset, let size): .holding([path, offset, Int64(size)] as [Any])
    case .couldNotReadBlock(let number), .couldNotReadInode(let number), .couldNotReadGroup(let number):
      .holding([UInt64(number)] as [Any])
    case .invalidSuperBlock, .deepExtentsUnimplemented, .invalidExtents, .invalidXattrEntry: .holding([] as [Any])
    }
  }

  func pathIOErrorKind() -> PathIOErrorKind {
    switch taken() as EXT4.PathIOError {
    case .notFound: .NotFound
    case .notAFile: .NotAFile
    case .isDirectory: .IsDirectory
    case .notADirectory: .NotADirectory
    case .symlinkLoop: .SymlinkLoop
    case .invalidPath: .InvalidPath
    }
  }

  func pathIOErrorPath() -> String {
    switch taken() as EXT4.PathIOError {
    case .notFound(let path), .notAFile(let path), .isDirectory(let path), .notADirectory(let path),
      .symlinkLoop(let path), .invalidPath(let path):
      path
    }
  }

  func formatterErrorKind() -> FormatterErrorKind {
    switch taken() as EXT4.Formatter.Error {
    case .notDirectory: .NotDirectory
    case .notFile: .NotFile
    case .notFound: .NotFound
    case .alreadyExists: .AlreadyExists
    case .unsupportedFiletype: .UnsupportedFiletype
    case .maximumLinksExceeded: .MaximumLinksExceeded
    case .fileTooBig: .FileTooBig
    case .invalidLink: .InvalidLink
    case .invalidName: .InvalidName
    case .noSpaceForTrailingDEntry: .NoSpaceForTrailingDEntry
    case .insufficientSpaceForGroupDescriptorBlocks: .InsufficientSpaceForGroupDescriptorBlocks
    case .cannotCreateHardlinksToDirTarget: .CannotCreateHardlinksToDirTarget
    case .cannotTruncateFile: .CannotTruncateFile
    case .cannotCreateSparseFile: .CannotCreateSparseFile
    case .cannotResizeFS: .CannotResizeFS
    case .internalInconsistency: .InternalInconsistency
    case .invalidBlockSize: .InvalidBlockSize
    case .journalTooSmall: .JournalTooSmall
    case .journalTooLarge: .JournalTooLarge
    }
  }

  func formatterErrorPayload() -> CzResult {
    switch taken() as EXT4.Formatter.Error {
    case .notDirectory(let path), .notFile(let path), .notFound(let path), .alreadyExists(let path),
      .maximumLinksExceeded(let path), .invalidLink(let path), .cannotCreateHardlinksToDirTarget(let path),
      .cannotTruncateFile(let path), .cannotCreateSparseFile(let path):
      .holding([path.string] as [Any])
    case .invalidName(let text), .internalInconsistency(let text): .holding([text] as [Any])
    case .fileTooBig(let size), .cannotResizeFS(let size), .journalTooSmall(let size), .journalTooLarge(let size):
      .holding([size] as [Any])
    case .invalidBlockSize(let size): .holding([UInt64(size)] as [Any])
    case .unsupportedFiletype, .noSpaceForTrailingDEntry, .insufficientSpaceForGroupDescriptorBlocks:
      .holding([] as [Any])
    }
  }

  func fileXattrsStateErrorKind() -> FileXattrsStateErrorKind {
    switch taken() as EXT4.FileXattrsState.Error {
    case .insufficientSpace: .InsufficientSpace
    case .malformedXattrBuffer: .MalformedXattrBuffer
    case .convertAsciiString: .ConvertAsciiString
    case .nonAsciiXattrName: .NonAsciiXattrName
    case .missingXAttrHeader: .MissingXAttrHeader
    case .invalidXAttr: .InvalidXAttr
    }
  }

  func fileXattrsStateErrorPayload() -> CzResult {
    switch taken() as EXT4.FileXattrsState.Error {
    case .insufficientSpace(let inode): .holding([Int64(inode)] as [Any])
    case .convertAsciiString(let text), .invalidXAttr(let text): .holding([text] as [Any])
    case .malformedXattrBuffer, .nonAsciiXattrName, .missingXAttrHeader: .holding([] as [Any])
    }
  }

  func unpackErrorKind() -> UnpackErrorKind {
    switch taken() as UnpackError {
    case .invalidName: .InvalidName
    case .circularLinks: .CircularLinks
    case .pathTraversal: .PathTraversal
    }
  }

  func unpackErrorPayload() -> CzResult {
    switch taken() as UnpackError {
    case .invalidName(let text), .pathTraversal(let text): .holding([text] as [Any])
    case .circularLinks: .holding([] as [Any])
    }
  }
}
