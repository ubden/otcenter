//! `otcenter-card`: answers with one JSON object per line, for people and for OTCenter.

#[cfg(windows)]
mod guard;
#[cfg(windows)]
mod service;

use std::{
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
    process::ExitCode,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

use clap::{Parser, Subcommand, ValueEnum};
use otc_card::{
    Access, CardError, CardResult, Content, Disk, Raw, Record, Refusal, Step, copy_to_file, look,
    refusal, trial, write_back,
};
use serde_json::{Value, json};

#[derive(Parser)]
#[command(version, about = "Copies memory cards bit by bit and writes them back")]
struct Args {
    #[command(flatten)]
    source: Source,
    /// Stop as soon as the standard input says `stop` or ends. A card that is already being
    /// written is always finished
    #[arg(long, global = true)]
    watch_input: bool,
    /// Work only if no other program has locked this file, and lock it meanwhile
    #[arg(long, global = true, value_name = "FILE")]
    lock: Option<PathBuf>,
    /// Open files with the rights that the service has handed on under this number
    #[cfg(windows)]
    #[arg(long, hide = true, value_name = "NUMBER")]
    files_as: Option<usize>,
    /// Work in this folder, so that its disk is never taken for a card. Only after the start:
    /// Windows also looks for libraries in the folder where a program begins
    #[cfg(windows)]
    #[arg(long, hide = true, value_name = "FOLDER")]
    work_in: Option<PathBuf>,
    #[command(subcommand)]
    task: Task,
}

#[derive(Subcommand)]
enum Task {
    /// Show all disks and which of them can be written
    List,
    /// Show one card with the token that is needed for writing it
    Show { disk: u32 },
    /// Copy a card into a file; the check values go to a file beside it
    Read { disk: u32, image: PathBuf },
    /// Write an image to a card and read it back
    Write {
        disk: u32,
        image: PathBuf,
        /// From `show`; notices a card that was exchanged or changed in between
        #[arg(long)]
        token: String,
        #[command(flatten)]
        current: Current,
    },
    /// Show what kind of card an image was made of
    Inspect { image: PathBuf },
    /// Make a file that can be used with `--trial-card`
    #[command(hide = true)]
    MakeTrial {
        card: PathBuf,
        #[arg(long, default_value_t = 32)]
        megabytes: u32,
        #[arg(long)]
        content: Option<Kind>,
    },
    /// The Windows service that opens cards for OTCenter
    #[cfg(windows)]
    #[command(subcommand)]
    Service(service::Command),
}

/// What happens to the present content of the card.
#[derive(clap::Args)]
#[group(required = true, multiple = false)]
struct Current {
    /// Copy the present content into this file first
    #[arg(long)]
    save_current: Option<PathBuf>,
    /// The present content may be lost
    #[arg(long)]
    discard_current: bool,
}

#[derive(Clone, Copy, ValueEnum)]
enum Kind {
    Simatic,
    Raspberry,
}

/// Where cards come from.
#[derive(clap::Args)]
struct Source {
    /// Also accept disks that are files. For trying the program.
    #[arg(long, global = true, hide = true)]
    allow_virtual: bool,
    /// Treat this file as a card. For trying the program.
    #[arg(long, global = true, hide = true, value_name = "FILE")]
    trial_card: Vec<PathBuf>,
    /// Leave the disks of this computer alone. For tests.
    #[arg(long, global = true, hide = true)]
    trial_only: bool,
}

impl Source {
    fn list(&self) -> CardResult<(Access, Vec<Disk>)> {
        let trial = trial::list(&self.trial_card);
        if self.trial_only {
            return Ok((Access::Ready, trial));
        }
        let mut disks = match otc_card::list() {
            Err(CardError::Platform) => vec![],
            found => found?,
        };
        disks.extend(trial);
        Ok((otc_card::access(), disks))
    }

    fn refusal(&self, disk: &Disk) -> Option<Refusal> {
        refusal(disk, self.allow_virtual || disk.number >= trial::FIRST)
    }

    fn usable(&self, number: u32) -> CardResult<Disk> {
        let disks = match number >= trial::FIRST || self.trial_only {
            true => trial::list(&self.trial_card),
            false => otc_card::list()?,
        };
        let disk = disks
            .into_iter()
            .find(|d| d.number == number)
            .ok_or(CardError::NotFound(number))?;
        match self.refusal(&disk) {
            Some(reason) => Err(CardError::Refused(reason)),
            None => Ok(disk),
        }
    }

    fn open(&self, disk: &Disk, write: bool) -> CardResult<Box<dyn Raw>> {
        match disk.number >= trial::FIRST {
            true => trial::open(&self.trial_card, disk, write),
            false => otc_card::open(disk, write),
        }
    }
}

fn main() -> ExitCode {
    let args = Args::parse();
    #[cfg(windows)]
    let args = match args.task {
        Task::Service(command) => return service::carry_out(command),
        _ => args,
    };
    #[cfg(windows)]
    if let Err(e) = begin(&args) {
        say(&json!({ "event": "error", "code": "helper_failed", "message": e.to_string() }));
        return ExitCode::FAILURE;
    }
    match run(args) {
        Ok(answer) => {
            say(&answer);
            ExitCode::SUCCESS
        }
        Err(e) => {
            say(&json!({ "event": "error", "code": e.code(), "message": e.to_string() }));
            ExitCode::FAILURE
        }
    }
}

/// The folder is opened with the rights that were handed on, like everything else.
#[cfg(windows)]
fn begin(args: &Args) -> io::Result<()> {
    if let Some(number) = args.files_as {
        otc_card::act_as(number)?;
    }
    args.work_in
        .as_ref()
        .map_or(Ok(()), std::env::set_current_dir)
}

/// When nobody listens any more the work goes on: a half written card is worse than silence.
fn say(line: &Value) {
    let _ = writeln!(io::stdout(), "{line}");
}

fn run(args: Args) -> CardResult<Value> {
    let source = &args.source;
    let works = matches!(args.task, Task::Read { .. } | Task::Write { .. });
    let _alone = match &args.lock {
        Some(path) if works => Some(lock(path)?),
        _ => None,
    };
    let stop = match args.watch_input {
        true => watch_input(),
        false => Arc::default(),
    };
    match args.task {
        Task::List => {
            let (access, disks) = source.list()?;
            let disks: Vec<_> = disks
                .iter()
                .map(|disk| json!({ "disk": disk, "refused": source.refusal(disk) }))
                .collect();
            Ok(json!({ "event": "disks", "access": access, "disks": disks }))
        }
        Task::Show { disk } => {
            let disk = source.usable(disk)?;
            let token = otc_card::token(&disk, &mut *source.open(&disk, false)?)?;
            Ok(json!({ "event": "disk", "disk": disk, "token": token }))
        }
        Task::Read { disk, image } => {
            let disk = source.usable(disk)?;
            let mut raw = source.open(&disk, false)?;
            let record = copy_to_file(&mut *raw, &image, &mut reporter(stop))?;
            record.keep(&image)?;
            Ok(json!({ "event": "done", "record": record }))
        }
        Task::Write {
            disk,
            image,
            token,
            current,
        } => {
            let disk = source.usable(disk)?;
            let record = Record::load(&image)?;
            let mut raw = source.open(&disk, true)?;
            // Under the lock, so that nobody can change the card any more.
            if otc_card::token(&disk, &mut *raw)? != token {
                return Err(CardError::Changed);
            }
            let save = current.save_current.as_deref();
            let saved = write_back(&mut *raw, &image, &record, save, &mut reporter(stop))?;
            Ok(json!({ "event": "done", "record": record, "saved": saved }))
        }
        Task::Inspect { image } => {
            let mut file = File::open(&image).map_err(|source| CardError::File {
                what: "opening the image",
                source,
            })?;
            let (volumes, content) = look(&mut file);
            Ok(json!({ "event": "image", "volumes": volumes, "content": content }))
        }
        Task::MakeTrial {
            card,
            megabytes,
            content,
        } => {
            let content = content.map(|kind| match kind {
                Kind::Simatic => Content::Simatic,
                Kind::Raspberry => Content::Raspberry,
            });
            trial::make(&card, megabytes, content)?;
            Ok(json!({ "event": "done" }))
        }
        #[cfg(windows)]
        Task::Service(_) => unreachable!("carried out in main"),
    }
}

/// The lock ends with this program, however it ends.
fn lock(path: &Path) -> CardResult<File> {
    let locking = |source| CardError::Io {
        what: "locking",
        source,
    };
    let file = File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path)
        .map_err(locking)?;
    for _ in 0..5 {
        match file.try_lock() {
            Ok(()) => return Ok(file),
            // OTCenter takes the lock for a moment to see whether somebody works.
            Err(fs::TryLockError::WouldBlock) => thread::sleep(Duration::from_millis(50)),
            Err(fs::TryLockError::Error(e)) => return Err(locking(e)),
        }
    }
    Err(CardError::Busy)
}

/// Becomes true with the line `stop`, and with the end of the input: then OTCenter is gone
/// and nobody waits for the copy any more.
fn watch_input() -> Arc<AtomicBool> {
    let stop = Arc::new(AtomicBool::new(false));
    let seen = stop.clone();
    thread::spawn(move || {
        let mut line = String::new();
        while io::stdin().read_line(&mut line).is_ok_and(|n| n > 0) && line.trim() != "stop" {
            line.clear();
        }
        seen.store(true, Ordering::Relaxed);
    });
    stop
}

/// One line for each second and stage. Tells the work to stop unless the card is being changed.
fn reporter(stop: Arc<AtomicBool>) -> impl FnMut(Step) -> bool {
    let mut last: Option<(Instant, Step)> = None;
    move |step| {
        let due = last.is_none_or(|(when, before)| {
            before.stage != step.stage
                || step.done == step.size
                || when.elapsed() >= Duration::from_secs(1)
        });
        if due {
            last = Some((Instant::now(), step));
            say(&json!({ "event": "progress", "step": step }));
        }
        step.stage.changes_card() || !stop.load(Ordering::Relaxed)
    }
}
