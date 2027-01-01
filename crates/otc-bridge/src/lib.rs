//! The bridge runs on an engineering computer and delivers project folders to OTCenter.
//!
//! It only reads folders that were allowed on this computer, whatever the server asks for,
//! and it never writes to them. It only starts programs that were set up on this computer.

mod client;
mod config;
mod run;
pub mod tool;
mod watch;

pub use client::Client;
pub use config::Config;
pub use run::clear;
pub use tool::Tool;
pub use watch::Bridge;

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;
