//===----------------------------------------------------------------------===//
// `ImageStore`, `Image`, `InitImage` and `KernelImage`, from Containerization.
//===----------------------------------------------------------------------===//

import Containerization
import Foundation

import struct ContainerizationOCI.Platform

func openImageStore(path: RustStr) -> CzResult {
  let path = URL(filePath: path.toString())

  return CzResult { CzImageStore(try ImageStore(path: path)) }
}

func defaultImageStore() -> CzResult {
  CzResult { CzImageStore(ImageStore.default) }
}

// The calls that take a content store are methods on it, because swift-bridge
// can't pass a borrowed Swift type as an argument.
extension CzLocalContentStore {
  func imageStore(path: RustStr) -> CzResult {
    let path = URL(filePath: path.toString())
    let store = store

    return CzResult { CzImageStore(try ImageStore(path: path, contentStore: store)) }
  }

  func image(description: RustImageDescription) -> CzImage {
    CzImage(Image(description: Image.Description(description), contentStore: store))
  }
}

final class CzImageStore: Sendable {
  let store: ImageStore

  init(_ store: ImageStore) {
    self.store = store
  }

  func path() -> String {
    store.path.path(percentEncoded: false)
  }

  func get(reference: RustStr, pull: Bool, completion: RustCompletion) -> CzTask {
    let reference = reference.toString()

    return .awaiting(completion) { CzImage(try await self.store.get(reference: reference, pull: pull)) }
  }

  /// Holds a `CzImage`, or `Absent` for `nil`.
  func getOrNil(reference: RustStr, completion: RustCompletion) -> CzTask {
    let reference = reference.toString()

    return .awaiting(completion) { absent(try await self.store.getOrNil(reference: reference).map(CzImage.init)) }
  }

  func list(completion: RustCompletion) -> CzTask {
    .awaiting(completion) { CzImages(try await self.store.list()) }
  }

  func delete(reference: RustStr, performCleanup: Bool, completion: RustCompletion) -> CzTask {
    let reference = reference.toString()

    return .awaiting(completion) {
      try await self.store.delete(reference: reference, performCleanup: performCleanup)
    }
  }

  func tag(existing: RustStr, new: RustStr, completion: RustCompletion) -> CzTask {
    let existing = existing.toString()
    let new = new.toString()

    return .awaiting(completion) { CzImage(try await self.store.tag(existing: existing, new: new)) }
  }

  func pull(
    reference: RustStr,
    hasPlatform: Bool,
    platform: RustPlatform,
    insecure: Bool,
    auth: CzAuthentication,
    progress: RustProgressHandler,
    maxConcurrentDownloads: UInt,
    completion: RustCompletion
  ) -> CzTask {
    let reference = reference.toString()
    let platform = hasPlatform ? Platform(platform) : nil
    let auth = auth.authentication
    let progress = progressHandler(progress)
    let store = store

    return .preparing(completion) {
      let maxConcurrentDownloads = try int(maxConcurrentDownloads, "maximum concurrent downloads")

      return {
        CzImage(
          try await store.pull(
            reference: reference,
            platform: platform,
            insecure: insecure,
            auth: auth,
            progress: progress,
            maxConcurrentDownloads: maxConcurrentDownloads
          )
        )
      }
    }
  }

  /// Holds a `[Platform]`.
  func platforms(reference: RustStr, insecure: Bool, auth: CzAuthentication, completion: RustCompletion) -> CzTask {
    let reference = reference.toString()
    let auth = auth.authentication

    return .awaiting(completion) {
      try await self.store.platforms(reference: reference, insecure: insecure, auth: auth)
    }
  }

  func push(
    reference: RustStr,
    hasPlatform: Bool,
    platform: RustPlatform,
    insecure: Bool,
    auth: CzAuthentication,
    progress: RustProgressHandler,
    completion: RustCompletion
  ) -> CzTask {
    let reference = reference.toString()
    let platform = hasPlatform ? Platform(platform) : nil
    let auth = auth.authentication
    let progress = progressHandler(progress)

    return .awaiting(completion) {
      try await self.store.push(
        reference: reference, platform: platform, insecure: insecure, auth: auth, progress: progress)
    }
  }

