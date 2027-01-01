//! Looks for devices in a network, when a person asks for it and in the range they give.

use std::{collections::BTreeMap, convert::Infallible, sync::Arc};

use axum::{
    Json,
    body::Body,
    extract::State,
    http::header,
    response::{IntoResponse, Response},
};
use futures_util::stream;
use otc_core::Transport;
use otc_drivers::find::{FoundDevice, Pace, Range, RangeError, Search, Step, Way};
use otc_store::{audit, devices};
use serde::{Deserialize, Serialize};
use serde_json::json;
use tokio::{
    sync::{OwnedMutexGuard, mpsc},
    task::JoinHandle,
};
use ts_rs::TS;

use crate::{
    App,
    auth::Engineer,
    demo,
    error::{ApiError, ApiResult},
    network::own_networks,
};

#[derive(Deserialize, TS)]
#[ts(export, optional_fields)]
pub struct DiscoveryInput {
    /// `192.168.0.0/24`, `192.168.0.10-50`, two addresses with a dash, or one address.
    pub range: String,
    /// Look for this protocol only. Without it the usual ones are tried.
    pub driver: Option<String>,
    pub port: Option<u16>,
    pub options: Option<BTreeMap<String, String>>,
}

/// One line of the answer.
#[derive(Serialize, TS)]
#[ts(export, tag = "kind", rename_all = "snake_case")]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DiscoveryStep {
    /// Replaces what was said about the same address before.
    Device {
        #[serde(flatten)]
        device: FoundDevice,
        /// Devices of the plant with this address.
        known: Vec<String>,
    },
    Progress {
        done: u32,
        total: u32,
    },
    /// The last line. Without it the search was cut off.
    Finished,
}

#[derive(Serialize, TS)]
#[ts(export)]
pub struct DiscoveryNetwork {
    /// Ready to search, at most 254 addresses.
    pub range: String,
    /// Our own address in it; nothing for the demo plant inside this computer.
    pub address: Option<String>,
}

/// The networks of this computer, as a suggestion. Nothing is sent.
pub async fn networks(
    State(app): State<App>,
    _: Engineer,
) -> ApiResult<Json<Vec<DiscoveryNetwork>>> {
    let mut list: Vec<DiscoveryNetwork> = Vec::new();
    for n in own_networks() {
        let range = n.suggestion();
        if !list.iter().any(|known| known.range == range) {
            list.push(DiscoveryNetwork {
                range,
                address: Some(n.address.to_string()),
            });
        }
    }
    let known = app.db.run(|c| devices(c)).await?;
    let demo = Range::parse(demo::NETWORK).map_err(|_| ApiError::internal("demo network"))?;
    let is_demo = |host: &str| host.trim().parse().is_ok_and(|ip| demo.contains(ip));
    if known.iter().any(|d| is_demo(&d.host)) {
        list.push(DiscoveryNetwork {
            range: demo::NETWORK.into(),
            address: None,
        });
    }
    Ok(Json(list))
}

/// Ends the search when nobody reads the answer any more.
struct Running {
    task: JoinHandle<()>,
    _turn: OwnedMutexGuard<()>,
}

impl Drop for Running {
    fn drop(&mut self) {
        self.task.abort();
    }
}

fn is_behind_broker(driver: Option<&str>) -> bool {
    let driver = driver.and_then(otc_drivers::by_id);
    driver.is_some_and(|d| d.info().transport == Transport::Mqtt)
}

/// Answers with a `DiscoveryStep` in each line, as soon as it is known.
pub async fn search(
    State(app): State<App>,
    Engineer(me): Engineer,
    Json(input): Json<DiscoveryInput>,
) -> ApiResult<Response> {
    let range = Range::parse(&input.range).map_err(|e| {
        ApiError::invalid(match e {
            RangeError::Unreadable => "invalid_range",
            RangeError::TooLarge => "range_too_large",
            RangeError::Public => "range_public",
        })
    })?;
    let driver = input.driver.filter(|d| !d.is_empty());
    if driver
        .as_deref()
        .is_some_and(|d| otc_drivers::by_id(d).is_none())
    {
        return Err(ApiError::invalid("invalid_driver"));
    }
    // Two at once would ask the devices twice as fast.
    let turn = Arc::clone(&app.searching)
        .try_lock_owned()
        .map_err(|_| ApiError::conflict("search_running"))?;
    let detail = json!({ "driver": driver });
    let target = input.range.trim().to_owned();
    let hosts = app
        .db
        .run(move |c| {
            audit(c, &me.username, "network.search", &target, detail)?;
            Ok(devices(c)?
                .into_iter()
                // Its address is that of the broker, which may serve any number of others.
                .filter(|d| !is_behind_broker(d.driver.as_deref()))
                .map(|d| (d.host.trim().to_owned(), d.id))
                .collect::<Vec<_>>())
        })
        .await?;
    let search = Search {
        range,
        way: driver.map(|driver| Way {
            driver,
            port: input.port,
            options: input.options.unwrap_or_default(),
        }),
        own: own_networks(),
        pace: Pace::default(),
    };
    let (out, steps) = mpsc::channel(32);
    let running = Running {
        task: tokio::spawn(search.run(out)),
        _turn: turn,
    };
    let lines = stream::unfold(Some((steps, running, hosts)), |state| async {
        let (mut steps, running, hosts) = state?;
        let (step, state) = match steps.recv().await {
            Some(Step::Device(device)) => {
                let is_here = |(host, _): &&(String, String)| *host == device.address;
                let known = hosts.iter().filter(is_here).map(|(_, id)| id.clone());
                let known = known.collect();
                let step = DiscoveryStep::Device { device, known };
                (step, Some((steps, running, hosts)))
            }
            Some(Step::Progress { done, total }) => {
                let step = DiscoveryStep::Progress { done, total };
                (step, Some((steps, running, hosts)))
            }
            None => (DiscoveryStep::Finished, None),
        };
        let mut line = serde_json::to_vec(&step).ok()?;
        line.push(b'\n');
        Some((Ok::<_, Infallible>(line), state))
    });
    let kind = [(header::CONTENT_TYPE, "application/x-ndjson")];
    Ok((kind, Body::from_stream(lines)).into_response())
}
