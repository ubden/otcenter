//! Program files that wait for one board, each under an address that works once.
//!
//! Whoever knows the address gets the program. So it stands in the signed job for the board
//! and nowhere else: only its hash is kept here, and nothing in this file can be printed.

use std::{
    collections::HashMap,
    convert::Infallible,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering::SeqCst},
    },
    time::{Duration, Instant},
};

use axum::{
    body::{Body, Bytes},
    http::header,
    response::{IntoResponse, Response},
};
use futures_util::stream;
use otc_core::sha256_hex;
use otc_store::{StoreResult, random_bytes};

/// Route of the files on the encrypted listener.
pub const ROUTE: &str = "/iot/v1/files/{token}";
const PIECE: usize = 16 * 1024;

#[derive(Clone, Default)]
pub struct Depot(Arc<Mutex<HashMap<String, Parcel>>>);

/// A file on its way to a board.
pub struct Parcel {
    file: Bytes,
    until: Instant,
    fetched: Arc<AtomicBool>,
}

/// An address that is on offer. Dropping it withdraws the address.
pub struct Place {
    depot: Depot,
    key: String,
    pub path: String,
    fetched: Arc<AtomicBool>,
}

impl Depot {
    pub fn offer(&self, file: Bytes, lasting: Duration) -> StoreResult<Place> {
        let token: String = random_bytes::<32>()?
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        let key = sha256_hex(token.as_bytes());
        let fetched = Arc::<AtomicBool>::default();
        let parcel = Parcel {
            file,
            until: Instant::now() + lasting,
            fetched: fetched.clone(),
        };
        self.0.lock().unwrap().insert(key.clone(), parcel);
        Ok(Place {
            depot: self.clone(),
            key,
            path: ROUTE.replace("{token}", &token),
            fetched,
        })
    }

    /// The file behind an address, for the first one who asks in time.
    pub fn take(&self, token: &str) -> Option<Parcel> {
        let parcel = self.0.lock().unwrap().remove(&sha256_hex(token.as_bytes()));
        parcel.filter(|p| Instant::now() < p.until)
    }
}

impl Place {
    /// Whether the whole file was handed out.
    pub fn fetched(&self) -> bool {
        self.fetched.load(SeqCst)
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        self.depot.0.lock().unwrap().remove(&self.key);
    }
}

impl IntoResponse for Parcel {
    fn into_response(self) -> Response {
        let Self { file, fetched, .. } = self;
        let size = file.len();
        let pieces = (0..size).step_by(PIECE).map(move |at| {
            let end = (at + PIECE).min(size);
            if end == size {
                fetched.store(true, SeqCst);
            }
            Ok::<_, Infallible>(file.slice(at..end))
        });
        (
            [
                (header::CONTENT_TYPE, "application/octet-stream".to_string()),
                (header::CONTENT_LENGTH, size.to_string()),
                (header::CACHE_CONTROL, "no-store".to_string()),
            ],
            Body::from_stream(stream::iter(pieces)),
        )
            .into_response()
    }
}

#[cfg(test)]
mod tests {
    use http_body_util::BodyExt;

    use super::*;

    const MINUTE: Duration = Duration::from_secs(60);

    fn token(place: &Place) -> String {
        place.path.rsplit('/').next().unwrap().into()
    }

    #[tokio::test]
    async fn an_address_works_once() {
        let depot = Depot::default();
        let file = Bytes::from(vec![7; 3 * PIECE + 1]);
        let place = depot.offer(file.clone(), MINUTE).unwrap();
        let token = token(&place);
        assert_eq!(token.len(), 64);
        assert!(depot.take("0").is_none());

        let mut body = depot.take(&token).unwrap().into_response().into_body();
        let first = body.frame().await.unwrap().unwrap().into_data().unwrap();
        assert!(!place.fetched(), "only the beginning was handed out");
        let rest = body.collect().await.unwrap().to_bytes();
        assert_eq!([first, rest].concat(), file);
        assert!(place.fetched());
        assert!(depot.take(&token).is_none());
    }

    #[test]
    fn an_address_ends_with_its_time_and_with_its_load() {
        let depot = Depot::default();
        let file = Bytes::from_static(b"program");
        let late = depot.offer(file.clone(), Duration::ZERO).unwrap();
        assert!(depot.take(&token(&late)).is_none());

        let place = depot.offer(file.clone(), MINUTE).unwrap();
        let other = depot.offer(file, MINUTE).unwrap();
        let gone = token(&place);
        drop(place);
        assert!(depot.take(&gone).is_none());
        assert!(depot.take(&token(&other)).is_some());
    }
}
