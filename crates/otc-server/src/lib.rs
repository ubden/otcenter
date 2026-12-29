//! The OTCenter server: inventory, monitoring and the web interface in one process.

mod api;
mod app;
mod auth;
mod demo;
mod error;
mod library;
mod live;
mod monitor;
mod web;

pub use api::router;
pub use app::{App, Config};
pub use error::{ApiError, ApiResult};
pub use library::Library;
