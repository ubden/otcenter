//! HTTPS with limits. [`Client::send`] is the only way onto the wire.

use std::{error::Error, io, time::Duration};

use bytes::Bytes;
use otc_core::{DriverError, DriverResult, Endpoint};
use reqwest::{Method, Response, header, redirect::Policy};
use rustls::ClientConfig;
use serde::Deserialize;
use serde_json::Value;
use tokio::{task::yield_now, time::timeout};

use super::{
    permit::{Call, Content, Errand, Request, Right, permitted},
    settings::{Refused, Settings},
};

const MAX_ANSWER: usize = 1 << 20;
/// A whole answer may take this many times as long as its start.
const PATIENCE: u32 = 10;

/// What a method gave, or the number of its error.
pub type Outcome = Result<Value, i64>;
/// The code for a missing right and for a token that is no longer valid.
pub const DENIED: i64 = 2;

pub struct Client {
    http: reqwest::Client,
    tls: ClientConfig,
    refused: Refused,
    base: String,
    timeout: Duration,
    next_id: u32,
}

#[derive(Deserialize)]
struct Reply {
    jsonrpc: String,
    id: Option<Value>,
    result: Option<Value>,
    error: Option<Fault>,
}

#[derive(Deserialize)]
struct Fault {
    code: i64,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Replies {
    All(Vec<Reply>),
    /// The request was turned down as a whole.
    One(Reply),
}

impl Client {
    pub fn new(settings: &Settings, ep: &Endpoint) -> DriverResult<Self> {
        let (tls, refused) = settings.tls()?;
        Ok(Self {
            http: http(&tls, ep.timeout)?,
            tls,
            refused,
            base: settings.base.clone(),
            timeout: ep.timeout,
            next_id: 1,
        })
    }

    /// The longest silence during a backup. One minute with the usual time limit, and never
    /// so long that the session ends.
    pub fn patience(&self) -> Duration {
        (self.timeout * 20).min(Duration::from_secs(60))
    }

    /// Changes with every request.
    pub fn next_id(&self) -> u32 {
        self.next_id
    }

    /// Calls the methods in one request. The outcomes have the order of the calls.
    pub async fn call(
        &mut self,
        errand: Errand<'_>,
        calls: Vec<Call>,
        token: &str,
    ) -> DriverResult<Vec<Outcome>> {
        let (first, count) = (self.next_id, calls.len());
        let request = Request::calls(calls);
        // Nobody could close a ticket whose number came too late.
        let limit = match errand {
            Errand::Backup | Errand::Restore(_) => self.patience(),
            _ => self.timeout,
        };
        let answer = match self.send(errand, &request, token, limit).await {
            Ok(response) => self.outcomes(response, first, count).await,
            Err(error) => Err(error),
        };
        if answer.is_err() {
            // What still arrives on this connection must not pass for the next answer.
            self.http = http(&self.tls, self.timeout)?;
        }
        answer
    }

    /// The file behind a ticket. `patience` is the longest silence, `received` hears how
    /// much has arrived.
    pub async fn download(
        &mut self,
        ticket: &str,
        largest: u64,
        patience: Duration,
        received: impl Fn(u64) + Send,
    ) -> DriverResult<Vec<u8>> {
        let request = Request::download(ticket);
        // The CPU does not ask for the token here, so it is not sent.
        let response = self
            .send(Errand::Ticket(ticket), &request, "", patience)
            .await?;
        match response.status().as_u16() {
            200 => read(response, largest as usize, patience, received).await,
            status => Err(DriverError::protocol(format!(
                "the CPU answered the download with status {status}"
            ))),
        }
    }

    /// Sends the file of a restore and returns the status. The CPU may break this off when it
    /// starts again. `longest` is for the whole way.
    pub async fn upload(
        &mut self,
        right: &Right,
        ticket: &str,
        file: Bytes,
        longest: Duration,
    ) -> DriverResult<u16> {
        let request = Request::upload(ticket, file);
        let errand = Errand::Upload(right, ticket);
        let response = self.send(errand, &request, "", longest).await?;
        Ok(response.status().as_u16())
    }