  func pushReferences(
    references: RustVec<RustString>,
    hasPlatform: Bool,
    platform: RustPlatform,
    insecure: Bool,
    auth: CzAuthentication,
    maxConcurrentUploads: UInt,
    progress: RustProgressHandler,
    completion: RustCompletion
  ) -> CzTask {
    let references = strings(references)
    let platform = hasPlatform ? Platform(platform) : nil
    let auth = auth.authentication
    let progress = progressHandler(progress)
    let store = store

    return .preparing(completion) {
      let maxConcurrentUploads = try int(maxConcurrentUploads, "maximum concurrent uploads")

      return {
        try await store.push(
          references: references,
          platform: platform,
          insecure: insecure,
          auth: auth,
          maxConcurrentUploads: maxConcurrentUploads,
          progress: progress
        )
      }
    }
  }

  func getInitImage(
    reference: RustStr,
    auth: CzAuthentication,
    progress: RustProgressHandler,
    completion: RustCompletion
  ) -> CzTask {
    let reference = reference.toString()
    let auth = auth.authentication
    let progress = progressHandler(progress)

    return .awaiting(completion) {
      CzInitImage(try await self.store.getInitImage(reference: reference, auth: auth, progress: progress))
    }
  }

  func save(
    references: RustVec<RustString>,
    out: RustStr,
    hasPlatform: Bool,
    platform: RustPlatform,
    completion: RustCompletion
  ) -> CzTask {
    let references = strings(references)
    let out = URL(filePath: out.toString())
    let platform = hasPlatform ? Platform(platform) : nil

    return .awaiting(completion) { try await self.store.save(references: references, out: out, platform: platform) }
  }

  func cleanUpOrphanedBlobs(completion: RustCompletion) -> CzTask {
    .awaiting(completion) {
      // Rebuilt without its labels, as the exact `([String], UInt64)` of a
      // content store's delete, which `strings` and `number` cast to.
      let (deleted, freed) = try await self.store.cleanUpOrphanedBlobs()
      return (deleted, freed)
    }
  }

  func calculateOrphanedBlobsSize(completion: RustCompletion) -> CzTask {
    .awaiting(completion) { try await self.store.calculateOrphanedBlobsSize() }
  }

  func create(description: RustImageDescription, completion: RustCompletion) -> CzTask {
    let description = Image.Description(description)

    return .awaiting(completion) { CzImage(try await self.store.create(description: description)) }
  }

  func load(from: RustStr, progress: RustProgressHandler, completion: RustCompletion) -> CzTask {
    let directory = URL(filePath: from.toString())
    let progress = progressHandler(progress)

    return .awaiting(completion) { CzImages(try await self.store.load(from: directory, progress: progress)) }
  }

  /// `load(from:as:platform:progress:)`, with the platform as in `save`.
  func loadAs(
    from: RustStr,
    reference: RustStr,
    hasPlatform: Bool,
    platform: RustPlatform,
    progress: RustProgressHandler,
    completion: RustCompletion
  ) -> CzTask {
    let directory = URL(filePath: from.toString())
    let reference = reference.toString()
    let platform = hasPlatform ? Platform(platform) : nil
    let progress = progressHandler(progress)

    return .awaiting(completion) {
      CzImage(try await self.store.load(from: directory, as: reference, platform: platform, progress: progress))
    }
  }

  func createInitImage(
    reference: RustStr,
    rootfs: RustStr,
    platform: RustPlatform,
    labelKeys: RustVec<RustString>,
    labelValues: RustVec<RustString>,
    contentStore: CzLocalContentStore,
    completion: RustCompletion
  ) -> CzTask {
    let reference = reference.toString()
    let rootfs = URL(filePath: rootfs.toString())
    let platform = Platform(platform)
    let labels = dictionary(labelKeys, labelValues)
    let contentStore = contentStore.store

    return .awaiting(completion) {
      CzInitImage(
        try await InitImage.create(
          reference: reference,
          rootfs: rootfs,
          platform: platform,
          labels: labels,
          imageStore: self.store,
          contentStore: contentStore
        )
      )
    }
  }

  func createKernelImage(
    reference: RustStr,
    binaries: RustVec<RustKernel>,
    labelKeys: RustVec<RustString>,
    labelValues: RustVec<RustString>,
    contentStore: CzLocalContentStore,
    completion: RustCompletion
  ) -> CzTask {
    let reference = reference.toString()
    let labels = dictionary(labelKeys, labelValues)
    let contentStore = contentStore.store
    let store = store

    return .preparing(completion) {
      let binaries = try binaries.map { try Kernel($0) }

      return {
        CzKernelImage(
          try await KernelImage.create(
            reference: reference,
            binaries: binaries,
            labels: labels,
            imageStore: store,
            contentStore: contentStore
          )
        )
      }
    }
  }
}

