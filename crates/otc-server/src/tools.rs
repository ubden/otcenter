//! Programs of the makers on an engineering computer.
//!
//! Some controllers give their program only to the software of their maker. The owner of an
//! engineering computer can set up such a program in the bridge there, and OTCenter asks the
//! bridge for it by name. Here waits what is asked for until the bridge fetches it, and here
//! arrives how it ended. Nothing of it is stored: when the server ends, nobody waits for the
//! result any more, and the bridge learns that with its next sign of life.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use async_trait::async_trait;
use otc_core::{
    Access, Ask, Capability, Driver, DriverError, DriverInfo, DriverResult, Endpoint, ErrorKind,
    Evidence, Function, HealthReport, Identity, OptionSpec, Progress, Route, Text, Transport,
    bridge::{Purpose, Run, RunEnd, RunFailure, Stored},
};
use otc_store::{Bridge, Device, bridge, new_id};
use tokio::sync::{oneshot, watch};

use crate::{
    App,
    error::{ApiError, ApiResult},
    history::Original,
};

pub const DRIVER_ID: &str = "engineering-pc";
/// Options of the way to the program: which bridge, and its programs for both directions.
pub const BRIDGE: &str = "bridge";
pub const READ: &str = "read";
pub const WRITE: &str = "write";
const EXTRA: &str = "extra";
/// `on` when the program writes its files anew each time.
const BY_TEXT: &str = "by_text";

/// The bridge asks every 15 seconds. After this time without a question it is not there.
const ABSENT: Duration = Duration::from_secs(60);
/// While a program runs, the bridge speaks every ten seconds.
const SILENT: Duration = Duration::from_secs(120);

/// What the list of drivers would say. It never speaks to a device by itself.
pub struct ToolDriver;

fn capability(function: Function, tr: &str, en: &str) -> Capability {
    Capability {
        function,
        access: Access::Bridge,
        // What the program does with a real device depends on whoever set it up.
        evidence: Evidence::Unverified,
        requires_stop: None,
        note: Text::new(tr, en),
    }
}

fn option(key: &str, tr: &str, en: &str, help: (&str, &str)) -> OptionSpec {
    OptionSpec {
        key: key.into(),
        label: Text::new(tr, en),
        help: Text::new(help.0, help.1),
        ask: Ask::Text,
        ..OptionSpec::default()
    }
}

#[async_trait]
impl Driver for ToolDriver {
    fn info(&self) -> DriverInfo {
        DriverInfo {
            id: DRIVER_ID.into(),
            name: "OTCenter Bridge".into(),
            transport: Transport::Tcp,
            default_port: 0,
            options: vec![
                option(
                    BRIDGE,
                    "Mühendislik bilgisayarı",
                    "Engineering computer",
                    ("", ""),
                ),
                option(
                    READ,
                    "Cihazdan okuyan program",
                    "Program that reads the device",
                    ("", ""),
                ),
                option(
                    WRITE,
                    "Cihaza yükleyen program",
                    "Program that loads the device",
                    ("", ""),
                ),
                option(
                    EXTRA,
                    "Ek bilgi",
                    "Extra value",
                    (
                        "Programın ayrıca istediği değer, örneğin yuva ya da istasyon numarası.",
                        "What the program needs besides the address, such as a slot or a station number.",
                    ),
                ),
                option(
                    BY_TEXT,
                    "Yalnız okunabilir dosyaları karşılaştır",
                    "Compare only the readable files",
                    (
                        "Üretici yazılımı, program değişmese de proje dosyasını her seferinde farklı yazıyorsa açın. O zaman yalnız metin olarak okunabilen dosyalar değişince yeni sürüm saklanır.",
                        "Turn it on when the maker's software writes its project file differently each time although nothing changed. Then a new version is kept only when a file that can be read as text has changed.",
                    ),
                )
                .switch(),
            ],
            needs_credentials: false,
            capabilities: vec![
                capability(
                    Function::ProgramRead,
                    "Mühendislik bilgisayarında kurduğunuz program çalıştırılır; ne okuduğu ona bağlıdır.",
                    "Starts the program you set up on the engineering computer; what it reads is up to it.",
                ),
                capability(
                    Function::ProgramWrite,
                    "Mühendislik bilgisayarında kurduğunuz program çalıştırılır; yükleme biçimi ona bağlıdır.",
                    "Starts the program you set up on the engineering computer; how it loads is up to it.",
                ),
            ],
        }
    }

