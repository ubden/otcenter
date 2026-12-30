//! Looks after a setup of OTCenter, which stops the server for its work.
//!
//! A setup that is ended from outside cannot start the server again, and Windows does so only
//! together with the computer. The setup therefore calls this before it stops anything. When
//! the computer itself goes off, the helper calls it after the next start: until the end of an
//! update Windows starts the copy of the helper by itself. What waits is a copy with a name of
//! its own, so that no other setup ever finds a program busy that it has to replace. It has the
//! rights of whoever called it and does nothing that he could not do himself. The guard of a
//! later setup relieves this one.

use std::{
    cell::Cell,
    fs::{self, File},
    io::{self, BufRead, BufReader, Write},
    os::windows::{
        fs::OpenOptionsExt,
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
        process::CommandExt,
    },
    path::{Path, PathBuf},
    process::{self, Command, Stdio},
    thread,
    time::{Duration, Instant},
};

use otc_service::{
    CARDS, Failed, NEVER_STARTED, SERVER, Standing, State, home, is_setup_open,
    needs_administrator, standing, state, wake,
};
use windows_sys::Win32::{
    Foundation::{ERROR_SHARING_VIOLATION, WAIT_OBJECT_0, WAIT_TIMEOUT},
    Storage::FileSystem::{FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE},
    System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject},
};

/// Of the copies. The server knows it as well (crates/otc-server/src/previous.rs).
const NAME: &str = "otcenter-guard";
/// Beside the copies: the number of the process that is on guard now.
const TURN: &str = "otcenter-guard.now";
/// What it says as soon as it waits.
const READY: &str = "ready";
const PAUSE: Duration = Duration::from_secs(1);
/// So often it looks after the end of the setup. A `service install` that the setup has begun
/// goes on alone and may wait ten minutes for a large database.
const TIME: u32 = 20 * 60;
/// While the server is on its way it may look so much longer: copying a database of many
/// gigabytes takes its time, also when nothing comes of it.
const LONG: u32 = 3 * 60 * 60;
/// So long a stopped server may wait for that command, or for Windows, which starts it a little
/// after everything else. So long a server that ends again and again may try it.
const PATIENCE: u32 = 5 * 60;
/// Between two orders to start. Windows tries it as well.
const AGAIN: u32 = 30;
/// A server that is just being stopped still seems to run at the first look.
const STEADY: u32 = 3;

/// Another process. It cannot be mistaken for a later one with the same number.
struct Process(OwnedHandle);

impl Process {
    fn open(number: u32) -> io::Result<Self> {
        // SAFETY: the handle is new and belongs to nobody else.
        unsafe {
            let handle = OpenProcess(PROCESS_SYNCHRONIZE, 0, number);
            match handle.is_null() {
                true => Err(io::Error::last_os_error()),
                false => Ok(Self(OwnedHandle::from_raw_handle(handle))),
            }
        }
    }

    /// Waits for its end, but only so long. Returns whether it has come.
    fn ends_in(&self, time: Duration) -> io::Result<bool> {
        let time = time.as_millis() as u32;
        // SAFETY: the handle is open and may be waited for.
        match unsafe { WaitForSingleObject(self.0.as_raw_handle(), time) } {
            WAIT_OBJECT_0 => Ok(true),
            WAIT_TIMEOUT => Ok(false),
            _ => Err(io::Error::last_os_error()),
        }
    }
}

/// Without a window, and not in the folder of anybody who could want to remove it.
fn quiet(program: &Path) -> Command {
    const DETACHED_PROCESS: u32 = 0x0000_0008;
    let windows = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
    let mut command = Command::new(program);
    command
        .current_dir(PathBuf::from(windows).join("System32"))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(DETACHED_PROCESS);
    command
}

fn command(copy: &Path, setup: Option<u32>) -> Command {
    let mut command = quiet(copy);
    command.args(["service", "guard", "--stay"]);
    command.args(setup.map(|number| number.to_string()));
    command.stdout(Stdio::piped());
    command
}

