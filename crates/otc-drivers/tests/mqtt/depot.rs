//! The server's side of a load: an HTTPS address that hands out one program file once, a
//! key that signs jobs, and a board that trusts both.

use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU32, Ordering::SeqCst},
    },
    time::Duration,
};

use otc_core::{DriverError, Endpoint, MaintenancePermit, PermitGates, sha256_hex};
use otc_drivers::mqtt::load::{Job, Loader, Order, Patience};
use otc_sim::mqtt::*;
use rcgen::{CertificateParams, KeyPair, PKCS_ECDSA_P256_SHA256, SigningKey};
use rumqttc::tokio_rustls::{TlsAcceptor, server::TlsStream};
use rustls::{
    ServerConfig,
    pki_types::{CertificateDer, PrivateKeyDer},
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    task::JoinHandle,
};

use super::plant::*;

/// How the server hands out the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Delivery {
    Whole,
    /// One byte is wrong.
    Damaged,
    /// Eight bytes are missing, and the header says so.
    Short,
    /// Eight bytes too many.
    Long,
    /// The connection breaks in the middle.
    BreaksOff,
    /// Half of the file, then nothing for a while, then the rest.
    Pauses(Duration),
    NotFound,
}

struct Shelf {
    file: Vec<u8>,
    delivery: Delivery,
    fetched: AtomicBool,
    visits: AtomicU32,
}

pub struct Depot {
    port: u16,
    /// SHA-256 of its certificate.
    pub certificate: String,
    shelf: Arc<Shelf>,
    task: JoinHandle<()>,
}

impl Drop for Depot {
    fn drop(&mut self) {
        self.task.abort();
    }
}

const PATH: &str = "/iot/v1/files/x7Kq";

impl Depot {
    #[allow(deprecated)]
    pub async fn start(file: Vec<u8>, delivery: Delivery) -> Self {
        let key = KeyPair::generate().unwrap();
        // Another name than the address: the board knows the certificate, not the name.
        let names = vec!["otcenter.example".to_string()];
        let cert = CertificateParams::new(names)
            .unwrap()
            .self_signed(&key)
            .unwrap();
        let der: CertificateDer<'static> = cert.der().clone();
        let certificate = sha256_hex(&der);
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let config = ServerConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(vec![der], PrivateKeyDer::Pkcs8(key.serialize_der().into()))
            .unwrap();
        let acceptor = TlsAcceptor::from(Arc::new(config));
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let shelf = Arc::new(Shelf {
            file,
            delivery,
            fetched: AtomicBool::new(false),
            visits: AtomicU32::new(0),
        });
        let served = shelf.clone();
        let task = tokio::spawn(async move {
            loop {
                let (stream, _) = listener.accept().await.unwrap();
                let (acceptor, shelf) = (acceptor.clone(), served.clone());
                tokio::spawn(async move {
                    if let Ok(stream) = acceptor.accept(stream).await {
                        let _ = hand_out(&shelf, stream).await;
                    }
                });
            }
        });
        Self {
            port,
            certificate,
            shelf,
            task,
        }
    }

    pub fn url(&self) -> String {
        format!("https://127.0.0.1:{}{PATH}", self.port)
    }

    pub fn fetched(&self) -> bool {
        self.shelf.fetched.load(SeqCst)
    }

    pub fn visits(&self) -> u32 {
        self.shelf.visits.load(SeqCst)
    }
}

async fn hand_out(shelf: &Shelf, mut stream: TlsStream<TcpStream>) -> std::io::Result<()> {
    let mut request = Vec::new();
    while !request.ends_with(b"\r\n\r\n") {
        request.push(stream.read_u8().await?);
    }
    let first = shelf.visits.fetch_add(1, SeqCst) == 0;
    let wanted = format!("GET {PATH} HTTP/1.1\r\n");
    if !first || !request.starts_with(wanted.as_bytes()) || shelf.delivery == Delivery::NotFound {
        let gone = b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
        stream.write_all(gone).await?;
        return stream.shutdown().await;
    }
    let mut file = shelf.file.clone();
    match shelf.delivery {
        Delivery::Damaged => file[100] ^= 1,
        Delivery::Short => file.truncate(file.len() - 8),
        Delivery::Long => file.extend([0; 8]),
        _ => {}
    }
    let head = format!(
        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        file.len()
    );
    stream.write_all(head.as_bytes()).await?;
    let (one, two) = file.split_at(file.len() / 2);
    stream.write_all(one).await?;
    stream.flush().await?;
    match shelf.delivery {
        Delivery::BreaksOff => return Ok(()),
        Delivery::Pauses(time) => tokio::time::sleep(time).await,
        _ => {}
    }
    shelf.fetched.store(true, SeqCst);
    stream.write_all(two).await?;
    stream.shutdown().await
}

