//===----------------------------------------------------------------------===//
// ContainerizationArchive's `ArchiveWriter`, `ArchiveReader` and `WriteEntry`,
// and `EXT4Unpacker.unpack(archive:compression:at:)`, which takes a `Filter`.
//
// Enums are passed as their `rawValue`s.
//===----------------------------------------------------------------------===//

import Containerization
import ContainerizationArchive
import Foundation
import SystemPackage

func unpackExt4Archive(
  unpacker: RustExt4Unpacker,
  archive: RustStr,
  compression: RustStr,
  at: RustStr,
  completion: RustCompletion
) -> CzTask {
  // `EXT4Unpacker` isn't `Sendable`, but only the task below uses this value.
  nonisolated(unsafe) let unpacker = EXT4Unpacker(unpacker)
  let archive = URL(filePath: archive.toString())
  let compression = compression.toString()
  let at = URL(filePath: at.toString())

  return .preparing(completion) {
    let filter = try archiveFilter(compression)

    return { try await unpacker.unpack(archive: archive, compression: filter, at: at) }
  }
}

func xattrFormatDescription(format: RustStr) -> CzResult {
  let format = format.toString()

  return CzResult { try xattrFormat(format).description }
}

/// Test only: the raw values of the enum `name`, in the order of Rust's `ALL`.
func archiveRawValues(name: RustStr) -> RustVec<RustString> {
  let name = name.toString()
  let rawValues: [String] =
    switch name {
    case "Format":
      [
        Format.ustar, .gnutar, .pax, .paxRestricted, .cpio, .cpioNewc, .zip, .shar, .sharDump, .iso9660,
        .sevenZip, .arBSD, .arGNU, .mtree, .xar,
      ].map(\.rawValue)
    case "Filter":
      [
        Filter.none, .gzip, .bzip2, .compress, .lzma, .xz, .uu, .rpm, .lzip, .lrzip, .lzop, .grzip, .lz4, .zstd,
      ].map(\.rawValue)
    case "XattrFormat":
      [Options.XattrFormat.schily, .libarchive, .all].map(\.rawValue)
    case "URLFileResourceType":
      [
        URLFileResourceType.namedPipe, .characterSpecial, .directory, .blockSpecial, .regular, .symbolicLink,
        .socket, .unknown,
      ].map(\.rawValue)
    default:
      preconditionFailure("no enum named \(name)")
    }

  return rustStrings(rawValues)
}

func archiveDefaultLocales() -> RustVec<RustString> {
  rustStrings(ArchiveWriterConfiguration.defaultLocales)
}

func archiveFormat(_ rawValue: String) throws -> Format {
  try parsedCase(rawValue, "archive format")
}

func archiveFilter(_ rawValue: String) throws -> Filter {
  try parsedCase(rawValue, "archive filter")
}

private func xattrFormat(_ rawValue: String) throws -> Options.XattrFormat {
  try parsedCase(rawValue, "extended attribute format")
}

extension ArchiveWriterConfiguration {
  init(_ configuration: RustArchiveWriterConfiguration) throws {
    let options = try list(configuration.optionsLen()) { index -> Options in
      switch configuration.optionKindAt(index) {
      case .CompressionLevel:
        return .compressionLevel(configuration.optionCompressionLevelAt(index))
      case .CompressionStore:
        return .compression(.store)
      case .CompressionDeflate:
        return .compression(.deflate)
      case .Xattrformat:
        return .xattrformat(try xattrFormat(configuration.optionXattrFormatAt(index).toString()))
      }
    }

    self.init(
      format: try archiveFormat(configuration.format().toString()),
      filter: try archiveFilter(configuration.filter().toString()),
      options: options,
      locales: strings(configuration.localesLen()) { configuration.localesAt($0) }
    )
  }
}

func newWriteEntry() -> CzResult {
  CzResult { CzWriteEntry(WriteEntry()) }
}

/// Unchecked: Rust's `WriteEntry` isn't `Sync`, so calls never overlap.
final class CzWriteEntry: @unchecked Sendable {
  let entry: WriteEntry

  init(_ entry: WriteEntry) {
    self.entry = entry
  }

  /// Another handle to the same entry, which Rust passes to a writer.
  func duplicate() -> CzWriteEntry {
    CzWriteEntry(entry)
  }

  func size() -> Int64? {
    entry.size
  }

  func setSize(size: Int64?) {
    entry.size = size
  }

  func permissions() -> UInt16 {
    entry.permissions
  }

  func setPermissions(permissions: UInt16) {
    entry.permissions = permissions
  }

  func owner() -> UInt32? {
    entry.owner
  }

  func setOwner(owner: UInt32?) {
    entry.owner = owner
  }

  func group() -> UInt32? {
    entry.group
  }

