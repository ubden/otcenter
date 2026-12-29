//! HTTP to a small board: one address, hard limits, no detours. Which requests are allowed
//! is decided by the driver, in the one function that calls [`Http::send`].

use std::{error::Error, io, sync::Arc, time::Duration};

use base64::{Engine, prelude::BASE64_STANDARD};
use otc_core::{DriverError, DriverResult, Endpoint};
use reqwest::{Method, Response, header, redirect::Policy};
use rustls::{ClientConfig, RootCertStore};
use serde::de::DeserializeOwned;
use tokio::time::timeout;

const MAX_ANSWER: usize = 1 << 20;
/// What a parsed answer may take in memory, estimated before it is parsed.
const MAX_MEMORY: usize = 64 << 20;
/// A slow board may take this many times as long for a whole answer as for its start.
const PATIENCE: u32 = 4;

pub struct Http {
    client: reqwest::Client,
    /// Such as `http://10.0.0.7:80`.
    pub base: String,
    timeout: Duration,
}

pub struct Answer {
    pub status: u16,
    /// What the board wants to see before it answers.
    pub challenge: Option<String>,
    body: Vec<u8>,
}

#[derive(Debug)]
pub struct Failure {
    pub error: DriverError,
    /// The board let us in, and then nothing came: silence, or the end of the connection.
    pub is_mute: bool,
}

impl From<Failure> for DriverError {
    fn from(failure: Failure) -> Self {
        failure.error
    }
}

impl Http {
    pub fn new(ep: &Endpoint, default_port: u16) -> DriverResult<Self> {
        let io = |e: &dyn Error| DriverError::Io(e.to_string());
        let client = reqwest::Client::builder()
            .tls_backend_preconfigured(no_tls().map_err(|e| io(&e))?)
            .connect_timeout(ep.timeout)
            // Another address could be another device, and would get the password.
            .redirect(Policy::none())
            // A board has only a few connections; none is kept.
            .pool_max_idle_per_host(0)
            .no_proxy()
            .no_gzip()
            .no_brotli()
            .no_zstd()
            .no_deflate()
            .build()
            .map_err(|e| io(&e))?;
        Ok(Self {
            client,
            base: base(ep, default_port)?,
            timeout: ep.timeout,
        })
    }

    /// Asks with `GET`, or with `POST` when there is content.
    pub async fn send(
        &self,
        path: &str,
        authorization: Option<&str>,
        json: Option<Vec<u8>>,
    ) -> Result<Answer, Failure> {
        let method = match json {
            Some(_) => Method::POST,
            None => Method::GET,
        };
        let mut request = self.client.request(method, format!("{}{path}", self.base));
        if let Some(value) = authorization {
            request = request.header(header::AUTHORIZATION, value);
        }
        if let Some(json) = json {
            request = request
                .header(header::CONTENT_TYPE, "application/json")
                .body(json);
        }
        let later = |error| Failure {
            error,
            is_mute: false,
        };
        // The connection alone has one time limit of its own, so when this one is over the
        // board has let us in and stays silent.
        let response = timeout(self.timeout * 2, request.send())
            .await
            .map_err(|_| Failure {
                error: DriverError::Timeout,
                is_mute: true,
            })?
            .map_err(|e| Failure {
                is_mute: !e.is_connect() && broke_off(&e),
                error: failure(&e),
            })?;
        let status = response.status().as_u16();
        let header = |name| response.headers().get(name).and_then(|v| v.to_str().ok());
        let challenge = header(header::WWW_AUTHENTICATE).map(str::to_owned);
        let to_https = header(header::LOCATION).is_some_and(|l| l.starts_with("https:"));
        if (300..400).contains(&status) && to_https {
            return Err(later(DriverError::Unsupported(
                "the device answers only over HTTPS, which this connection does not speak yet"
                    .into(),
            )));
        }
        let body = timeout(self.timeout * PATIENCE, self.read(response))
            .await
            .map_err(|_| later(DriverError::Timeout))?
            .map_err(later)?;
        Ok(Answer {
            status,
            challenge,
            body,
        })
    }