    async fn identify(&self, _ep: &Endpoint) -> DriverResult<Identity> {
        Err(DriverError::Unsupported("identification".into()))
    }

    async fn health(&self, _ep: &Endpoint) -> DriverResult<HealthReport> {
        Err(DriverError::Unsupported("health".into()))
    }

    fn route(&self, ep: &Endpoint) -> Route {
        let bridge = ep.options.get(BRIDGE).cloned().unwrap_or_default();
        Route {
            address: format!("bridge:{bridge}"),
            ..Route::default()
        }
    }
}

/// Every driver there is: those that speak to devices, and the one for the makers' programs.
pub fn driver(id: &str) -> Option<Arc<dyn Driver>> {
    match id {
        DRIVER_ID => Some(Arc::new(ToolDriver)),
        _ => otc_drivers::by_id(id),
    }
}

struct Order {
    run: Run,
    /// When the bridge took it, or spoke about it last.
    heard: Option<Instant>,
    said: watch::Sender<String>,
    end: Option<oneshot::Sender<RunEnd>>,
}

#[derive(Default)]
struct Desk {
    seen: Option<Instant>,
    orders: Vec<Order>,
}

/// What waits for the bridges, by the id of the bridge.
#[derive(Default)]
pub struct Tools(Mutex<HashMap<String, Desk>>);

/// Takes the order back when nobody waits for its end any more.
struct Waiting<'a> {
    tools: &'a Tools,
    bridge: String,
    run: String,
}

impl Drop for Waiting<'_> {
    fn drop(&mut self) {
        let mut desks = self.tools.0.lock().unwrap();
        if let Some(desk) = desks.get_mut(&self.bridge) {
            desk.orders.retain(|o| o.run.id != self.run);
        }
    }
}

impl Tools {
    /// The bridge asks for work. It gets one run at a time.
    pub fn next(&self, bridge: &str) -> Option<Run> {
        let mut desks = self.0.lock().unwrap();
        let desk = desks.entry(bridge.into()).or_default();
        desk.seen = Some(Instant::now());
        if desk.orders.iter().any(|o| o.heard.is_some()) {
            return None;
        }
        let order = desk.orders.first_mut()?;
        order.heard = Some(Instant::now());
        Some(order.run.clone())
    }

    fn with<T>(&self, bridge: &str, run: &str, f: impl FnOnce(&mut Order) -> T) -> Option<T> {
        let mut desks = self.0.lock().unwrap();
        let desk = desks.get_mut(bridge)?;
        desk.seen = Some(Instant::now());
        let taken = |o: &&mut Order| o.run.id == run && o.heard.is_some();
        desk.orders.iter_mut().find(taken).map(f)
    }

    /// `false` when nobody waits for this run.
    pub fn step(&self, bridge: &str, run: &str, text: String) -> bool {
        self.with(bridge, run, |o| {
            o.heard = Some(Instant::now());
            o.said.send_replace(text);
        })
        .is_some()
    }

    /// Whether an image is awaited from this run.
    pub fn makes_image(&self, bridge: &str, run: &str) -> bool {
        self.with(bridge, run, |o| o.run.purpose == Purpose::Image)
            .unwrap_or_default()
    }

