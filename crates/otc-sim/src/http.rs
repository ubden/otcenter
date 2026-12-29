//! The little of HTTP/1.1 that the web server of a small board speaks.

use std::{
    collections::BTreeMap,
    sync::{Mutex, MutexGuard, PoisonError},
};

use base64::{Engine, prelude::BASE64_STANDARD};
use serde_json::Value;

/// A request as it arrived.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seen {
    pub method: String,
    pub path: String,
    /// Parameters behind the path, decoded.
    pub query: BTreeMap<String, String>,
    /// Names in lower case.
    pub headers: BTreeMap<String, String>,
    pub body: Vec<u8>,
}

impl Seen {
    pub(crate) fn parse(frame: &[u8]) -> Option<Self> {
        let end = end_of_head(frame)?;
        let head = std::str::from_utf8(&frame[..end]).ok()?;
        let mut lines = head.split("\r\n");
        let mut first = lines.next()?.split(' ');
        let (method, target) = (first.next()?, first.next()?);
        let (path, query) = target.split_once('?').unwrap_or((target, ""));
        let pairs = query.split('&').filter(|p| !p.is_empty());
        let headers = lines.filter_map(|l| l.split_once(':'));
        Some(Self {
            method: method.into(),
            path: path.into(),
            query: pairs
                .map(|p| p.split_once('=').unwrap_or((p, "")))
                .map(|(k, v)| (decoded(k), decoded(v)))
                .collect(),
            headers: headers
                .map(|(k, v)| (k.to_ascii_lowercase(), v.trim().to_owned()))
                .collect(),
            body: frame[end..].to_vec(),
        })
    }

    pub fn header(&self, name: &str) -> &str {
        self.headers.get(name).map_or("", String::as_str)
    }

    /// Name and password of the header `Authorization: Basic`.
    pub fn basic(&self) -> Option<(String, String)> {
        let text = self.header("authorization").strip_prefix("Basic ")?;
        let text = String::from_utf8(BASE64_STANDARD.decode(text).ok()?).ok()?;
        let (user, password) = text.split_once(':')?;
        Some((user.into(), password.into()))
    }
}

pub(crate) fn frame_len(buf: &[u8]) -> Option<usize> {
    let end = end_of_head(buf)?;
    let body =
        Seen::parse(&buf[..end]).map_or(0, |s| s.header("content-length").parse().unwrap_or(0));
    Some(end + body)
}

fn end_of_head(buf: &[u8]) -> Option<usize> {
    buf.windows(4).position(|w| w == b"\r\n\r\n").map(|n| n + 4)
}

fn decoded(text: &str) -> String {
    let mut out = Vec::new();
    let mut bytes = text.bytes();
    while let Some(b) = bytes.next() {
        out.push(match b {
            b'+' => b' ',
            b'%' => {
                let digits: String = bytes.by_ref().take(2).map(char::from).collect();
                u8::from_str_radix(&digits, 16).unwrap_or(b'?')
            }
            other => other,
        });
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// `header` is a line of its own or empty.
pub(crate) fn answer(status: u16, header: &str, kind: &str, body: &[u8]) -> Vec<u8> {
    let words = match status {
        200 => "OK",
        302 => "Found",
        401 => "Unauthorized",
        404 => "Not Found",
        429 => "Too Many Requests",
        _ => "Error",
    };
    let line = if header.is_empty() { "" } else { "\r\n" };
    let head = format!(
        "HTTP/1.1 {status} {words}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\n\
         Connection: close{line}{header}\r\n\r\n",
        body.len()
    );
    [head.as_bytes(), body].concat()
}

pub(crate) fn json(status: u16, body: &Value) -> Vec<u8> {
    answer(status, "", "application/json", body.to_string().as_bytes())
}

pub(crate) fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}
