use std::fmt;

/// `AddressError`, which Swift makes through its static properties. Its
/// [`fmt::Display`] is Swift's `description`, which names Swift's internal
/// case, so [`AddressError::InvalidIPv4SuffixInIPv6Address`] reads
/// `invalidIPv4Suffix`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum AddressError {
  UnableToParse,
  InvalidZoneIdentifier,
  InvalidIPv4SuffixInIPv6Address,
  MultipleEllipsis,
  InvalidHexGroup,
  MalformedAddress,
  IncompleteAddress,
}

impl fmt::Display for AddressError {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter.write_str(match self {
      Self::UnableToParse => "unableToParse",
      Self::InvalidZoneIdentifier => "invalidZoneIdentifier",
      Self::InvalidIPv4SuffixInIPv6Address => "invalidIPv4Suffix",
      Self::MultipleEllipsis => "multipleEllipsis",
      Self::InvalidHexGroup => "invalidHexGroup",
      Self::MalformedAddress => "malformedAddress",
      Self::IncompleteAddress => "incompleteAddress",
    })
  }
}

impl std::error::Error for AddressError {}
