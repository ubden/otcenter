use rusqlite::{Connection, OptionalExtension};
use serde::{Serialize, de::DeserializeOwned};

use crate::StoreResult;

pub fn setting<T: DeserializeOwned>(c: &Connection, key: &str) -> StoreResult<Option<T>> {
    let raw: Option<String> = c
        .query_row("SELECT value FROM setting WHERE key = ?1", [key], |r| {
            r.get(0)
        })
        .optional()?;
    Ok(raw.map(|v| serde_json::from_str(&v)).transpose()?)
}

pub fn set_setting<T: Serialize>(c: &Connection, key: &str, value: &T) -> StoreResult<()> {
    c.execute(
        "INSERT INTO setting (key, value) VALUES (?1, ?2) ON CONFLICT (key) DO UPDATE SET value = excluded.value",
        [key, &serde_json::to_string(value)?],
    )?;
    Ok(())
}