/// Whether `helper` is the copy of an update that never came to its end, while the new server is
/// registered already. A setup that is still at work brings both to their place itself.
pub fn is_needed(helper: &Path) -> bool {
    let server = otc_service::command(SERVER).ok().flatten();
    server.is_some_and(|(server, _)| is_cut_off(helper, &server)) && !is_setup_open()
}

fn is_cut_off(program: &Path, server: &Path) -> bool {
    let lower = |path: &Path| path.to_string_lossy().to_lowercase();
    home(program).is_some_and(|home| {
        program.parent() != Some(home) && lower(server) == lower(&home.join("otcenter.exe"))
    })
}

/// Copies this program under a name that no earlier guard uses.
fn copy(own: &Path, folder: &Path) -> io::Result<PathBuf> {
    let mut last = io::Error::from(io::ErrorKind::ResourceBusy);
    for n in 1..=9 {
        let copy = folder.join(format!("{NAME}-{n}.exe"));
        match fs::copy(own, &copy) {
            Ok(_) => return Ok(copy),
            Err(e) => last = e,
        }
    }
    Err(last)
}

/// Returns when the guard is waiting. It is no child of the setup, so it stays when somebody
/// ends the setup together with all that it has started. Without a setup it begins at once.
pub fn post(setup: Option<u32>) -> Result<(), Failed> {
    needs_administrator()?;
    let own = std::env::current_exe()?;
    let copy = copy(&own, own.parent().unwrap_or(&own))?;
    let mut guard = command(&copy, setup).spawn()?;
    let mut said = String::new();
    if let Some(out) = guard.stdout.take() {
        BufReader::new(out).read_line(&mut said)?;
    }
    match said.trim() == READY {
        true => Ok(()),
        false => Err(Failed::other("the guard has ended at once")),
    }
}

pub fn stay(setup: Option<u32>) -> Result<(), Failed> {
    let setup = setup.map(Process::open).transpose()?;
    let own = std::env::current_exe()?;
    let is_relieved = take_turn(&own.with_file_name(TURN), process::id());
    // The setup may be gone by now, and `println!` would end the guard with it.
    let _ = writeln!(io::stdout(), "{READY}");
    if let Some(setup) = setup {
        while !setup.ends_in(PAUSE)? {
            // One setup may post many guards, and each one has a file of its own.
            if is_relieved() {
                return Ok(());
            }
        }
    }
    let server = home(&own).map(|folder| folder.join("otcenter.exe"));
    let is_busy = || server.as_ref().is_some_and(|at| is_busy(at));
    let windows = Windows { own };
    let last = Cell::new(Instant::now());
    let pause = || {
        thread::sleep(PAUSE);
        let passed = last.replace(Instant::now()).elapsed();
        // At most a minute: the computer may have slept, and a way back takes its own time.
        (passed.as_secs_f32().round() as u32).clamp(1, 60)
    };
    look_after(&windows, is_busy, is_relieved, pause);
    Ok(())
}

/// From now on this process is on guard, until the answer is `true`. Two of them would give
/// their orders in the middle of each other's work.
fn take_turn(at: &Path, number: u32) -> impl Fn() -> bool + use<> {
    let own = number.to_string();
    // On a full disk nobody else can take it either.
    let is_noted = fs::write(at, &own).is_ok();
    let at = at.to_owned();
    // A setup clears the note away before its guard comes.
    move || is_noted && fs::read_to_string(&at).is_ok_and(|now| now != own)
}

/// Windows does not let anybody write to a program that runs.
fn is_busy(program: &Path) -> bool {
    let opened = File::options()
        .write(true)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE)
        .open(program);
    let code = opened.err().and_then(|e| e.raw_os_error());
    code == Some(ERROR_SHARING_VIOLATION as i32)
}

/// What is asked of Windows. Tests stand in for it.
trait Server {
    fn standing(&self) -> Result<Standing, Failed>;
    fn wake(&self) -> Result<(), Failed>;
    /// Brings the earlier server back if the present one has never worked. When that is not
    /// possible the present one stays registered, and is tried again.
    fn recover(&self);
    /// The server works. Does what a setup that was cut off would have done next, and returns
    /// whether nothing is left of it.
    fn finish(&self) -> bool;
}

