//! A virtual CPU behind a small TLS front, as the real one never speaks without encryption.

use std::{
    ops::Deref,
    sync::{
        Arc, Mutex, MutexGuard,
        atomic::{AtomicU32, Ordering},
    },
    time::Duration,
};

use otc_core::{Credentials, Diagnostic, Driver, Endpoint, HealthReport, sha256_hex};
use otc_drivers::siemens_web::SiemensWebDriver;
use otc_sim::{Sim, siemens_web::*};
use rcgen::{CertifiedKey, generate_simple_self_signed};
use rumqttc::tokio_rustls::{TlsAcceptor, server::TlsStream};
use rustls::{ServerConfig, pki_types::PrivateKeyDer};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
};

pub const USER: &str = "izleme";
pub const PASSWORD: &str = "gizli \"parola\" ğ";
pub const RIGHTS: [&str; 2] = ["read_diagnostics", "backup_plc"];

/// What happens to a backup on its way.
#[derive(Debug, Clone, Copy, Default)]
pub enum Trouble {
    #[default]
    None,
    /// The CPU takes this long until it has a ticket.
    Late(Duration),
    /// This much time passes after each part of the file.
    Slow(Duration),
    /// The connection breaks after the first part.
    Cut,
    /// So many uploads get lost on their way to the CPU.
    LostUploads(u32),
    /// So many uploads break off in the middle.
    BrokenUploads(u32),
    /// The next upload breaks off, but the head of the file was enough for the CPU.
    HeadOnly,
    /// With the next upload the network goes away, and it does not come back by itself.
    GoneWithUpload,
    Gone,
}

#[derive(Clone)]
pub struct Line {
    pub sim: Arc<Sim<WebCpu>>,
    pub ep: Endpoint,
    pub sha256: String,
    connections: Arc<AtomicU32>,
    trouble: Arc<Mutex<Trouble>>,
    acceptor: Arc<Mutex<TlsAcceptor>>,
}

impl Deref for Line {
    type Target = WebCpu;

    fn deref(&self) -> &WebCpu {
        &self.sim.device
    }
}

impl Line {
    /// Connections since the start.
    pub fn connections(&self) -> u32 {
        self.connections.load(Ordering::Relaxed)
    }

    pub fn trouble(&self, trouble: Trouble) {
        *self.trouble.lock().unwrap() = trouble;
    }

    /// From now on the web server shows another certificate, whose SHA-256 this gives.
    pub fn renew_certificate(&self) -> String {
        let (acceptor, sha256) = certificate();
        *self.acceptor.lock().unwrap() = acceptor;
        sha256
    }

    pub fn change(&self, change: impl FnOnce(&mut MutexGuard<State>)) {
        change(&mut self.state());
    }

    /// Nothing is left behind in the CPU.
    pub fn assert_tidy(&self) {
        let state = self.state();
        assert_eq!((state.open_sessions(), state.open_tickets()), (0, 0));
        assert_eq!(state.strange, [""; 0]);
    }
}

pub fn cpu(family: Family, version: u8) -> State {
    State::new(family, version).with_user(USER, PASSWORD, &RIGHTS)
}

pub async fn start(state: State) -> Line {
    let sim = Sim::tcp(([127, 0, 0, 1], 0), WebCpu::new(state));
    let sim = Arc::new(sim.await.unwrap());
    let connections = Arc::new(AtomicU32::new(0));
    let trouble = Arc::new(Mutex::new(Trouble::None));
    let (acceptor, sha256) = certificate();
    let acceptor = Arc::new(Mutex::new(acceptor));
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let (cpu, count, kind) = (sim.clone(), connections.clone(), trouble.clone());
    let current = acceptor.clone();
    tokio::spawn(async move {
        loop {
            let (outer, _) = listener.accept().await.unwrap();
            count.fetch_add(1, Ordering::Relaxed);
            let acceptor = current.lock().unwrap().clone();
            let (cpu, kind) = (cpu.clone(), kind.clone());
            if is_gone(&kind) {
                continue;
            }
            tokio::spawn(async move {
                if let Ok(outer) = acceptor.accept(outer).await {
                    carry(outer, &cpu, &kind).await;
                }
            });
        }
    });
    let mut ep = Endpoint::new("127.0.0.1").with_port(port);
    ep.timeout = Duration::from_secs(3);
    let ep = ep.with_option("tls_sha256", sha256.clone());
    Line {
        ep: with_account(&ep, USER, PASSWORD),
        sim,
        sha256,
        connections,
        trouble,
        acceptor,
    }
}

