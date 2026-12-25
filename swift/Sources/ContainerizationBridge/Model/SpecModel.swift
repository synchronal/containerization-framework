//===----------------------------------------------------------------------===//
// Conversions from Rust's OCI runtime spec types to ContainerizationOCI's, and
// getters for ContainerizationOCI's types, which Rust reads field by field.
// Enums are passed as their `rawValue`s.
//
// This file contains `Spec`, `Root` and `RuntimeSpecVersion`. The types of
// `Spec`'s other fields are in `Spec/`, which has one file for each file in
// `bridge::accessors::spec`.
//===----------------------------------------------------------------------===//

import ContainerizationOCI
import Foundation

// MARK: Rust to Swift

extension Spec {
  init(_ spec: RustSpecRef) {
    self.init(
      version: spec.version().toString(),
      hooks: spec.hasHooks() ? Hooks(spec.hooks()) : nil,
      process: spec.hasProcess() ? ContainerizationOCI.Process(spec.process()) : nil,
      hostname: spec.hostname().toString(),
      domainname: spec.domainname().toString(),
      mounts: list(spec.mountsLen()) { ContainerizationOCI.Mount(spec.mountsAt($0)) },
      annotations: spec.hasAnnotations()
        ? dictionary(spec.annotationsLen(), spec.annotationKeyAt, spec.annotationValueAt) : nil,
      root: spec.hasRoot() ? Root(path: spec.rootPath().toString(), readonly: spec.rootReadonly()) : nil,
      linux: spec.hasLinux() ? Linux(spec.linux()) : nil
    )
  }
}

// MARK: Swift to Rust

extension CzResult {
  // `Spec`.

  func specVersion() -> String {
    (taken() as Spec).version
  }

  func specHooks() -> CzResult {
    CzResult.holding((taken() as Spec).hooks)
  }

  func specProcess() -> CzResult {
    CzResult.holding((taken() as Spec).process)
  }

  func specHostname() -> String {
    (taken() as Spec).hostname
  }

  func specDomainname() -> String {
    (taken() as Spec).domainname
  }

  func specMounts() -> CzResult {
    CzResult.holding((taken() as Spec).mounts)
  }

  func specAnnotations() -> CzResult {
    CzResult.holding((taken() as Spec).annotations)
  }

  func specRoot() -> CzResult {
    CzResult.holding((taken() as Spec).root)
  }

  func specLinux() -> CzResult {
    CzResult.holding((taken() as Spec).linux)
  }

  // `Root`.

  func rootPath() -> String {
    (taken() as Root).path
  }

  func rootReadonly() -> Bool {
    (taken() as Root).readonly
  }

  // `RuntimeSpecVersion`.

  func runtimeSpecVersionMajor() -> Int {
    (taken() as RuntimeSpecVersion).major
  }

  func runtimeSpecVersionMinor() -> Int {
    (taken() as RuntimeSpecVersion).minor
  }

  func runtimeSpecVersionPatch() -> Int {
    (taken() as RuntimeSpecVersion).patch
  }

  func runtimeSpecVersionDev() -> String {
    (taken() as RuntimeSpecVersion).dev
  }
}