struct Windows {
    own: PathBuf,
}

impl Server for Windows {
    fn standing(&self) -> Result<Standing, Failed> {
        standing(SERVER)
    }

    fn wake(&self) -> Result<(), Failed> {
        wake(SERVER)
    }

    fn recover(&self) {
        // Whatever comes of it is seen at the next look.
        let earlier = self.own.with_file_name("otcenter.exe");
        let _ = quiet(&earlier).args(["service", "recover"]).status();
    }

    fn finish(&self) -> bool {
        let program = |name| otc_service::command(name).ok().flatten().map(|(at, _)| at);
        let is_cut_off = match (program(CARDS), program(SERVER)) {
            (Some(helper), Some(server)) => is_cut_off(&helper, &server),
            _ => false,
        };
        // One that somebody has switched off has not shown that it works.
        let runs = matches!(state(SERVER), Ok(Some(State::Running { .. })));
        let Some(home) = home(&self.own).filter(|_| is_cut_off && runs) else {
            return true;
        };
        // A setup that is still open does it itself, and the helper may be writing a card.
        if is_setup_open() || is_busy(&self.own.with_file_name("otcenter-card.exe")) {
            return false;
        }
        // Only the new helper knows what the new server asks for, and with it the way back ends.
        let new = home.join("otcenter-card.exe");
        let _ = quiet(&new).args(["service", "install"]).status();
        true
    }
}

/// After the end of the setup, whatever its end was. `is_busy`: a command of the setup still
/// works on the service. It starts the server itself, or gives up and leaves it stopped. `pause`
/// waits a second and returns how many have passed since it was called last: an order may keep
/// Windows busy for half a minute.
fn look_after(
    server: &impl Server,
    is_busy: impl Fn() -> bool,
    is_relieved: impl Fn() -> bool,
    pause: impl Fn() -> u32,
) {
    let (mut other, mut changing, mut fine, mut waited, mut order_in) = (0, 0, 0, 0, 0);
    let (mut is_tried, mut is_up, mut failing_since) = (false, false, None);
    while other < TIME && changing < LONG && !is_relieved() {
        let time = other + changing;
        let now = server.standing();
        let mut is_waiting = false;
        match now {
            Ok(Standing::Fine) => {
                fine += 1;
                is_up |= fine >= STEADY;
                if is_up {
                    failing_since = None;
                    if server.finish() {
                        return;
                    }
                }
            }
            // After a crash Windows starts it again. Anything else is the wish of a person.
            Ok(Standing::Stopped(_)) if is_up => {}
            Ok(Standing::Changing) => (fine, is_tried) = (0, true),
            Ok(Standing::Stopped(code)) => {
                fine = 0;
                is_waiting = waited < PATIENCE && (code == NEVER_STARTED || is_busy());
                if !is_waiting {
                    // The earlier server could not have the address either.
                    if is_tried && code != u32::from(Failed::ADDRESS) {
                        // Not after so many tries: each may take minutes.
                        if time - *failing_since.get_or_insert(time) >= PATIENCE {
                            server.recover();
                            failing_since = None;
                        }
                    }
                    order_in = match order_in {
                        0 if server.wake().is_ok() => AGAIN,
                        n => u32::saturating_sub(n, 1),
                    };
                    is_tried = true;
                }
            }
            // Windows does not answer for a moment.
            Err(_) => fine = 0,
        }
        let passed = pause();
        waited += if is_waiting { passed } else { 0 };
        match now {
            Ok(Standing::Changing) => changing += passed,
            _ => other += passed,
        }
    }
    if failing_since.is_some() && !is_relieved() {
        server.recover();
    }
}

#[cfg(test)]
mod tests {
    use std::process::Child;

    use super::*;

    /// Goes through these states, one with each look, and stays in the last one.
    struct Trial {
        states: Vec<Result<Standing, Failed>>,
        looks: Cell<usize>,
        /// So often Windows refuses the order.
        refused: Cell<u32>,
        orders: Cell<u32>,
        recovered: Cell<u32>,
        /// So often the helper is still at work.
        at_work: Cell<u32>,
        finished: Cell<bool>,
    }