    /// A few bytes too many here can stop a machine, so nothing leaves unchecked.
    pub async fn send(
        &mut self,
        errand: Errand<'_>,
        request: &Request,
        token: &str,
        patience: Duration,
    ) -> DriverResult<Response> {
        let body = permitted(request, errand, self.next_id)?;
        let url = format!("{}{}", self.base, request.path);
        let mut http = match &request.content {
            Content::Calls(calls) => {
                self.next_id = self.next_id.wrapping_add(calls.len() as u32);
                self.http
                    .request(Method::POST, url)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(body)
            }
            Content::Ticket(id) => self.http.request(Method::GET, format!("{url}?id={id}")),
            Content::File(id, _) => self
                .http
                .request(Method::POST, format!("{url}?id={id}"))
                .header(header::CONTENT_TYPE, "application/octet-stream")
                .body(body),
        };
        if !token.is_empty() {
            http = http.header("X-Auth-Token", token);
        }
        timeout(patience, http.send())
            .await
            .map_err(|_| DriverError::Timeout)?
            .map_err(|e| self.failure(&e))
    }

    async fn outcomes(
        &self,
        response: Response,
        first: u32,
        count: usize,
    ) -> DriverResult<Vec<Outcome>> {
        match response.status().as_u16() {
            200 | 201 => {}
            // Not described for this address, but it can only mean the token.
            401 | 403 => return Ok(vec![Err(DENIED); count]),
            status => {
                return Err(DriverError::protocol(format!(
                    "the Web API answered with status {status}"
                )));
            }
        }
        let whole = read(response, MAX_ANSWER, self.timeout, |_| {});
        let body = timeout(self.timeout * PATIENCE, whole)
            .await
            .map_err(|_| DriverError::Timeout)??;
        // Lets the connection become free for the next request, which would otherwise open
        // a second one.
        yield_now().await;
        matched(&body, first, count)
    }

