//! Everything OTCenter keeps: inventory, status, users, audit trail and secrets.

mod areas;
mod audit;
mod db;
mod devices;
mod error;
mod events;
mod settings;
mod status;
mod users;
mod vault;

pub use areas::*;
pub use audit::*;
pub use db::Db;
pub use devices::*;
pub use error::*;
pub use events::*;
pub use settings::*;
pub use status::*;
pub use users::*;
pub use vault::*;

/// Milliseconds since the Unix epoch.
pub fn now_ms() -> i64 {
    (time::OffsetDateTime::now_utc().unix_timestamp_nanos() / 1_000_000) as i64
}

/// Time-ordered identifier.
pub fn new_id() -> String {
    uuid::Uuid::now_v7().simple().to_string()
}
