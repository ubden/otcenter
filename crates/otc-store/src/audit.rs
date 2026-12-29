use otc_core::sha256_hex;
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{StoreResult, now_ms};

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AuditEntry {
    pub id: i64,
    pub at: i64,
    pub actor: String,
    pub action: String,
    pub target: String,
    pub detail: serde_json::Value,
}

fn link(prev: &str, at: i64, actor: &str, action: &str, target: &str, detail: &str) -> String {
    // Length prefixes keep "ab"+"c" and "a"+"bc" apart.
    let fields = [prev, &at.to_string(), actor, action, target, detail];
    sha256_hex(
        fields
            .iter()
            .map(|f| format!("{}:{f}", f.len()))
            .collect::<String>()
            .as_bytes(),
    )
}

pub fn audit(
    c: &Connection,
    actor: &str,
    action: &str,
    target: &str,
    detail: serde_json::Value,
) -> StoreResult<()> {
    let prev: String = c
        .query_row("SELECT hash FROM audit ORDER BY id DESC LIMIT 1", [], |r| {
            r.get(0)
        })
        .optional()?
        .unwrap_or_default();
    let (at, detail) = (now_ms(), detail.to_string());
    let hash = link(&prev, at, actor, action, target, &detail);
    c.execute(
        "INSERT INTO audit (at, actor, action, target, detail, prev_hash, hash) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![at, actor, action, target, detail, prev, hash],
    )?;
    Ok(())
}

pub fn audit_entries(
    c: &Connection,
    before: Option<i64>,
    limit: u32,
) -> StoreResult<Vec<AuditEntry>> {
    let mut q = c.prepare_cached(
        "SELECT id, at, actor, action, target, detail FROM audit WHERE (?1 IS NULL OR id < ?1) ORDER BY id DESC LIMIT ?2",
    )?;
    let rows = q.query_map(params![before, limit.min(500)], |r| {
        Ok(AuditEntry {
            id: r.get(0)?,
            at: r.get(1)?,
            actor: r.get(2)?,
            action: r.get(3)?,
            target: r.get(4)?,
            detail: serde_json::from_str(&r.get::<_, String>(5)?).unwrap_or_default(),
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Id of the first entry whose chain is broken, or `None` when the trail is intact.
pub fn verify_audit(c: &Connection) -> StoreResult<Option<i64>> {
    let mut q = c.prepare(
        "SELECT id, at, actor, action, target, detail, prev_hash, hash FROM audit ORDER BY id",
    )?;
    let mut rows = q.query([])?;
    let mut prev = String::new();
    while let Some(r) = rows.next()? {
        let text = |i: usize| r.get::<_, String>(i);
        let expected = link(&prev, r.get(1)?, &text(2)?, &text(3)?, &text(4)?, &text(5)?);
        if text(6)? != prev || text(7)? != expected {
            return Ok(Some(r.get(0)?));
        }
        prev = expected;
    }
    Ok(None)
}
