use std::collections::BTreeMap;

use rusqlite::{Connection, OptionalExtension, Row, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{StoreError, StoreResult, areas::clean_name, new_id, now_ms};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Device {
    pub id: String,
    pub area_id: String,
    pub model_id: String,
    pub name: String,
    pub asset_tag: String,
    pub note: String,
    /// `None` keeps the device in the inventory without contacting it.
    pub driver: Option<String>,
    pub host: String,
    pub port: Option<u16>,
    pub options: BTreeMap<String, String>,
    pub username: String,
    pub has_password: bool,
    pub poll_seconds: u32,
    pub program: Option<ProgramWay>,
    pub created_at: i64,
    pub updated_at: i64,
    #[serde(skip)]
    #[ts(skip)]
    pub secret_id: Option<String>,
}

impl Device {
    /// The driver that backs up the program and notices when it changed.
    pub fn program_driver(&self) -> Option<&str> {
        let own = self.program.as_ref().map(|p| p.driver.as_str());
        own.or(self.driver.as_deref())
    }

    /// The settings of that driver.
    pub fn program_options(&self) -> &BTreeMap<String, String> {
        self.program.as_ref().map_or(&self.options, |p| &p.options)
    }
}

/// A second way into a device, only for its program: some controllers show their state over
/// one protocol and hand out their program over another.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProgramWay {
    pub driver: String,
    #[serde(default)]
    pub port: Option<u16>,
    #[serde(default)]
    pub options: BTreeMap<String, String>,
    #[serde(default)]
    pub username: String,
    /// Only an answer. The password travels separately, like that of the device.
    #[serde(default)]
    pub has_password: bool,
    #[serde(skip)]
    #[ts(skip)]
    pub secret_id: Option<String>,
}

/// Which of the two ways into a device is meant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
    Device,
    Program,
}

/// Fields a user can set. The password travels separately because it is never read back.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DeviceInput {
    pub area_id: String,
    pub model_id: String,
    pub name: String,
    #[serde(default)]
    pub asset_tag: String,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub driver: Option<String>,
    #[serde(default)]
    pub host: String,
    #[serde(default)]
    pub port: Option<u16>,
    #[serde(default)]
    pub options: BTreeMap<String, String>,
    #[serde(default)]
    pub username: String,
    #[serde(default = "default_poll")]
    pub poll_seconds: u32,
    #[serde(default)]
    pub program: Option<ProgramWay>,
}

fn default_poll() -> u32 {
    15
}

const COLUMNS: &str = "id, area_id, model_id, name, asset_tag, note, driver, host, port, options, username, secret_id, \
                       poll_seconds, created_at, updated_at, program, program_secret_id";

fn row(r: &Row) -> rusqlite::Result<Device> {
    let secret_id: Option<String> = r.get(11)?;
    let program: Option<String> = r.get(15)?;
    let program_secret: Option<String> = r.get(16)?;
    Ok(Device {
        id: r.get(0)?,
        area_id: r.get(1)?,
        model_id: r.get(2)?,
        name: r.get(3)?,
        asset_tag: r.get(4)?,
        note: r.get(5)?,
        driver: r.get(6)?,
        host: r.get(7)?,
        port: r.get(8)?,
        options: serde_json::from_str(&r.get::<_, String>(9)?).unwrap_or_default(),
        username: r.get(10)?,
        has_password: secret_id.is_some(),
        poll_seconds: r.get(12)?,
        program: program
            .and_then(|text| serde_json::from_str(&text).ok())
            .map(|p| ProgramWay {
                has_password: program_secret.is_some(),
                secret_id: program_secret,
                ..p
            }),
        created_at: r.get(13)?,
        updated_at: r.get(14)?,
        secret_id,
    })
}

