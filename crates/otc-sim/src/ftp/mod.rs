//! Devices with a file server: Modicon M241 and M262, Omron NJ, GOT2000, Weintek and
//! DOP-100. Codes follow RFC 959, 3659 and 4217, words the manuals where they print them;
//! see `docs/protokol/dosya-aktarimi.md`.
//!
//! The server refuses no command that changes something. It says yes and writes the command
//! down: a driver must be harmless by itself and not because the device refuses. Only a device
//! with a [`State::writer`] knows rights and takes files.

mod session;

use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    io,
    net::SocketAddr,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::Duration,
};

use rustls::{
    ServerConfig,
    pki_types::{CertificateDer, PrivateKeyDer, pem::PemObject},
};
use tokio::{
    net::TcpListener,
    task::{JoinHandle, JoinSet},
};
use tokio_rustls::TlsAcceptor;

use crate::Behavior;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Model {
    M241,
    /// As described in 2020: plain FTP, no `Version.ini`.
    M262,
    Nj501,
    Got2000,
    Weintek,
    Dop100,
}

/// No manual shows a list, so there are several.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListForm {
    Unix,
    Dos,
    /// The form of an old real-time system.
    Other,
}

/// What goes wrong on the way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trouble {
    None,
    /// The data connection ends after half of a file, and the server says so.
    Broken,
    /// The same, but no second reply follows.
    Cut,
    /// Half of a file, and the server claims that all is well.
    Short,
    /// Another program has the file open.
    Busy,
    /// The same for every folder.
    BusyFolder,
    /// Somebody in between adds a reply in the clear before the encryption starts.
    Injected,
    /// The data connection cannot be made.
    NoData,
    /// The passive answer names another device.
    ForeignAddress,
    /// A reply that nobody asked for follows each one to `TYPE`.
    Unasked,
    /// The session times out when the first folder is listed.
    TimedOut,
}

/// What happens to one file that is being stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Accident {
    None,
    /// The connections end after half of it.
    Cut,
    /// The memory is full after half of it, and the server says so.
    Full,
    /// Half of it, and the server claims that all is well.
    Half,
    /// The controller is switched off after half of it and does not come back.
    Dead,
}

#[derive(Debug, Clone)]
pub struct SimFile {
    pub bytes: Vec<u8>,
    /// Month, day, hour, minute.
    pub date: [u8; 4],
    /// Size in the list, if it is not the real one.
    pub announced: Option<u64>,
}

/// How something arrives that comes slowly.
#[derive(Debug, Clone, Copy)]
pub struct Drip {
    /// Bytes that come without a pause.
    pub at_once: usize,
    /// Bytes of each part after them.
    pub part: usize,
    /// After each part.
    pub pause: Duration,
}

impl Drip {
    pub const fn of(part: usize, pause: Duration) -> Self {
        Self {
            at_once: 0,
            part,
            pause,
        }
    }
}

pub struct State {
    pub model: Model,
    pub greeting: String,
    pub user: String,
    pub password: String,
    /// A second account, with the right to create and delete files. The first one is refused
    /// both then.
    pub writer: Option<(String, String)>,
    /// One for each file that is stored, in this order.
    pub accidents: VecDeque<Accident>,
    /// Names of the files that were stored or, with a minus before it, deleted.
    pub written: Vec<String>,
    /// Nobody can sign in any more.
    pub is_dead: bool,
    pub files: BTreeMap<String, SimFile>,
    pub folders: BTreeSet<String>,
    /// Folders and files that this account cannot open.
    pub closed: BTreeSet<String>,
    /// Files that somebody is writing: longer after each list.
    pub growing: BTreeSet<String>,
    /// Files that are removed as soon as their folder was listed.
    pub vanishing: BTreeSet<String>,
    /// Files on a bad place of the card: the connection breaks off in the middle of them.
    pub damaged: BTreeSet<String>,
    /// Folders that cannot be opened any more once a file was read there.
    pub shutting: BTreeSet<String>,
    /// Files, and folders with their lists, that arrive in small parts.
    pub dripping: BTreeMap<String, Drip>,
    /// The session ends without a word when the client closes the connection for a file.
    pub takes_offence: bool,
    /// How long the device thinks before it sends a file.
    pub delay: Duration,
    /// Lines put into the list of a folder as they are.
    pub extra_lines: Vec<(String, String)>,
    pub list_form: ListForm,
    pub knows_size: bool,
    pub knows_passive: bool,
    /// A GOT2000 whose setting does not let it leave the writing mode.
    pub stays_writing: bool,
    pub places: usize,
    pub trouble: Trouble,
    /// Lines as they came, without the password.
    pub seen: Vec<String>,
    /// Everything that changed or could have changed the device, and every word that was
    /// sent in the clear although the device wants encryption.
    pub harm: Vec<String>,
    pub sign_ins: u32,
    pub sessions: u32,
    pub open: usize,
    /// The most connections at the same time so far.
    pub most_open: usize,
}

