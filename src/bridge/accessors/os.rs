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

impl ffi::CzResult {
  /// The `Binfmt.Entry` a result holds as its fields.
  pub(crate) fn binfmt_entry(&self) -> binfmt::Entry {
    let [name, r#type, offset, magic, mask, flags] = accessors::fixed(self.strings(), "a `Binfmt.Entry`'s fields");

    binfmt::Entry {
      name,
      r#type,
      offset,
      magic,
      mask,
      flags,
    }
  }

  /// The `Stat` a result holds.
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

  /// The `ProcNetSnmp` a result holds.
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

  /// The `ProcNetSnmp.Counters` a result holds.
  fn proc_net_snmp_counters_value(&self) -> proc_net_snmp::Counters {
    let [received_packets, transmitted_packets] = accessors::fixed(
      self.proc_net_snmp_counters_numbers(),
      "a `ProcNetSnmp.Counters`' packet counts",
    );
    let optional = self
      .proc_net_snmp_counters_optional_numbers()
      .list(|number| number.optional(Self::uint64));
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

  /// The `KeychainQueryResult` a result holds, its dates crossing as
  /// seconds since 1970.
  pub(crate) fn keychain_query_result(&self) -> Result<keychain::KeychainQueryResult, Error> {
    Ok(keychain::KeychainQueryResult {
      username: self.keychain_query_result_username(),
      password: self.keychain_query_result_password(),
      modified_date: platform::system_time(self.keychain_query_result_modified_date())?,
      created_date: platform::system_time(self.keychain_query_result_created_date())?,
    })
  }

  /// The `[RegistryInfo]` a result holds, its dates crossing as seconds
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

  /// The `EntryType?` a result holds.
  pub(crate) fn optional_file_descriptor_ops_entry_type(&self) -> Option<file_descriptor_ops::EntryType> {
    self.optional(|entry_type| entry_type.entry_type().into())
  }

  /// The `FileStatus` a result holds.
  pub(crate) fn file_descriptor_ops_file_status(&self) -> file_descriptor_ops::FileStatus {
    file_descriptor_ops::FileStatus {
      r#type: self.status_type().into(),
      permissions: self.status_permissions(),
      size: self.status_size(),
      user_id: self.status_user_id(),
      group_id: self.status_group_id(),
      modification_seconds: self.status_modification_seconds(),
      modification_nanoseconds: self.status_modification_nanoseconds(),
    }
  }

  /// The `FileStatus?` a result holds.
  pub(crate) fn optional_file_descriptor_ops_file_status(&self) -> Option<file_descriptor_ops::FileStatus> {
    self.optional(Self::file_descriptor_ops_file_status)
  }

  /// The `FileDescriptorOps.Error` a result holds.
  pub(crate) fn file_descriptor_ops_error(&self) -> file_descriptor_ops::Error {
    match self.file_descriptor_ops_error_kind() {
      ffi::FileDescriptorOpsErrorKind::InvalidRelativePath => file_descriptor_ops::Error::InvalidRelativePath,
      ffi::FileDescriptorOpsErrorKind::InvalidPathComponent => file_descriptor_ops::Error::InvalidPathComponent,
      ffi::FileDescriptorOpsErrorKind::CannotFollowSymlink => file_descriptor_ops::Error::CannotFollowSymlink,
      ffi::FileDescriptorOpsErrorKind::NotFound => file_descriptor_ops::Error::NotFound,
      ffi::FileDescriptorOpsErrorKind::AlreadyExists => file_descriptor_ops::Error::AlreadyExists,
      ffi::FileDescriptorOpsErrorKind::Conflict => {
        file_descriptor_ops::Error::Conflict(self.file_descriptor_ops_error_entry_type().into())
      }
      ffi::FileDescriptorOpsErrorKind::SystemError => file_descriptor_ops::Error::SystemError(
        self.file_descriptor_ops_error_operation(),
        self.file_descriptor_ops_error_number(),
      ),
    }
  }

  /// The `(subpath:options:)` that `VolumeSubpath.extract(from:)` returned.
  pub(crate) fn volume_subpath_extracted(&self) -> (String, Vec<String>) {
    (
      self.volume_subpath_extracted_subpath(),
      self.volume_subpath_extracted_options(),
    )
  }

  /// The `VolumeSubpath.Error` a result holds.
  pub(crate) fn volume_subpath_error(&self) -> volume_subpath::Error {
    match self.volume_subpath_error_kind() {
      ffi::VolumeSubpathErrorKind::Invalid => volume_subpath::Error::Invalid {
        subpath: self.volume_subpath_error_subpath(),
        reason: self.volume_subpath_error_reason(),
      },
      ffi::VolumeSubpathErrorKind::Missing => volume_subpath::Error::Missing {
        options: self.volume_subpath_error_options(),
      },
      ffi::VolumeSubpathErrorKind::NotBind => volume_subpath::Error::NotBind,
      ffi::VolumeSubpathErrorKind::Resolve => volume_subpath::Error::Resolve {
        subpath: self.volume_subpath_error_subpath(),
        errno: self.volume_subpath_error_number(),
      },
    }
  }

  /// The `KeychainQuery.Error` a result holds.
  pub(crate) fn keychain_query_error(&self) -> keychain::keychain_query::Error {
    type Kind = ffi::KeychainQueryErrorKind;
    let payload = self.keychain_query_error_payload();

    match self.keychain_query_error_kind() {
      Kind::UnhandledError => keychain::keychain_query::Error::UnhandledError {
        status: payload.at(0).int32(),
      },
      Kind::UnexpectedDataFetched => keychain::keychain_query::Error::UnexpectedDataFetched,
      Kind::KeyNotPresent => keychain::keychain_query::Error::KeyNotPresent {
        key: payload.at(0).text(),
      },
      Kind::InvalidPasswordConversion => keychain::keychain_query::Error::InvalidPasswordConversion,
    }
  }

  /// The `SocketError` a result holds.
  pub(crate) fn socket_error(&self) -> containerization_os::SocketError {
    type SocketError = containerization_os::SocketError;
    type Kind = ffi::SocketErrorKind;
    let payload = self.socket_error_payload();

    match self.socket_error_kind() {
      Kind::Closed => SocketError::Closed,
      Kind::AcceptStreamExists => SocketError::AcceptStreamExists,
      Kind::InvalidOperationOnSocket => SocketError::InvalidOperationOnSocket(payload.at(0).text()),
      Kind::MissingBaseAddress => SocketError::MissingBaseAddress,
      Kind::WithErrno => SocketError::WithErrno {
        message: payload.at(0).text(),
        errno: payload.at(1).int32(),
      },
      Kind::InvalidFileDescriptor => SocketError::InvalidFileDescriptor,
    }
  }

  /// The `CapabilityParsingError` a result holds.
  pub(crate) fn capability_parsing_error(&self) -> containerization_os::linux::CapabilityParsingError {
    type CapabilityParsingError = containerization_os::linux::CapabilityParsingError;
    let value = self.capability_parsing_error_value();

    match self.capability_parsing_error_kind() {
      ffi::CapabilityParsingErrorKind::InvalidCapabilitySet => CapabilityParsingError::InvalidCapabilitySet(value),
      ffi::CapabilityParsingErrorKind::InvalidCapabilityName => CapabilityParsingError::InvalidCapabilityName(value),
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
  fn copies_swifts_binfmt_path() {
    assert_eq!(ffi::cz_binfmt_path(), containerization_os::linux::binfmt::PATH);
  }

  #[test]
  fn reads_swifts_amd64_binfmt_entry() {
    let amd64 = containerization_os::linux::binfmt::Entry::amd64().expect("an entry");

    assert_eq!(
      (amd64.name.as_str(), amd64.r#type.as_str(), amd64.flags.as_str()),
      ("x86_64", "M", "CF")
    );
    assert!(amd64.magic.starts_with(r"\x7fELF"), "{}", amd64.magic);
  }

  #[test]
  fn copies_swifts_symlink_limit() {
    assert_eq!(
      ffi::cz_file_descriptor_ops_maximum_symlinks_followed(),
      containerization_os::file_descriptor_ops::MAXIMUM_SYMLINKS_FOLLOWED
    );
  }

  #[test]
  fn volume_subpath_error_display_matches_swift() {
    let option = containerization_os::volume_subpath::to_mount_option("data").expect("an option");
    let thrown = [
      ffi::cz_volume_subpath_extract(vec!["bind".into()]),
      ffi::cz_volume_subpath_extract(vec![option.clone(), option.clone()]),
      ffi::cz_volume_subpath_is_subpath_mount(vec!["rbind".into(), option]),
    ];

    for result in thrown {
      let message = result.error().expect("a thrown error");
      let error = result.thrown().swift_error();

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
