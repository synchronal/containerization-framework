// swift-tools-version: 6.2

import Foundation
import PackageDescription

// The bridging header is set only for this target. With `-Xswiftc`, it would be
// an input to every target in the graph, including swift-nio, gRPC and
// Containerization, and each change to the Rust bridge would rebuild them all.
//
// The path is absolute because SwiftPM passes the flag to the compiler
// unchanged, and the compiler's working directory is unspecified.
let bridgingHeader =
  "\(URL(fileURLWithPath: #filePath).deletingLastPathComponent().path)/Sources/ContainerizationBridge/bridging-header.h"

// Pinned to an exact version, because the guest agent in the init image
// (`versions::INIT_IMAGE`) uses this release's protocol. A mismatch fails at
// runtime, not at build time.
let containerization: Version = "0.61.0"

let package = Package(
  name: "ContainerizationBridge",
  platforms: [.macOS("26.0")],
  products: [
    .library(
      name: "ContainerizationBridge",
      type: .static,
      targets: ["ContainerizationBridge"]
    )
  ],
  dependencies: [
    .package(url: "https://github.com/apple/containerization.git", exact: containerization),
    // The bridge imports these directly. The version requirements match
    // Containerization's.
    .package(url: "https://github.com/apple/swift-crypto.git", "3.0.0"..<"5.0.0"),
    .package(url: "https://github.com/apple/swift-log.git", from: "1.10.1"),
    .package(url: "https://github.com/apple/swift-system.git", from: "1.6.4"),
  ],
  targets: [
    .target(
      name: "ContainerizationBridge",
      dependencies: [
        .product(name: "CloudHypervisor", package: "containerization"),
        .product(name: "Containerization", package: "containerization"),
        .product(name: "ContainerizationArchive", package: "containerization"),
        .product(name: "ContainerizationEXT4", package: "containerization"),
        .product(name: "ContainerizationExtras", package: "containerization"),
        .product(name: "ContainerizationIO", package: "containerization"),
        .product(name: "ContainerizationOCI", package: "containerization"),
        .product(name: "ContainerizationOS", package: "containerization"),
        .product(name: "ContainerizationTestSupport", package: "containerization"),
        .product(name: "Crypto", package: "swift-crypto"),
        .product(name: "Logging", package: "swift-log"),
        .product(name: "SystemPackage", package: "swift-system"),
      ],
      swiftSettings: [.unsafeFlags(["-import-objc-header", bridgingHeader])]
    )
  ]
)