    impl Server for Trial {
        fn standing(&self) -> Result<Standing, Failed> {
            let now = self.looks.replace(self.looks.get() + 1);
            self.states[now.min(self.states.len() - 1)].clone()
        }

        fn wake(&self) -> Result<(), Failed> {
            self.orders.set(self.orders.get() + 1);
            match self.refused.get() {
                0 => Ok(()),
                n => {
                    self.refused.set(n - 1);
                    Err(Failed::other("not now"))
                }
            }
        }

        fn recover(&self) {
            self.recovered.set(self.recovered.get() + 1);
        }

        fn finish(&self) -> bool {
            let left = self.at_work.get();
            self.at_work.set(left.saturating_sub(1));
            self.finished.set(left == 0);
            left == 0
        }
    }

    impl Trial {
        fn new(states: &[Result<Standing, Failed>]) -> Self {
            Self {
                states: states.to_vec(),
                looks: Cell::default(),
                refused: Cell::default(),
                orders: Cell::default(),
                recovered: Cell::default(),
                at_work: Cell::default(),
                finished: Cell::default(),
            }
        }
    }

    /// Returns how often it looked, how often it gave the order and how often it wanted the
    /// earlier server back. The command of the setup ends after so many pauses.
    fn after(states: &[Result<Standing, Failed>], busy: u32, refused: u32) -> (usize, u32, u32) {
        let trial = Trial::new(states);
        trial.refused.set(refused);
        let pauses = Cell::new(0);
        let pause = || {
            pauses.set(pauses.get() + 1);
            1
        };
        look_after(&trial, || pauses.get() < busy, || false, pause);
        let is_up = states.last() == Some(&FINE);
        assert_eq!(trial.finished.get(), is_up, "only when the server works");
        let count = |cell: &Cell<u32>| cell.get();
        (
            trial.looks.get(),
            count(&trial.orders),
            count(&trial.recovered),
        )
    }

    const FINE: Result<Standing, Failed> = Ok(Standing::Fine);
    const CHANGING: Result<Standing, Failed> = Ok(Standing::Changing);
    /// Somebody has stopped it.
    const STOPPED: Result<Standing, Failed> = Ok(Standing::Stopped(0));

    #[test]
    fn a_server_that_the_setup_has_left_stopped_is_started() {
        // A normal end, or no service at all
        assert_eq!(after(&[FINE], 0, 0), (3, 0, 0));
        assert_eq!(after(&[STOPPED, CHANGING, FINE], 0, 0), (5, 1, 0));
        // The setup was ended just after its order to stop, or while the server was stopping.
        assert_eq!(after(&[FINE, FINE, STOPPED, FINE], 0, 0), (6, 1, 0));
        assert_eq!(after(&[CHANGING, CHANGING, STOPPED, FINE], 0, 0), (6, 1, 0));
        // The new server is just starting.
        assert_eq!(after(&[CHANGING, FINE], 0, 0), (4, 0, 0));
        // Windows does not take the order at once.
        let refusing = [STOPPED, STOPPED, STOPPED, STOPPED, FINE];
        assert_eq!(after(&refusing, 0, 3), (7, 4, 0));
        let unknown = Err(Failed::other("?"));
        assert_eq!(after(&[unknown, STOPPED, FINE], 0, 0), (5, 1, 0));
    }

    #[test]
    fn a_server_that_never_comes_up_gives_its_place_back_after_a_while() {
        let failed = |code: u8| Ok(Standing::Stopped(code.into()));
        let patience = PATIENCE as usize;
        let mut states = vec![failed(1); patience + 2];
        states.push(FINE);
        assert_eq!(after(&states, 0, 0), (states.len() + 2, 10, 1));
        // One less, and it was not asked for.
        assert_eq!(after(&states[1..], 0, 0).2, 0);
        // It gets the time that it needs for a start.
        let mut slow = vec![CHANGING; 2 * patience];
        slow.push(FINE);
        assert_eq!(after(&slow, 0, 0).2, 0);
        // Only the address is taken.
        let taken = after(&[failed(Failed::ADDRESS)], 0, 0);
        assert_eq!((taken.0, taken.2), (TIME as usize, 0));
        assert!(taken.1 > 30, "it may be free a minute later");
        // That was not possible at once. Nothing is tried for ever.
        let (looks, orders, recovered) = after(&[failed(1)], 0, 0);
        assert_eq!((looks, recovered), (TIME as usize, 4));
        assert!(orders > 30);
    }