impl DeviceInput {
    fn validate(&self) -> StoreResult<()> {
        clean_name(&self.name)?;
        let host = self.host.trim();
        // The host goes into sockets and command lines later, so keep it to names and addresses.
        if !host
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || ".-:_".contains(c))
            || host.len() > 253
        {
            return Err(StoreError::Invalid("host"));
        }
        if !(5..=86_400).contains(&self.poll_seconds) {
            return Err(StoreError::Invalid("poll_seconds"));
        }
        // Whether the device answers is only known over its first way.
        if self.program.is_some() && self.driver.is_none() {
            return Err(StoreError::Invalid("program"));
        }
        Ok(())
    }

    fn program_json(&self) -> StoreResult<Option<String>> {
        let text = self.program.as_ref().map(serde_json::to_string);
        Ok(text.transpose()?)
    }
}

pub fn devices(c: &Connection) -> StoreResult<Vec<Device>> {
    let mut q = c.prepare_cached(&format!("SELECT {COLUMNS} FROM device ORDER BY name"))?;
    Ok(q.query_map([], row)?.collect::<Result<_, _>>()?)
}

pub fn device(c: &Connection, id: &str) -> StoreResult<Device> {
    c.query_row(
        &format!("SELECT {COLUMNS} FROM device WHERE id = ?1"),
        [id],
        row,
    )
    .optional()?
    .ok_or(StoreError::NotFound("device"))
}

pub fn create_device(c: &Connection, d: &DeviceInput) -> StoreResult<Device> {
    d.validate()?;
    crate::area(c, &d.area_id)?;
    let (id, now) = (new_id(), now_ms());
    c.execute(
        "INSERT INTO device (id, area_id, model_id, name, asset_tag, note, driver, host, port, options, username,
                             poll_seconds, created_at, updated_at, program)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?13, ?14)",
        params![
            id,
            d.area_id,
            d.model_id,
            d.name.trim(),
            d.asset_tag.trim(),
            d.note,
            d.driver,
            d.host.trim(),
            d.port,
            serde_json::to_string(&d.options)?,
            d.username,
            d.poll_seconds,
            now,
            d.program_json()?
        ],
    )?;
    device(c, &id)
}

pub fn update_device(c: &Connection, id: &str, d: &DeviceInput) -> StoreResult<Device> {
    d.validate()?;
    crate::area(c, &d.area_id)?;
    let before = device(c, id)?.program;
    let changed = c.execute(
        "UPDATE device SET area_id = ?2, model_id = ?3, name = ?4, asset_tag = ?5, note = ?6, driver = ?7, host = ?8,
                port = ?9, options = ?10, username = ?11, poll_seconds = ?12, updated_at = ?13, program = ?14
         WHERE id = ?1",
        params![
            id,
            d.area_id,
            d.model_id,
            d.name.trim(),
            d.asset_tag.trim(),
            d.note,
            d.driver,
            d.host.trim(),
            d.port,
            serde_json::to_string(&d.options)?,
            d.username,
            d.poll_seconds,
            now_ms(),
            d.program_json()?
        ],
    )?;
    if changed == 0 {
        return Err(StoreError::NotFound("device"));
    }
    // The password of a program goes to the computer that it was entered for, to no other.
    let helper = |p: &Option<ProgramWay>| {
        let bridge = |p: &ProgramWay| p.options.get("bridge").cloned();
        p.as_ref().and_then(bridge)
    };
    if d.program.is_none() || helper(&before) != helper(&d.program) {
        set_device_secret(c, id, Way::Program, None)?;
    }
    // After a move the device leaves the drawings of areas it no longer belongs to.
    c.execute(
        &format!("DELETE FROM placement WHERE device_id = ?1 AND area_id NOT IN ({LINEAGE})"),
        [id],
    )?;
    device(c, id)
}

/// Gives the devices of an address another port, or their screen when that is all they have.
/// For the virtual plant, whose ports can differ from one start to the next.
pub fn set_port(c: &Connection, host: &str, port: u16) -> StoreResult<()> {
    let at = params![host, port];
    c.execute(
        "UPDATE device SET port = ?2 WHERE host = ?1 AND port IS NOT NULL",
        at,
    )?;
    c.execute(
        "UPDATE screen SET port = ?2 WHERE device_id IN
            (SELECT id FROM device WHERE host = ?1 AND port IS NULL)",
        at,
    )?;
    Ok(())
}

