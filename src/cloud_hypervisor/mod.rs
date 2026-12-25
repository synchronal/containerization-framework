//! Containerization's `CloudHypervisor` module, a client for the
//! cloud-hypervisor VMM used by Containerization's Linux backend. Only the
//! device configurations returned by Containerization's macOS API are bound.
//! They are in [`device`], and Swift declares them in
//! `Types/DeviceConfigs.swift`.

pub mod device;
