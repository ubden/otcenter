//! Something that says the same to every visitor, whatever it is asked, and remembers what
//! it was told. For devices that are not what somebody thought they were. Each test file
//! uses what it needs.
#![allow(dead_code)]

use std::sync::{Arc, Mutex};

use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    task::JoinHandle,
};

pub struct Speaker {
    pub port: u16,
    heard: Arc<Mutex<Vec<u8>>>,
    task: JoinHandle<()>,
}

impl Drop for Speaker {
    fn drop(&mut self) {
        self.task.abort();
    }
}

impl Speaker {
    pub async fn new(bytes: &[u8]) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let heard = Arc::new(Mutex::new(Vec::new()));
        let (bytes, ears) = (bytes.to_vec(), heard.clone());
        let task = tokio::spawn(async move {
            loop {
                let (mut stream, _) = listener.accept().await.unwrap();
                let mut buf = [0; 4096];
                let mut first = true;
                while let Ok(n @ 1..) = stream.read(&mut buf).await {
                    ears.lock().unwrap().extend(&buf[..n]);
                    if std::mem::take(&mut first) {
                        let _ = stream.write_all(&bytes).await;
                        let _ = stream.shutdown().await;
                    }
                }
            }
        });
        Self { port, heard, task }
    }

    pub fn heard(&self) -> Vec<u8> {
        self.heard.lock().unwrap().clone()
    }

    pub fn heard_text(&self) -> String {
        String::from_utf8_lossy(&self.heard()).into_owned()
    }
}

pub fn http(head: &str, body: &str) -> Vec<u8> {
    let len = body.len();
    format!("HTTP/1.1 {head}\r\nContent-Length: {len}\r\n\r\n{body}").into_bytes()
}

/// Asks past the driver, to show that a virtual device does notice an order.
pub async fn get(port: u16, target: &str) {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    let request = format!("GET {target} HTTP/1.1\r\nHost: x\r\n\r\n");
    stream.write_all(request.as_bytes()).await.unwrap();
    let mut buf = [0; 64];
    assert!(stream.read(&mut buf).await.unwrap() > 0);
}
