//! Keeps the connection of each computer between two calls. A sign-in costs a small
//! board more than the answer itself, and each one leaves lines in its log.

use std::{
    collections::HashMap,
    future::Future,
    sync::{Arc, Mutex, PoisonError},
    time::Duration,
};

use otc_core::{DriverError, DriverResult, Endpoint};
use tokio::{sync::Mutex as AsyncMutex, time::Instant};

use super::{settings::Settings, ssh::Session, trouble::Trouble};

/// A refused sign-in is forgotten when nobody asked for so long.
const REMEMBERED: Duration = Duration::from_secs(24 * 3600);

#[derive(Default)]
struct Slot {
    session: Option<Arc<Session>>,
    refused: Option<DriverError>,
}

struct Place {
    used: Instant,
    slot: Arc<AsyncMutex<Slot>>,
}

static PLACES: Mutex<Option<HashMap<String, Place>>> = Mutex::new(None);

fn slot(key: String) -> Arc<AsyncMutex<Slot>> {
    let mut places = PLACES.lock().unwrap_or_else(PoisonError::into_inner);
    let places = places.get_or_insert_default();
    let now = Instant::now();
    places.retain(|_, p| now.saturating_duration_since(p.used) < REMEMBERED);
    let place = places.entry(key).or_insert_with(|| Place {
        used: now,
        slot: Arc::default(),
    });
    place.used = now;
    place.slot.clone()
}

/// Lets the credentials of this endpoint be tried once more.
pub async fn forget_refusal(ep: &Endpoint) -> DriverResult<()> {
    let slot = slot(Settings::of(ep)?.key(ep));
    slot.lock().await.refused = None;
    Ok(())
}

/// Runs `work` on the kept connection or on a new one. When a kept connection turns out
/// to be dead, for example after a restart, the work is done once more on a new one.
pub async fn with<T, F, W>(ep: &Endpoint, work: F) -> Result<T, Trouble>
where
    F: Fn(Arc<Session>) -> W,
    W: Future<Output = DriverResult<T>>,
{
    let settings = Settings::of(ep)?;
    let slot = slot(settings.key(ep));
    let (session, kept) = take(&slot, ep, &settings).await?;
    match work(session.clone()).await {
        Err(e) if kept && e.is_transient() => {
            drop_from(&slot, &session).await;
            let (session, _) = take(&slot, ep, &settings).await?;
            finish(&slot, &session, work(session.clone()).await).await
        }
        result => finish(&slot, &session, result).await,
    }
}

async fn take(
    slot: &AsyncMutex<Slot>,
    ep: &Endpoint,
    settings: &Settings,
) -> Result<(Arc<Session>, bool), Trouble> {
    let mut slot = slot.lock().await;
    if let Some(e) = &slot.refused {
        return Err(e.clone().into());
    }
    if let Some(session) = slot.session.as_ref().filter(|s| !s.is_closed()) {
        return Ok((session.clone(), true));
    }
    slot.session = None;
    match Session::open(ep, settings).await {
        Ok(session) => {
            let session = Arc::new(session);
            slot.session = Some(session.clone());
            Ok((session, false))
        }
        Err(trouble) => {
            if let Trouble::Refused(e) = &trouble {
                slot.refused = Some(e.clone());
            }
            Err(trouble)
        }
    }
}

/// After a lost or senseless answer nobody knows what the connection would bring next.
async fn finish<T>(
    slot: &AsyncMutex<Slot>,
    session: &Arc<Session>,
    result: DriverResult<T>,
) -> Result<T, Trouble> {
    if let Err(e) = &result
        && (e.is_transient() || matches!(e, DriverError::Protocol(_)))
    {
        drop_from(slot, session).await;
    }
    Ok(result?)
}

async fn drop_from(slot: &AsyncMutex<Slot>, session: &Arc<Session>) {
    let mut slot = slot.lock().await;
    if slot
        .session
        .as_ref()
        .is_some_and(|s| Arc::ptr_eq(s, session))
    {
        slot.session = None;
    }
}