    /// Whether the bridge may have this file: only while it loads it into a device.
    pub fn may_fetch(&self, bridge: &str, run: &str, sha256: &str) -> bool {
        let holds = |o: &mut Order| o.run.files.iter().any(|f| f.sha256 == sha256);
        self.with(bridge, run, holds).unwrap_or_default()
    }

    pub fn end(&self, bridge: &str, run: &str, end: RunEnd) -> bool {
        self.with(bridge, run, |o| o.end.take().map(|e| e.send(end).is_ok()))
            .flatten()
            .unwrap_or_default()
    }

    /// Whether the bridge has asked for work a moment ago.
    pub fn is_there(&self, bridge: &str) -> bool {
        let desks = self.0.lock().unwrap();
        desks
            .get(bridge)
            .and_then(|d| d.seen)
            .is_some_and(|t| t.elapsed() < ABSENT)
    }

    /// Has the program run on the computer of this bridge and waits for its end.
    pub async fn ask(&self, bridge: &str, run: Run, progress: &Progress) -> DriverResult<RunEnd> {
        let (id, writes) = (run.id.clone(), run.purpose == Purpose::Write);
        let (said, mut words) = watch::channel(String::new());
        let (end, mut ended) = oneshot::channel();
        let asked = Instant::now();
        progress.step(0, 2, "");
        self.0
            .lock()
            .unwrap()
            .entry(bridge.into())
            .or_default()
            .orders
            .push(Order {
                run,
                heard: None,
                said,
                end: Some(end),
            });
        let _waiting = Waiting {
            tools: self,
            bridge: bridge.into(),
            run: id.clone(),
        };
        let mut tick = tokio::time::interval(Duration::from_secs(1));
        loop {
            tokio::select! {
                end = &mut ended => {
                    return end.map_err(|_| DriverError::Io("the server is stopping".into()));
                }
                Ok(()) = words.changed() => {
                    let text = words.borrow_and_update().clone();
                    progress.step(1, 2, &text);
                }
                _ = tick.tick() => {
                    let (seen, heard) = {
                        let desks = self.0.lock().unwrap();
                        let desk = desks.get(bridge);
                        let order = desk.and_then(|d| d.orders.iter().find(|o| o.run.id == id));
                        (desk.and_then(|d| d.seen), order.and_then(|o| o.heard))
                    };
                    match heard {
                        None if seen.unwrap_or(asked).max(asked).elapsed() > ABSENT => {
                            return Err(DriverError::Unreachable(
                                "the engineering computer does not answer".into(),
                            ));
                        }
                        Some(t) if t.elapsed() > SILENT && writes => {
                            return Err(DriverError::Protocol(
                                "the engineering computer went silent while it was loading; it is \
                                 not known whether the device was written"
                                    .into(),
                            ));
                        }
                        Some(t) if t.elapsed() > SILENT => {
                            return Err(DriverError::Unreachable(
                                "the engineering computer went silent".into(),
                            ));
                        }
                        _ => {}
                    }
                }
            }
        }
    }
}

fn error_of(f: RunFailure) -> DriverError {
    match f.kind {
        ErrorKind::Timeout => DriverError::Io(f.text),
        ErrorKind::Unreachable => DriverError::Unreachable(f.text),
        ErrorKind::Protected => DriverError::Protected(f.text),
        ErrorKind::Auth => DriverError::Auth,
        ErrorKind::Unsupported => DriverError::Unsupported(f.text),
        ErrorKind::Precondition => DriverError::Precondition(f.text),
        _ => DriverError::Io(f.text),
    }
}

/// The settings of a way over the engineering computer.
pub struct ToolWay {
    pub bridge: Bridge,
    pub tool: String,
}

