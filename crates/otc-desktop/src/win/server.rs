//! Finds the server, starts one when there is none, and ends the one it has started. Works on
//! a thread of its own, so that the window never waits.

use std::{
    env,
    ffi::OsString,
    fs::{self, File},
    io,
    net::SocketAddr,
    os::windows::{
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
        process::CommandExt,
    },
    path::{Path, PathBuf},
    process::{Child as Process, Command, Stdio},
    sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel},
    thread,
    time::{Duration, Instant},
};

use windows::{
    Win32::{
        Foundation::{ERROR_ACCESS_DENIED, HANDLE, HWND},
        System::{
            Console::{
                AttachConsole, CTRL_C_EVENT, FreeConsole, GenerateConsoleCtrlEvent,
                SetConsoleCtrlHandler,
            },
            JobObjects::{
                AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
                JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
                JobObjectExtendedLimitInformation, SetInformationJobObject,
            },
            Threading::{CREATE_NO_WINDOW, OpenMutexW, SYNCHRONIZATION_SYNCHRONIZE},
        },
    },
    core::{BOOL, HSTRING},
};

use super::{listener, system::start_service};
use crate::{
    ask::ask,
    decide::{Answer, Child, Notice, Seen, Service, Step, believed, decide},
    options::Options,
    words::{Refusal, Wish},
};

/// The server ends within 15 seconds, unless it is writing a program into a controller. That must
/// not be cut off, and the server itself knows when waiting is no help. Nobody sees this wait.
const LIMIT: Duration = Duration::from_secs(140 * 60);
const SOON: Duration = Duration::from_millis(150);
const PAUSE: Duration = Duration::from_millis(500);
/// `SetupMutex` in installer/otcenter.iss. It is there as long as the setup is open.
const SETUP: &str = r"Global\OTCenterSetup";
/// So many bytes of its last words are shown.
const WORDS: usize = 600;

#[derive(Debug)]
pub enum Order {
    Wish(Wish),
    /// The interface could not be loaded.
    Lost,
    /// End the server that was started here. A wish begins again after that.
    End,
}

#[derive(Debug)]
pub enum Told {
    Open,
    Say(Notice, Option<Refusal>),
    Ended,
}