  func setGroup(group: UInt32?) {
    entry.group = group
  }

  func hardlink() -> String? {
    entry.hardlink
  }

  func setHardlink(hardlink: RustString?) {
    entry.hardlink = hardlink?.toString()
  }

  func hardlinkUtf8() -> String? {
    entry.hardlinkUtf8
  }

  func setHardlinkUtf8(hardlink: RustString?) {
    entry.hardlinkUtf8 = hardlink?.toString()
  }

  func strmode() -> String? {
    entry.strmode
  }

  func fileType() -> String {
    entry.fileType.rawValue
  }

  func setFileType(fileType: RustStr) {
    entry.fileType = URLFileResourceType(rawValue: fileType.toString())
  }

  // Dates are passed as seconds since 1970.

  func contentAccessDate() -> Double? {
    entry.contentAccessDate?.timeIntervalSince1970
  }

  func setContentAccessDate(seconds: Double?) {
    entry.contentAccessDate = seconds.map(Date.init(timeIntervalSince1970:))
  }

  func creationDate() -> Double? {
    entry.creationDate?.timeIntervalSince1970
  }

  func setCreationDate(seconds: Double?) {
    entry.creationDate = seconds.map(Date.init(timeIntervalSince1970:))
  }

  func modificationDate() -> Double? {
    entry.modificationDate?.timeIntervalSince1970
  }

  func setModificationDate(seconds: Double?) {
    entry.modificationDate = seconds.map(Date.init(timeIntervalSince1970:))
  }

  func path() -> String? {
    entry.path
  }

  func setPath(path: RustString?) {
    entry.path = path?.toString()
  }

  func pathUtf8() -> String? {
    entry.pathUtf8
  }

  func setPathUtf8(path: RustString?) {
    entry.pathUtf8 = path?.toString()
  }

  func symlinkTarget() -> String? {
    entry.symlinkTarget
  }

  func setSymlinkTarget(target: RustString?) {
    entry.symlinkTarget = target?.toString()
  }

  func xattrs() -> CzResult {
    CzResult { entry.xattrs }
  }

  func setXattrs(names: RustVec<RustString>, lengths: RustVec<UInt64>, values: RustVec<UInt8>) {
    entry.xattrs = dataMap(names: names, lengths: lengths, values: values)
  }
}

/// Builds a `[String: Data]` from its keys, the length of each value, and the
/// concatenated values.
func dataMap(names: RustVec<RustString>, lengths: RustVec<UInt64>, values: RustVec<UInt8>) -> [String: Data] {
  let values = Data(values)
  var map: [String: Data] = [:]
  var offset = values.startIndex
  for (name, length) in zip(strings(names), lengths) {
    let end = offset + Int(length)
    map[name] = values.subdata(in: offset..<end)
    offset = end
  }
  return map
}

func newArchiveWriter(configuration: RustArchiveWriterConfiguration) -> CzResult {
  CzResult { CzArchiveWriter(try ArchiveWriter(configuration: try ArchiveWriterConfiguration(configuration))) }
}

func archiveWriterWithFile(configuration: RustArchiveWriterConfiguration, file: RustStr) -> CzResult {
  let file = URL(filePath: file.toString())

  return CzResult {
    let configuration = try ArchiveWriterConfiguration(configuration)
    return CzArchiveWriter(
      try ArchiveWriter(
        format: configuration.format,
        filter: configuration.filter,
        options: configuration.options,
        locales: configuration.locales,
        file: file
      )
    )
  }
}

/// Unchecked: Rust's `ArchiveWriter` isn't `Sync`, so calls never overlap.
final class CzArchiveWriter: @unchecked Sendable {
  let writer: ArchiveWriter

  init(_ writer: ArchiveWriter) {
    self.writer = writer
  }

  func newEntry() -> CzWriteEntry {
    CzWriteEntry(WriteEntry(writer))
  }

  func open(file: RustStr) -> CzResult {
    let file = URL(filePath: file.toString())

    return CzResult { try writer.open(file: file) }
  }

  func openFileDescriptor(fileDescriptor: Int32) -> CzResult {
    CzResult { try writer.open(fileDescriptor: fileDescriptor) }
  }

  func finishEncoding() -> CzResult {
    CzResult { try writer.finishEncoding() }
  }

  func makeTransactionWriter() -> CzArchiveWriterTransaction {
    CzArchiveWriterTransaction(writer.makeTransactionWriter())
  }

  func writeEntry(entry: CzWriteEntry, hasData: Bool, data: RustVec<UInt8>) -> CzResult {
    let data = hasData ? Data(data) : nil

    return CzResult {
      if let data {
        try writer.writeEntry(entry: entry.entry, data: data)
      } else {
        try writer.writeEntry(entry: entry.entry, data: nil)
      }
      return ()
    }
  }