/// The program that is loaded in the tests.
pub fn next_program() -> NodeProgram {
    NodeProgram {
        project: "dolum-olcum".into(),
        version: "1.5.0".into(),
        elf: "4e".repeat(32),
    }
}

pub fn file_for(chip: &str) -> Vec<u8> {
    program_file(chip, (0, 99), &next_program(), 60_000)
}

/// Something that is different about a board.
pub type Change = fn(&mut NodeState);

/// Everything around one board.
pub struct Plant {
    pub broker: MqttBroker,
    pub node: VirtualNode,
    pub depot: Depot,
    pub key: KeyPair,
    pub file: Vec<u8>,
}

/// A board that gives up a new program after `trial`.
pub fn pace(trial: Duration) -> NodePace {
    NodePace {
        start: Duration::from_millis(200),
        trial,
        ..NodePace::default()
    }
}

/// Long enough for a busy computer; for tests in which everything comes.
pub fn patience() -> Patience {
    Patience {
        answer: Duration::from_secs(5),
        progress: Duration::from_secs(5),
        restart: Duration::from_secs(20),
        repeat: Duration::from_millis(400),
    }
}

/// For tests in which something never comes.
pub fn haste() -> Patience {
    Patience {
        answer: Duration::from_millis(1000),
        progress: Duration::from_millis(1000),
        restart: Duration::from_millis(2500),
        repeat: Duration::from_millis(400),
    }
}

impl Plant {
    pub async fn new(state: NodeState) -> Self {
        let file = file_for(state.chip);
        Self::with(state, file, Delivery::Whole).await
    }

    pub async fn filling() -> Self {
        Self::new(NodeState::filling()).await
    }

    pub async fn with(state: NodeState, file: Vec<u8>, delivery: Delivery) -> Self {
        Self::on_trial(state, file, delivery, Duration::from_secs(20)).await
    }

    pub async fn on_trial(
        mut state: NodeState,
        file: Vec<u8>,
        delivery: Delivery,
        trial: Duration,
    ) -> Self {
        let broker = open_broker().await;
        let depot = Depot::start(file.clone(), delivery).await;
        let key = job_key();
        state.trust = Some(NodeTrust {
            key: key.public_key_raw().to_vec(),
            certificate: depot.certificate.clone(),
        });
        let node = VirtualNode::start(broker.addr, "dolum-1", None, state, pace(trial));
        known(&broker, "otc/v1/dolum-1/health").await;
        Self {
            broker,
            node,
            depot,
            key,
            file,
        }
    }

    pub fn endpoint(&self) -> Endpoint {
        endpoint(&self.broker, "dolum-1")
    }

    pub fn loader(&self) -> Loader {
        let loader = Loader::new(&self.endpoint(), &permit()).unwrap();
        loader.with_patience(patience())
    }

    pub fn job(&self) -> Job {
        let (chip, mac) = self.state(|s| (s.chip, s.mac));
        let program = next_program();
        let sha256 = sha256_hex(&self.file);
        Job {
            device: "dolum-1".into(),
            mac: mac.into(),
            chip: chip.into(),
            project: program.project,
            version: program.version,
            elf: match chip {
                "esp8266" => sha256.clone(),
                _ => program.elf,
            },
            size: self.file.len() as u64,
            sha256,
            url: self.depot.url(),
            until: in_seconds(600),
            n: 42,
        }
    }

    pub fn order(&self) -> Order {
        self.sign(self.job())
    }

    pub fn sign(&self, job: Job) -> Order {
        Order::sign(job, |text| signature(&self.key, text)).unwrap()
    }

    pub fn state<T>(&self, look: impl FnOnce(&NodeState) -> T) -> T {
        look(&self.node.state.lock().unwrap())
    }

    /// Version, confirmed, returned.
    pub fn runs(&self) -> (String, bool, bool) {
        self.state(|s| (s.version.clone(), s.confirmed, s.returned))
    }
}

/// The default of the library is another curve.
pub fn job_key() -> KeyPair {
    KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256).unwrap()
}

pub fn signature(key: &KeyPair, text: &[u8]) -> Result<Vec<u8>, DriverError> {
    key.sign(text)
        .map_err(|_| DriverError::Io("no signature".into()))
}

pub fn in_seconds(s: i64) -> u64 {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap();
    now.as_secs().checked_add_signed(s).unwrap()
}

pub fn permit() -> MaintenancePermit {
    permit_of("job-1")
}

pub fn permit_of(job: &str) -> MaintenancePermit {
    MaintenancePermit::issue(PermitGates {
        job_id: job.into(),
        device_id: "device-1".into(),
        typed_name_matches: true,
        safety_acknowledged: true,
        current_state_saved: true,
        identity_matches: true,
        no_safety_program: true,
    })
    .unwrap()
}