    #[test]
    fn a_server_that_needs_long_until_it_fails_gives_its_place_back_as_well() {
        for minutes in [2, 7, 40] {
            // Each time it copies its large database first, and Windows tries it again.
            let mut round = vec![CHANGING; minutes * 60];
            round.extend(vec![Ok(Standing::Stopped(1)); 20]);
            let mut states = round.clone();
            // The first end may have had another reason.
            assert_eq!(after(&[&states[..], &[FINE]].concat(), 0, 0).2, 0);
            while states.len() < round.len() + PATIENCE as usize + 20 {
                states.extend_from_slice(&round);
            }
            states.push(FINE);
            assert_eq!(after(&states, 0, 0).2, 1, "{minutes}");
        }
        // One that neither comes up nor ends stays, and the guard does not.
        let (looks, _, recovered) = after(&[CHANGING], 0, 0);
        assert_eq!((looks, recovered), (LONG as usize, 0));
        // It ends just before the guard goes.
        let mut states = vec![Err(Failed::other("?")); TIME as usize - 9];
        states.push(Ok(Standing::Stopped(1)));
        assert_eq!(after(&states, 0, 0).2, 1);
    }

    #[test]
    fn the_guard_of_a_later_setup_relieves_the_earlier_one() {
        let dir = tempfile::tempdir().unwrap();
        let at = dir.path().join(TURN);
        let first = take_turn(&at, 11);
        assert!(!first());
        // The next setup clears the folder before its own guard comes.
        fs::remove_file(&at).unwrap();
        assert!(!first(), "nobody else is there yet");
        let second = take_turn(&at, 12);
        assert!(first() && !second());
        // Nothing can be written.
        let full = take_turn(&dir.path().join("no such folder/x"), 13);
        assert!(!full());

        let trial = Trial::new(&[STOPPED]);
        look_after(&trial, || false, || trial.looks.get() == 40, || 1);
        assert_eq!((trial.looks.get(), trial.orders.get()), (40, 2));
        assert_eq!((trial.recovered.get(), trial.finished.get()), (0, false));
    }

    #[test]
    fn an_order_that_keeps_windows_busy_counts_with_its_time() {
        let trial = Trial::new(&[Ok(Standing::Stopped(1))]);
        look_after(&trial, || false, || false, || 31);
        // 20 minutes, and the earlier server every 5
        assert_eq!(trial.looks.get(), 39);
        assert_eq!(trial.recovered.get(), 4);
    }

    #[test]
    fn a_helper_that_is_at_work_is_not_ended() {
        let trial = Trial::new(&[FINE]);
        trial.at_work.set(50);
        look_after(&trial, || false, || false, || 1);
        assert_eq!((trial.looks.get(), trial.finished.get()), (53, true));
        // For hours: the next guard does it. The first start of the server went wrong, but it has
        // worked since then, and later a person stops it.
        let mut states = vec![Ok(Standing::Stopped(1)), CHANGING, Ok(Standing::Stopped(1))];
        states.extend([FINE, FINE, FINE, STOPPED]);
        let trial = Trial::new(&states);
        trial.at_work.set(u32::MAX);
        look_after(&trial, || false, || false, || 1);
        // One look while it was starting is not counted.
        assert_eq!(
            (trial.looks.get(), trial.orders.get()),
            (TIME as usize + 1, 1)
        );
        assert_eq!((trial.recovered.get(), trial.finished.get()), (0, false));
    }

