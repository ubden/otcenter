//! The OTCenter server: inventory, monitoring and the web interface in one process.

mod api;
mod app;
mod auth;
mod cards;
mod compare;
mod copies;
mod demo;
mod error;
mod history;
mod jobs;
mod library;
mod live;
mod load;
mod logs;
mod monitor;
mod network;
mod panel_data;
mod pins;
#[cfg(windows)]
mod previous;
mod reach;
mod schedule;
mod screens;
mod serve;
#[cfg(windows)]
mod service;
mod tools;
mod update;
mod watcher;
mod web;
mod writeback;

pub use api::router;
pub use app::{App, Config};
pub use cards::CardAccess;
pub use copies::{RestoreInput, RestoreLook, RestorePhase, look, restore};
pub use error::{ApiError, ApiResult};
pub use library::Library;
pub use load::LoadPace;
pub use logs::DailyLog;
#[cfg(windows)]
pub use previous::{hold_programs, keep_programs, note_last, put_back_programs, recover};
pub use serve::{DataLock, serve, unopened};
#[cfg(windows)]
pub use service::{install_service, installed_option, remove_service, run_service, service_status};
pub use update::{CanInstall, Handover, Installer, Trouble, UpdateAccess, UpdatePace};
