//! The service `OTCenterCard`: opens cards for a server that has no administrator rights.
//!
//! It listens on a named pipe that only the account of OTCenter and the administrators can
//! open. Each connection is one job. The client sends a [`Request`] in one line and may send
//! `stop` later; it gets the lines of `otcenter-card`, which is started for every job with a
//! card, and after them `{"event":"end","ok":…}`. Without that last line the connection was
//! lost. For an update the only line before is `{"event":"started"}`, once the setup runs.

use std::{
    ffi::OsString,
    fs::{File, TryLockError},
    future::Future,
    io,
    os::windows::{fs::OpenOptionsExt, io::AsRawHandle},
    path::PathBuf,
    pin::pin,
    process::Stdio,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

use otc_service::Descriptor;
use serde_json::{Value, json};
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader, ReadHalf, WriteHalf, split},
    net::windows::named_pipe::{NamedPipeServer, ServerOptions},
    process::{Child, Command},
    sync::{OwnedRwLockReadGuard, RwLock, watch},
    task::{JoinSet, spawn_blocking},
    time::{Instant, sleep, sleep_until, timeout},
};
use windows_sys::Win32::Storage::FileSystem::FILE_FLAG_OPEN_REPARSE_POINT;

use crate::{
    request::{Ask, Folders, Release, Request},
    rights::Client,
    update::{Failed, Updates},
};

pub const PIPE: &str = r"\\.\pipe\OTCenterCard";
/// Clients at the same time. Only one of them can work with a card, the others look.
const MANY: usize = 16;
/// Longest request. The manifest of a release alone can have 64 KB, and more in base64.
const LINE: u64 = 128 * 1024;
/// For the request, and at the end for the client to take the last lines.
const MOMENT: Duration = Duration::from_secs(10);
/// How long a copy may take to stop by itself; a defective card answers slowly.
const PATIENCE: Duration = Duration::from_secs(30);
/// A setup that cannot work ends at once. The others need longer until they stop this service.
const FIRST_LOOK: Duration = Duration::from_millis(1500);

pub struct Helper {
    pub pipe: String,
    /// Who may open the pipe, see [`otc_service::pipe_list`].
    pub access: String,
    /// `otcenter-card`
    pub program: PathBuf,
    pub folders: Folders,
    /// `None` where a program that may do everything must not be started from.
    pub updates: Option<Updates>,
    /// It ends by itself after this time without a client.
    pub idle: Duration,
}

type Input = BufReader<ReadHalf<NamedPipeServer>>;
type Output = WriteHalf<NamedPipeServer>;
/// Work with cards shares it, and an update has it alone.
type Cards = Arc<RwLock<()>>;

enum Job {
    /// With what keeps updates away while a card is copied or written.
    Card(Ask, Box<Child>, Option<OwnedRwLockReadGuard<()>>),
    Update(Release, Client),
}

impl Helper {
    fn listen(&self, list: &Descriptor, is_first: bool) -> io::Result<NamedPipeServer> {
        let mut attributes = list.attributes();
        let mut options = ServerOptions::new();
        // The first one fails when somebody else already uses this name.
        options
            .first_pipe_instance(is_first)
            .reject_remote_clients(true);
        // SAFETY: the attributes and the list in them outlive the call.
        unsafe {
            options.create_with_security_attributes_raw(&self.pipe, (&raw mut attributes).cast())
        }
    }

