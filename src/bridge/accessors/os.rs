//! Readers for what ContainerizationOS returns, including the keychain's
//! registry entries and `ProcNetSnmp`, and getters for the `Binfmt.Entry`
//! Swift reads.

use crate::bridge::accessors;
use crate::bridge::ffi;
use crate::containerization_os;
use crate::containerization_os::file_descriptor_ops;
use crate::containerization_os::keychain;
use crate::containerization_os::linux::binfmt;
use crate::containerization_os::linux::proc_net_snmp;
use crate::containerization_os::volume_subpath;
use crate::error::Error;
use crate::platform;

impl binfmt::Entry {
  getters! {
    str name;
    str r#type => entry_type;
    str offset;
    str magic;
    str mask;
    str flags;
  }
}

impl ffi::CzOutcome {
  /// The `Stat` an outcome holds.
  pub(crate) fn stat(&self) -> containerization_os::Stat {
    let [dev, ino, mode, nlink, uid, gid, rdev] = accessors::fixed(self.stat_unsigned(), "a `Stat`'s unsigned fields");
    let [
      size,
      blksize,
      blocks,
      atime,
      atime_nanos,
      mtime,
      mtime_nanos,
      ctime,
      ctime_nanos,
    ] = accessors::fixed(self.stat_signed(), "a `Stat`'s signed fields");
    let time = |seconds, nanoseconds: i64| containerization_os::TimeSpec {
      seconds,
      nanoseconds: nanoseconds as i32,
    };

    containerization_os::Stat {
      dev,
      ino,
      mode: mode as u32,
      nlink,
      uid: uid as u32,
      gid: gid as u32,
      rdev,
      size,
      blksize,
      blocks,
      atime: time(atime, atime_nanos),
      mtime: time(mtime, mtime_nanos),
      ctime: time(ctime, ctime_nanos),
    }
  }

  /// The `ProcNetSnmp` an outcome holds.
  pub(crate) fn proc_net_snmp(&self) -> proc_net_snmp::ProcNetSnmp {
    let counters = self
      .proc_net_snmp_counters()
      .list(|counters| counters.optional(Self::proc_net_snmp_counters_value));
    let [tcp, udp, icmp, ip, udp6, icmp6, ip6] = accessors::fixed(counters, "`ProcNetSnmp`'s protocols");
    let required = |counters: Option<_>| {
      counters.unwrap_or_else(|| unreachable!("Swift sends `ProcNetSnmp`'s tcp, udp, icmp and ip counters"))
    };
    let [tcp, udp, icmp, ip] = [tcp, udp, icmp, ip].map(required);

    proc_net_snmp::ProcNetSnmp {
      tcp,
      udp,
      icmp,
      ip,
      udp6,
      icmp6,
      ip6,
    }
  }

  /// The `ProcNetSnmp.Counters` an outcome holds.
  fn proc_net_snmp_counters_value(&self) -> proc_net_snmp::Counters {
    let [received_packets, transmitted_packets] = accessors::fixed(
      self.proc_net_snmp_counters_numbers(),
      "a `ProcNetSnmp.Counters`' packet counts",
    );
    let optional = self
      .proc_net_snmp_counters_optional_numbers()
      .list(|number| number.optional(Self::number));
    let [
      received_bytes,
      transmitted_bytes,
      received_drops,
      transmitted_drops,
      received_errors,
      transmitted_errors,
    ] = accessors::fixed(optional, "a `ProcNetSnmp.Counters`' optional counters");

    proc_net_snmp::Counters {
      received_packets,
      transmitted_packets,
      received_bytes,
      transmitted_bytes,
      received_drops,
      transmitted_drops,
      received_errors,
      transmitted_errors,
    }
  }

  /// The `KeychainQueryResult` an outcome holds, its dates crossing as
  /// seconds since 1970.
  pub(crate) fn keychain_query_result(&self) -> Result<keychain::KeychainQueryResult, Error> {
    Ok(keychain::KeychainQueryResult {
      username: self.keychain_query_result_username(),
      password: self.keychain_query_result_password(),
      modified_date: platform::system_time(self.keychain_query_result_modified_date())?,
      created_date: platform::system_time(self.keychain_query_result_created_date())?,
    })
  }

