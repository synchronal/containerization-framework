//===----------------------------------------------------------------------===//
// `SnapshotManager`, from Containerization.
//===----------------------------------------------------------------------===//

import Containerization
import ContainerizationOCI
import Foundation

func snapshotManager(path: RustStr, capacityInBytes: UInt64) -> CzResult {
  let path = URL(filePath: path.toString())

  return CzResult { CzSnapshotManager(try SnapshotManager(path: path, capacityInBytes: capacityInBytes)) }
}

/// `SnapshotManager.key(of:for:)`. Uses Swift's default platform unless
/// `hasPlatform` is true.
func snapshotKey(image: CzImage, hasPlatform: Bool, platform: RustPlatform, completion: RustCompletion) -> CzTask {
  let image = image.image
  let platform = hasPlatform ? Platform(platform) : nil

  return .awaiting(completion) {
    if let platform {
      try await SnapshotManager.key(of: image, for: platform)
    } else {
      try await SnapshotManager.key(of: image)
    }
  }
}

final class CzSnapshotManager: Sendable {
  let snapshots: SnapshotManager

  init(_ snapshots: SnapshotManager) {
    self.snapshots = snapshots
  }

  func duplicate() -> CzSnapshotManager {
    CzSnapshotManager(snapshots)
  }

  func path() -> String {
    snapshots.path.path(percentEncoded: false)
  }

  func unpack(
    image: CzImage,
    hasPlatform: Bool,
    platform: RustPlatform,
    progress: RustProgressHandler,
    completion: RustCompletion
  ) -> CzTask {
    let image = image.image
    let platform = hasPlatform ? Platform(platform) : nil
    let progress = progressHandler(progress)

    return .awaiting(completion) {
      let snapshot =
        if let platform {
          try await self.snapshots.unpack(image, for: platform, progress: progress)
        } else {
          try await self.snapshots.unpack(image, progress: progress)
        }

      return snapshot.path(percentEncoded: false)
    }
  }

  /// Returns the path, or `Absent` for `nil`.
  func get(image: CzImage, hasPlatform: Bool, platform: RustPlatform, completion: RustCompletion) -> CzTask {
    let image = image.image
    let platform = hasPlatform ? Platform(platform) : nil

    return .awaiting(completion) {
      let snapshot =
        if let platform {
          try await self.snapshots.get(image, for: platform)
        } else {
          try await self.snapshots.get(image)
        }

      return absent(snapshot?.path(percentEncoded: false))
    }
  }

  func clone(
    image: CzImage,
    hasPlatform: Bool,
    platform: RustPlatform,
    to: RustStr,
    completion: RustCompletion
  ) -> CzTask {
    let image = image.image
    let platform = hasPlatform ? Platform(platform) : nil
    let to = URL(filePath: to.toString())

    return .awaiting(completion) {
      if let platform {
        try await self.snapshots.clone(image, for: platform, to: to)
      } else {
        try await self.snapshots.clone(image, to: to)
      }
    }
  }

  func delete(keeping: CzImageList, completion: RustCompletion) -> CzTask {
    let images = keeping.images

    return .awaiting(completion) {
      // Rebuilt without labels to match the `([String], UInt64)` that `strings`
      // and `uint64` cast to.
      let (deleted, freed) = try await self.snapshots.delete(keeping: images)
      return (deleted, freed)
    }
  }

  func asSnapshots() -> CzSnapshots {
    CzSnapshots(snapshots)
  }
}

/// A `SnapshotManager?`, which `ContainerManager`'s initializers take.
final class CzSnapshots: Sendable {
  let snapshots: SnapshotManager?

  init(_ snapshots: SnapshotManager?) {
    self.snapshots = snapshots
  }
}

func noSnapshots() -> CzSnapshots {
  CzSnapshots(nil)
}

/// Unchecked: Rust fills the list on one thread before passing it to `delete`.
final class CzImageList: @unchecked Sendable {
  var images: [Containerization.Image] = []

  func push(image: CzImage) {
    images.append(image.image)
  }
}

func newImageList() -> CzImageList {
  CzImageList()
}

extension CzResult {
  func snapshotManager() -> CzSnapshotManager { taken() }
}
