//! The bridge runs on an engineering computer and delivers project folders to OTCenter.
//!
//! It only reads folders that were allowed on this computer, whatever the server asks for,
//! and it never writes to them.

mod client;
mod config;
mod watch;

pub use client::Client;
pub use config::Config;
pub use watch::Bridge;

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;