    /// In our own words: the texts of the library name the whole address, ticket included.
    fn failure(&self, error: &reqwest::Error) -> DriverError {
        if let Some(sha256) = self.refused.take() {
            return DriverError::Precondition(format!(
                "the certificate of the CPU is not known here or was renewed. {ITS_SHA256}\
                 {sha256}. Compare it with the certificate in TIA Portal before you enter it; \
                 if it differs, somebody may sit in between"
            ));
        }
        if error.is_timeout() {
            DriverError::Timeout
        } else if is_about_tls(error) {
            DriverError::Precondition(
                "no encrypted connection; check that the web server of the CPU uses this port"
                    .into(),
            )
        } else if error.is_connect() {
            DriverError::Unreachable(
                "no connection; check the address and that the web server is on for this \
                 interface of the CPU"
                    .into(),
            )
        } else {
            DriverError::protocol("the answer broke off or is no HTTP")
        }
    }
}

const ITS_SHA256: &str = "Its SHA-256 is ";

/// The certificate that such an error speaks of.
pub fn presented(e: &DriverError) -> Option<String> {
    let DriverError::Precondition(text) = e else {
        return None;
    };
    let (_, seen) = text.split_once(ITS_SHA256)?;
    Some(seen.split('.').next()?.into())
}

fn http(tls: &ClientConfig, patience: Duration) -> DriverResult<reqwest::Client> {
    reqwest::Client::builder()
        .tls_backend_preconfigured(tls.clone())
        .https_only(true)
        .connect_timeout(patience)
        // The CPU keeps two connections for its web server.
        .pool_max_idle_per_host(1)
        // Another address could be another device, and would get the password.
        .redirect(Policy::none())
        .no_proxy()
        .no_gzip()
        .no_brotli()
        .no_zstd()
        .no_deflate()
        .build()
        .map_err(|e| DriverError::Io(e.to_string()))
}

async fn read(
    mut response: Response,
    largest: usize,
    patience: Duration,
    received: impl Fn(u64),
) -> DriverResult<Vec<u8>> {
    let too_large = || DriverError::protocol(format!("more than {} MB", largest >> 20));
    if response
        .content_length()
        .is_some_and(|n| n > largest as u64)
    {
        return Err(too_large());
    }
    let mut body = Vec::new();
    loop {
        let part = timeout(patience, response.chunk())
            .await
            .map_err(|_| DriverError::Timeout)?
            .map_err(|_| DriverError::protocol("the answer broke off"))?;
        let Some(part) = part else { return Ok(body) };
        if body.len() + part.len() > largest {
            return Err(too_large());
        }
        body.extend_from_slice(&part);
        received(body.len() as u64);
    }
}

/// Puts the replies into the order of the calls. Each call needs exactly one of its own.
fn matched(body: &[u8], first: u32, count: usize) -> DriverResult<Vec<Outcome>> {
    let foreign = || DriverError::protocol("the answer does not belong to the question");
    // The reason would quote the answer, which can hold a token.
    let replies = serde_json::from_slice(body)
        .map_err(|_| DriverError::protocol("this is not an answer of the Web API"))?;
    let replies = match replies {
        Replies::All(replies) => replies,
        Replies::One(Reply { error: Some(e), .. }) => {
            return Err(DriverError::protocol(format!(
                "the CPU turned the whole request down with code {}",
                e.code
            )));
        }
        Replies::One(_) => return Err(foreign()),
    };
    let mut found: Vec<Option<Outcome>> = vec![None; count];
    for reply in replies {
        let id = reply.id.as_ref().and_then(Value::as_u64);
        let place = id
            .and_then(|id| id.checked_sub(first.into()))
            .and_then(|at| found.get_mut(at as usize))
            .filter(|place| place.is_none() && reply.jsonrpc == "2.0")
            .ok_or_else(foreign)?;
        *place = Some(match (reply.result, reply.error) {
            (Some(result), None) => Ok(result),
            (None, Some(fault)) => Err(fault.code),
            _ => return Err(foreign()),
        });
    }
    let all: Option<Vec<_>> = found.into_iter().collect();
    all.ok_or_else(foreign)
}

fn is_about_tls(error: &reqwest::Error) -> bool {
    let mut next = error.source();
    while let Some(e) = next {
        if e.is::<rustls::Error>() {
            return true;
        }
        // TLS errors travel inside of i/o errors, where `source` would skip them.
        let inner = e.downcast_ref::<io::Error>().and_then(|e| e.get_ref());
        next = match inner {
            Some(inner) => Some(inner),
            None => e.source(),
        };
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replies_find_their_calls_by_number() {
        let body = br#"[{"jsonrpc":"2.0","id":8,"error":{"code":2,"message":"Permission denied"}},
                        {"id":7,"result":"run","jsonrpc":"2.0","new":1}]"#;
        let outcomes = matched(body, 7, 2).unwrap();
        assert_eq!(outcomes, [Ok(Value::from("run")), Err(2)]);
    }

    #[test]
    fn a_short_foreign_or_doubled_answer_is_none() {
        let one = |id: &str| format!(r#"{{"jsonrpc":"2.0","id":{id},"result":true}}"#);
        for body in [
            "".to_owned(),
            "true".into(),
            "[]".into(),
            one("7"),
            format!("[{}]", one("7")),
            format!("[{},{}]", one("7"), one("7")),
            format!("[{},{}]", one("7"), one("9")),
            format!("[{},{}]", one("6"), one("7")),
            format!("[{},{}]", one("7"), one("\"8\"")),
            format!("[{},{}]", one("7"), one("8").replace("2.0", "1.0")),
            format!("[{},{}]", one("7"), one("8").replace("result", "nothing")),
            format!("[{},{},{}]", one("7"), one("8"), one("9")),
            format!("[{},{}", one("7"), one("8")),
        ] {
            assert!(matched(body.as_bytes(), 7, 2).is_err(), "{body}");
        }
    }
}