    /// Serves clients until `stop`, or until nobody has come for a while. A card that is
    /// being written then goes on without us.
    pub async fn run(self, ready: impl FnOnce(), stop: impl Future<Output = ()>) -> io::Result<()> {
        let list = Descriptor::of(&self.access)?;
        let mut next = self.listen(&list, true)?;
        ready();
        let this = Arc::new(self);
        let stopping = watch::Sender::new(false);
        let cards = Cards::default();
        let mut clients = JoinSet::new();
        let mut stop = pin!(stop);
        loop {
            tokio::select! {
                () = &mut stop => break,
                came = next.connect(), if clients.len() < MANY => {
                    let pipe = std::mem::replace(&mut next, this.listen(&list, false)?);
                    // It can be gone again already.
                    if came.is_ok() {
                        let job = this.clone().attend(pipe, cards.clone(), stopping.subscribe());
                        clients.spawn(job);
                    }
                }
                Some(_) = clients.join_next() => {}
                () = sleep(this.idle), if clients.is_empty() => return Ok(()),
            }
        }
        drop(next);
        stopping.send_replace(true);
        let _ = timeout(MOMENT, async {
            while clients.join_next().await.is_some() {}
        })
        .await;
        Ok(())
    }

    async fn attend(
        self: Arc<Self>,
        pipe: NamedPipeServer,
        cards: Cards,
        stopping: watch::Receiver<bool>,
    ) {
        // A number, because the handle itself cannot wait in this future.
        let handle = pipe.as_raw_handle() as usize;
        let (input, mut output) = split(pipe);
        let mut input = BufReader::new(input);
        let ok = match self.begin(handle, &mut input, &cards).await {
            Ok(Job::Card(ask, child, _alone)) => {
                carry_on(&ask, *child, &mut input, &mut output, stopping).await
            }
            Ok(Job::Update(release, client)) => {
                let done = self.update(release, client, cards, &mut input, stopping);
                let done = done.await;
                let started = done.as_ref().map(|()| json!({ "event": "started" }));
                say(
                    &mut output,
                    started.as_ref().unwrap_or_else(|refused| refused),
                )
                .await;
                Ok(done.is_ok())
            }
            Err(refused) => {
                say(&mut output, &refused).await;
                Ok(false)
            }
        };
        let Ok(ok) = ok else { return };
        say(&mut output, &json!({ "event": "end", "ok": ok })).await;
        // Closing the pipe now would throw away what the client has not read. It closes first.
        let mut rest = vec![];
        let _ = timeout(MOMENT, input.take(LINE).read_to_end(&mut rest)).await;
    }

    /// Reads the request and starts the program for cards, or says why not.
    async fn begin(&self, pipe: usize, input: &mut Input, cards: &Cards) -> Result<Job, Value> {
        let mut line = vec![];
        let mut head = input.take(LINE);
        match timeout(MOMENT, head.read_until(b'\n', &mut line)).await {
            Ok(Ok(_)) if line.ends_with(b"\n") => {}
            _ => return Err(failed("helper_refused", "there is no whole request".into())),
        }
        let request: Request = serde_json::from_slice(&line).map_err(|e| {
            let nonsense = crate::Refused::Nonsense(e.to_string());
            failed(nonsense.code(), nonsense.to_string())
        })?;
        let broken = |e: io::Error| failed("helper_failed", e.to_string());
        if let Ask::Update(release) = request.ask {
            let ours = self.folders.check_data(&request.data);
            ours.map_err(|e| failed(e.code(), e.to_string()))?;
            return Ok(Job::Update(release, Client::of(pipe as _).map_err(broken)?));
        }
        let args = self.folders.arguments(&request);
        let args = args.map_err(|e| failed(e.code(), e.to_string()))?;
        let is_work = request.ask.is_work();
        let alone = is_work.then(|| cards.clone().try_read_owned()).transpose();
        let alone = alone.map_err(|_| failed("busy", "OTCenter is being updated".into()))?;
        let child = self.start(pipe, args, &request.ask).map_err(broken)?;
        Ok(Job::Card(request.ask, child.into(), alone))
    }

