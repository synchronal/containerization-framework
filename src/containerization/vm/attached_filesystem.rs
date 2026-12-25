/// `AttachedFilesystem`, which describes how the guest mounts a filesystem
/// attached to its VM. The initializer that takes an `AddressAllocator` isn't
/// bound.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AttachedFilesystem {
  pub r#type: String,
  pub source: String,
  pub destination: String,
  pub options: Vec<String>,
}