pub struct FtpDevice {
    state: Mutex<State>,
    acceptor: Option<TlsAcceptor>,
}

fn file(bytes: impl Into<Vec<u8>>, date: [u8; 4]) -> SimFile {
    SimFile {
        bytes: bytes.into(),
        date,
        announced: None,
    }
}

/// Bytes of every value, line ends among them, so that a change on the way shows.
fn binary(len: usize) -> Vec<u8> {
    (0..len).map(|n| (n * 7 + n / 256) as u8).collect()
}

impl FtpDevice {
    fn new(model: Model, greeting: &str, files: Vec<(&str, SimFile)>, folders: &[&str]) -> Self {
        Self {
            state: Mutex::new(State {
                model,
                greeting: greeting.into(),
                user: "otc-oku".into(),
                password: "Gizli parola 1".into(),
                writer: None,
                accidents: VecDeque::new(),
                written: vec![],
                is_dead: false,
                files: files.into_iter().map(|(p, f)| (p.into(), f)).collect(),
                folders: folders.iter().map(|f| (*f).into()).collect(),
                closed: BTreeSet::new(),
                growing: BTreeSet::new(),
                vanishing: BTreeSet::new(),
                damaged: BTreeSet::new(),
                shutting: BTreeSet::new(),
                dripping: BTreeMap::new(),
                takes_offence: false,
                delay: Duration::ZERO,
                extra_lines: vec![],
                list_form: ListForm::Unix,
                knows_size: true,
                knows_passive: true,
                stays_writing: false,
                places: 4,
                trouble: Trouble::None,
                seen: vec![],
                harm: vec![],
                sign_ins: 0,
                sessions: 0,
                open: 0,
                most_open: 0,
            }),
            acceptor: None,
        }
    }

    /// Wants encryption. `certificate` and `key` are PEM texts.
    pub fn m241(certificate: &str, key: &str) -> io::Result<Self> {
        let mut files = application();
        files.extend([
            (
                "/sys/OS/Version.ini",
                file("[Version]\r\nFw=5.1.9.34\r\n", [1, 5, 8, 0]),
            ),
            ("/sys/OS/M241M251FW1v_05.01", file(binary(50), [1, 5, 8, 0])),
            ("/usr/App/Application.map", file("map", [12, 1, 9, 5])),
            ("/usr/App/settings.conf", file("opcua=1", [12, 1, 9, 5])),
            ("/usr/pki/own.key", file("PRIVATE", [1, 5, 8, 0])),
            ("/usr/Rcp/bread.rcp", file("t=180", [12, 3, 7, 15])),
            (
                "/usr/Log/line 1/shift.log",
                file("a;b\n1;2\n", [12, 28, 6, 0]),
            ),
            ("/usr/Syslog/PlcLog.txt", file("start\n", [12, 28, 6, 0])),
            ("/data/retain.bin", file(binary(20), [12, 28, 6, 0])),
        ]);
        Ok(Self {
            acceptor: Some(acceptor(certificate, key).map_err(io::Error::other)?),
            ..Self::new(Model::M241, "FTP server ready", files, &["/usr/Fdr"])
        })
    }

    /// With a second account that may write.
    pub fn with_writer(self, name: &str, password: &str) -> Self {
        self.state().writer = Some((name.into(), password.into()));
        self
    }

    pub fn m262() -> Self {
        let mut files = application();
        files.extend([
            (
                "/usr/Cfg/FirewallDefault.cmd",
                file("Firewall Enable;", [2, 2, 8, 0]),
            ),
            ("/usr/Syslog/crash.txt", file("#1", [11, 2, 3, 4])),
            (
                "/usr/Syslog/LoggerFile_0.mel",
                file(binary(30), [12, 28, 6, 0]),
            ),
        ]);
        Self::new(Model::M262, "FTP", files, &["/usr/Rcp", "/usr/Log"])
    }