    /// Checks a newer OTCenter and starts its setup, which ends this service soon after.
    async fn update(
        self: &Arc<Self>,
        release: Release,
        client: Client,
        cards: Cards,
        input: &mut Input,
        mut stopping: watch::Receiver<bool>,
    ) -> Result<(), Value> {
        let said = |e: Failed| failed(e.code(), e.to_string());
        let broken = |e: String| failed("helper_failed", e);
        let Some(updates) = &self.updates else {
            let text = "the programs are not where only administrators can change them";
            return Err(failed("helper_refused", text.into()));
        };
        let alone = cards.try_write_owned().ok();
        let alone = alone.filter(|_| !self.is_card_locked(&client));
        let alone = alone.ok_or_else(|| {
            failed(
                "update_card",
                "a card is being worked on, or an update has begun".into(),
            )
        })?;

        let stop = Arc::new(AtomicBool::new(false));
        let (this, asked) = (self.clone(), stop.clone());
        let mut looking = spawn_blocking(move || {
            let updates = this.updates.as_ref().expect("looked at above");
            updates.prepare(&release, &this.folders.data, &client, &asked)
        });
        let mut heard = vec![];
        let ready = loop {
            let waits = !stop.load(Ordering::Relaxed);
            tokio::select! {
                done = &mut looking => break done,
                _ = word(input, &mut heard), if waits => stop.store(true, Ordering::Relaxed),
                () = is_true(&mut stopping), if waits => stop.store(true, Ordering::Relaxed),
            }
        };
        let ready = ready.map_err(|e| broken(e.to_string()))?.map_err(said)?;
        if stop.load(Ordering::Relaxed) {
            return Err(said(Failed::Stopped));
        }
        let setup = (updates.start)(&ready.program, &ready.log);
        let mut setup = setup.map_err(|e| broken(format!("the setup does not start: {e}")))?;
        tokio::select! {
            biased;
            // That was the setup.
            () = is_true(&mut stopping) => {}
            ended = setup.wait() => {
                let how = ended.map_or_else(|e| e.to_string(), |status| status.to_string());
                return Err(broken(format!("the setup has ended at once: {how}")));
            }
            () = sleep(FIRST_LOOK) => {}
        }
        // Nobody begins with a card while the programs are being replaced.
        tokio::spawn(async move {
            let _ = setup.wait().await;
            drop((alone, ready));
        });
        Ok(())
    }

    /// Whether somebody works with a card without this service. Looked at with the rights of
    /// the server, because the file lies in its folder.
    fn is_card_locked(&self, client: &Client) -> bool {
        let path = self.folders.data.join("card.lock");
        let look = || {
            let file = File::options()
                .read(true)
                .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
                .open(path);
            file.is_ok_and(|file| matches!(file.try_lock(), Err(TryLockError::WouldBlock)))
        };
        client.lend(look).unwrap_or(false)
    }

    fn start(&self, pipe: usize, args: Vec<OsString>, ask: &Ask) -> io::Result<Child> {
        let client = Client::of(pipe as _)?;
        self.command(client.hand_on()?, args, ask)?.spawn()
    }

    fn command(&self, rights: String, args: Vec<OsString>, ask: &Ask) -> io::Result<Command> {
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        // The program refuses the disk with the folder it works in. The client can write there,
        // so a program with all rights must not begin in it.
        let work_in = match self.folders.backups.is_dir() {
            true => &self.folders.backups,
            false => &self.folders.data,
        };
        let own = self.program.parent().ok_or(io::ErrorKind::NotFound)?;
        let mut command = Command::new(&self.program);
        command
            .args(["--files-as".into(), rights])
            .arg("--work-in")
            .arg(work_in)
            .args(args)
            .current_dir(own)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            // Work ends by itself when its input ends, or goes on if a card is being written.
            .kill_on_drop(!ask.is_work())
            .creation_flags(CREATE_NEW_PROCESS_GROUP | CREATE_NO_WINDOW);
        Ok(command)
    }
}

fn failed(code: &str, message: String) -> Value {
    json!({ "event": "error", "code": code, "message": message })
}

/// Waits until the service is told to end.
async fn is_true(stopping: &mut watch::Receiver<bool>) {
    drop(stopping.wait_for(|now| *now).await);
}

async fn say(output: &mut Output, line: &Value) {
    let _ = output.write_all(format!("{line}\n").as_bytes()).await;
    let _ = output.flush().await;
}

