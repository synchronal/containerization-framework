//! The OCI runtime spec's lifecycle hooks.

use crate::bridge::ffi;
use crate::containerization_oci::runtime;

impl ffi::CzResult {
  fn hook(&self) -> runtime::Hook {
    runtime::Hook {
      path: self.hook_path(),
      args: self.hook_args(),
      env: self.hook_env(),
      timeout: self.hook_timeout(),
    }
  }

  pub(super) fn hooks(&self) -> runtime::Hooks {
    let hooks = |kind| self.hooks_of(kind).list(Self::hook);

    runtime::Hooks {
      prestart: hooks(ffi::HooksProperty::Prestart),
      create_runtime: hooks(ffi::HooksProperty::CreateRuntime),
      create_container: hooks(ffi::HooksProperty::CreateContainer),
      start_container: hooks(ffi::HooksProperty::StartContainer),
      poststart: hooks(ffi::HooksProperty::Poststart),
      poststop: hooks(ffi::HooksProperty::Poststop),
    }
  }
}

impl runtime::Hook {
  getters! {
    str path;
    list args: str => args_len, args_at;
    list env: str => env_len, env_at;
    copy timeout: Option<isize>;
  }
}

impl runtime::Hooks {
  pub(crate) fn hooks_len(&self, kind: ffi::HooksProperty) -> usize {
    self.of(kind).len()
  }

  pub(crate) fn hooks_at(&self, kind: ffi::HooksProperty, index: usize) -> &runtime::Hook {
    &self.of(kind)[index]
  }

  fn of(&self, kind: ffi::HooksProperty) -> &[runtime::Hook] {
    match kind {
      ffi::HooksProperty::Prestart => &self.prestart,
      ffi::HooksProperty::CreateRuntime => &self.create_runtime,
      ffi::HooksProperty::CreateContainer => &self.create_container,
      ffi::HooksProperty::StartContainer => &self.start_container,
      ffi::HooksProperty::Poststart => &self.poststart,
      ffi::HooksProperty::Poststop => &self.poststop,
    }
  }
}