/// The bridge and the program for this purpose, as the settings of the device name them.
pub async fn way(app: &App, ep: &Endpoint, purpose: Purpose) -> DriverResult<ToolWay> {
    let text = |key: &str| ep.options.get(key).map(|v| v.trim().to_owned());
    let key = match purpose {
        Purpose::Write => WRITE,
        _ => READ,
    };
    let tool = text(key)
        .filter(|t| !t.is_empty())
        .ok_or_else(|| DriverError::Unsupported("no program is set for this".into()))?;
    let id = text(BRIDGE).unwrap_or_default();
    let known = app.db.run(move |c| bridge(c, &id)).await;
    let bridge = known.map_err(|_| {
        DriverError::Precondition("the engineering computer was removed from OTCenter".into())
    })?;
    let is_offered = |t: &otc_core::bridge::ToolOffer| t.name == tool && t.purpose == purpose;
    if !bridge.tools.iter().any(is_offered) {
        return Err(DriverError::Precondition(format!(
            "{} no longer offers the program {tool:?}",
            bridge.name
        )));
    }
    Ok(ToolWay { bridge, tool })
}

fn order(d: &Device, ep: &Endpoint, tool: String, purpose: Purpose, files: Vec<Stored>) -> Run {
    let extra = ep.options.get(EXTRA).map(|v| v.trim().to_owned());
    let (username, password) = ep
        .credentials
        .as_ref()
        .map(|c| (c.username.clone(), c.password.clone()))
        .unwrap_or_default();
    Run {
        id: new_id(),
        tool,
        purpose,
        values: [
            ("address", d.host.trim().to_owned()),
            ("name", d.name.clone()),
            ("port", ep.port.map(|p| p.to_string()).unwrap_or_default()),
            ("extra", extra.unwrap_or_default()),
        ]
        .map(|(k, v)| (k.to_owned(), v))
        .into(),
        username,
        password,
        files,
    }
}

/// Asks for an image. The run carries the id of the job, so that its file finds the way back.
pub fn image_order(job: &str, d: &Device, tool: String) -> Run {
    let ep = Endpoint::new(d.host.trim());
    Run {
        id: job.into(),
        ..order(d, &ep, tool, Purpose::Image, vec![])
    }
}

/// Reads the program of a device with the program that is set for it. With the files comes the
/// last line of that program, which can say what it had to leave out.
pub async fn read(
    app: &App,
    d: &Device,
    ep: &Endpoint,
    progress: &Progress,
) -> DriverResult<(Vec<Original>, String)> {
    let way = way(app, ep, Purpose::Read).await?;
    let run = order(d, ep, way.tool, Purpose::Read, vec![]);
    let end = app.tools.ask(&way.bridge.id, run, progress).await?;
    if let Some(f) = end.failure {
        return Err(error_of(f));
    }
    progress.step(2, 2, "");
    let files = originals(app, None, end.files).await;
    let files = files.map_err(|e| DriverError::Io(format!("{} {}", e.code, e.detail)))?;
    Ok((files, short(&end.said)))
}

/// A bridge cuts a line off itself, but it runs on another computer.
fn short(said: &str) -> String {
    said.trim().chars().take(300).collect()
}

/// Whether only the readable files decide if the program is another one.
pub fn is_by_text(ep: &Endpoint) -> bool {
    ep.options.get(BY_TEXT).is_some_and(|v| v == "on")
}

/// Loads these files into a device with the program that is set for it. Returns its last line:
/// it can say in which mode the CPU was left.
pub async fn write(
    app: &App,
    d: &Device,
    ep: &Endpoint,
    files: Vec<Stored>,
    progress: &Progress,
) -> DriverResult<String> {
    let way = way(app, ep, Purpose::Write).await?;
    let run = order(d, ep, way.tool, Purpose::Write, files);
    let end = app.tools.ask(&way.bridge.id, run, progress).await?;
    match end.failure {
        Some(f) => Err(error_of(f)),
        None => Ok(short(&end.said)),
    }
}

/// Whether the nightly backup may ask: a program for reading is set, and its computer is on.
pub fn is_ready(app: &App, d: &Device) -> bool {
    let text = |key: &str| d.program_options().get(key).map(|v| v.trim());
    text(READ).is_some_and(|t| !t.is_empty()) && text(BRIDGE).is_some_and(|b| app.tools.is_there(b))
}