  /// The `[RegistryInfo]` an outcome holds, its dates crossing as seconds
  /// since 1970.
  pub(crate) fn registry_infos(&self) -> Result<Vec<keychain::RegistryInfo>, Error> {
    self
      .list(|info| {
        Ok(keychain::RegistryInfo {
          hostname: info.registry_info_hostname(),
          username: info.registry_info_username(),
          modified_date: platform::system_time(info.registry_info_modified_date())?,
          created_date: platform::system_time(info.registry_info_created_date())?,
        })
      })
      .into_iter()
      .collect()
  }

  /// The `EntryType?` an outcome holds.
  pub(crate) fn optional_fd_ops_entry_type(&self) -> Option<file_descriptor_ops::EntryType> {
    self.optional(|entry_type| entry_type.held_entry_type().into())
  }

  /// The `FileStatus` an outcome holds.
  pub(crate) fn fd_ops_file_status(&self) -> file_descriptor_ops::FileStatus {
    file_descriptor_ops::FileStatus {
      r#type: self.held_status_type().into(),
      permissions: self.held_status_permissions(),
      size: self.held_status_size(),
      user_id: self.held_status_user_id(),
      group_id: self.held_status_group_id(),
      modification_seconds: self.held_status_modification_seconds(),
      modification_nanoseconds: self.held_status_modification_nanoseconds(),
    }
  }

  /// The `FileStatus?` an outcome holds.
  pub(crate) fn optional_fd_ops_file_status(&self) -> Option<file_descriptor_ops::FileStatus> {
    self.optional(Self::fd_ops_file_status)
  }

  /// The `FileDescriptorOps.Error` an outcome holds.
  pub(crate) fn fd_ops_error(&self) -> file_descriptor_ops::Error {
    match self.held_fd_ops_error_kind() {
      ffi::FdOpsErrorKind::InvalidRelativePath => file_descriptor_ops::Error::InvalidRelativePath,
      ffi::FdOpsErrorKind::InvalidPathComponent => file_descriptor_ops::Error::InvalidPathComponent,
      ffi::FdOpsErrorKind::CannotFollowSymlink => file_descriptor_ops::Error::CannotFollowSymlink,
      ffi::FdOpsErrorKind::NotFound => file_descriptor_ops::Error::NotFound,
      ffi::FdOpsErrorKind::AlreadyExists => file_descriptor_ops::Error::AlreadyExists,
      ffi::FdOpsErrorKind::Conflict => file_descriptor_ops::Error::Conflict(self.held_fd_ops_error_entry_type().into()),
      ffi::FdOpsErrorKind::SystemError => {
        file_descriptor_ops::Error::SystemError(self.held_fd_ops_error_operation(), self.held_fd_ops_error_number())
      }
    }
  }

  /// The `(subpath:options:)` that `VolumeSubpath.extract(from:)` returned.
  pub(crate) fn volume_subpath_extracted(&self) -> (String, Vec<String>) {
    (
      self.volume_subpath_extracted_subpath(),
      self.volume_subpath_extracted_options(),
    )
  }

  /// The `VolumeSubpath.Error` an outcome holds.
  pub(crate) fn volume_subpath_error(&self) -> volume_subpath::Error {
    match self.held_volume_subpath_error_kind() {
      ffi::VolumeSubpathErrorKind::Invalid => volume_subpath::Error::Invalid {
        subpath: self.held_volume_subpath_error_subpath(),
        reason: self.held_volume_subpath_error_reason(),
      },
      ffi::VolumeSubpathErrorKind::Missing => volume_subpath::Error::Missing {
        options: self.held_volume_subpath_error_options(),
      },
      ffi::VolumeSubpathErrorKind::NotBind => volume_subpath::Error::NotBind,
      ffi::VolumeSubpathErrorKind::Resolve => volume_subpath::Error::Resolve {
        subpath: self.held_volume_subpath_error_subpath(),
        errno: self.held_volume_subpath_error_number(),
      },
    }
  }

  /// The `KeychainQuery.Error` an outcome holds.
  pub(crate) fn keychain_query_error(&self) -> keychain::keychain_query::Error {
    type Case = ffi::KeychainQueryErrorCase;
    let payload = self.keychain_query_error_payload();

    match self.keychain_query_error_case() {
      Case::UnhandledError => keychain::keychain_query::Error::UnhandledError {
        status: payload.at(0).int32(),
      },
      Case::UnexpectedDataFetched => keychain::keychain_query::Error::UnexpectedDataFetched,
      Case::KeyNotPresent => keychain::keychain_query::Error::KeyNotPresent {
        key: payload.at(0).text(),
      },
      Case::InvalidPasswordConversion => keychain::keychain_query::Error::InvalidPasswordConversion,
    }
  }