/// Ends the server together with this program, however that ends. What the server has started
/// goes on: it could be writing a card.
struct Job(#[expect(dead_code, reason = "only held")] OwnedHandle);

impl Job {
    fn around(process: &Process) -> windows::core::Result<Self> {
        let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        limits.BasicLimitInformation.LimitFlags =
            JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE | JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK;
        // SAFETY: both handles are open, and the size belongs to the structure.
        unsafe {
            let job = CreateJobObjectW(None, None)?;
            let held = Self(OwnedHandle::from_raw_handle(job.0));
            SetInformationJobObject(
                job,
                JobObjectExtendedLimitInformation,
                (&raw const limits).cast(),
                size_of_val(&limits) as u32,
            )?;
            AssignProcessToJobObject(job, HANDLE(process.as_raw_handle()))?;
            Ok(held)
        }
    }
}

fn arguments(options: &Options) -> Vec<OsString> {
    let mut out = Vec::new();
    if let Some(data) = &options.data {
        out.extend(["--data".into(), data.into()]);
    }
    let listen = options.server.to_string();
    out.extend(["run".into(), "--listen".into(), listen.into()]);
    out
}

struct Server {
    process: Process,
    errors: PathBuf,
    _job: Option<Job>,
}

impl Server {
    fn start(program: &Path, options: &Options, home: &Path) -> io::Result<Self> {
        Self::launch(Command::new(program).args(arguments(options)), home)
    }

    fn launch(command: &mut Command, home: &Path) -> io::Result<Self> {
        let errors = home.join("server-error.txt");
        // Whoever started this program may have switched Ctrl+C off, which is passed on. The
        // server would not hear that it should end.
        // SAFETY: a call without memory of ours.
        let _ = unsafe { SetConsoleCtrlHandler(None, false) };
        let process = command
            .current_dir(home)
            .env("NO_COLOR", "1")
            .stdin(Stdio::null())
            .stdout(File::create(home.join("server.log"))?)
            .stderr(File::create(&errors)?)
            .creation_flags(CREATE_NO_WINDOW.0)
            .spawn()?;
        let job = Job::around(&process).ok();
        Ok(Self {
            process,
            errors,
            _job: job,
        })
    }

    /// Exit code and last words, once it has ended.
    fn ended(&mut self) -> Option<Child> {
        let status = self.process.try_wait().ok()??;
        let words = fs::read(&self.errors).unwrap_or_default();
        let words = &words[words.len().saturating_sub(WORDS)..];
        let words = String::from_utf8_lossy(words).trim().to_string();
        Some(Child::Ended(status.code(), words))
    }

    fn end(mut self) {
        let asked = press_ctrl_c(self.process.id()).is_ok();
        let begun = Instant::now();
        while asked && begun.elapsed() < LIMIT {
            if !matches!(self.process.try_wait(), Ok(None)) {
                return;
            }
            thread::sleep(Duration::from_millis(50));
        }
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

/// The server has a console that nobody sees. This program joins it for a moment.
fn press_ctrl_c(process: u32) -> windows::core::Result<()> {
    /// The key is not meant for this program. Unlike the switch that ignores it, a handler is
    /// not passed on to the next server.
    unsafe extern "system" fn ignore(_: u32) -> BOOL {
        true.into()
    }
    // SAFETY: calls without memory of ours.
    unsafe {
        let _ = FreeConsole();
        AttachConsole(process)?;
        // Only now: a new console forgets the handlers from before.
        let _ = SetConsoleCtrlHandler(Some(ignore), true);
        let sent = GenerateConsoleCtrlEvent(CTRL_C_EVENT, 0);
        // Windows passes the key on from another thread.
        thread::sleep(Duration::from_millis(100));
        let _ = FreeConsole();
        sent
    }
}

/// The server lies beside this program. A copy of this program under the name of the server
/// would start itself for ever.
fn beside() -> Option<PathBuf> {
    let own = env::current_exe().ok()?;
    let server = own.with_file_name("otcenter.exe");
    let is_own = own.canonicalize().ok() == server.canonicalize().ok();
    (server.is_file() && !is_own).then_some(server)
}

/// The address that the service was installed with. Everybody may ask for that.
pub fn installed() -> Option<SocketAddr> {
    let given = otc_service::arguments(otc_service::SERVER).ok()??;
    let listen = otc_service::option(&given, "--listen")?;
    listen.to_str()?.parse().ok()
}

/// With the number of its process while it runs.
fn service() -> (Service, Option<u32>) {
    match otc_service::state(otc_service::SERVER) {
        Ok(Some(otc_service::State::Running { process })) => (Service::Running, Some(process)),
        Ok(Some(otc_service::State::Changing)) => (Service::Changing, None),
        Ok(Some(otc_service::State::Stopped(code))) => (Service::Stopped(code), None),
        // Everybody may ask for the state. If not, the server itself says what is wrong.
        Ok(None) | Err(_) => (Service::Missing, None),
    }
}

/// Also when it belongs to somebody else, such as Windows itself.
fn exists(mutex: &str) -> bool {
    // SAFETY: the name outlives the call, and the handle is ours alone.
    let opened = unsafe {
        OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, false, &HSTRING::from(mutex))
            .map(|mutex| OwnedHandle::from_raw_handle(mutex.0))
    };
    opened.map_or_else(|e| e.code() == ERROR_ACCESS_DENIED.to_hresult(), |_| true)
}

struct Worker<T> {
    options: Options,
    home: PathBuf,
    program: Option<PathBuf>,
    window: Option<isize>,
    tell: T,
    server: Option<Server>,
    child: Child,
    begun: Instant,
    asked: bool,
    refusal: Option<Refusal>,
}

/// `tell` is called on the thread of the worker.
pub fn begin(
    options: Options,
    home: PathBuf,
    window: Option<HWND>,
    tell: impl Fn(Told) + Send + 'static,
) -> Sender<Order> {
    let (orders, inbox) = channel();
    let worker = Worker {
        options,
        home,
        program: beside(),
        window: window.map(|w| w.0 as isize),
        tell,
        server: None,
        child: Child::None,
        begun: Instant::now(),
        asked: false,
        refusal: None,
    };
    thread::spawn(move || worker.work(&inbox));
    orders
}

impl<T: Fn(Told)> Worker<T> {
    fn work(mut self, orders: &Receiver<Order>) {
        let mut open = false;
        let mut shown = None;
        loop {
            self.look_after_server();
            // The interface watches its connection itself. Only the end of our server is news.
            open &= !matches!(self.child, Child::Ended(..));
            if !open {
                match decide(&self.seen()) {
                    Step::Open => {
                        open = true;
                        shown = None;
                        (self.tell)(Told::Open);
                    }
                    Step::StartServer => {
                        self.start();
                        continue;
                    }
                    Step::Tell(notice) => {
                        let now = Some((notice, self.refusal));
                        if shown != now {
                            if let Some((notice, refusal)) = &now {
                                (self.tell)(Told::Say(notice.clone(), *refusal));
                            }
                            shown = now;
                        }
                    }
                }
            }
            let pause = match open || self.server.is_none() {
                true => PAUSE,
                false => SOON,
            };
            match orders.recv_timeout(pause) {
                Err(RecvTimeoutError::Timeout) => continue,
                Ok(Order::Wish(Wish::Again)) => self.again(),
                Ok(Order::Wish(Wish::StartService)) => {
                    let window = self.window.map(|w| HWND(w as *mut _));
                    self.refusal = start_service(window).err();
                    self.asked = self.refusal.is_none();
                    self.begun = Instant::now();
                }
                Ok(Order::Lost) => {
                    // A page that fails although the server answers must not go round quickly.
                    thread::sleep(Duration::from_millis(500));
                    self.begun = Instant::now();
                }
                Ok(Order::End) => {
                    if let Some(server) = self.server.take() {
                        server.end();
                    }
                    (self.tell)(Told::Ended);
                    if orders.recv().is_err() {
                        return;
                    }
                    self.again();
                }
                Err(RecvTimeoutError::Disconnected) => {
                    if let Some(server) = self.server.take() {
                        server.end();
                    }
                    return;
                }
            }
            open = false;
            shown = None;
        }
    }

    fn again(&mut self) {
        if self.server.is_none() {
            self.child = Child::None;
        }
        self.begun = Instant::now();
        self.asked = false;
        self.refusal = None;
    }

    fn start(&mut self) {
        let Some(program) = &self.program else { return };
        self.begun = Instant::now();
        self.child = match Server::start(program, &self.options, &self.home) {
            Ok(server) => {
                self.server = Some(server);
                Child::Running
            }
            Err(e) => Child::NotStarted(e.to_string()),
        };
    }

    fn look_after_server(&mut self) {
        if let Some(end) = self.server.as_mut().and_then(Server::ended) {
            self.child = end;
            self.server = None;
        }
    }

    fn seen(&self) -> Seen {
        let mut answer = ask(self.options.server);
        let listener = listener::at(self.options.server);
        let (service, process) = service();
        if answer == Answer::OtCenter {
            answer = believed(service, process, listener);
        }
        Seen {
            answer,
            service,
            beside: self.program.is_some(),
            child: self.child.clone(),
            waited: self.begun.elapsed(),
            asked: self.asked,
            updating: exists(SETUP),
        }
    }
}

#[cfg(test)]
mod tests {
    use windows::Win32::System::Threading::{CREATE_NEW_PROCESS_GROUP, CreateMutexW};

    use super::*;

    #[test]
    fn the_server_chooses_its_usual_data_folder() {
        let mut options = Options::read([], || None).unwrap();
        assert_eq!(arguments(&options), ["run", "--listen", "127.0.0.1:8470"]);
        options.data = Some(r"D:\Veri 1".into());
        let given = arguments(&options);
        assert_eq!(given[..2], ["--data", r"D:\Veri 1"]);
    }

    #[test]
    fn an_open_setup_is_noticed() {
        let name = format!(r"Local\OTCenter test {}", std::process::id());
        assert!(!exists(&name));
        // SAFETY: the name outlives the call, and the handle is ours alone.
        let held = unsafe {
            let mutex = CreateMutexW(None, false, &HSTRING::from(&name)).unwrap();
            OwnedHandle::from_raw_handle(mutex.0)
        };
        assert!(exists(&name));
        drop(held);
        assert!(!exists(&name));

        let script = include_str!("../../../../installer/otcenter.iss");
        let line = script.lines().find(|line| line.starts_with("SetupMutex="));
        assert!(line.unwrap().split(['=', ',']).any(|name| name == SETUP));
    }

    #[test]
    fn the_end_of_a_program_is_noticed() {
        let dir = tempfile::tempdir().unwrap();
        let options = Options::read([], || None).unwrap();
        let cmd = PathBuf::from(env::var_os("ComSpec").unwrap());
        // Has no idea of these arguments, and ends with words of its own or none.
        let mut server = Server::start(&cmd, &options, dir.path()).unwrap();
        let begun = Instant::now();
        while server.ended().is_none() && begun.elapsed() < LIMIT {
            thread::sleep(Duration::from_millis(20));
        }
        assert!(matches!(server.ended(), Some(Child::Ended(Some(_), _))));

        let missing = Server::start(&dir.path().join("no.exe"), &options, dir.path());
        assert!(missing.is_err());
    }

    /// Ending a server takes the console away from the caller, so this runs in a process of its
    /// own. A new group begins with Ctrl+C switched off.
    #[test]
    fn a_server_ends_in_peace_even_if_ctrl_c_was_off() {
        let status = Command::new(env::current_exe().unwrap())
            .args(["--ignored", "--exact", "win::server::tests::ends_in_peace"])
            .creation_flags(CREATE_NO_WINDOW.0 | CREATE_NEW_PROCESS_GROUP.0)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        assert!(status.unwrap().success());
    }

    #[test]
    #[ignore = "started by the test above"]
    fn ends_in_peace() {
        let dir = tempfile::tempdir().unwrap();
        let mut ping = Command::new("ping");
        let server = Server::launch(ping.args(["-n", "60", "127.0.0.1"]), dir.path()).unwrap();
        thread::sleep(Duration::from_secs(1));
        let begun = Instant::now();
        server.end();
        assert!(begun.elapsed() < LIMIT / 2);
    }
}