/// Files that a bridge has sent, below `prefix` if there is one.
pub async fn originals(
    app: &App,
    prefix: Option<String>,
    files: Vec<Stored>,
) -> ApiResult<Vec<Original>> {
    let blobs = app.archive().await?.blobs;
    let list = tokio::task::spawn_blocking(move || {
        files
            .into_iter()
            .map(|f| {
                let path = match &prefix {
                    Some(p) => format!("{p}/{}", f.path),
                    None => f.path,
                };
                otc_store::check_path(&path)?;
                // The size decides what is read later, so it is taken from the stored file.
                let size = std::fs::metadata(blobs.path(&f.sha256)?)
                    .map_err(|_| otc_store::StoreError::Conflict("file_missing"))?
                    .len();
                Ok(Original {
                    path,
                    class: None,
                    sha256: f.sha256,
                    size,
                })
            })
            .collect::<otc_store::StoreResult<Vec<_>>>()
    });
    Ok(list.await.map_err(|_| otc_store::StoreError::Task)??)
}

/// Whether the settings name an engineering computer that is there.
pub async fn validate(
    app: &App,
    options: &std::collections::BTreeMap<String, String>,
) -> ApiResult<()> {
    let id = options.get(BRIDGE).cloned().unwrap_or_default();
    let known = app.db.run(move |c| bridge(c, &id)).await;
    known
        .map(|_| ())
        .map_err(|_| ApiError::invalid("invalid_bridge"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(id: &str) -> Run {
        Run {
            id: id.into(),
            tool: "t".into(),
            purpose: Purpose::Read,
            values: Default::default(),
            username: String::new(),
            password: String::new(),
            files: vec![],
        }
    }

    const DONE: RunEnd = RunEnd {
        files: vec![],
        failure: None,
        said: String::new(),
    };

    #[tokio::test]
    async fn a_bridge_gets_one_run_at_a_time() {
        let tools = Arc::new(Tools::default());
        let ask = |id: &'static str| {
            let tools = tools.clone();
            tokio::spawn(async move { tools.ask("b", run(id), &Progress::silent()).await })
        };
        let first = ask("1");
        tokio::task::yield_now().await;
        let second = ask("2");
        tokio::task::yield_now().await;
        assert!(tools.next("other").is_none());
        assert_eq!(tools.next("b").unwrap().id, "1");
        assert!(tools.next("b").is_none());
        // Nobody else can speak about it, and nobody about what was not fetched.
        assert!(tools.step("b", "1", "x".into()));
        assert!(!tools.step("other", "1", "x".into()) && !tools.step("b", "2", "x".into()));
        assert!(!tools.end("b", "2", DONE));
        assert!(tools.end("b", "1", DONE));
        assert!(first.await.unwrap().is_ok());
        assert_eq!(tools.next("b").unwrap().id, "2");
        second.abort();
        let _ = second.await;
        assert!(!tools.step("b", "2", "x".into()), "nobody waits for it");
    }

    #[tokio::test]
    async fn a_file_is_only_for_the_bridge_that_loads_it() {
        let tools = Arc::new(Tools::default());
        let file = Stored {
            path: "a".into(),
            sha256: "ab".into(),
            size: 1,
        };
        let order = Run {
            purpose: Purpose::Write,
            files: vec![file],
            ..run("w")
        };
        let asked = tools.clone();
        let work = tokio::spawn(async move { asked.ask("b", order, &Progress::silent()).await });
        tokio::task::yield_now().await;
        assert!(!tools.may_fetch("b", "w", "ab"), "not taken yet");
        tools.next("b").unwrap();
        assert!(tools.may_fetch("b", "w", "ab"));
        assert!(!tools.may_fetch("b", "w", "cd") && !tools.may_fetch("c", "w", "ab"));
        work.abort();
    }
}
