//! Talks to `otcenter-card`, the only program that touches cards. It runs with a few fixed
//! options, numbers, a token and paths that this server made; see [`Tool::arguments`].
//! Without administrator rights the service `OTCenterCard` starts it for us, see `helper`.

use std::{
    ffi::OsString,
    fs::{self, File, TryLockError},
    future::pending,
    path::{Path, PathBuf},
    process::Stdio,
    time::Duration,
};

use otc_store::CardContent;
use serde::{Deserialize, Serialize};
use tokio::{
    io::{AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, BufReader},
    process::Command,
    sync::Notify,
    time::{sleep, timeout},
};
use ts_rs::TS;

use crate::error::{ApiError, ApiResult};

/// How long a question may take. Looking at a card reads a few dozen megabytes.
const QUESTION: Duration = Duration::from_secs(60);
/// How long a copy may take to stop by itself; a defective card answers slowly.
const PATIENCE: Duration = Duration::from_secs(30);
/// Longest line that is an answer.
const LINE: u64 = 256 * 1024;

/// How cards are reached. The default suits every ordinary installation.
#[derive(Debug, Clone, Default)]
pub struct CardAccess {
    /// Used instead of the program beside this one.
    pub tool: Option<PathBuf>,
    /// Leaves the disks of this computer alone, for tests.
    pub trial_only: bool,
    /// Works through this pipe as if it belonged to the service for cards, for tests.
    pub pipe: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum CardState {
    Ready,
    /// The server does not run with administrator rights, and the service for cards is not
    /// installed. Trial cards work all the same.
    Rights,
    /// Not possible on this operating system yet.
    Platform,
    /// The program `otcenter-card` is not there.
    Missing,
    /// The program is there but does not answer as it should.
    Broken,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum CardBus {
    Usb,
    Sd,
    Mmc,
    /// A file that stands in for a card.
    Virtual,
    Internal,
}

/// Why the computer needs a disk itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum CardHolds {
    Windows,
    /// OTCenter or its data.
    Program,
    PageFile,
    SpannedVolume,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum CardRefusal {
    InService(CardHolds),
    /// Neither connected by USB nor in a card slot.
    Internal,
    Virtual,
    /// A reader without a card.
    Empty,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CardVolume {
    /// Such as `E:\`; empty for a partition without a letter.
    pub path: String,
    pub label: String,
    pub file_system: String,
}

/// A disk of the computer on which the server runs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Card {
    /// Belongs to this disk only until it is taken out.
    pub number: u32,
    pub name: String,
    /// Often the number of the reader and not of the card.
    pub serial: String,
    pub bus: CardBus,
    pub size: u64,
    pub volumes: Vec<CardVolume>,
    pub content: Option<CardContent>,
    /// Why it is never copied or written; `null` for a card that can be used.
    #[serde(default)]
    pub refused: Option<CardRefusal>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    CheckImage,
    SaveCurrent,
    Read,
    Write,
    Verify,
}

impl Stage {
    pub fn word(self) -> &'static str {
        match self {
            Self::CheckImage => "check_image",
            Self::SaveCurrent => "save_current",
            Self::Read => "read",
            Self::Write => "write",
            Self::Verify => "verify",
        }
    }

    /// The card is no longer what it was, and the program does not stop any more.
    pub fn changes_card(self) -> bool {
        matches!(self, Self::Write | Self::Verify)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct Step {
    pub stage: Stage,
    pub done: u64,
    pub size: u64,
}

#[derive(Debug, Deserialize)]
struct Listed {
    disk: Card,
    refused: Option<CardRefusal>,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
enum Answer {
    Disks {
        access: CardState,
        disks: Vec<Listed>,
    },
    Disk {
        disk: Card,
        token: String,
    },
    Image {
        content: Option<CardContent>,
    },
    Progress {
        step: Step,
    },
    Done {},
    Error {
        code: String,
        message: String,
    },
    /// Only from the service: how the program ended.
    End {
        ok: bool,
    },
}

/// Recognises a card that somebody has looked at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token(String);

impl Token {
    /// 64 hexadecimal digits; nothing else is ever handed on.
    pub fn parse(text: &str) -> ApiResult<Self> {
        match text.len() == 64 && text.bytes().all(|b| b.is_ascii_hexdigit()) {
            true => Ok(Self(text.to_ascii_lowercase())),
            false => Err(ApiError::invalid("invalid_card_token")),
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// What the program is asked to do. Paths come from `CardFiles`.
#[derive(Debug, Clone)]
pub enum Task {
    List,
    Show {
        disk: u32,
    },
    Inspect {
        image: PathBuf,
    },
    MakeTrial {
        card: PathBuf,
    },
    Read {
        disk: u32,
        image: PathBuf,
    },
    Write {
        disk: u32,
        image: PathBuf,
        token: Token,
        /// `None` when the present content may be lost.
        save: Option<PathBuf>,
    },
}

/// Why something with a card did not work: a stable word and a technical text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
    pub code: &'static str,
    pub text: String,
}

impl Failure {
    pub const TOOL: &str = "card_tool_failed";
    pub const MISSING: &str = "card_tool_missing";
    pub const STOPPED: &str = "card_stopped";
    pub const PROTECTED: &str = "card_write_protected";
    /// The image or the backup folder, not the card.
    pub const FILE: &str = "card_file";

    pub fn new(code: &'static str, text: impl Into<String>) -> Self {
        Self {
            code,
            text: text.into(),
        }
    }

    fn told(code: &str, text: String) -> Self {
        let code = match code {
            "rights" => "card_rights",
            "not_found" => "card_not_found",
            "refused" => "card_refused",
            "in_use" => "card_in_use",
            "busy" => "card_busy",
            "changed" => "card_changed",
            "write_protected" => Self::PROTECTED,
            "too_small" => "card_too_small",
            "image_damaged" => "card_image_damaged",
            "image_incomplete" => "card_image_incomplete",
            "differs" => "card_differs",
            "defective" => "card_defective",
            "stopped" => Self::STOPPED,
            "platform" => "card_platform",
            "io" => "card_io",
            "file" => Self::FILE,
            "helper_folder" => "card_helper_folder",
            _ => Self::TOOL,
        };
        Self { code, text }
    }
}

impl From<Failure> for ApiError {
    fn from(f: Failure) -> Self {
        Self::new(axum::http::StatusCode::CONFLICT, f.code, f.text)
    }
}

/// The program and the folders of this server.
#[derive(Debug, Clone)]
// The service for cards, which two of the fields are about, is only there on Windows.
#[cfg_attr(not(windows), allow(dead_code))]
pub struct Tool {
    program: PathBuf,
    /// Not the program beside this one, so the service is not asked either.
    is_chosen: bool,
    trial_only: bool,
    pipe: Option<String>,
    data: PathBuf,
    storage: PathBuf,
}

impl Tool {
    pub fn new(access: &CardAccess, data: &Path, storage: &Path) -> Self {
        let beside = || {
            let name = format!("otcenter-card{}", std::env::consts::EXE_SUFFIX);
            std::env::current_exe()
                .map_or_else(|_| name.clone().into(), |p| p.with_file_name(&name))
        };
        let program = access.tool.clone().unwrap_or_else(beside);
        Self {
            // It is started in another folder.
            program: std::path::absolute(&program).unwrap_or(program),
            is_chosen: access.tool.is_some(),
            trial_only: access.trial_only,
            pipe: access.pipe.clone(),
            data: data.into(),
            storage: storage.into(),
        }
    }

    /// Files in this folder are offered as trial cards.
    pub fn trial_folder(&self) -> PathBuf {
        self.data.join("trial-cards")
    }

    fn lock(&self) -> PathBuf {
        self.data.join("card.lock")
    }

    /// Whether a program that an earlier server started is still writing a card.
    pub fn is_still_working(&self) -> bool {
        let lock = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(self.lock());
        lock.is_ok_and(|f| matches!(f.try_lock(), Err(TryLockError::WouldBlock)))
    }

    fn trial_cards(&self) -> Vec<PathBuf> {
        let mut cards: Vec<_> = fs::read_dir(self.trial_folder())
            .into_iter()
            .flatten()
            .filter_map(|e| Some(e.ok()?.path()))
            .filter(|p| p.extension().is_some_and(|e| e == "card"))
            .collect();
        cards.sort();
        cards
    }

    /// The whole command line. Nothing that a person typed is in it: numbers are numbers, a
    /// token has only hexadecimal digits, and every path was made by this server.
    fn arguments(&self, trial_cards: Vec<PathBuf>, task: &Task) -> Vec<OsString> {
        let mut args: Vec<OsString> = Vec::new();
        if self.trial_only {
            args.push("--trial-only".into());
        }
        for card in trial_cards {
            args.extend(["--trial-card".into(), card.into()]);
        }
        if matches!(task, Task::Read { .. } | Task::Write { .. }) {
            args.extend(["--watch-input".into(), "--lock".into(), self.lock().into()]);
        }
        match task {
            Task::List => args.push("list".into()),
            Task::Show { disk } => args.extend(["show".into(), disk.to_string().into()]),
            Task::Inspect { image } => args.extend(["inspect".into(), image.into()]),
            Task::MakeTrial { card } => args.extend(["make-trial".into(), card.into()]),
            Task::Read { disk, image } => {
                args.extend(["read".into(), disk.to_string().into(), image.into()]);
            }
            Task::Write {
                disk,
                image,
                token,
                save,
            } => {
                args.extend(["write".into(), disk.to_string().into(), image.into()]);
                args.extend(["--token".into(), token.0.clone().into()]);
                match save {
                    Some(path) => args.extend(["--save-current".into(), path.into()]),
                    None => args.push("--discard-current".into()),
                }
            }
        }
        args
    }

    /// Does the work and reports its steps. `stop` ends it cleanly, unless the card is
    /// already being changed.
    pub async fn work(
        &self,
        task: Task,
        stop: &Notify,
        on: impl FnMut(Step),
    ) -> Result<(), Failure> {
        match self.run(&task, stop, on).await? {
            Answer::Done {} => Ok(()),
            other => Err(unexpected(&other)),
        }
    }

    pub async fn list(&self) -> Result<(CardState, Vec<Card>), Failure> {
        match self.ask(Task::List).await? {
            Answer::Disks { access, disks } => {
                let cards = disks.into_iter().map(|l| {
                    let refused = l.refused.or_else(|| self.needs(&l.disk));
                    Card { refused, ..l.disk }
                });
                Ok((access, cards.collect()))
            }
            other => Err(unexpected(&other)),
        }
    }

    /// A card that may be copied.
    pub async fn card(&self, disk: u32) -> Result<Card, Failure> {
        let (state, cards) = self.list().await?;
        let card = cards.into_iter().find(|c| c.number == disk);
        match (card, state) {
            (Some(card), _) if card.refused.is_some() => Err(Failure::told("refused", card.name)),
            (Some(card), CardState::Ready) => Ok(card),
            (Some(card), _) if card.bus == CardBus::Virtual => Ok(card),
            (_, CardState::Rights) => Err(Failure::told("rights", String::new())),
            (_, CardState::Platform) => Err(Failure::told("platform", String::new())),
            _ => Err(Failure::told("not_found", disk.to_string())),
        }
    }

    /// Looks at the content of a card, which gives the token for writing it.
    pub async fn show(&self, disk: u32) -> Result<(Card, Token), Failure> {
        match self.ask(Task::Show { disk }).await? {
            Answer::Disk { disk, .. } if self.needs(&disk).is_some() => {
                Err(Failure::told("refused", disk.name))
            }
            Answer::Disk { disk, token } => match Token::parse(&token) {
                Ok(token) => Ok((disk, token)),
                Err(_) => Err(Failure::new(Failure::TOOL, "the token is none")),
            },
            other => Err(unexpected(&other)),
        }
    }

    /// What kind of card an image was made of, if that can be seen.
    pub async fn inspect(&self, image: PathBuf) -> Option<CardContent> {
        match self.ask(Task::Inspect { image }).await {
            Ok(Answer::Image { content }) => content,
            _ => None,
        }
    }

    pub async fn make_trial(&self, card: PathBuf) -> Result<(), Failure> {
        self.ask(Task::MakeTrial { card }).await.map(|_| ())
    }

    /// A disk on USB with our backups looks like any card to the program.
    fn needs(&self, card: &Card) -> Option<CardRefusal> {
        // The path of a volume ends with a backslash, also when it is mounted in a folder.
        let text = |p: &Path| {
            let text = p.to_string_lossy().to_lowercase();
            let text = text.trim_start_matches(r"\\?\").trim_end_matches('\\');
            format!(r"{text}\")
        };
        // A folder of ours may be a link to another disk.
        let ours: Vec<_> = [&self.data, &self.storage]
            .into_iter()
            .flat_map(|p| [Some(p.clone()), fs::canonicalize(p).ok()])
            .flatten()
            .map(|p| text(&p))
            .collect();
        let mut paths = card.volumes.iter().map(|v| v.path.to_lowercase());
        paths
            .any(|v| !v.is_empty() && ours.iter().any(|o| o.starts_with(&v)))
            .then_some(CardRefusal::InService(CardHolds::Program))
    }

    async fn ask(&self, task: Task) -> Result<Answer, Failure> {
        timeout(QUESTION, self.run(&task, &Notify::new(), |_| {}))
            .await
            .unwrap_or_else(|_| Err(Failure::new(Failure::TOOL, "no answer in time")))
    }

    async fn run(
        &self,
        task: &Task,
        stop: &Notify,
        on: impl FnMut(Step),
    ) -> Result<Answer, Failure> {
        #[cfg(windows)]
        if let Some(ask) = super::helper::request(task)
            && (self.pipe.is_some()
                || !self.is_chosen && !self.trial_only && super::helper::is_needed().await)
        {
            return self.run_by_service(task, ask, stop, on).await;
        }
        self.run_program(task, stop, on).await
    }

    #[cfg(windows)]
    async fn run_by_service(
        &self,
        task: &Task,
        ask: otc_card::Ask,
        stop: &Notify,
        on: impl FnMut(Step),
    ) -> Result<Answer, Failure> {
        let request = otc_card::Request {
            data: self.data.clone(),
            backups: self.storage.clone(),
            ask,
        };
        let connected = super::helper::ask(self.pipe.as_deref(), &request).await;
        let pipe = connected.map_err(|e| Failure::new(Failure::TOOL, e.to_string()))?;
        let (output, input) = tokio::io::split(pipe);
        // The service ends the program by force itself, and a moment later says so.
        let patience = PATIENCE + Duration::from_secs(5);
        let Some((heard, end)) = until_end(task, input, output, stop, patience, on).await else {
            return Err(Failure::new(Failure::STOPPED, "ended by force"));
        };
        if end.is_none() && matches!(task, Task::Read { .. } | Task::Write { .. }) {
            // The service is gone. The program ends by itself, or goes on with the card.
            while self.is_still_working() {
                sleep(Duration::from_millis(500)).await;
            }
        }
        match end {
            Some(ok) => outcome(heard, ok, || "ended without an answer".into()),
            None => Err(Failure::new(
                Failure::TOOL,
                "the connection to the service for cards was lost",
            )),
        }
    }

    async fn run_program(
        &self,
        task: &Task,
        stop: &Notify,
        on: impl FnMut(Step),
    ) -> Result<Answer, Failure> {
        if !self.program.is_file() {
            let path = self.program.display().to_string();
            return Err(Failure::new(Failure::MISSING, path));
        }
        let failed = |e: std::io::Error| Failure::new(Failure::TOOL, e.to_string());
        let mut command = Command::new(&self.program);
        command
            .args(self.arguments(self.trial_cards(), task))
            // The program refuses the disk with the folder it runs in.
            .current_dir(match self.storage.is_dir() {
                true => &self.storage,
                false => &self.data,
            })
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            // Work ends by itself when its input ends, or goes on if a card is being written.
            .kill_on_drop(matches!(
                task,
                Task::List | Task::Show { .. } | Task::Inspect { .. }
            ));
        by_itself(&mut command);
        let mut child = command.spawn().map_err(failed)?;
        let (Some(input), Some(output)) = (child.stdin.take(), child.stdout.take()) else {
            return Err(Failure::new(Failure::TOOL, "no connection to the program"));
        };
        let Some((heard, _)) = until_end(task, input, output, stop, PATIENCE, on).await else {
            let _ = child.kill().await;
            return Err(Failure::new(Failure::STOPPED, "ended by force"));
        };
        let status = child.wait().await.map_err(failed)?;
        outcome(heard, status.success(), || {
            format!("ended without an answer, {status}")
        })
    }
}

/// The last answer, or what was wrong with one.
type Heard = Result<Option<Answer>, String>;

/// Listens to the end and passes a stop on. `None` when the program did not stop in time.
async fn until_end(
    task: &Task,
    mut input: impl AsyncWrite + Unpin,
    output: impl AsyncRead + Unpin,
    stop: &Notify,
    patience: Duration,
    on: impl FnMut(Step),
) -> Option<(Heard, Option<bool>)> {
    let stopping = async {
        stop.notified().await;
        let _ = input.write_all(b"stop\n").await;
        let _ = input.flush().await;
        // Ending it by force while it writes would leave half a card.
        if matches!(task, Task::Write { .. }) {
            pending::<()>().await;
        }
        sleep(patience).await;
    };
    tokio::select! {
        heard = listen(output, on) => Some(heard),
        () = stopping => None,
    }
}

fn outcome(heard: Heard, ok: bool, silence: impl FnOnce() -> String) -> Result<Answer, Failure> {
    match heard {
        Ok(Some(Answer::Error { code, message })) => Err(Failure::told(&code, message)),
        Ok(Some(answer)) if ok => Ok(answer),
        Ok(_) => Err(Failure::new(Failure::TOOL, silence())),
        Err(text) => Err(Failure::new(Failure::TOOL, text)),
    }
}

/// Neither Ctrl+C for the server nor closing its window may end the program: it could be
/// writing a card.
fn by_itself(command: &mut Command) {
    #[cfg(windows)]
    {
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NEW_PROCESS_GROUP | CREATE_NO_WINDOW);
    }
    #[cfg(unix)]
    command.process_group(0);
}

/// Reads to the end, also after something that makes no sense: the program may be writing a
/// card and must not be held up. Also returns how the service says that it ended.
async fn listen(output: impl AsyncRead + Unpin, mut on: impl FnMut(Step)) -> (Heard, Option<bool>) {
    let mut output = BufReader::new(output);
    let mut last = Ok(None);
    loop {
        let mut line = Vec::new();
        let read = (&mut output).take(LINE).read_until(b'\n', &mut line).await;
        match read {
            Ok(0) => return (last, None),
            Ok(_) => {}
            Err(e) => return (Err(e.to_string()), None),
        }
        match serde_json::from_slice(&line) {
            Ok(Answer::Progress { step }) => on(step),
            Ok(Answer::End { ok }) => return (last, Some(ok)),
            Ok(answer) if last.is_ok() => last = Ok(Some(answer)),
            Err(e) if last.is_ok() => last = Err(format!("an answer makes no sense: {e}")),
            _ => {}
        }
    }
}

fn unexpected(answer: &Answer) -> Failure {
    Failure::new(Failure::TOOL, format!("unexpected answer: {answer:?}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tool(trial_only: bool) -> Tool {
        let access = CardAccess {
            tool: Some("tool".into()),
            trial_only,
            pipe: None,
        };
        Tool::new(&access, Path::new("/data"), Path::new("/backups"))
    }

    #[test]
    fn a_token_is_64_hexadecimal_digits() {
        assert!(Token::parse(&"aF09".repeat(16)).is_ok());
        let long = "a".repeat(63);
        for bad in [
            "",
            "--discard-current",
            &long,
            &format!("{long}g"),
            &format!("{long} "),
        ] {
            assert_eq!(Token::parse(bad).unwrap_err().code, "invalid_card_token");
        }
    }

    #[test]
    fn the_command_line_has_only_our_own_words() {
        let token = "ab".repeat(32);
        let write = |save: Option<PathBuf>| Task::Write {
            disk: 3,
            image: "/i/a.img".into(),
            token: Token::parse(&token).unwrap(),
            save,
        };
        let line = |trial_only, cards: &[&str], task: &Task| {
            let cards = cards.iter().map(PathBuf::from).collect();
            let args = tool(trial_only).arguments(cards, task);
            args.iter()
                .map(|a| a.to_string_lossy().replace('\\', "/"))
                .collect::<Vec<_>>()
                .join(" ")
        };
        assert_eq!(line(false, &[], &Task::List), "list");
        assert_eq!(
            line(true, &["/t/x.card"], &Task::Show { disk: 1000 }),
            "--trial-only --trial-card /t/x.card show 1000"
        );
        assert_eq!(
            line(false, &[], &write(Some("/i/b.part".into()))),
            format!(
                "--watch-input --lock /data/card.lock write 3 /i/a.img --token {token} --save-current /i/b.part"
            )
        );
        assert_eq!(
            line(false, &[], &write(None)),
            format!(
                "--watch-input --lock /data/card.lock write 3 /i/a.img --token {token} --discard-current"
            )
        );
    }

    #[test]
    #[cfg(windows)]
    fn the_disk_with_our_folders_is_no_card() {
        let access = CardAccess::default();
        let dir = tempfile::tempdir().unwrap();
        let (real, link) = (dir.path().join("real"), dir.path().join("link"));
        fs::create_dir(&real).unwrap();
        let linked = std::process::Command::new("cmd")
            .args(["/c", "mklink", "/J"])
            .args([&link, &real])
            .output();
        assert!(linked.unwrap().status.success());
        let on = |data: &Path, path: &str| {
            let tool = Tool::new(&access, data, Path::new(r"\\?\E:\Yedek"));
            tool.needs(&Card {
                number: 1,
                name: String::new(),
                serial: String::new(),
                bus: CardBus::Usb,
                size: 1,
                volumes: vec![CardVolume {
                    path: path.into(),
                    label: String::new(),
                    file_system: String::new(),
                }],
                content: None,
                refused: None,
            })
        };
        let ours = Some(CardRefusal::InService(CardHolds::Program));
        let data = Path::new(r"C:\Data");
        for path in [r"e:\", r"C:\", r"E:\Yedek\"] {
            assert_eq!(on(data, path), ours, "{path}");
        }
        for path in [r"F:\", r"C:\Data 2\", ""] {
            assert_eq!(on(data, path), None, "{path}");
        }
        // As if a disk were mounted in the folder to which the link leads.
        let mounted = fs::canonicalize(&real).unwrap();
        let mounted = mounted.to_string_lossy();
        let mounted = format!(r"{}\", mounted.trim_start_matches(r"\\?\"));
        assert_eq!(on(&link, &mounted), ours);
        assert_eq!(on(data, &mounted), None);
    }
}