    #[test]
    fn after_a_start_of_the_computer_windows_gets_time_first() {
        let never = Ok(Standing::Stopped(NEVER_STARTED));
        // Two minutes after everything else
        let mut states = vec![never.clone(); 120];
        states.extend([CHANGING, FINE]);
        assert_eq!(after(&states, 0, 0), (124, 0, 0));
        let mut states = vec![never; PATIENCE as usize + 1];
        states.push(FINE);
        assert_eq!(after(&states, 0, 0).1, 1);
    }

    #[test]
    fn only_the_copy_of_an_update_that_was_cut_off_is_needed() {
        let card = Path::new(r"C:\Program Files\OTCenter\previous\otcenter-card.exe");
        let new = Path::new(r"c:\program files\otcenter\OTCenter.exe");
        assert!(is_cut_off(card, new));
        // The earlier server watches the plant.
        assert!(!is_cut_off(card, &card.with_file_name("otcenter.exe")));
        // Nothing was cut off.
        assert!(!is_cut_off(&new.with_file_name("otcenter-card.exe"), new));
        assert!(!is_cut_off(card, Path::new(r"D:\other\otcenter.exe")));
    }

    #[test]
    fn a_command_of_the_setup_that_goes_on_alone_is_not_disturbed() {
        // It brings the server up itself.
        assert_eq!(after(&[STOPPED, CHANGING, FINE], 9, 0), (5, 0, 0));
        // Or it gives up: then nobody else would start the earlier server.
        let mut states = vec![STOPPED; 10];
        states.push(FINE);
        assert_eq!(after(&states, 9, 0), (13, 1, 0));
        // Somebody has another command open for hours.
        let mut states = vec![STOPPED; PATIENCE as usize + 1];
        states.push(FINE);
        assert_eq!(after(&states, u32::MAX, 0).1, 1);
    }

    fn system(name: &str) -> PathBuf {
        let windows = PathBuf::from(std::env::var_os("SystemRoot").unwrap());
        windows.join("System32").join(name)
    }

    /// Waits for its input until somebody ends it.
    fn run(program: &Path) -> Child {
        let mut command = Command::new(program);
        command.stdin(Stdio::piped()).stdout(Stdio::null());
        command.spawn().unwrap()
    }

    #[test]
    fn the_end_of_a_process_is_noticed_whatever_it_was() {
        let mut child = run(&system("cmd.exe"));
        let process = Process::open(child.id()).unwrap();
        thread::scope(|scope| {
            assert!(!process.ends_in(Duration::from_millis(200)).unwrap());
            let waits = scope.spawn(|| process.ends_in(Duration::from_secs(60)));
            child.kill().unwrap();
            assert!(waits.join().unwrap().unwrap());
        });
        child.wait().unwrap();
        // Nobody has this number.
        assert!(Process::open(3).is_err());
    }

    #[test]
    fn a_program_that_runs_is_busy() {
        assert!(is_busy(&std::env::current_exe().unwrap()));
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("otcenter.exe");
        assert!(!is_busy(&file), "there is none");
        fs::write(&file, "half a program").unwrap();
        assert!(!is_busy(&file));
    }

    #[test]
    fn the_guard_has_a_file_of_its_own() {
        let dir = tempfile::tempdir().unwrap();
        let own = dir.path().join("otcenter-card.exe");
        fs::copy(system("cmd.exe"), &own).unwrap();
        let first = copy(&own, dir.path()).unwrap();
        assert_eq!(first, dir.path().join("otcenter-guard-1.exe"));
        // One of an earlier setup still waits.
        let mut waits = run(&first);
        let second = copy(&own, dir.path()).unwrap();
        assert_eq!(second, dir.path().join("otcenter-guard-2.exe"));
        waits.kill().unwrap();
        waits.wait().unwrap();
        assert!(!is_busy(&own));

        let command = command(&second, Some(4711));
        assert_eq!(command.get_current_dir(), system("cmd.exe").parent());
        let words: Vec<_> = command.get_args().map(|a| a.to_str().unwrap()).collect();
        assert_eq!(words, ["service", "guard", "--stay", "4711"]);
    }
}
