//! A server on a free port and a small HTTP client for it.
#![allow(dead_code)] // Each test program uses a different part.

use std::{net::SocketAddr, sync::Arc, time::Duration};

use otc_server::{App, CardAccess, Config, LoadPace, router};
use serde_json::{Value, json};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
};

pub struct Server {
    pub addr: SocketAddr,
    pub cookie: String,
    pub dir: Arc<tempfile::TempDir>,
}

pub struct Reply {
    pub status: u16,
    pub head: String,
    pub body: Value,
    pub bytes: Vec<u8>,
}

/// The disks of the computer that runs the tests are nobody's business.
pub fn no_cards() -> CardAccess {
    CardAccess {
        tool: Some("no-such-program".into()),
        trial_only: true,
        pipe: None,
    }
}

impl Server {
    pub async fn start() -> Self {
        Self::start_in(tempfile::tempdir().unwrap().into(), no_cards()).await
    }

    /// A server on data that may be there already.
    pub async fn start_in(dir: Arc<tempfile::TempDir>, cards: CardAccess) -> Self {
        Self::start_at(dir, cards, LoadPace::default()).await
    }

    pub async fn start_at(dir: Arc<tempfile::TempDir>, cards: CardAccess, loads: LoadPace) -> Self {
        let config = Config {
            dir: dir.path().into(),
            loads,
        };
        let app = App::open_with(config, cards).await.unwrap();
        Self::serve(app, dir).await
    }

    /// For tests that need the app itself as well.
    pub async fn serve(app: App, dir: Arc<tempfile::TempDir>) -> Self {
        app.start().await;
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            axum::serve(
                listener,
                router(app).into_make_service_with_connect_info::<SocketAddr>(),
            )
            .await
            .unwrap();
        });
        Self {
            addr,
            cookie: String::new(),
            dir,
        }
    }

    pub async fn raw(&self, request: impl AsRef<[u8]>) -> Reply {
        let mut s = TcpStream::connect(self.addr).await.unwrap();
        // Otherwise Windows keeps every connection for two minutes, and the tests use up its ports.
        s.set_zero_linger().unwrap();
        s.write_all(request.as_ref()).await.unwrap();
        let mut out = Vec::new();
        let complete = |out: &[u8]| {
            let Some(end) = out.windows(4).position(|w| w == b"\r\n\r\n") else {
                return false;
            };
            let length = String::from_utf8_lossy(&out[..end])
                .to_lowercase()
                .split("content-length: ")
                .nth(1)
                .and_then(|l| l.lines().next()?.parse::<usize>().ok());
            length.is_some_and(|n| out.len() >= end + 4 + n)
        };
        // Large files need their time while the computer is busy with other tests.
        let _ = tokio::time::timeout(Duration::from_secs(60), async {
            while !complete(&out) && s.read_buf(&mut out).await.is_ok_and(|n| n > 0) {}
        })
        .await;
        let text = String::from_utf8_lossy(&out).into_owned();
        let (head, body) = text.split_once("\r\n\r\n").unwrap_or((&text, ""));
        Reply {
            status: head
                .split(' ')
                .nth(1)
                .and_then(|s| s.parse().ok())
                .unwrap_or(0),
            bytes: out[(head.len() + 4).min(out.len())..].to_vec(),
            head: head.to_lowercase(),
            body: serde_json::from_str(body).unwrap_or(Value::Null),
        }
    }

    pub async fn send(&self, method: &str, path: &str, body: Value) -> Reply {
        let body = if body.is_null() {
            String::new()
        } else {
            body.to_string()
        };
        self.raw(format!(
            "{method} /api/v1{path} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\nX-OTC: 1\r\nCookie: otc_session={}\r\n\
             Content-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
            self.addr,
            self.cookie,
            body.len()
        ))
        .await
    }

    /// Uploads files the way a browser form does.
    pub async fn upload(&self, path: &str, files: &[(&str, &[u8])], note: &str) -> Reply {
        let mut body =
            format!("--XX\r\nContent-Disposition: form-data; name=\"note\"\r\n\r\n{note}\r\n")
                .into_bytes();
        for (name, content) in files {
            body.extend(
                format!("--XX\r\nContent-Disposition: form-data; name=\"files\"; filename=\"{name}\"\r\n\r\n")
                    .as_bytes(),
            );
            body.extend(*content);
            body.extend(b"\r\n");
        }
        body.extend(b"--XX--\r\n");
        let mut request = format!(
            "POST /api/v1{path} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\nX-OTC: 1\r\nCookie: otc_session={}\r\n\
             Content-Type: multipart/form-data; boundary=XX\r\nContent-Length: {}\r\n\r\n",
            self.addr,
            self.cookie,
            body.len()
        )
        .into_bytes();
        request.extend(body);
        self.raw(request).await
    }

    pub async fn get(&self, path: &str) -> Reply {
        self.send("GET", path, Value::Null).await
    }

    pub fn keep_cookie(&mut self, r: &Reply) {
        self.cookie = r
            .head
            .split("otc_session=")
            .nth(1)
            .and_then(|c| c.split(';').next())
            .unwrap_or_default()
            .into();
    }

    pub async fn set_up(&mut self, demo: bool) -> Reply {
        let r = self
            .send(
                "POST",
                "/setup",
                json!({ "username": "admin", "name": "Yönetici", "password": "uzun-bir-parola", "plant": "Fabrika",
                        "areas": ["Hat 1", " "], "storage": "", "demo": demo }),
            )
            .await;
        self.keep_cookie(&r);
        r
    }

    pub async fn login(&mut self, username: &str, password: &str) -> Reply {
        let r = self
            .send(
                "POST",
                "/auth/login",
                json!({ "username": username, "password": password }),
            )
            .await;
        self.keep_cookie(&r);
        r
    }

    /// Polls until `test` accepts the reply, for state that the monitor changes on its own.
    pub async fn wait(&self, path: &str, test: impl Fn(&Value) -> bool) -> Value {
        let mut last = Value::Null;
        // Long enough for a computer that builds something else at the same time.
        for _ in 0..240 {
            last = self.get(path).await.body;
            if test(&last) {
                return last;
            }
            tokio::time::sleep(Duration::from_millis(250)).await;
        }
        let short = |v: &Value| v.to_string().chars().take(2000).collect::<String>();
        let mut jobs = self.get("/jobs").await.body;
        if let Some(jobs) = jobs.as_array_mut() {
            jobs.retain(|j| j["state"] != "done");
        }
        panic!(
            "{path} never reached the expected state: {}\nunfinished or failed jobs: {}",
            short(&last),
            short(&jobs)
        );
    }
}
