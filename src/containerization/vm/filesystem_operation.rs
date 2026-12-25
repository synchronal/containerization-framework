use crate::platform::ffi;

/// `FilesystemOperation`, performed by
/// [`crate::containerization::container::LinuxContainer::filesystem_operation`],
/// [`crate::containerization::container::LinuxPod::filesystem_operation`] and
/// [`super::Vminitd::filesystem_operation`].
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum FilesystemOperation {
  Freeze,
  Thaw,
  Trim,
}

same_variants!(FilesystemOperation, ffi::FilesystemOperationKind { Freeze, Thaw, Trim });