  func archiveDirectory(dir: RustStr) -> CzResult {
    let dir = URL(filePath: dir.toString())

    return CzResult { try writer.archiveDirectory(dir) }
  }

  func archive(paths: RustVec<RustString>, base: RustStr) -> CzResult {
    let paths = strings(paths).map { FilePath($0) }
    let base = FilePath(base.toString())

    return CzResult { try writer.archive(paths, base: base) }
  }
}

/// Unchecked: Rust's `ArchiveWriterTransaction` isn't `Sync`, so calls never
/// overlap.
final class CzArchiveWriterTransaction: @unchecked Sendable {
  let transaction: ArchiveWriterTransaction

  init(_ transaction: ArchiveWriterTransaction) {
    self.transaction = transaction
  }

  func writeHeader(entry: CzWriteEntry) -> CzResult {
    CzResult { try transaction.writeHeader(entry: entry.entry) }
  }

  func writeChunk(data: RustVec<UInt8>) -> CzResult {
    let data = Data(data)

    return CzResult { try data.withUnsafeBytes { try transaction.writeChunk(data: $0) } }
  }

  func finish() -> CzResult {
    CzResult { try transaction.finish() }
  }
}

func openArchiveReader(file: RustStr) -> CzResult {
  let file = URL(filePath: file.toString())

  return CzResult { CzArchiveReader(try ArchiveReader(file: file)) }
}

func archiveReaderWithFormat(format: RustStr, filter: RustStr, file: RustStr) -> CzResult {
  let format = format.toString()
  let filter = filter.toString()
  let file = URL(filePath: file.toString())

  return CzResult {
    CzArchiveReader(try ArchiveReader(format: try archiveFormat(format), filter: try archiveFilter(filter), file: file))
  }
}

/// The reader takes ownership of the descriptor and closes it.
func archiveReaderWithFileHandle(format: RustStr, filter: RustStr, fileHandle: Int32) -> CzResult {
  let format = format.toString()
  let filter = filter.toString()
  let fileHandle = FileHandle(fileDescriptor: fileHandle, closeOnDealloc: true)

  return CzResult {
    CzArchiveReader(
      try ArchiveReader(
        format: try archiveFormat(format),
        filter: try archiveFilter(filter),
        fileHandle: fileHandle
      )
    )
  }
}

func archiveReaderWithBundle(name: RustStr, bundle: RustVec<UInt8>, tempDirectoryBaseName: RustString?) -> CzResult {
  let name = name.toString()
  let bundle = Data(bundle)
  let tempDirectoryBaseName = tempDirectoryBaseName?.toString()

  return CzResult {
    CzArchiveReader(try ArchiveReader(name: name, bundle: bundle, tempDirectoryBaseName: tempDirectoryBaseName))
  }
}

/// Unchecked: Rust's `ArchiveReader` isn't `Sync`, so calls never overlap.
final class CzArchiveReader: @unchecked Sendable {
  let reader: ArchiveReader

  init(_ reader: ArchiveReader) {
    self.reader = reader
  }

  /// Another handle to the same reader, which Rust passes to a formatter.
  func duplicate() -> CzArchiveReader {
    CzArchiveReader(reader)
  }

  func makeIterator() -> CzArchiveIterator {
    CzArchiveIterator(reader.makeIterator())
  }

  func makeStreamingIterator() -> CzStreamingIterator {
    CzStreamingIterator(reader.makeStreamingIterator())
  }

  func throwIfStreamFailed() -> CzResult {
    CzResult { try reader.throwIfStreamFailed() }
  }

  func extractContents(to: RustStr) -> CzResult {
    let to = URL(filePath: to.toString())

    return CzResult { try reader.extractContents(to: to) }
  }

  func extractFile(path: RustStr) -> CzResult {
    let path = path.toString()

    return CzResult { try reader.extractFile(path: path) }
  }
}

/// Unchecked: Rust's iterator borrows its reader and isn't `Sync`.
final class CzArchiveIterator: @unchecked Sendable {
  var iterator: ArchiveReader.Iterator

  init(_ iterator: ArchiveReader.Iterator) {
    self.iterator = iterator
  }

  func next() -> CzResult {
    CzResult.holding(iterator.next())
  }
}

/// Unchecked: Rust's iterator borrows its reader and isn't `Sync`.
final class CzStreamingIterator: @unchecked Sendable {
  var iterator: ArchiveReader.StreamingIterator

  init(_ iterator: ArchiveReader.StreamingIterator) {
    self.iterator = iterator
  }

  func next() -> CzResult {
    CzResult.holding(iterator.next())
  }
}

/// Unchecked: Rust's entry reader borrows the `ArchiveReader` and isn't `Sync`.
final class CzArchiveEntryReader: @unchecked Sendable {
  let reader: ArchiveEntryReader