#[allow(deprecated)]
fn certificate() -> (TlsAcceptor, String) {
    let CertifiedKey { cert, signing_key } =
        generate_simple_self_signed(vec!["127.0.0.1".into()]).unwrap();
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let key = PrivateKeyDer::Pkcs8(signing_key.serialize_der().into());
    let config = ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(vec![cert.der().clone()], key)
        .unwrap();
    (TlsAcceptor::from(Arc::new(config)), sha256_hex(cert.der()))
}

async fn carry(mut outer: TlsStream<TcpStream>, sim: &Sim<WebCpu>, trouble: &Mutex<Trouble>) {
    let mut cpu = TcpStream::connect(sim.addr).await.unwrap();
    let (mut up, mut down) = (vec![0; 8192], vec![0; 8192]);
    let has = |bytes: &[u8], word: &str| bytes.windows(word.len()).any(|w| w == word.as_bytes());
    let mut is_backup = false;
    loop {
        tokio::select! {
            n = outer.read(&mut up) => match n {
                Ok(n) if n > 0 => {
                    let is_upload = has(&up[..n], "POST /api/ticket");
                    if is_gone(trouble) || is_upload && breaks_off(sim, trouble) {
                        return;
                    }
                    let trouble = *trouble.lock().unwrap();
                    if let Trouble::Late(time) = trouble && has(&up[..n], "Plc.CreateBackup") {
                        tokio::time::sleep(time).await;
                    }
                    cpu.write_all(&up[..n]).await.unwrap();
                }
                _ => return,
            },
            n = cpu.read(&mut down) => match n {
                Ok(n) if n > 0 => {
                    if outer.write_all(&down[..n]).await.is_err() || outer.flush().await.is_err() {
                        return;
                    }
                    is_backup |= has(&down[..n], "Content-Disposition");
                    let trouble = *trouble.lock().unwrap();
                    match trouble {
                        Trouble::Slow(time) if is_backup => tokio::time::sleep(time).await,
                        Trouble::Cut if is_backup => return,
                        _ => {}
                    }
                }
                _ => {
                    let _ = outer.shutdown().await;
                    return;
                }
            },
        }
    }
}

fn is_gone(trouble: &Mutex<Trouble>) -> bool {
    matches!(*trouble.lock().unwrap(), Trouble::Gone)
}

/// Whether this upload gets lost, and what the CPU has seen of it.
fn breaks_off(sim: &Sim<WebCpu>, trouble: &Mutex<Trouble>) -> bool {
    let mut trouble = trouble.lock().unwrap();
    let (next, part) = match *trouble {
        Trouble::LostUploads(n @ 1..) => (Trouble::LostUploads(n - 1), None),
        Trouble::BrokenUploads(n @ 1..) => (Trouble::BrokenUploads(n - 1), Some(false)),
        Trouble::HeadOnly => (Trouble::None, Some(true)),
        Trouble::GoneWithUpload => (Trouble::Gone, None),
        _ => return false,
    };
    *trouble = next;
    if let Some(is_enough) = part {
        sim.device.state().receive_part(is_enough);
    }
    true
}

pub fn with_account(ep: &Endpoint, user: &str, password: &str) -> Endpoint {
    let credentials = Credentials {
        username: user.into(),
        password: password.into(),
    };
    Endpoint {
        credentials: Some(credentials),
        ..ep.clone()
    }
}

pub fn without_account(ep: &Endpoint) -> Endpoint {
    Endpoint {
        credentials: None,
        ..ep.clone()
    }
}

/// With another limit for each request, to see what happens when time runs out.
pub fn hurried(ep: &Endpoint, millis: u64) -> Endpoint {
    Endpoint {
        timeout: Duration::from_millis(millis),
        ..ep.clone()
    }
}

pub async fn look(line: &Line) -> HealthReport {
    SiemensWebDriver.health(&line.ep).await.unwrap()
}

pub fn codes(report: &HealthReport) -> Vec<&str> {
    report.diagnostics.iter().map(|d| d.code.as_str()).collect()
}

pub fn find<'r>(report: &'r HealthReport, code: &str) -> &'r Diagnostic {
    let found = report.diagnostics.iter().find(|d| d.code == code);
    found.unwrap_or_else(|| panic!("no {code} in {:?}", codes(report)))
}
