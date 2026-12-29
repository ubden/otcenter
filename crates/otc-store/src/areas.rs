use rusqlite::{Connection, OptionalExtension, Row, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{StoreError, StoreResult, new_id, now_ms};

/// A plant, a section or a line. Nesting is free; the top level is the plant.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Area {
    pub id: String,
    pub parent_id: Option<String>,
    pub name: String,
    pub position: i64,
    /// Hash of the stored floor plan image.
    pub plan_image: Option<String>,
    /// Size the plan image represents, in millimetres.
    pub plan_width: Option<f64>,
    pub plan_height: Option<f64>,
}

const COLUMNS: &str = "id, parent_id, name, position, plan_image, plan_width, plan_height";

fn row(r: &Row) -> rusqlite::Result<Area> {
    Ok(Area {
        id: r.get(0)?,
        parent_id: r.get(1)?,
        name: r.get(2)?,
        position: r.get(3)?,
        plan_image: r.get(4)?,
        plan_width: r.get(5)?,
        plan_height: r.get(6)?,
    })
}

pub(crate) fn clean_name(name: &str) -> StoreResult<&str> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 120 {
        Err(StoreError::Invalid("name"))
    } else {
        Ok(name)
    }
}

pub fn areas(c: &Connection) -> StoreResult<Vec<Area>> {
    let mut q = c.prepare_cached(&format!(
        "SELECT {COLUMNS} FROM area ORDER BY position, name"
    ))?;
    Ok(q.query_map([], row)?.collect::<Result<_, _>>()?)
}

pub fn area(c: &Connection, id: &str) -> StoreResult<Area> {
    c.query_row(
        &format!("SELECT {COLUMNS} FROM area WHERE id = ?1"),
        [id],
        row,
    )
    .optional()?
    .ok_or(StoreError::NotFound("area"))
}

pub fn create_area(c: &Connection, parent_id: Option<&str>, name: &str) -> StoreResult<Area> {
    let name = clean_name(name)?;
    if let Some(p) = parent_id {
        area(c, p)?;
    }
    let id = new_id();
    c.execute(
        "INSERT INTO area (id, parent_id, name, position, created_at)
         VALUES (?1, ?2, ?3, (SELECT COALESCE(MAX(position), 0) + 1 FROM area WHERE parent_id IS ?2), ?4)",
        params![id, parent_id, name, now_ms()],
    )?;
    area(c, &id)
}

pub fn rename_area(c: &Connection, id: &str, name: &str) -> StoreResult<Area> {
    c.execute(
        "UPDATE area SET name = ?2 WHERE id = ?1",
        [id, clean_name(name)?],
    )?;
    area(c, id)
}

pub fn set_area_plan(
    c: &Connection,
    id: &str,
    plan: Option<(&str, f64, f64)>,
) -> StoreResult<Area> {
    if plan.is_some_and(|(_, w, h)| !(w.is_finite() && h.is_finite() && w > 0.0 && h > 0.0)) {
        return Err(StoreError::Invalid("plan_size"));
    }
    c.execute(
        "UPDATE area SET plan_image = ?2, plan_width = ?3, plan_height = ?4 WHERE id = ?1",
        params![id, plan.map(|p| p.0), plan.map(|p| p.1), plan.map(|p| p.2)],
    )?;
    area(c, id)
}

/// Only an empty area can go; its devices must be moved first.
pub fn delete_area(c: &Connection, id: &str) -> StoreResult<()> {
    area(c, id)?;
    let used: bool = c.query_row(
        "SELECT EXISTS (SELECT 1 FROM device WHERE area_id = ?1) OR EXISTS (SELECT 1 FROM area WHERE parent_id = ?1)",
        [id],
        |r| r.get(0),
    )?;
    if used {
        return Err(StoreError::Conflict("area_not_empty"));
    }
    c.execute("DELETE FROM area WHERE id = ?1", [id])?;
    Ok(())
}
