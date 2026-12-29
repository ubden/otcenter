//! The OTCenter server: inventory, monitoring and the web interface in one process.

mod api;
mod app;
mod auth;
mod compare;
mod demo;
mod error;
mod history;
mod jobs;
mod library;
mod live;
mod monitor;
mod network;
mod reach;
mod schedule;
mod screens;
mod watcher;
mod web;

pub use api::router;
pub use app::{App, Config};
pub use error::{ApiError, ApiResult};
pub use library::Library;
