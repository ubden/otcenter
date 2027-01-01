//! Everything OTCenter keeps: inventory, status, users, audit trail and secrets.

mod areas;
mod audit;
mod backups;
mod blobs;
mod boards;
mod card_images;
mod copies;
mod db;
mod devices;
mod error;
mod events;
mod git;
mod image_kind;
mod jobs;
mod panel_data;
mod screens;
mod settings;
mod status;
mod users;
mod vault;
mod versions;
mod watches;

pub use rusqlite::{Connection, TransactionBehavior};

pub use areas::*;
pub use audit::*;
pub use backups::*;
pub use blobs::{Blobs, Rescue};
pub use boards::*;
pub use card_images::*;
pub use copies::*;
pub use db::Db;
pub use devices::*;
pub use error::*;
pub use events::*;
pub use git::{Repo, TextEntry};
pub use image_kind::*;
pub use jobs::*;
pub use panel_data::*;
pub use screens::*;
pub use settings::*;
pub use status::*;
pub use users::*;
pub use vault::*;
pub use versions::*;
pub use watches::*;

/// Milliseconds since the Unix epoch.
pub fn now_ms() -> i64 {
    (time::OffsetDateTime::now_utc().unix_timestamp_nanos() / 1_000_000) as i64
}

/// Time-ordered identifier.
pub fn new_id() -> String {
    uuid::Uuid::now_v7().simple().to_string()
}
