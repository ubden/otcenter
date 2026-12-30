//! Boards that announce themselves at an MQTT broker.

use std::{collections::BTreeMap, time::Duration};

use axum::{Json, extract::State};
use otc_core::Endpoint;
use otc_drivers::mqtt::{self, Claim, ZIGBEE_TOPIC};
use otc_store::{Device, devices};
use serde::Serialize;
use ts_rs::TS;

use super::devices::{Address, endpoint};
use crate::{App, auth::Engineer, error::ApiResult};

/// Most boards keep their announcement at the broker, so it arrives at once. The others
/// report within seconds.
const LISTEN: Duration = Duration::from_secs(5);

#[derive(Serialize, TS)]
#[ts(export)]
pub struct BrokerSearch {
    pub boards: Vec<Announced>,
    /// There were more than a search keeps.
    pub truncated: bool,
    /// Topics this account may not listen to.
    pub closed: Vec<String>,
}

#[derive(Serialize, TS)]
#[ts(export)]
pub struct Announced {
    pub claim: Claim,
    /// The device that already reads this board through the same broker.
    pub device_id: Option<String>,
}

/// Listens for a few seconds and changes nothing, neither at the broker nor here.
pub async fn search(
    State(app): State<App>,
    _: Engineer,
    Json(address): Json<Address>,
) -> ApiResult<Json<BrokerSearch>> {
    let ep = endpoint(&app, address).await?;
    let lock = app.monitor.lock(&format!("search:{}", ep.host));
    let _guard = lock.lock().await;
    let found = mqtt::search(&ep, LISTEN).await?;
    let known = app.db.run(|c| devices(c)).await?;
    let boards = found
        .claims
        .into_iter()
        .map(|claim| Announced {
            device_id: known
                .iter()
                .find(|d| reads(d, &ep, &claim))
                .map(|d| d.id.clone()),
            claim,
        })
        .collect();
    Ok(Json(BrokerSearch {
        boards,
        truncated: found.truncated,
        closed: found.closed,
    }))
}

fn reads(d: &Device, broker: &Endpoint, claim: &Claim) -> bool {
    let mut ep = Endpoint::new(&d.host);
    ep.port = d.port;
    ep.options = d.options.clone();
    let place = |options: &BTreeMap<String, String>| {
        let topic = options.get("base_topic").map(|t| t.trim());
        let topic = topic.filter(|t| !t.is_empty()).unwrap_or(ZIGBEE_TOPIC);
        (options.get("device").cloned(), topic.to_owned())
    };
    d.driver.is_some()
        && d.driver == claim.driver
        && place(&d.options) == place(&claim.options)
        && mqtt::broker_of(&ep)
            .is_ok_and(|b| mqtt::broker_of(broker).is_ok_and(|a| a.eq_ignore_ascii_case(&b)))
}