  /// The `SocketError` an outcome holds.
  pub(crate) fn socket_error(&self) -> containerization_os::SocketError {
    type SocketError = containerization_os::SocketError;
    type Case = ffi::SocketErrorCase;
    let payload = self.socket_error_payload();

    match self.socket_error_case() {
      Case::Closed => SocketError::Closed,
      Case::AcceptStreamExists => SocketError::AcceptStreamExists,
      Case::InvalidOperationOnSocket => SocketError::InvalidOperationOnSocket(payload.at(0).text()),
      Case::MissingBaseAddress => SocketError::MissingBaseAddress,
      Case::WithErrno => SocketError::WithErrno {
        message: payload.at(0).text(),
        errno: payload.at(1).int32(),
      },
      Case::InvalidFileDescriptor => SocketError::InvalidFileDescriptor,
    }
  }

  /// The `CapabilityParsingError` an outcome holds.
  pub(crate) fn capability_parsing_error(&self) -> containerization_os::linux::CapabilityParsingError {
    type CapabilityParsingError = containerization_os::linux::CapabilityParsingError;
    let value = self.capability_parsing_error_value();

    match self.capability_parsing_error_case() {
      ffi::CapabilityParsingErrorCase::InvalidCapabilitySet => CapabilityParsingError::InvalidCapabilitySet(value),
      ffi::CapabilityParsingErrorCase::InvalidCapabilityName => CapabilityParsingError::InvalidCapabilityName(value),
    }
  }
}

#[cfg(test)]
mod tests {
  use crate::bridge::ffi;
  use crate::containerization_os;

  #[test]
  fn copies_swifts_capability_names() {
    let names = containerization_os::linux::CapabilityName::ALL_CASES;

    assert_eq!(
      ffi::cz_capability_name_descriptions(),
      names
        .iter()
        .map(|name| name.description())
        .collect::<Vec<_>>()
    );
    assert_eq!(
      ffi::cz_capability_name_cap_values(),
      names
        .iter()
        .map(|name| name.cap_value())
        .collect::<Vec<_>>()
    );
  }

  #[test]
  fn copies_swifts_binfmt_values() {
    let amd64 = containerization_os::linux::binfmt::Entry::amd64();

    assert_eq!(ffi::cz_binfmt_path(), containerization_os::linux::binfmt::PATH);
    assert_eq!(
      ffi::cz_binfmt_entry_amd64(),
      [
        amd64.name,
        amd64.r#type,
        amd64.offset,
        amd64.magic,
        amd64.mask,
        amd64.flags,
      ]
    );
  }

  #[test]
  fn copies_swifts_symlink_limit() {
    assert_eq!(
      ffi::cz_fd_ops_maximum_symlinks_followed(),
      containerization_os::file_descriptor_ops::MAXIMUM_SYMLINKS_FOLLOWED
    );
  }

  #[test]
  fn copies_swifts_subpath_mount_option() {
    assert_eq!(
      ffi::cz_volume_subpath_to_mount_option("data/cache"),
      containerization_os::volume_subpath::to_mount_option("data/cache")
    );
  }

  #[test]
  fn volume_subpath_error_display_matches_swift() {
    let option = containerization_os::volume_subpath::to_mount_option("data");
    let thrown = [
      ffi::cz_volume_subpath_extract(vec!["bind".into()]),
      ffi::cz_volume_subpath_extract(vec![option.clone(), option.clone()]),
      ffi::cz_volume_subpath_is_subpath_mount(vec!["rbind".into(), option]),
    ];

    for outcome in thrown {
      let message = outcome.error().expect("a thrown error");
      let error = outcome.thrown().swift_error();

      assert!(matches!(error, crate::error::SwiftError::VolumeSubpath(_)), "{error:?}");
      assert_eq!(error.to_string(), message);
    }
  }

  #[test]
  fn copies_swifts_capability_sets() {
    assert_eq!(
      ffi::cz_capability_set_descriptions(),
      containerization_os::linux::CapabilitySet::ALL
        .iter()
        .map(|set| set.description())
        .collect::<Vec<_>>()
    );
  }
}
