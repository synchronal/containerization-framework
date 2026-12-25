//! Containerization's `ContainerizationOCI` module.
//!
//! Each type wraps the Swift type of the same name, and its methods are the
//! Swift methods in snake case. The submodules cover the image format, the
//! content store, registry clients, and the runtime spec.

pub mod client;
pub mod content;
pub mod image;
pub mod runtime;