/// The same for the way to their program.
pub fn set_program_port(c: &Connection, host: &str, port: u16) -> StoreResult<()> {
    c.execute(
        "UPDATE device SET program = json_set(program, '$.port', ?2)
         WHERE host = ?1 AND program IS NOT NULL",
        params![host, port],
    )?;
    Ok(())
}

/// Gives the devices of an address driver `to` when they still have `from`.
pub fn replace_driver(c: &Connection, host: &str, from: &str, to: &str) -> StoreResult<()> {
    c.execute(
        "UPDATE device SET driver = ?3 WHERE host = ?1 AND driver = ?2",
        params![host, from, to],
    )?;
    Ok(())
}

/// Gives the devices of an address model `to` when they still have `from`. For the virtual plant,
/// whose older versions had to do with a plain box. Another model was somebody's choice.
pub fn replace_model(c: &Connection, host: &str, from: &str, to: &str) -> StoreResult<()> {
    c.execute(
        "UPDATE device SET model_id = ?3 WHERE host = ?1 AND model_id = ?2",
        params![host, from, to],
    )?;
    Ok(())
}

/// The area of device `?1` and every area above it.
const LINEAGE: &str = "WITH RECURSIVE up (id) AS (
        SELECT area_id FROM device WHERE id = ?1
        UNION SELECT area.parent_id FROM area JOIN up ON area.id = up.id WHERE area.parent_id IS NOT NULL
    ) SELECT id FROM up";

/// Where a device stands on the drawing of an area, in millimetres.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Placement {
    pub area_id: String,
    pub device_id: String,
    /// `null` takes the device off the drawing.
    pub x: Option<f64>,
    pub y: Option<f64>,
}

pub fn placements(c: &Connection) -> StoreResult<Vec<Placement>> {
    let mut q = c.prepare_cached("SELECT area_id, device_id, x, y FROM placement")?;
    let rows = q.query_map([], |r| {
        Ok(Placement {
            area_id: r.get(0)?,
            device_id: r.get(1)?,
            x: r.get(2)?,
            y: r.get(3)?,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Saves a moved selection completely or not at all.
pub fn place_devices(c: &mut Connection, list: &[Placement]) -> StoreResult<()> {
    let tx = c.transaction()?;
    for p in list {
        let (Some(x), Some(y)) = (p.x, p.y) else {
            tx.execute(
                "DELETE FROM placement WHERE area_id = ?1 AND device_id = ?2",
                [&p.area_id, &p.device_id],
            )?;
            continue;
        };
        if !x.is_finite() || !y.is_finite() {
            return Err(StoreError::Invalid("position"));
        }
        let allowed: bool = tx.query_row(
            &format!("SELECT ?2 IN ({LINEAGE})"),
            [&p.device_id, &p.area_id],
            |r| r.get(0),
        )?;
        if !allowed {
            return Err(StoreError::Invalid("placement"));
        }
        tx.execute(
            "INSERT INTO placement (area_id, device_id, x, y) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT (area_id, device_id) DO UPDATE SET x = excluded.x, y = excluded.y",
            params![p.area_id, p.device_id, x, y],
        )?;
    }
    tx.commit()?;
    Ok(())
}

pub fn set_device_secret(
    c: &Connection,
    id: &str,
    way: Way,
    secret_id: Option<&str>,
) -> StoreResult<()> {
    let column = match way {
        Way::Device => "secret_id",
        Way::Program => "program_secret_id",
    };
    let old: Option<String> = c
        .query_row(
            &format!("SELECT {column} FROM device WHERE id = ?1"),
            [id],
            |r| r.get(0),
        )
        .optional()?
        .ok_or(StoreError::NotFound("device"))?;
    c.execute(
        &format!("UPDATE device SET {column} = ?2 WHERE id = ?1"),
        params![id, secret_id],
    )?;
    if let Some(old) = old {
        c.execute("DELETE FROM secret WHERE id = ?1", [old])?;
    }
    Ok(())
}

pub fn delete_device(c: &Connection, id: &str) -> StoreResult<()> {
    set_device_secret(c, id, Way::Device, None)?;
    set_device_secret(c, id, Way::Program, None)?;
    c.execute("DELETE FROM device WHERE id = ?1", [id])?;
    Ok(())
}