    pub fn nj501() -> Self {
        let files = vec![
            (
                "/MEMCARD1/NJBackup.dat",
                file(binary(70_000), [12, 20, 22, 0]),
            ),
            (
                "/MEMCARD1/RestoreCommand.ini",
                file("UserProgram=yes\r\n", [12, 20, 22, 0]),
            ),
            (
                "/MEMCARD1/AutoloadCommand.ini",
                file("x=no\r\n", [12, 20, 22, 0]),
            ),
            ("/MEMCARD1/photo.jpg", file(binary(9), [3, 3, 3, 3])),
            (
                "/MEMCARD1/old/NJBackup.dat",
                file(binary(300), [6, 1, 12, 0]),
            ),
        ];
        let greeting = "NJ501-1500 FTP server ready.";
        let device = Self::new(Model::Nj501, greeting, files, &["/usr", "/bin", "/dev"]);
        device.state().places = 6;
        device
    }

    pub fn got2000() -> Self {
        let files = vec![
            (
                "A:/snapshot/snap0001.bmp",
                file(binary(900), [12, 24, 10, 1]),
            ),
            (
                "A:/alarm/LOG00001.CSV",
                file("no;text\r\n1;high\r\n", [12, 24, 10, 1]),
            ),
            ("A:/alarm/LOG00001.G2A", file(binary(40), [12, 24, 10, 1])),
            ("A:/project/BASE.OUT", file(binary(40), [12, 24, 10, 1])),
            ("B:/recipe/r1.csv", file("1;2", [12, 24, 10, 1])),
        ];
        let device = Self::new(Model::Got2000, "GOT2000 FTP server ready.", files, &[]);
        device.state().places = 1;
        device
    }

    pub fn weintek() -> Self {
        let files = vec![
            (
                "/datalog/temperature/20261228.dtl",
                file(binary(700), [12, 28, 23, 59]),
            ),
            (
                "/eventlog/EL_20261228.evt",
                file(binary(120), [12, 28, 23, 59]),
            ),
            ("/recipe/recipe.rcp", file(binary(64), [12, 28, 12, 0])),
            ("/recipe/recipe_a.rcp", file(binary(32), [12, 28, 12, 0])),
        ];
        Self::new(Model::Weintek, "Welcome", files, &["/usb1"])
    }

    pub fn dop100() -> Self {
        let files = vec![
            ("/ALARM/20261228.csv", file("1,2\r\n", [12, 28, 12, 0])),
            ("/HMI-000/screen.bmp", file(binary(200), [12, 28, 12, 0])),
            ("/holiday.mp4", file(binary(10), [8, 1, 12, 0])),
        ];
        let device = Self::new(Model::Dop100, "", files, &[]);
        device.state().places = 3;
        device
    }

    pub fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// As if somebody had stored a file again a minute later.
    pub fn edit_file(&self, path: &str, bytes: &[u8]) {
        let mut state = self.state();
        let old = state.files.get(path).map_or([1, 1, 0, 0], |f| f.date);
        let date = [old[0], old[1], old[2], (old[3] + 1) % 60];
        state.files.insert(path.into(), file(bytes, date));
    }
}

fn application() -> Vec<(&'static str, SimFile)> {
    vec![
        (
            "/usr/App/Application.app",
            file(binary(150_000), [12, 1, 9, 5]),
        ),
        (
            "/usr/App/Application.crc",
            file([0x12, 0x0A, 0xD0, 0x7F], [12, 1, 9, 5]),
        ),
        ("/usr/App/Archive.prj", file(binary(5000), [12, 1, 9, 6])),
        ("/usr/App/Application.err", file("", [12, 1, 9, 5])),
        (
            "/usr/Cfg/Machine.cfg",
            file("param=1106;1\r\n", [2, 2, 8, 0]),
        ),
    ]
}

impl State {
    fn is_folder(&self, path: &str) -> bool {
        let inside = match path.ends_with('/') {
            true => path.to_owned(),
            false => format!("{path}/"),
        };
        path == "/"
            || self.folders.contains(path)
            || self.files.keys().any(|f| f.starts_with(&inside))
    }

    /// Name and file of everything directly in a folder; `None` stands for a folder.
    fn children(&self, folder: &str) -> BTreeMap<String, Option<&SimFile>> {
        let inside = match folder.ends_with('/') {
            true => folder.to_owned(),
            false => format!("{folder}/"),
        };
        let files = self.files.iter().map(|(p, f)| (p.as_str(), Some(f)));
        let all = files.chain(self.folders.iter().map(|p| (p.as_str(), None)));
        all.filter_map(|(path, file)| {
            let below = path.strip_prefix(&inside)?;
            Some(match below.split_once('/') {
                Some((name, _)) => (name.to_owned(), None),
                None => (below.to_owned(), file),
            })
        })
        .collect()
    }