/// An `[Image]`, by index.
final class CzImages {
  let images: [Image]

  init(_ images: [Image]) {
    self.images = images
  }

  func len() -> UInt {
    UInt(images.count)
  }

  func at(index: UInt) -> CzImage {
    CzImage(images[Int(index)])
  }
}

final class CzImage: Sendable {
  let image: Image

  init(_ image: Image) {
    self.image = image
  }

  /// Another handle on the same image, to pass where Rust would lend one.
  func duplicate() -> CzImage {
    CzImage(image)
  }

  func reference() -> String {
    image.reference
  }

  func digest() -> String {
    image.digest
  }

  func mediaType() -> String {
    image.mediaType
  }

  /// `descriptor`, which doesn't throw: Rust reads it without asking `error`.
  func descriptor() -> CzResult {
    CzResult.holding(image.descriptor)
  }

  func index(completion: RustCompletion) -> CzTask {
    .awaiting(completion) { try await self.image.index() }
  }

  func manifest(platform: RustPlatform, completion: RustCompletion) -> CzTask {
    let platform = Platform(platform)

    return .awaiting(completion) { try await self.image.manifest(for: platform) }
  }

  func descriptorFor(platform: RustPlatform, completion: RustCompletion) -> CzTask {
    let platform = Platform(platform)

    return .awaiting(completion) { try await self.image.descriptor(for: platform) }
  }

  func config(platform: RustPlatform, completion: RustCompletion) -> CzTask {
    let platform = Platform(platform)

    return .awaiting(completion) { try await self.image.config(for: platform) }
  }

  func referencedDigests(completion: RustCompletion) -> CzTask {
    .awaiting(completion) { try await self.image.referencedDigests() }
  }

  func getContent(digest: RustStr, completion: RustCompletion) -> CzTask {
    let digest = digest.toString()

    return .awaiting(completion) { CzContent(try await self.image.getContent(digest: digest)) }
  }

  func initImage() -> CzInitImage {
    CzInitImage(InitImage(image: image))
  }

  func kernelImage() -> CzKernelImage {
    CzKernelImage(KernelImage(image: image))
  }
}

final class CzKernelImage: Sendable {
  let image: KernelImage

  init(_ image: KernelImage) {
    self.image = image
  }

  /// Another handle on the same kernel image, as a copy of Swift's struct.
  func duplicate() -> CzKernelImage {
    CzKernelImage(image)
  }

  func name() -> String {
    image.name
  }

  func kernel(platform: RustSystemPlatform, completion: RustCompletion) -> CzTask {
    let image = image

    return .preparing(completion) {
      let platform = try SystemPlatform(platform)

      return { try await image.kernel(for: platform) }
    }
  }
}

func kernelImageMediaType() -> String {
  KernelImage.mediaType
}

extension CzResult {
  func imageStore() -> CzImageStore { taken() }
  func image() -> CzImage { taken() }
  func images() -> CzImages { taken() }
  func initImage() -> CzInitImage { taken() }
  func kernelImage() -> CzKernelImage { taken() }

  // A `Kernel`, field by field: Rust builds its own.

  func kernelPath() -> String {
    (taken() as Kernel).path.path(percentEncoded: false)
  }

  func kernelPlatformOs() -> PlatformOs {
    switch (taken() as Kernel).platform.os {
    case .linux: .Linux
    case .darwin: .Darwin
    }
  }

  func kernelPlatformArchitecture() -> PlatformArchitecture {
    switch (taken() as Kernel).platform.architecture {
    case .arm64: .Arm64
    case .amd64: .Amd64
    }
  }

  func kernelKernelArgs() -> RustVec<RustString> {
    rustStrings((taken() as Kernel).commandLine.kernelArgs)
  }

  func kernelInitArgs() -> RustVec<RustString> {
    rustStrings((taken() as Kernel).commandLine.initArgs)
  }
}

final class CzInitImage: Sendable {
  let image: InitImage

  init(_ image: InitImage) {
    self.image = image
  }

  /// Another handle on the same init image, as a copy of Swift's struct.
  func duplicate() -> CzInitImage {
    CzInitImage(image)
  }

  func name() -> String {
    image.name
  }

  func initBlock(at: RustStr, platform: RustSystemPlatform, completion: RustCompletion) -> CzTask {
    let at = URL(filePath: at.toString())
    let image = image

    return .preparing(completion) {
      let platform = try SystemPlatform(platform)

      return { try await image.initBlock(at: at, for: platform) }
    }
  }
}
