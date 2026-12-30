//! The task behind a hub: connects, reads, keeps the subscriptions and connects again.

use std::{sync::Arc, time::Duration};

use rumqttc::{AsyncClient, Event, EventLoop, Packet as Incoming, SubscribeReasonCode};
use tokio::time::{Instant, sleep, timeout};

use super::{
    hub::{Access, Hub, Link, send},
    permit::Packet,
    trouble::Why,
};

/// Filters in one SUBSCRIBE packet, so that it stays small with hundreds of devices.
const FILTERS_AT_ONCE: usize = 64;
/// A broker that does not confirm a subscription for this long is not working.
const PATIENCE: Duration = Duration::from_secs(10);

/// Marks the hub as ended even if the runtime drops the task.
struct Leaving(Arc<Hub>);

impl Drop for Leaving {
    fn drop(&mut self) {
        self.0.abandoned();
    }
}

pub fn start(hub: Arc<Hub>) {
    let leaving = Leaving(hub);
    tokio::spawn(async move { run(&leaving.0).await });
}

enum Ending {
    Idle,
    Refused,
    Lost(Why),
}

async fn run(hub: &Hub) {
    let mut pause = hub.limits.first_pause;
    loop {
        let started = Instant::now();
        match session(hub).await {
            Ending::Idle => return,
            Ending::Refused => return hub.set_link(Link::Refused),
            Ending::Lost(why) => hub.set_link(Link::Down(why)),
        }
        // Only a connection that held for a while proves that the broker is well again.
        if started.elapsed() > hub.limits.longest_pause {
            pause = hub.limits.first_pause;
        }
        sleep(pause).await;
        if hub.end_if_idle() {
            return;
        }
        pause = (pause * 2).min(hub.limits.longest_pause);
    }
}

async fn session(hub: &Hub) -> Ending {
    if !hub.settings.is_known_host().await {
        return Ending::Lost(Why::NoSuchHost);
    }
    let (client, events) = match hub.settings.client() {
        Ok(pair) => pair,
        Err(e) => return Ending::Lost(Why::of_tls(&e)),
    };
    // Neither side is interrupted in the middle of a packet: both run until one ends.
    tokio::select! {
        ending = read(hub, &client, events) => ending,
        ending = keep(hub, &client) => ending,
    }
}

async fn read(hub: &Hub, client: &AsyncClient, mut events: EventLoop) -> Ending {
    loop {
        match events.poll().await {
            Ok(Event::Incoming(Incoming::ConnAck(_))) => hub.opened(client.clone()),
            Ok(Event::Incoming(Incoming::Publish(p))) => {
                hub.arrived(&p.topic, &p.payload, p.retain);
            }
            Ok(_) => {}
            // After our own goodbye the broker may also be the first to hang up.
            Err(_) if matches!(hub.state().link, Link::Ended) => return Ending::Idle,
            Err(e) => return Why::of(&e).map_or(Ending::Refused, Ending::Lost),
        }
    }
}

/// Subscribes to what is asked for and lets go of what is not.
async fn keep(hub: &Hub, client: &AsyncClient) -> Ending {
    let look = (hub.limits.idle / 20).max(Duration::from_millis(20));
    loop {
        // Also looks around without being woken, to notice when the questions stop.
        let _ = timeout(look, hub.wanted.notified()).await;
        if hub.end_if_idle() {
            // `read` returns when the goodbye is out and ends the session.
            if client.disconnect_now().await.is_err() {
                return Ending::Idle;
            }
            std::future::pending::<()>().await;
        }
        if !matches!(hub.state().link, Link::Up(_)) {
            continue;
        }
        let idle = hub.drop_idle();
        for filters in idle.chunks(FILTERS_AT_ONCE) {
            let packet = Packet::Unsubscribe(filters.to_vec());
            if send(client, hub.list(), packet).await.is_err() {
                return Ending::Lost(Why::Dropped);
            }
        }
        while let Some(batch) = next_batch(hub) {
            match timeout(PATIENCE, subscribe(hub, client, batch)).await {
                Ok(Ok(())) => {}
                Ok(Err(())) => return Ending::Lost(Why::Dropped),
                Err(_) => return Ending::Lost(Why::Silent),
            }
        }
    }
}

type Batch = Vec<(String, Vec<String>)>;

fn next_batch(hub: &Hub) -> Option<Batch> {
    let mut batch = Batch::new();
    let mut count = 0;
    for (name, watch) in &mut hub.state().watches {
        if watch.access == Access::Pending && count < FILTERS_AT_ONCE {
            watch.access = Access::Asked;
            count += watch.subject.filters.len();
            batch.push((name.clone(), watch.subject.filters.clone()));
        }
    }
    (!batch.is_empty()).then_some(batch)
}

async fn subscribe(hub: &Hub, client: &AsyncClient, batch: Batch) -> Result<(), ()> {
    let filters = batch.iter().flat_map(|(_, f)| f.clone()).collect();
    let notice = send(client, hub.list(), Packet::Subscribe(filters))
        .await
        .map_err(drop)?
        .ok_or(())?;
    let answer = notice.wait_async().await.map_err(drop)?;
    let mut codes = answer.return_codes.into_iter();
    for (name, filters) in batch {
        // One closed topic is enough to make the picture of a device wrong.
        let granted = codes
            .by_ref()
            .take(filters.len())
            .filter(|c| matches!(c, SubscribeReasonCode::Success(_)))
            .count();
        let access = if granted == filters.len() {
            Access::Open
        } else {
            Access::Denied(Instant::now())
        };
        hub.granted(&name, access);
    }
    Ok(())
}