    fn list(&self, folder: &str) -> String {
        const MONTHS: [&str; 12] = [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ];
        let mut lines = vec![];
        if self.list_form == ListForm::Unix {
            lines.push("total 8".to_owned());
            lines.push("drwxr-xr-x   2 root     root          512 Jan  1 00:00 .".to_owned());
        }
        for (name, file) in self.children(folder) {
            let [month, day, hour, minute] = file.map_or([1, 1, 0, 0], |f| f.date);
            let size = file.map_or(512, |f| f.announced.unwrap_or(f.bytes.len() as u64));
            let word = MONTHS[usize::from(month - 1) % 12];
            lines.push(match self.list_form {
                ListForm::Unix => {
                    let kind = if file.is_some() { "-rw-r--r--" } else { "drwxr-xr-x" };
                    format!(
                        "{kind}   1 root     root     {size:>8} {word} {day:>2} {hour:02}:{minute:02} {name}"
                    )
                }
                ListForm::Dos => {
                    let half = if hour < 12 { "AM" } else { "PM" };
                    let hour = (hour + 11) % 12 + 1;
                    let what = match file {
                        Some(_) => format!("{size:>20}"),
                        None => format!("{:<20}", "      <DIR>"),
                    };
                    format!("{month:02}-{day:02}-26  {hour:02}:{minute:02}{half} {what} {name}")
                }
                ListForm::Other => {
                    format!("{size:>8}    {word}-{day:02}-2026  {hour:02}:{minute:02}:00   {name}")
                }
            });
        }
        let extra = self.extra_lines.iter().filter(|(f, _)| f == folder);
        lines.extend(extra.map(|(_, line)| line.clone()));
        lines.iter().map(|line| format!("{line}\r\n")).collect()
    }

    /// Somebody writes on, or cleans up, while others look.
    fn move_on(&mut self, folder: &str) {
        let folder = folder.trim_end_matches('/');
        let is_here = |path: &&String| {
            path.rsplit_once('/')
                .is_some_and(|(above, _)| above == folder)
        };
        for path in self.growing.iter().filter(is_here) {
            if let Some(file) = self.files.get_mut(path) {
                file.bytes.push(0x55);
            }
        }
        for path in self.vanishing.iter().filter(is_here) {
            self.files.remove(path);
        }
    }
}

// The provider that needs no C tool chain; see `otc_drivers::siemens_web`.
#[allow(deprecated)]
fn acceptor(
    certificate: &str,
    key: &str,
) -> Result<TlsAcceptor, Box<dyn std::error::Error + Send + Sync>> {
    let certificate = CertificateDer::from_pem_slice(certificate.as_bytes())?;
    let key = PrivateKeyDer::from_pem_slice(key.as_bytes())?;
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let config = ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()?
        .with_no_client_auth()
        .with_single_cert(vec![certificate], key)?;
    Ok(TlsAcceptor::from(Arc::new(config)))
}

/// A device that listens. Dropping it closes the port and all connections.
pub struct FtpSim {
    pub device: Arc<FtpDevice>,
    pub addr: SocketAddr,
    behavior: Arc<Mutex<Behavior>>,
    task: JoinHandle<()>,
}

impl Drop for FtpSim {
    fn drop(&mut self) {
        self.task.abort();
    }
}

impl FtpSim {
    /// Port 0 picks a free one.
    pub async fn start(addr: impl Into<SocketAddr>, device: FtpDevice) -> io::Result<Self> {
        let listener = TcpListener::bind(addr.into()).await?;
        let addr = listener.local_addr()?;
        let device = Arc::new(device);
        let behavior = Arc::new(Mutex::new(Behavior::Normal));
        let (served, mood) = (device.clone(), behavior.clone());
        let task = tokio::spawn(async move {
            // Owned by this task, so aborting it also ends every connection.
            let mut connections = JoinSet::new();
            loop {
                tokio::select! {
                    accepted = listener.accept() => match accepted {
                        Ok((stream, _)) => {
                            let mood = *mood.lock().unwrap_or_else(PoisonError::into_inner);
                            connections.spawn(session::serve(stream, served.clone(), mood));
                        }
                        Err(_) => tokio::task::yield_now().await,
                    },
                    Some(_) = connections.join_next() => {}
                }
            }
        });
        Ok(Self {
            device,
            addr,
            behavior,
            task,
        })
    }

    /// Applies to new connections.
    pub fn set_behavior(&self, b: Behavior) {
        *self.behavior.lock().unwrap_or_else(PoisonError::into_inner) = b;
    }
}