    async fn read(&self, mut response: Response) -> DriverResult<Vec<u8>> {
        let too_large = || DriverError::protocol("the answer is too large");
        if response
            .content_length()
            .is_some_and(|n| n > MAX_ANSWER as u64)
        {
            return Err(too_large());
        }
        let mut body = Vec::new();
        let body = loop {
            let part = timeout(self.timeout, response.chunk())
                .await
                .map_err(|_| DriverError::Timeout)?
                .map_err(|e| failure(&e))?;
            let Some(part) = part else { break body };
            if body.len() + part.len() > MAX_ANSWER {
                return Err(too_large());
            }
            body.extend_from_slice(&part);
        };
        match memory_of(&body) > MAX_MEMORY {
            true => Err(too_large()),
            false => Ok(body),
        }
    }
}

impl Answer {
    pub fn body(&self) -> &[u8] {
        &self.body
    }

    /// `None` when it is something else. The reason would quote the answer.
    pub fn json<T: DeserializeOwned>(&self) -> Option<T> {
        serde_json::from_slice(&self.body).ok()
    }
}

/// `Authorization` for a board that wants to read name and password as they are.
pub fn basic(user: &str, password: &str) -> String {
    let both = format!("{user}:{password}");
    format!("Basic {}", BASE64_STANDARD.encode(both))
}

/// Nothing here is encrypted; the library wants to be told so.
#[allow(deprecated)] // As in the driver for Node-RED: the provider without a C tool chain.
fn no_tls() -> Result<ClientConfig, rustls::Error> {
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    Ok(ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()?
        .with_root_certificates(RootCertStore::empty())
        .with_no_client_auth())
}

fn base(ep: &Endpoint, default_port: u16) -> DriverResult<String> {
    let host = ep.host.trim().trim_matches(['[', ']']);
    let fits = |c: char| c.is_alphanumeric() || matches!(c, '.' | '-' | '_' | ':');
    if host.is_empty() || !host.chars().all(fits) {
        return Err(DriverError::Precondition(
            "the address of the device is missing or not valid".into(),
        ));
    }
    let shown = match host.contains(':') {
        true => format!("[{host}]"),
        false => host.to_owned(),
    };
    Ok(format!(
        "http://{shown}:{}",
        ep.port.unwrap_or(default_port)
    ))
}

/// Brackets and commas outside of texts tell how much the parsed form needs: a few bytes
/// such as `{"a":1}` can take several hundred.
fn memory_of(json: &[u8]) -> usize {
    let (mut size, mut in_text, mut escaped) = (json.len(), false, false);
    for b in json {
        match b {
            _ if escaped => escaped = false,
            b'\\' if in_text => escaped = true,
            b'"' => in_text = !in_text,
            _ if in_text => {}
            b'{' => size += 640,
            b'[' => size += 160,
            b',' => size += 32,
            _ => {}
        }
    }
    size
}

/// The kinds of trouble in our own words: the texts of the library name whole addresses and
/// its own inner parts.
fn failure(error: &reqwest::Error) -> DriverError {
    if error.is_timeout() {
        return DriverError::Timeout;
    }
    let mut source = error.source();
    while let Some(e) = source {
        if let Some(io) = e.downcast_ref::<io::Error>() {
            match DriverError::from(io::Error::from(io.kind())) {
                // An unknown host name has no kind of its own.
                DriverError::Io(_) => break,
                other => return other,
            }
        }
        source = e.source();
    }
    if error.is_connect() {
        DriverError::Unreachable("no connection; check the address and the port".into())
    } else {
        DriverError::protocol("the answer broke off or is no HTTP")
    }
}

/// Whether the other side hung up in good order instead of sending something unreadable. A
/// broken line is something else and may be better in a moment.
fn broke_off(error: &reqwest::Error) -> bool {
    // The library below keeps this kind to itself; only its words get out.
    const HUNG_UP: &str = "connection closed before message completed";
    let mut source = error.source();
    while let Some(e) = source {
        if e.to_string() == HUNG_UP {
            return true;
        }
        source = e.source();
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_cannot_smuggle_in_another_request() {
        let of = |host: &str| base(&Endpoint::new(host), 80);
        assert_eq!(of("10.0.0.7").unwrap(), "http://10.0.0.7:80");
        assert_eq!(of("fe80::1").unwrap(), "http://[fe80::1]:80");
        for host in ["", "a/b", "user:p@host", "host?x", "a b", "h#x", "h%2f"] {
            assert!(of(host).is_err(), "{host}");
        }
    }

    #[test]
    fn memory_is_estimated_from_the_structure_and_not_from_texts() {
        assert!(memory_of(br#"{"a":1}"#) > 600);
        let text = br#""{\"[,{{{""#;
        assert_eq!(memory_of(text), text.len());
    }
}
