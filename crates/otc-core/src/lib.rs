//! Types and contracts shared by every OTCenter crate.
//!
//! The central rule comes from the technical catalogue: reading tags is not the
//! same as backing up a program, and monitoring is not the same as writing.
//! [`Driver`] can only read. Everything that changes a device goes through
//! [`Writer`], which demands a [`MaintenancePermit`].

mod artifact;
pub mod bridge;
mod capability;
mod driver;
mod error;
pub mod folder;
mod health;
mod io;
mod library;

pub use artifact::*;
pub use capability::*;
pub use driver::*;
pub use error::*;
pub use health::*;
pub use io::*;
pub use library::*;