  init(_ reader: ArchiveEntryReader) {
    self.reader = reader
  }

  /// Returns the bytes read, or fails if Swift returns `-1`.
  func read(maxLength: UInt) -> CzResult {
    CzResult {
      var buffer = [UInt8](repeating: 0, count: try int(maxLength, "maximum length"))
      let count = buffer.withUnsafeMutableBufferPointer { buffer in
        guard let baseAddress = buffer.baseAddress else { return 0 }
        return reader.read(baseAddress, maxLength: buffer.count)
      }
      guard count >= 0 else {
        throw BridgeError.readFailed
      }
      return Array(buffer[..<count])
    }
  }
}

extension CzResult {
  func archiveWriter() -> CzArchiveWriter { taken() }
  func archiveReader() -> CzArchiveReader { taken() }

  // A `WriteEntry`, either alone or paired with its data or its reader.

  func writeEntry() -> CzWriteEntry {
    switch value {
    case let (entry, _) as (WriteEntry, Data): CzWriteEntry(entry)
    case let (entry, _) as (WriteEntry, ArchiveEntryReader): CzWriteEntry(entry)
    default: taken()
    }
  }

  func entryData() -> RustVec<UInt8> {
    rustVec((taken() as (WriteEntry, Data)).1)
  }

  func archiveEntryReader() -> CzArchiveEntryReader {
    CzArchiveEntryReader((taken() as (WriteEntry, ArchiveEntryReader)).1)
  }

  // `[String: Data]`: its keys, and the value for a key.

  func dataMapKeys() -> RustVec<RustString> {
    rustStrings((taken() as [String: Data]).keys)
  }

  func dataMapValue(key: RustStr) -> RustVec<UInt8> {
    rustVec((taken() as [String: Data])[key.toString()] ?? Data())
  }

  // `ArchiveError`: the case and its associated values.

  func archiveErrorKind() -> ArchiveErrorKind {
    switch taken() as ArchiveError {
    case .unableToCreateArchive: .UnableToCreateArchive
    case .noUnderlyingArchive: .NoUnderlyingArchive
    case .noArchiveInCallback: .NoArchiveInCallback
    case .noDelegateConfigured: .NoDelegateConfigured
    case .delegateFreedBeforeCallback: .DelegateFreedBeforeCallback
    case .unableToSetFormat: .UnableToSetFormat
    case .unableToAddFilter: .UnableToAddFilter
    case .unableToWriteEntryHeader: .UnableToWriteEntryHeader
    case .unableToWriteData: .UnableToWriteData
    case .unableToCloseArchive: .UnableToCloseArchive
    case .unableToOpenArchive: .UnableToOpenArchive
    case .unableToSetOption: .UnableToSetOption
    case .failedToSetLocale: .FailedToSetLocale
    case .failedToGetProperty: .FailedToGetProperty
    case .failedToDetectFilter: .FailedToDetectFilter
    case .failedToDetectFormat: .FailedToDetectFormat
    case .failedToExtractArchive: .FailedToExtractArchive
    case .failedToCreateArchive: .FailedToCreateArchive
    case .invalidBaseAddressArchiveWrite: .InvalidBaseAddressArchiveWrite
    }
  }

  /// Codes are `Int32`s, except that `unableToWriteData`'s is an `Int64`.
  /// Formats, filters and resource keys are passed as their `rawValue`s.
  func archiveErrorPayload() -> CzResult {
    switch taken() as ArchiveError {
    case .unableToSetFormat(let code, let format): .holding([code, format.rawValue] as [Any])
    case .unableToAddFilter(let code, let filter): .holding([code, filter.rawValue] as [Any])
    case .unableToWriteEntryHeader(let code), .unableToCloseArchive(let code), .unableToOpenArchive(let code),
      .unableToSetOption(let code):
      .holding([code] as [Any])
    case .unableToWriteData(let code): .holding([Int64(code)] as [Any])
    case .failedToSetLocale(let locales): .holding([locales] as [Any])
    case .failedToGetProperty(let path, let key): .holding([path, key.rawValue] as [Any])
    case .failedToExtractArchive(let reason), .failedToCreateArchive(let reason): .holding([reason] as [Any])
    case .unableToCreateArchive, .noUnderlyingArchive, .noArchiveInCallback, .noDelegateConfigured,
      .delegateFreedBeforeCallback, .failedToDetectFilter, .failedToDetectFormat, .invalidBaseAddressArchiveWrite:
      .holding([] as [Any])
    }
  }

  // `LibArchiveError`, field by field.

  func libArchiveErrorSource() -> CzResult {
    .holding((taken() as LibArchiveError).source)
  }

  func libArchiveErrorDescription() -> String {
    (taken() as LibArchiveError).description
  }
}
