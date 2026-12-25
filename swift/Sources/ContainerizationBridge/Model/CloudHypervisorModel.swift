//===----------------------------------------------------------------------===//
// CloudHypervisor's `DiskConfig`, which Rust reads field by field. Its
// `ImageType` is returned as its `rawValue`.
//===----------------------------------------------------------------------===//

import CloudHypervisor

extension CzResult {
  func diskConfigPath() -> String {
    (taken() as CloudHypervisor.DiskConfig).path
  }

  func diskConfigReadonly() -> Bool? {
    (taken() as CloudHypervisor.DiskConfig).readonly
  }

  func diskConfigDirect() -> Bool? {
    (taken() as CloudHypervisor.DiskConfig).direct
  }

  func diskConfigIommu() -> Bool? {
    (taken() as CloudHypervisor.DiskConfig).iommu
  }

  func diskConfigId() -> String? {
    (taken() as CloudHypervisor.DiskConfig).id
  }

  func diskConfigPciSegment() -> UInt16? {
    (taken() as CloudHypervisor.DiskConfig).pciSegment
  }

  func diskConfigImageType() -> String? {
    (taken() as CloudHypervisor.DiskConfig).imageType?.rawValue
  }
}

/// Test only: the raw values of `ImageType`, in Swift's declaration order.
func imageTypeRawValues() -> RustVec<RustString> {
  let imageTypes: [CloudHypervisor.ImageType] = [.raw, .qcow2, .fixedVhd, .vhdx, .unknown]

  return rustStrings(imageTypes.map(\.rawValue))
}
