use std::fmt;

/// `AllocatorError`. Its [`fmt::Display`] is Swift's `description`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AllocatorError {
  AllocatorDisabled,
  AllocatorFull,
  /// The address.
  AlreadyAllocated(String),
  /// The address.
  InvalidAddress(String),
  /// The message.
  InvalidArgument(String),
  /// The index.
  InvalidIndex(isize),
  /// The address.
  NotAllocated(String),
  RangeExceeded,
}

impl fmt::Display for AllocatorError {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::AllocatorDisabled => formatter.write_str("the allocator is shutting down"),
      Self::AllocatorFull => formatter.write_str("no free indices are available for allocation"),
      Self::AlreadyAllocated(address) => write!(formatter, "cannot choose already-allocated address {address}"),
      Self::InvalidAddress(address) => write!(formatter, "cannot create index using address {address}"),
      Self::InvalidArgument(message) => write!(formatter, "invalid argument: {message}"),
      Self::InvalidIndex(index) => write!(formatter, "cannot create address using index {index}"),
      Self::NotAllocated(address) => write!(formatter, "cannot free unallocated address {address}"),
      Self::RangeExceeded => formatter.write_str("cannot create allocator that overflows maximum address value"),
    }
  }
}

impl std::error::Error for AllocatorError {}