enum Word {
    Stop,
    Gone,
}

/// The next word of the client. Nothing gets lost when somebody stops waiting for it.
async fn word(input: &mut Input, heard: &mut Vec<u8>) -> Word {
    loop {
        let piece = match input.fill_buf().await {
            Ok(piece) if !piece.is_empty() && heard.len() < 64 => piece,
            _ => return Word::Gone,
        };
        let length = piece.len();
        heard.extend(piece);
        input.consume(length);
        let mut lines = heard.split_inclusive(|b| *b == b'\n');
        if lines.any(|line| line == b"stop\n") {
            heard.clear();
            return Word::Stop;
        }
    }
}

/// Passes lines on in both directions until the program has ended. Says whether it ended
/// well; an error when nobody is there to hear that.
async fn carry_on(
    ask: &Ask,
    mut child: Child,
    input: &mut Input,
    output: &mut Output,
    mut stopping: watch::Receiver<bool>,
) -> Result<bool, ()> {
    let (mut to_child, Some(mut lines)) = (child.stdin.take(), child.stdout.take()) else {
        return Ok(false);
    };
    let mut heard = vec![];
    let mut piece = vec![0; 8 * 1024];
    let (mut is_there, mut has_stopped) = (true, false);
    // When the program is ended by force. Never while it may be writing a card.
    let mut force: Option<Instant> = None;
    loop {
        let (mut stop, mut gone) = (false, false);
        tokio::select! {
            read = lines.read(&mut piece) => match read {
                Ok(0) | Err(_) => break,
                // Read on without a client: the program must not be held up.
                Ok(n) => gone = is_there && output.write_all(&piece[..n]).await.is_err(),
            },
            word = word(input, &mut heard), if is_there => match word {
                Word::Stop => stop = true,
                Word::Gone => gone = true,
            },
            () = is_true(&mut stopping), if !has_stopped => stop = true,
            () = sleep_until(force.unwrap_or_else(Instant::now)), if force.is_some() => {
                let _ = child.start_kill();
                force = None;
                let text = json!({ "event": "error", "code": "stopped", "message": "ended by force" });
                say(output, &text).await;
            }
        }
        if gone {
            // The end of its input tells the program the same.
            (is_there, to_child, stop) = (false, None, true);
        }
        if !stop {
            continue;
        }
        has_stopped = true;
        if !ask.is_work() {
            let _ = child.start_kill();
        } else {
            if let Some(input) = &mut to_child {
                let _ = input.write_all(b"stop\n").await;
                let _ = input.flush().await;
            }
            if !ask.changes_card() {
                force = force.or(Some(Instant::now() + PATIENCE));
            }
        }
    }
    let ended = child.wait().await.is_ok_and(|status| status.success());
    match is_there {
        true => Ok(ended),
        false => Err(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Windows looks for libraries where a program begins, and a client can write into both
    /// of its folders.
    #[test]
    fn a_program_with_all_rights_begins_beside_itself() {
        let dir = tempfile::tempdir().unwrap();
        let helper = Helper {
            pipe: PIPE.into(),
            access: String::new(),
            program: r"C:\Program Files\OTCenter\otcenter-card.exe".into(),
            folders: Folders {
                data: dir.path().join("data"),
                backups: dir.path().into(),
                trial_only: true,
            },
            updates: None,
            idle: MOMENT,
        };
        let command = helper.command("7".into(), vec!["list".into()], &Ask::List {});
        let command = command.unwrap();
        let begins = command.as_std().get_current_dir().unwrap();
        assert_eq!(begins, helper.program.parent().unwrap());
        let args: Vec<_> = command.as_std().get_args().collect();
        let begin = ["--files-as", "7", "--work-in"].map(std::ffi::OsStr::new);
        assert_eq!(args[..3], begin);
        assert_eq!(args[3..], [dir.path().as_os_str(), "list".as_ref()]);
    }
}
