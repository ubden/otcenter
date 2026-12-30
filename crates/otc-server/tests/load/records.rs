//! The encrypted listener as a small board sees it: no TLS record may be larger than its
//! buffer. Browsers have to go on working behind that, with HTTP/2 and with WebSockets.

use std::{
    io::{Read, Result, Write},
    net::TcpStream,
    sync::Arc,
};

use otc_sim::mqtt::{LoadTrouble, NodeState};
use rustls::{
    ClientConfig, ClientConnection, DigitallySignedStruct, SignatureScheme, StreamOwned,
    client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier},
    crypto::{CryptoProvider, ring},
    pki_types::{CertificateDer, ServerName, UnixTime},
};
use tokio::task::spawn_blocking;
use tokio_tungstenite::tungstenite::{self, client::IntoClientRequest};

use crate::plant::*;

/// What `max_fragment_size` allows: 4096 bytes with the header of the record, which has 5.
/// Encryption adds up to 24 bytes to the content.
const LARGEST: usize = 4096 - 5 + 24;

/// The provider of the whole project; rustls marks it as deprecated because it lacks
/// post-quantum algorithms.
#[allow(deprecated)]
fn provider() -> CryptoProvider {
    ring::default_provider()
}

/// Every certificate is good enough here.
#[derive(Debug)]
struct Trusting;

