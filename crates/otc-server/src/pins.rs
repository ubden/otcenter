//! Live inputs and outputs. They are read only while somebody looks at them, and once
//! for everybody who looks.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use otc_core::{DriverError, IoRange, IoReport};
use otc_store::{Device, device, now_ms};
use serde::Serialize;
use tokio::sync::Mutex as AsyncMutex;
use ts_rs::TS;

use crate::{
    App,
    error::{ApiError, ApiResult},
};

/// Every window that asks within this time gets the same reading.
const FRESH: Duration = Duration::from_millis(1500);
/// A device that did not answer is left alone for a while, one that refused for longer:
/// it may have no connection left for the operator panel.
const REST: Duration = Duration::from_secs(10);
const REFUSED: Duration = Duration::from_secs(30);

/// Option of a device that replaces the factory addresses, such as `I0.0:14, Q0.0:10`.
pub const OPTION: &str = "io";

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct LiveIo {
    /// When the answer arrived, by the clock of the server.
    pub read_at: i64,
    pub report: IoReport,
}

struct Reading {
    at: Instant,
    /// An edited device is asked again at once.
    version: i64,
    result: ApiResult<LiveIo>,
}

#[derive(Default)]
pub struct Pins(Mutex<HashMap<String, Arc<AsyncMutex<Option<Reading>>>>>);

pub async fn read(app: &App, id: &str) -> ApiResult<LiveIo> {
    let key = id.to_string();
    let d = app.db.run(move |c| device(c, &key)).await?;
    let slot = {
        let mut all = app.pins.0.lock().unwrap();
        all.entry(d.id.clone()).or_default().clone()
    };
    let mut last = slot.lock().await;
    if let Some(r) = last.as_ref().filter(|r| r.version == d.updated_at) {
        let keep = match &r.result {
            Ok(_) => FRESH,
            Err(e) if e.code == "device_timeout" => REST,
            Err(_) => REFUSED,
        };
        if r.at.elapsed() < keep {
            return r.result.clone();
        }
    }
    let result = ask(app, &d).await;
    *last = Some(Reading {
        at: Instant::now(),
        version: d.updated_at,
        result: result.clone(),
    });
    result
}

async fn ask(app: &App, d: &Device) -> ApiResult<LiveIo> {
    let typed = d.options.get(OPTION).filter(|text| !text.trim().is_empty());
    let known = app.library.find(&d.model_id);
    let ranges = match typed {
        Some(text) => parse(text)?,
        None => known.map(|(_, _, m)| m.io.clone()).unwrap_or_default(),
    };
    let (driver, ep) = app.endpoint(d).await?;
    let lock = app.monitor.lock(&d.id);
    let _guard = lock.lock().await;
    match driver.read_io(&ep, &ranges).await {
        Ok(report) => Ok(LiveIo {
            read_at: now_ms(),
            report,
        }),
        // Boards name their pins themselves; a controller has to be told which ones it has.
        Err(e) if IoRange::check(&[]).is_err_and(|none| none == e) => {
            Err(ApiError::conflict("io_unknown"))
        }
        // The factory addresses are written for the driver that the library names; another one
        // may call the same terminals differently, and then a person has to enter them.
        Err(DriverError::Precondition(_))
            if typed.is_none() && known.is_some_and(|(_, f, _)| f.driver != d.driver) =>
        {
            Err(ApiError::conflict("io_unknown"))
        }
        Err(e) => Err(e.into()),
    }
}

/// Reads `I0.0:14, Q0.0:10`: the first address and how many follow.
pub fn parse(text: &str) -> ApiResult<Vec<IoRange>> {
    let invalid = || ApiError::invalid("invalid_io");
    let ranges = text
        .split([',', ';', '\n'])
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| {
            let (start, count) = s.rsplit_once(':').ok_or_else(invalid)?;
            let range = IoRange::new(start.trim(), count.trim().parse().map_err(|_| invalid())?);
            range.split().map_err(|_| invalid())?;
            Ok(range)
        })
        .collect::<ApiResult<Vec<_>>>()?;
    IoRange::check(&ranges).map_err(|_| invalid())?;
    Ok(ranges)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_are_typed_as_start_and_count() {
        let good = parse("I0.0:14, Q0.0:10").unwrap();
        assert_eq!(good, [IoRange::new("I0.0", 14), IoRange::new("Q0.0", 10)]);
        assert_eq!(parse(" X0 : 8 ;\nY0:6").unwrap().len(), 2);
        assert_eq!(parse("XF:16").unwrap(), [IoRange::new("XF", 16)]);
        for bad in ["", "I0.0", "I0.0:0", "I0.0:9999", "I0.0:x", "motor:4"] {
            assert_eq!(parse(bad).unwrap_err().code, "invalid_io", "{bad}");
        }
    }
}
