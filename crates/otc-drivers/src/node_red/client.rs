//! HTTP with limits. [`Client::exchange`] is the only way onto the wire.

use std::{error::Error, io, time::Duration};

use otc_core::{DriverError, DriverResult, Endpoint};
use reqwest::{Method, Response, header, redirect::Policy};
use serde::{Serialize, de::DeserializeOwned};
use tokio::time::timeout;

use super::{
    permit::{Body, Node, Request, Rights, check},
    settings::{Settings, Tls},
};

/// A real program has a few megabytes at most.
const MAX_FLOWS: usize = 16 << 20;
const MAX_ANSWER: usize = 4 << 20;
/// What a parsed answer may take in memory, estimated before it is parsed.
const MAX_MEMORY: usize = 256 << 20;
/// A slow board may take this many times as long for a whole answer as for its start.
const PATIENCE: u32 = 10;
/// Before Node-RED confirms a new program it stops every node, for which each has 15 s.
const DEPLOY: Duration = Duration::from_secs(60);

pub struct Client {
    http: reqwest::Client,
    base: String,
    timeout: Duration,
}

pub struct Answer {
    pub status: u16,
    body: Vec<u8>,
}

/// The program as it goes over the wire. The revision always goes with it.
#[derive(Serialize)]
struct Deploy<'a> {
    rev: &'a str,
    flows: &'a [Node],
}

impl Client {
    pub fn new(settings: &Settings, ep: &Endpoint) -> DriverResult<Self> {
        let io = |e: &dyn Error| DriverError::Io(e.to_string());
        let http = reqwest::Client::builder()
            .tls_backend_preconfigured(settings.client_config().map_err(|e| io(&e))?)
            .https_only(settings.tls != Tls::Off)
            .connect_timeout(ep.timeout)
            // Another address could be another device, and would get the token.
            .redirect(Policy::none())
            .no_proxy()
            .no_gzip()
            .no_brotli()
            .no_zstd()
            .no_deflate()
            .build()
            .map_err(|e| io(&e))?;
        Ok(Self {
            http,
            base: settings.base.clone(),
            timeout: ep.timeout,
        })
    }

    pub async fn exchange(
        &self,
        rights: Rights<'_>,
        request: Request,
        token: Option<&str>,
    ) -> DriverResult<Answer> {
        check(&request, rights)?;
        let method = match request.method {
            "POST" => Method::POST,
            _ => Method::GET,
        };
        let mut http = self
            .http
            .request(method, format!("{}{}", self.base, request.path))
            // Exactly this, or Node-RED sends the web page of the modules instead of a list.
            .header(header::ACCEPT, "application/json")
            .header("Node-RED-API-Version", "v2");
        if let Some(token) = token {
            http = http.bearer_auth(token);
        }
        let mut patience = self.timeout;
        http = match &request.body {
            Body::None => http,
            Body::Form(form) => http.form(form),
            Body::Flows { rev, flows } => {
                patience = patience.max(DEPLOY);
                http.json(&Deploy { rev, flows })
            }
        };
        let largest = match request.path {
            "/flows" => MAX_FLOWS,
            _ => MAX_ANSWER,
        };
        let response = timeout(patience, http.send())
            .await
            .map_err(|_| DriverError::Timeout)?
            .map_err(|e| failure(&e))?;
        let status = response.status().as_u16();
        let body = timeout(self.timeout * PATIENCE, self.read(response, largest))
            .await
            .map_err(|_| DriverError::Timeout)??;
        Ok(Answer { status, body })
    }

    pub async fn get(&self, path: &'static str, token: Option<&str>) -> DriverResult<Answer> {
        self.exchange(Rights::Read, Request::get(path), token).await
    }

    async fn read(&self, mut response: Response, largest: usize) -> DriverResult<Vec<u8>> {
        let too_large = || DriverError::protocol(format!("answer above {} MB", largest >> 20));
        if response
            .content_length()
            .is_some_and(|n| n > largest as u64)
        {
            return Err(too_large());
        }
        let mut body = Vec::new();
        loop {
            let part = timeout(self.timeout, response.chunk())
                .await
                .map_err(|_| DriverError::Timeout)?
                .map_err(|e| failure(&e))?;
            let Some(part) = part else { return Ok(body) };
            if body.len() + part.len() > largest {
                return Err(too_large());
            }
            body.extend_from_slice(&part);
        }
    }
}

impl Answer {
    pub fn mentions(&self, words: &str) -> bool {
        let words = words.as_bytes();
        self.body.windows(words.len()).any(|w| w == words)
    }

    /// Whether the token is useless now. The runtime may have forgotten it before.
    pub fn ends_token(&self) -> DriverResult<()> {
        match self.status {
            200..=299 | 401 | 404 => Ok(()),
            status => Err(DriverError::protocol(format!("status {status}"))),
        }
    }

    /// The runtime wants a sign-in, or this one does not reach far enough.
    pub fn is_refused(&self) -> bool {
        matches!(self.status, 401 | 403)
    }

    /// This version does not have the address.
    pub fn is_unknown(&self) -> bool {
        self.status == 404
    }

    pub fn json<T: DeserializeOwned>(&self) -> DriverResult<T> {
        if memory_of(&self.body) > MAX_MEMORY {
            return Err(DriverError::protocol("answer with too many values"));
        }
        // The reason would quote the answer, which can hold anything.
        serde_json::from_slice(&self.body)
            .map_err(|_| DriverError::protocol("this is not an answer of Node-RED"))
    }

    /// The content, or what the refusal of `path` means.
    pub fn expect<T: DeserializeOwned>(&self, path: &str) -> DriverResult<T> {
        match self.status {
            200 => self.json(),
            401 | 403 => Err(DriverError::Protected(format!(
                "the account may not read {path}"
            ))),
            status => Err(DriverError::protocol(format!(
                "{path} answered with status {status}; check the address and the option root"
            ))),
        }
    }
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
            b',' => size += 128,
            _ => {}
        }
    }
    size
}

/// The kinds of trouble in our own words: the texts of the library name the whole address.
fn failure(error: &reqwest::Error) -> DriverError {
    if error.is_timeout() {
        return DriverError::Timeout;
    }
    let mut source = error.source();
    while let Some(e) = source {
        if let Some(tls) = e.downcast_ref::<rustls::Error>() {
            return of_tls(tls);
        }
        source = match e.downcast_ref::<io::Error>() {
            Some(io) => match io.get_ref() {
                // TLS errors travel inside of i/o errors, sometimes two deep. `source`
                // would skip them.
                Some(inner) => Some(inner),
                None => match DriverError::from(io::Error::from(io.kind())) {
                    // An unknown host name has no kind of its own.
                    DriverError::Io(_) if error.is_connect() => break,
                    other => return other,
                },
            },
            None => e.source(),
        };
    }
    if error.is_connect() {
        DriverError::Unreachable("no connection; check the address and the port".into())
    } else {
        DriverError::protocol("the answer broke off or is no HTTP")
    }
}

/// Trying again does not help here, so these are not reported as a lost connection.
fn of_tls(error: &rustls::Error) -> DriverError {
    DriverError::Precondition(match error {
        rustls::Error::InvalidCertificate(_) => {
            "the runtime does not show the expected certificate; if it was renewed, enter the \
             new fingerprint, if not, somebody may sit in between"
                .into()
        }
        _ => "no encrypted connection; check that the runtime uses https at this port".into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_is_estimated_from_the_structure_and_not_from_texts() {
        let small = memory_of(br#"{"a":1}"#);
        assert!(small > 600);
        let text = br#""{\"[,{{{""#;
        assert_eq!(memory_of(text), text.len());
    }
}