impl ServerCertVerifier for Trusting {
    fn verify_server_cert(
        &self,
        _: &CertificateDer<'_>,
        _: &[CertificateDer<'_>],
        _: &ServerName<'_>,
        _: &[u8],
        _: UnixTime,
    ) -> std::result::Result<ServerCertVerified, rustls::Error> {
        Ok(ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        _: &[u8],
        _: &CertificateDer<'_>,
        _: &DigitallySignedStruct,
    ) -> std::result::Result<HandshakeSignatureValid, rustls::Error> {
        Ok(HandshakeSignatureValid::assertion())
    }

    fn verify_tls13_signature(
        &self,
        _: &[u8],
        _: &CertificateDer<'_>,
        _: &DigitallySignedStruct,
    ) -> std::result::Result<HandshakeSignatureValid, rustls::Error> {
        Ok(HandshakeSignatureValid::assertion())
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        provider()
            .signature_verification_algorithms
            .supported_schemes()
    }
}

/// A connection that notes the length of every record that comes in.
struct Tap {
    stream: TcpStream,
    head: Vec<u8>,
    left: usize,
    records: Vec<usize>,
}

impl Read for Tap {
    fn read(&mut self, out: &mut [u8]) -> Result<usize> {
        let size = self.stream.read(out)?;
        let mut bytes = &out[..size];
        while !bytes.is_empty() {
            if self.left > 0 {
                let here = self.left.min(bytes.len());
                self.left -= here;
                bytes = &bytes[here..];
                continue;
            }
            self.head.push(bytes[0]);
            bytes = &bytes[1..];
            if let [_, _, _, high, low] = self.head[..] {
                self.left = usize::from(high) << 8 | usize::from(low);
                self.records.push(self.left);
                self.head.clear();
            }
        }
        Ok(size)
    }
}

impl Write for Tap {
    fn write(&mut self, bytes: &[u8]) -> Result<usize> {
        self.stream.write(bytes)
    }

    fn flush(&mut self) -> Result<()> {
        self.stream.flush()
    }
}

type Line = StreamOwned<ClientConnection, Tap>;

fn connect(port: u16, version: &'static rustls::SupportedProtocolVersion, alpn: &str) -> Line {
    let mut config = ClientConfig::builder_with_provider(Arc::new(provider()))
        .with_protocol_versions(&[version])
        .unwrap()
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(Trusting))
        .with_no_client_auth();
    config.alpn_protocols = vec![alpn.into()];
    let tap = Tap {
        stream: TcpStream::connect(("127.0.0.1", port)).unwrap(),
        head: vec![],
        left: 0,
        records: vec![],
    };
    let host = ServerName::try_from("localhost").unwrap();
    StreamOwned::new(ClientConnection::new(Arc::new(config), host).unwrap(), tap)
}

/// The body of an answer. No record of the whole connection may be too large.
fn get(port: u16, version: &'static rustls::SupportedProtocolVersion, path: &str) -> Vec<u8> {
    let mut line = connect(port, version, "http/1.1");
    let ask = format!("GET {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n");
    line.write_all(ask.as_bytes()).unwrap();
    let mut answer = Vec::new();
    // The server may close without the goodbye of TLS.
    let _ = line.read_to_end(&mut answer);
    let (largest, all) = (line.sock.records.iter().max(), line.sock.records.len());
    assert!(largest <= Some(&LARGEST), "{largest:?}");
    assert!(all > answer.len() / 4096, "{all} records");
    assert!(answer.starts_with(b"HTTP/1.1 200"), "{path}");
    let head = answer.windows(4).position(|w| w == b"\r\n\r\n").unwrap();
    answer.split_off(head + 4)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn no_record_of_a_download_is_larger_than_a_small_board_can_hold() {
    let mut p = Plant::new(NodeState::filling(), quick()).await;
    p.board.set(|s| s.loading = LoadTrouble::Stalls);
    // An ESP8266 speaks TLS 1.2.
    for version in [&rustls::version::TLS12, &rustls::version::TLS13] {
        let job = p.begin().await;
        p.job(&job, |j| j["done"].as_u64() > Some(0)).await;
        let (port, url) = (p.port, p.address());
        let path = url.split_once(&format!(":{port}")).unwrap().1.to_owned();
        let file = spawn_blocking(move || get(port, version, &path)).await;
        assert!(file.unwrap() == program("esp32s3", NEW));
        p.say("stop", &job).await;
        p.ended(&job).await;
        p.replug().await;
    }
}

fn frame(kind: u8, flags: u8, stream: u8, content: &[u8]) -> Vec<u8> {
    let head = [0, 0, content.len() as u8, kind, flags, 0, 0, 0, stream];
    [&head[..], content].concat()
}

/// One page over HTTP/2, written by hand: SETTINGS, then GET / on the first stream.
fn page_over_http2(port: u16) -> Vec<u8> {
    let mut line = connect(port, &rustls::version::TLS13, "h2");
    let ask = [
        b"PRI * HTTP/2.0\r\n\r\nSM\r\n\r\n".to_vec(),
        frame(4, 0, 0, &[]),
        frame(1, 5, 1, b"\x82\x87\x84\x01\x09localhost"),
    ];
    line.write_all(&ask.concat()).unwrap();
    let mut page = Vec::new();
    loop {
        let mut head = [0; 9];
        line.read_exact(&mut head).unwrap();
        assert_eq!(line.conn.alpn_protocol(), Some(&b"h2"[..]));
        let size = usize::from(head[0]) << 16 | usize::from(head[1]) << 8 | usize::from(head[2]);
        let mut content = vec![0; size];
        line.read_exact(&mut content).unwrap();
        if head[8] == 1 {
            match head[3] {
                0 => page.extend(content),
                1 => assert_eq!(content[0], 0x88, "status 200"),
                _ => {}
            }
            if head[3] < 2 && head[4] & 1 != 0 {
                return page;
            }
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn small_records_disturb_neither_http2_nor_websockets() {
    let p = Plant::new(NodeState::filling(), quick()).await;
    let (port, cookie) = (p.port, p.server.cookie.clone());
    spawn_blocking(move || {
        let page = get(port, &rustls::version::TLS13, "/");
        assert!(!page.is_empty());
        assert!(page_over_http2(port) == page);

        let address = format!("wss://localhost:{port}/api/v1/live");
        let mut ask = address.into_client_request().unwrap();
        let cookie = format!("otc_session={cookie}").parse().unwrap();
        ask.headers_mut().insert("cookie", cookie);
        let origin = format!("https://localhost:{port}").parse().unwrap();
        ask.headers_mut().insert("origin", origin);
        let line = connect(port, &rustls::version::TLS13, "http/1.1");
        let (mut socket, _) = tungstenite::client(ask, line).unwrap();
        // The server begins with a ping.
        let news = socket.read().unwrap();
        assert!(news.is_ping(), "{news:?}");
    })
    .await
    .unwrap();
}
