//! The programs from before an update, in the folder `previous` beside the others.
//!
//! The setup replaces programs that Windows starts by itself, and the computer may go off in the
//! middle of that. So it asks for three things: [`keep_programs`] copies the programs that work,
//! [`hold_programs`] lets Windows start the copies while the others are replaced, and
//! [`put_back_programs`] undoes both. `service install` registers the new programs, and only
//! after they have worked they may take the place of the copies. When nobody is left to do that,
//! [`recover`] does it as well.

use std::{
    cell::Cell,
    ffi::OsStr,
    fs::{self, File},
    io::{self, Read},
    path::{Path, PathBuf},
    thread,
    time::Duration,
};

use otc_service::{
    CARDS, Failed, Held, PREVIOUS, SERVER, State, command, home, is_only_here, needs_administrator,
    relocate, state, stop, tell, wake, warn,
};
use otc_store::Db;
use sha2::{Digest, Sha256};

use crate::DataLock;

/// Each service with its program.
const PROGRAMS: [(&str, &str); 2] = [(SERVER, OWN), (CARDS, "otcenter-card.exe")];
const OWN: &str = "otcenter.exe";
/// Names the server beside it that has worked, by its content. After an update that was cut off
/// it does not fit any more.
const MARK: &str = "otcenter.worked";
/// The same in the data folder, for the server that was ready last. Only what newer ones have
/// done since then may be undone.
const LAST: &str = "otcenter.last";
const FILE: &str = "otcenter.db";
/// A program that is still open under this name, and a copy that is not complete: our own one or
/// that of a setup which was ended by force.
const LEFT: [&str; 3] = ["old", "part", "tmp"];
/// Copies of the helper that look after a setup (crates/otc-card/src/guard.rs).
const GUARD: &str = "otcenter-guard";

/// What is asked of Windows. Tests stand in for it.
trait Services {
    fn program(&self, name: &str) -> Result<Option<PathBuf>, Failed>;
    fn relocate(&self, name: &str, program: &Path, by_itself: Option<bool>) -> Result<(), Failed>;
    /// The server is ready, not just starting.
    fn server_runs(&self) -> Result<bool, Failed>;
    /// Returns whether the server was running, or on the way to that.
    fn stop_server(&self) -> Result<bool, Failed>;
    fn wake_server(&self) -> Result<(), Failed>;
}

struct Windows;

impl Services for Windows {
    fn program(&self, name: &str) -> Result<Option<PathBuf>, Failed> {
        Ok(command(name)?.map(|(program, _)| program))
    }

    fn relocate(&self, name: &str, program: &Path, by_itself: Option<bool>) -> Result<(), Failed> {
        relocate(name, program, by_itself)
    }

    fn server_runs(&self) -> Result<bool, Failed> {
        Ok(matches!(state(SERVER)?, Some(State::Running { .. })))
    }

    fn stop_server(&self) -> Result<bool, Failed> {
        stop(SERVER)
    }

    fn wake_server(&self) -> Result<(), Failed> {
        wake(SERVER)
    }
}

/// Paths of Windows mean the same with small and capital letters.
fn same(a: &Path, b: &Path) -> bool {
    a.to_string_lossy().to_lowercase() == b.to_string_lossy().to_lowercase()
}

fn hash(program: &Path) -> io::Result<String> {
    let (mut hash, mut piece) = (Sha256::new(), vec![0; 1 << 20]);
    let mut program = File::open(program)?;
    loop {
        match program.read(&mut piece)? {
            0 => break,
            n => hash.update(&piece[..n]),
        }
    }
    Ok(hash.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// Remembers that this server has worked.
pub fn note_that_it_works(program: &Path) -> io::Result<()> {
    fs::write(program.with_file_name(MARK), hash(program)?)
}

/// Remembers that this server works with this data now. It has no rights in its own folder. An
/// earlier note goes when this one is not `possible`: it would let somebody undo the work.
pub fn note_last(dir: &Path, possible: io::Result<()>) -> io::Result<()> {
    let note = dir.join(LAST);
    let write = || fs::write(&note, hash(&std::env::current_exe()?)?);
    possible.and_then(|()| write()).inspect_err(|_| {
        let _ = fs::remove_file(&note);
    })
}

/// Whether the server in this folder is still the one of which the note speaks.
fn is_noted(note: &Path, folder: &Path) -> bool {
    let noted = fs::read_to_string(note);
    noted.is_ok_and(|noted| hash(&folder.join(OWN)).is_ok_and(|now| now == noted.trim()))
}

/// Whether the server in this folder has worked.
fn has_worked(folder: &Path) -> bool {
    is_noted(&folder.join(MARK), folder)
}

/// Whether `program` is only the copy of `own` that an update has made.
pub fn is_copy_of(program: &Path, own: &Path) -> bool {
    let is_kept = home(own).is_some_and(|at| same(program, &at.join(PREVIOUS).join(OWN)));
    is_kept && matches!((hash(program), hash(own)), (Ok(a), Ok(b)) if a == b)
}

/// The account of the server may write in the data folder and has few rights, while whoever calls
/// this has all. A database that leads to a file in another place is therefore left alone.
pub fn check_database(dir: &Path) -> Result<(), Failed> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().to_lowercase();
        let at = entry.path();
        if name.starts_with("otcenter.") && !is_only_here(&at)? {
            let at = at.display();
            return Err(Failed::new(
                Failed::OTHER,
                format!("{at} başka bir yerdeki dosyaya bağlı, bu yüzden dokunulmadı."),
                format!("{at} leads to a file in another place, so it was left alone."),
            ));
        }
    }
    Ok(())
}

/// The names of the files in a folder.
fn names(folder: &Path) -> io::Result<Vec<String>> {
    let mut names = vec![];
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        if entry.file_type()?.is_file() {
            names.extend(entry.file_name().into_string().ok());
        }
    }
    // The mark comes last: it stands for all the others.
    names.sort_by_key(|name| name == MARK);
    Ok(names)
}

fn is_left(name: &str) -> bool {
    let end = name.rsplit_once('.').map_or("", |(_, end)| end);
    LEFT.iter().any(|left| end.eq_ignore_ascii_case(left)) || name.starts_with(GUARD)
}

fn unreadable() -> Failed {
    Failed::new(
        Failed::OTHER,
        "Önceki program bu veritabanını okuyamaz, bu yüzden geri konmadı.",
        "The earlier program cannot read this database, so it was not put back.",
    )
}

fn gone() -> Failed {
    Failed::new(
        Failed::OTHER,
        "Veri klasörü yerinde değil, bu yüzden programlar değiştirilmedi.",
        "The data folder is not there, so the programs were left as they are.",
    )
}

/// One installation.
struct Folders {
    home: PathBuf,
    previous: PathBuf,
    /// `None` when it was not there at the first look. It is not looked for again: somebody
    /// with fewer rights could put anything in its place meanwhile.
    data: Option<PathBuf>,
    /// The same for a folder that is there.
    _held: Option<Held>,
}

impl Folders {
    fn of(program: &Path, data: Option<&Path>) -> Option<Self> {
        let home = home(program)?.to_owned();
        let previous = home.join(PREVIOUS);
        let data = data.map(Path::to_owned);
        Some(Self {
            home,
            previous,
            data,
            _held: None,
        })
    }

    /// Keeps every server away from the data for as long as the answer lives. Without the data
    /// folder nobody knows which server can read it, for instance when a disk is missing.
    fn alone(&self) -> Result<DataLock, Failed> {
        let data = self.data.as_ref().ok_or_else(gone)?;
        let alone = DataLock::take(data)?;
        // Until now the server could still change something.
        check_database(data)?;
        Ok(alone)
    }

    /// Whether this program can read what is in the data folder. If that is not known it is not
    /// tried.
    fn can_read(&self) -> bool {
        let db = self
            .data
            .as_ref()
            .map(|data| Db::can_read(&data.join(FILE)));
        db.unwrap_or(Ok(true)).unwrap_or_else(|e| {
            warn(
                format_args!("Veritabanına bakılamadı: {e}"),
                format_args!("Cannot look at the database: {e}"),
            );
            false
        })
    }

    /// Whether the server in this folder was the last one that was ready with the data.
    fn was_last(&self, folder: &Path) -> bool {
        let note = self.data.as_ref().map(|data| data.join(LAST));
        note.is_some_and(|note| is_noted(&note, folder))
    }

    /// What newer programs have made of the database counts for nothing as long as none of
    /// them has ever worked: it becomes again what the copy has left. Returns whether the copy
    /// can read it now. Needs the data folder alone.
    fn undo(&self) -> bool {
        let data = self.data.as_ref();
        let Some(data) = data.filter(|_| self.was_last(&self.previous)) else {
            return false;
        };
        match Db::undo_raise(&data.join(FILE)) {
            Ok(None) => {}
            Ok(Some(theirs)) => {
                let theirs = theirs.display();
                tell(
                    format_args!(
                        "Veritabanı, hiç çalışmamış yeni programdan önceki hâline döndü. Onun değiştirdiği hâli duruyor: {theirs}"
                    ),
                    format_args!(
                        "The database is again as it was before the new program, which has never worked. The one that it has changed is kept: {theirs}"
                    ),
                );
            }
            Err(e) => warn(
                format_args!("Veritabanı güncellemeden önceki hâline döndürülemedi: {e}"),
                format_args!("The database could not be put back as it was before the update: {e}"),
            ),
        }
        self.can_read()
    }

    /// Clears the place of a program that may still be running: Windows lets it be renamed, and
    /// what is open goes on with it.
    fn set_aside(&self, path: &Path) -> io::Result<()> {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let mut free = (1..)
            .map(|n| self.previous.join(format!("{name}.{n}.old")))
            .filter(|at| !at.exists());
        fs::rename(path, free.next().expect("there is always one more number"))
    }

    /// Copies a file. Its place is taken only when the whole copy is on the disk.
    fn place(&self, from: &Path, to: &Path) -> io::Result<()> {
        let mut part = to.as_os_str().to_owned();
        part.push(".part");
        let part = PathBuf::from(part);
        let copy = || {
            let mut from = File::open(from)?;
            let mut copy = File::create(&part)?;
            io::copy(&mut from, &mut copy)?;
            copy.set_modified(from.metadata()?.modified()?)?;
            copy.sync_all()
        };
        let take = || fs::rename(&part, to);
        let done = copy().and_then(|()| {
            take().or_else(|_| {
                self.set_aside(to)?;
                take()
            })
        });
        if done.is_err() {
            let _ = fs::remove_file(&part);
        }
        done
    }

    /// Copies the programs that are there. They also stay where they are, so that the server
    /// goes on and can be started at any moment.
    fn keep(&self, windows: &impl Services) -> Result<(), Failed> {
        let server = windows.program(SERVER)?;
        let is_at = |folder: &Path| {
            server
                .as_ref()
                .is_some_and(|at| same(at, &folder.join(OWN)))
        };
        // An update was cut off, and the plant is watched by the copy. What lies in the usual
        // place then has never worked.
        if is_at(&self.previous) {
            return Ok(());
        }
        if !has_worked(&self.home) {
            if self.was_last(&self.home) || is_at(&self.home) && windows.server_runs()? {
                note_that_it_works(&self.home.join(OWN))?;
            } else if has_worked(&self.previous) {
                tell(
                    "Kurulu sunucu hiç çalışmamış; ondan önceki programların kopyası kalıyor.",
                    "The installed server has never worked; the copy from before it stays.",
                );
                return Ok(());
            }
        }
        fs::create_dir_all(&self.previous)?;
        // Not the part of Windows for the removal, unins000.exe and its data
        let is_ours = |name: &String| !is_left(name) && !name.to_lowercase().starts_with("unins");
        let mut ours = names(&self.home)?;
        ours.retain(is_ours);
        for name in names(&self.previous)? {
            if name == MARK || !ours.contains(&name) {
                // A window that is still open since the last update keeps its file.
                let _ = fs::remove_file(self.previous.join(name));
            }
        }
        for name in ours {
            let done = self.place(&self.home.join(&name), &self.previous.join(&name));
            done.map_err(|e| {
                Failed::new(
                    Failed::OTHER,
                    format!("{name}: {e}"),
                    format!("{name}: {e}"),
                )
            })?;
        }
        Ok(())
    }

    /// Windows starts the copies from now on, unless they cannot read the data. Then the
    /// programs `aside` make room for new ones, although they may still be open.
    fn hold(
        &self,
        windows: &impl Services,
        can_read: bool,
        aside: &[String],
    ) -> Result<(), Failed> {
        // Anything else would lead out of the folder.
        let is_name = |name: &String| Path::new(name).file_name() == Some(OsStr::new(name));
        if let Some(path) = aside.iter().find(|name| !is_name(name)) {
            return Err(Failed::new(
                Failed::OTHER,
                format!("Bu bir dosya adı değil: {path}"),
                format!("This is not the name of a file: {path}"),
            ));
        }
        match can_read {
            true => {
                self.register(windows, &self.home, &self.previous)?;
                // Windows may have started the other one a moment ago. As long as nobody gets the
                // data folder it only waits for that, and its program could not be replaced.
                windows.stop_server()?;
            }
            false => tell(
                "Önceki program bu veritabanını okuyamaz; hizmetler olduğu gibi kalıyor.",
                "The earlier program cannot read this database; the services stay as they are.",
            ),
        }
        for path in aside.iter().map(|name| self.home.join(name)) {
            if path.exists() {
                self.set_aside(&path)?;
            }
        }
        Ok(())
    }

    /// The copies come back into their usual place, and Windows starts them there again.
    /// `alone` keeps every server away from the data for as long as its answer lives, and notes
    /// when it had to stop one for that.
    fn put_back<Alone>(
        &self,
        windows: &impl Services,
        can_read: impl Fn() -> bool,
        alone: impl FnOnce(&Cell<bool>) -> Result<Alone, Failed>,
    ) -> Result<(), Failed> {
        let server = windows.program(SERVER)?;
        let is_at = |folder: &Path| {
            server
                .as_ref()
                .is_some_and(|at| same(at, &folder.join(OWN)))
        };
        if !is_at(&self.home) {
            // The earlier one may be watching the plant meanwhile.
            if can_read() {
                return self.bring_back(windows);
            }
            if !is_at(&self.previous) {
                return Err(unreadable());
            }
        }
        // The command that has registered the new server has crashed, and that server may be
        // changing the database just now. Windows also starts it again after a few seconds.
        self.replace(windows, || can_read() || self.undo(), alone)
    }

    /// The copies take the place of the server that is registered in the usual one, if they
    /// `may`. That is asked when nobody works with the data any more.
    fn replace<Alone>(
        &self,
        windows: &impl Services,
        may: impl FnOnce() -> bool,
        alone: impl FnOnce(&Cell<bool>) -> Result<Alone, Failed>,
    ) -> Result<(), Failed> {
        let was_up = Cell::new(windows.stop_server()?);
        let done = alone(&was_up).and_then(|_alone| match may() {
            true => {
                // This needs no room on the disk. Whatever becomes of the files, Windows starts
                // a whole program from here on, and one that can read the data.
                self.register(windows, &self.home, &self.previous)?;
                self.bring_back(windows)
            }
            false => Err(unreadable()),
        });
        // Without a way back it is the only server.
        if done.is_err() && was_up.get() {
            windows.wake_server()?;
        }
        done
    }

    /// The setup is gone, and the server that it has registered does not come up. If that one
    /// has never worked, the copies take its place and the earlier server starts.
    fn recover<Alone>(
        &self,
        windows: &impl Services,
        can_read: impl Fn() -> bool,
        alone: impl FnOnce(&Cell<bool>) -> Result<Alone, Failed>,
    ) -> Result<(), Failed> {
        let is_at = |folder: &Path| {
            let server = windows.program(SERVER)?;
            Ok::<_, Failed>(server.is_some_and(|at| same(&at, &folder.join(OWN))))
        };
        let has_come_up = || has_worked(&self.home) || self.was_last(&self.home);
        if !is_at(&self.home)? || has_come_up() {
            return Ok(());
        }
        let may = || !has_come_up() && (can_read() || self.undo());
        match self.replace(windows, may, alone) {
            // In the last moment, and by now it runs again.
            Err(_) if has_come_up() => return Ok(()),
            Err(e) if is_at(&self.previous)? => warn(
                format_args!(
                    "Önceki programlar yerine konamadı, sunucu kopyasından çalışıyor: {e}"
                ),
                format_args!(
                    "The earlier programs are not back in their place, so the server runs from its copy: {e}"
                ),
            ),
            done => done?,
        }
        windows.wake_server()
    }

    fn bring_back(&self, windows: &impl Services) -> Result<(), Failed> {
        for name in names(&self.previous)?.iter().filter(|name| !is_left(name)) {
            self.place(&self.previous.join(name), &self.home.join(name))?;
        }
        self.register(windows, &self.previous, &self.home)
    }

    /// Each service that Windows starts out of one folder is started out of the other one. The
    /// copy of the helper also starts by itself: it looks after an update that was cut off
    /// together with the computer.
    fn register(&self, windows: &impl Services, from: &Path, to: &Path) -> Result<(), Failed> {
        for (service, program) in PROGRAMS {
            let is_there = |at: PathBuf| same(&at, &from.join(program));
            let by_itself = (service == CARDS).then_some(to == self.previous);
            let to = to.join(program);
            if to.is_file() && windows.program(service)?.is_some_and(is_there) {
                windows.relocate(service, &to, by_itself)?;
            }
        }
        Ok(())
    }
}

/// The installation of this program.
fn own(dir: &Path) -> Result<Folders, Failed> {
    needs_administrator()?;
    let held = match Held::open(dir) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(e) => {
            let at = dir.display();
            return Err(Failed::new(
                Failed::OTHER,
                format!("Veri klasörü kullanılamıyor: {at}: {e}"),
                format!("Cannot use the data folder {at}: {e}"),
            ));
        }
        Ok(held) => Some(held),
    };
    let data = held.as_ref().map(Held::path);
    data.map_or(Ok(()), check_database)?;
    let program = std::env::current_exe()?;
    let own = Folders::of(&program, data).ok_or_else(|| Failed::other("no folder"))?;
    Ok(Folders { _held: held, ..own })
}

/// After the server was stopped. Windows starts it again up to two minutes after a crash, also
/// when it has worked and was stopped on purpose meanwhile, so it is stopped `again`. And
/// somebody else may just be bringing the earlier one back, which ends soon.
fn soon<T>(
    take: impl Fn() -> Result<T, Failed>,
    again: impl Fn() -> Result<(), Failed>,
    pause: impl Fn(Duration),
) -> Result<T, Failed> {
    for _ in 0..20 {
        match take() {
            Err(e) if e.code == Failed::IN_USE => {
                again()?;
                pause(Duration::from_secs(1));
            }
            taken => return taken,
        }
    }
    take()
}

/// `was_up` becomes true when a server had to be stopped for it.
fn alone_soon(own: &Folders, was_up: &Cell<bool>) -> Result<DataLock, Failed> {
    let again = || {
        if stop(SERVER)? {
            was_up.set(true);
        }
        Ok(())
    };
    soon(|| own.alone(), again, thread::sleep)
}

/// Before an update, while the server still runs. Called with the installed program.
pub fn keep_programs(dir: &Path) -> Result<(), Failed> {
    own(dir)?.keep(&Windows)
}

/// After the server was stopped and before its program is replaced. Called with the copy.
pub fn hold_programs(dir: &Path, aside: &[String]) -> Result<(), Failed> {
    let own = own(dir)?;
    // Somebody may have removed the folder to begin anew, but not the place where it was.
    if own.data.is_none() && !dir.parent().is_some_and(Path::is_dir) {
        return Err(gone());
    }
    // Whatever comes of it, the setup starts the server again.
    let alone = |_: &PathBuf| alone_soon(&own, &Cell::default());
    let _alone = own.data.as_ref().map(alone).transpose()?;
    own.hold(&Windows, own.can_read() || own.undo(), aside)
}

/// After an update that has failed. Called with the copy, which it does not start.
pub fn put_back_programs(dir: &Path) -> Result<(), Failed> {
    let own = own(dir)?;
    let alone = |was_up: &Cell<bool>| alone_soon(&own, was_up);
    own.put_back(&Windows, || own.can_read(), alone)
}

/// Called with the copy, by the guard of an update (crates/otc-card/src/guard.rs).
pub fn recover(dir: &Path) -> Result<(), Failed> {
    let own = own(dir)?;
    let alone = |was_up: &Cell<bool>| alone_soon(&own, was_up);
    own.recover(&Windows, || own.can_read(), alone)
}

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, collections::BTreeMap};

    use otc_store::Connection;
    use tempfile::TempDir;

    use super::*;

    const CARD: &str = "otcenter-card.exe";
    const WINDOW: &str = "otcenter-desktop.exe";

    /// Stands in for Windows.
    #[derive(Default)]
    struct Trial {
        registered: RefCell<BTreeMap<String, PathBuf>>,
        /// The helper starts together with the computer.
        by_itself: Cell<bool>,
        runs: Cell<bool>,
    }

    impl Services for Trial {
        fn program(&self, name: &str) -> Result<Option<PathBuf>, Failed> {
            Ok(self.registered.borrow().get(name).cloned())
        }

        fn relocate(
            &self,
            name: &str,
            program: &Path,
            by_itself: Option<bool>,
        ) -> Result<(), Failed> {
            assert_eq!(by_itself.is_some(), name == CARDS, "the server always does");
            self.by_itself
                .set(by_itself.unwrap_or(self.by_itself.get()));
            assert!(
                program.is_file(),
                "Windows never gets a program that is not there"
            );
            let mut registered = self.registered.borrow_mut();
            registered.insert(name.into(), program.into()).unwrap();
            Ok(())
        }

        fn server_runs(&self) -> Result<bool, Failed> {
            Ok(self.runs.get())
        }

        fn stop_server(&self) -> Result<bool, Failed> {
            Ok(self.runs.replace(false))
        }

        fn wake_server(&self) -> Result<(), Failed> {
            self.runs.set(true);
            Ok(())
        }
    }

    /// An installation of the version `1` that has worked.
    struct Plant {
        dir: TempDir,
        _data: TempDir,
        folders: Folders,
        windows: Trial,
    }

    impl Plant {
        fn new() -> Self {
            let (dir, data) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
            let folders = Folders::of(&dir.path().join(OWN), Some(data.path())).unwrap();
            let windows = Trial::default();
            for (service, program) in PROGRAMS {
                let program = dir.path().join(program);
                windows
                    .registered
                    .borrow_mut()
                    .insert(service.into(), program);
            }
            let plant = Self {
                dir,
                _data: data,
                folders,
                windows,
            };
            plant.bring("1");
            note_that_it_works(&plant.dir.path().join(OWN)).unwrap();
            plant
        }

        /// What a setup does with the files.
        fn bring(&self, version: &str) {
            for name in [OWN, CARD, WINDOW, "unins000.exe"] {
                fs::write(self.dir.path().join(name), format!("{name} {version}")).unwrap();
            }
        }

        fn keep(&self) {
            self.folders.keep(&self.windows).unwrap();
        }

        fn hold(&self) {
            self.folders.hold(&self.windows, true, &[]).unwrap();
        }

        fn put_back(&self, can_read: bool) -> Result<(), Failed> {
            self.folders
                .put_back(&self.windows, || can_read, |_| Ok(()))
        }

        /// What the server in this folder does as soon as it is ready.
        fn works(&self, folder: &Path) {
            let noted = hash(&folder.join(OWN)).unwrap();
            fs::write(self.at(LAST), noted).unwrap();
        }

        fn at(&self, name: &str) -> PathBuf {
            self.folders.data.as_ref().unwrap().join(name)
        }

        /// A database that this program cannot read, and the copy from before.
        fn raise(&self) {
            let db = Db::open(&self.at(FILE)).unwrap();
            let version = |c: &Connection| -> i64 {
                c.query_row("PRAGMA user_version", [], |r| r.get(0))
                    .unwrap()
            };
            let now = db.run_blocking(|c| Ok(version(c))).unwrap();
            let copy = self.at(&format!("{FILE}.v{now}"));
            db.snapshot_blocking(&copy).unwrap();
            db.run_blocking(|c| Ok(c.pragma_update(None, "user_version", now + 1)?))
                .unwrap();
        }

        fn can_read(&self) -> bool {
            self.folders.can_read()
        }

        fn put_back_alone(&self) -> Result<(), Failed> {
            let alone = |_: &Cell<bool>| self.folders.alone();
            self.folders
                .put_back(&self.windows, || self.can_read(), alone)
        }

        fn recover(&self) -> Result<(), Failed> {
            let alone = |_: &Cell<bool>| self.folders.alone();
            self.folders
                .recover(&self.windows, || self.can_read(), alone)
        }

        /// The version of a program, by its path in the installation.
        fn version(&self, path: &str) -> Option<String> {
            let content = fs::read_to_string(self.dir.path().join(path)).ok()?;
            Some(content.rsplit_once(' ')?.1.into())
        }

        fn kept(&self) -> Option<String> {
            self.version(r"previous\otcenter.exe")
        }

        /// The version that Windows would start after a power cut.
        fn starts(&self, service: &str) -> String {
            let at = self.windows.program(service).unwrap().unwrap();
            let content = fs::read_to_string(at).unwrap();
            content.rsplit_once(' ').unwrap().1.into()
        }

        fn is_held(&self, service: &str) -> bool {
            let at = self.windows.program(service).unwrap().unwrap();
            at.starts_with(&self.folders.previous)
        }
    }

    #[test]
    fn the_programs_that_work_are_copied() {
        let p = Plant::new();
        fs::create_dir(p.dir.path().join("update")).unwrap();
        p.keep();
        let mut kept = names(&p.folders.previous).unwrap();
        kept.sort();
        assert_eq!(
            kept,
            [CARD, WINDOW, OWN, MARK],
            "not the removal, nothing else"
        );
        assert_eq!(p.kept().as_deref(), Some("1"));
        assert!(has_worked(&p.folders.previous));

        // The next version has worked as well, and does not have all the files any more.
        p.bring("2");
        note_that_it_works(&p.dir.path().join(OWN)).unwrap();
        fs::remove_file(p.dir.path().join(WINDOW)).unwrap();
        fs::write(p.folders.previous.join("otcenter-bridge.exe.1.old"), "x").unwrap();
        p.keep();
        assert_eq!(p.kept().as_deref(), Some("2"));
        assert_eq!(names(&p.folders.previous).unwrap().len(), 3);
    }

    #[test]
    fn at_any_moment_of_an_update_windows_knows_a_whole_program() {
        let p = Plant::new();
        p.keep();
        p.hold();
        for (service, _) in PROGRAMS {
            assert!(p.is_held(service));
        }
        assert!(p.windows.by_itself.get(), "somebody looks after the rest");
        // The computer goes off now.
        fs::write(p.dir.path().join(OWN), "").unwrap();
        for (service, _) in PROGRAMS {
            assert_eq!(p.starts(service), "1");
        }
        // The setup is run once more. Half a program never becomes the copy.
        p.keep();
        p.hold();
        assert_eq!(p.kept().as_deref(), Some("1"));
        // And is given up.
        p.put_back(true).unwrap();
        for (service, program) in PROGRAMS {
            assert!(!p.is_held(service));
            assert_eq!(p.version(program).as_deref(), Some("1"));
        }
        assert!(has_worked(p.dir.path()));
        assert!(!p.windows.by_itself.get());
    }

    /// The setup has registered the new server, and then the computer went off.
    fn cut_off() -> Plant {
        let p = Plant::new();
        drop(Db::open(&p.at(FILE)).unwrap());
        p.works(&p.folders.home);
        p.keep();
        p.hold();
        p.bring("2");
        let new = p.dir.path().join(OWN);
        p.windows.registered.borrow_mut().insert(SERVER.into(), new);
        p
    }

    #[test]
    fn a_new_server_that_never_comes_up_gives_its_place_back() {
        let p = cut_off();
        p.raise();
        assert!(!p.can_read());
        assert_eq!(p.recover(), Ok(()));
        assert!(p.can_read() && p.windows.runs.get());
        assert_eq!(p.version(OWN).as_deref(), Some("1"));
        for (service, _) in PROGRAMS {
            assert!(!p.is_held(service));
        }
        // It is asked once more, now that everything is as before.
        p.windows.runs.set(false);
        assert_eq!(p.recover(), Ok(()));
        assert!(!p.windows.runs.get(), "whoever has stopped it");
    }

    #[test]
    fn a_server_that_has_worked_is_never_replaced_by_the_one_before_it() {
        let p = cut_off();
        p.raise();
        p.works(&p.folders.home);
        assert_eq!(p.recover(), Ok(()));
        assert_eq!(p.version(OWN).as_deref(), Some("2"));
        assert!(!p.can_read(), "its data stays");
        // The next update knows it, although it does not run at that moment.
        p.keep();
        assert_eq!(p.kept().as_deref(), Some("2"));
        assert!(has_worked(p.dir.path()) && has_worked(&p.folders.previous));
    }

    #[test]
    fn without_the_copy_of_the_database_the_new_server_stays() {
        let p = cut_off();
        p.raise();
        // Somebody else has worked with the data in between.
        fs::write(p.at(LAST), "another one").unwrap();
        assert_eq!(p.recover(), Err(unreadable()));
        assert_eq!(p.version(OWN).as_deref(), Some("2"));
        assert!(!p.can_read() && !p.is_held(SERVER));
        // There was no room for a copy.
        p.works(&p.folders.previous);
        for name in names(p._data.path()).unwrap() {
            if name.starts_with("otcenter.db.v") {
                fs::remove_file(p.at(&name)).unwrap();
            }
        }
        assert_eq!(p.recover(), Err(unreadable()));
        assert!(!p.can_read() && !p.is_held(SERVER));
    }

    #[test]
    fn the_earlier_server_runs_from_its_copy_when_its_place_cannot_be_taken() {
        let p = cut_off();
        p.raise();
        // Such as a disk that is full.
        fs::create_dir(p.dir.path().join(format!("{CARD}.part"))).unwrap();
        assert_eq!(p.recover(), Ok(()));
        assert!(p.can_read() && p.windows.runs.get());
        assert!(p.is_held(SERVER) && p.is_held(CARDS));
        assert_eq!(p.starts(SERVER), "1");
    }

    #[test]
    fn a_new_server_that_comes_up_in_the_last_moment_stays() {
        // It was there already, or it came only now and had to be stopped for this.
        for was_there in [true, false] {
            let p = cut_off();
            p.windows.runs.set(was_there);
            let alone = |was_up: &Cell<bool>| {
                assert_eq!(was_up.replace(true), was_there);
                p.works(&p.folders.home);
                p.folders.alone()
            };
            let done = p.folders.recover(&p.windows, || true, alone);
            assert_eq!(done, Ok(()));
            assert_eq!(p.version(OWN).as_deref(), Some("2"));
            assert!(!p.is_held(SERVER) && p.windows.runs.get());
        }
    }

    #[test]
    fn a_database_that_leads_to_another_place_is_left_alone() {
        let p = cut_off();
        p.raise();
        let elsewhere = tempfile::tempdir().unwrap();
        let other = elsewhere.path().join("of somebody else");
        fs::write(&other, "x").unwrap();
        fs::hard_link(&other, p.at("otcenter.db-wal")).unwrap();
        let e = p.recover().unwrap_err();
        assert!(e.text.contains("leads to a file in another place"), "{e}");
        assert_eq!(fs::read_to_string(&other).unwrap(), "x");
        assert!(!p.is_held(SERVER));
    }

    #[test]
    fn a_data_folder_that_was_not_there_is_not_touched_when_it_comes() {
        let mut p = cut_off();
        p.raise();
        let before = names(p._data.path()).unwrap();
        // Its disk was missing, or somebody has moved it away. By now something lies there.
        p.folders.data = None;
        p.windows.runs.set(true);
        for refused in [p.recover(), p.put_back_alone()] {
            let e = refused.unwrap_err();
            assert!(e.text.contains("The data folder is not there"), "{e}");
        }
        assert_eq!(p.version(OWN).as_deref(), Some("2"));
        assert!(!p.is_held(SERVER) && p.windows.runs.get());
        assert_eq!(names(p._data.path()).unwrap(), before);

        // An installation without data, for instance because somebody begins anew, is updated.
        let mut p = Plant::new();
        p.folders.data = None;
        p.keep();
        assert!(p.can_read());
        p.hold();
        p.bring("2");
        assert_eq!(p.put_back_alone(), Ok(()));
        assert_eq!(p.version(OWN).as_deref(), Some("1"));
        assert!(!p.is_held(SERVER));
    }

    #[test]
    fn a_note_that_is_not_possible_takes_the_earlier_one_along() {
        let data = tempfile::tempdir().unwrap();
        let note = data.path().join(LAST);
        note_last(data.path(), Ok(())).unwrap();
        assert_eq!(fs::read_to_string(&note).unwrap().len(), 64);
        let not_now = || Err(io::Error::from(io::ErrorKind::PermissionDenied));
        assert!(note_last(data.path(), not_now()).is_err());
        assert!(!note.exists());
    }

    #[test]
    fn whoever_has_the_data_for_a_moment_is_waited_for() {
        let (tries, stops) = (Cell::new(0), Cell::new(0));
        let after = |busy: u32, code| {
            tries.set(0);
            stops.set(0);
            let take = || {
                tries.set(tries.get() + 1);
                match tries.get() > busy {
                    true => Ok(()),
                    false => Err(Failed::new(code, "?", "?")),
                }
            };
            let again = || {
                stops.set(stops.get() + 1);
                Ok(())
            };
            (soon(take, again, |_| ()).is_ok(), tries.get(), stops.get())
        };
        assert_eq!(after(0, Failed::IN_USE), (true, 1, 0));
        assert_eq!(after(7, Failed::IN_USE), (true, 8, 7));
        assert_eq!(after(99, Failed::IN_USE), (false, 21, 20));
        assert_eq!(after(7, Failed::OTHER), (false, 1, 0));
    }

    #[test]
    fn a_version_that_has_never_worked_does_not_take_the_place_of_the_copy() {
        let p = Plant::new();
        p.keep();
        // It is registered, but its server does not start: the setup has ended with 10.
        p.bring("2");
        p.keep();
        assert_eq!(p.kept().as_deref(), Some("1"));
        // Later it runs after all, because only its port was taken.
        p.windows.runs.set(true);
        p.keep();
        assert_eq!(p.kept().as_deref(), Some("2"));
        assert!(has_worked(p.dir.path()) && has_worked(&p.folders.previous));
        // Some other server that runs proves nothing.
        p.bring("3");
        let elsewhere = PathBuf::from(r"D:\other\otcenter.exe");
        p.windows
            .registered
            .borrow_mut()
            .insert(SERVER.into(), elsewhere);
        p.keep();
        assert_eq!(p.kept().as_deref(), Some("2"));
        // Without a good copy any copy is better than none.
        fs::remove_dir_all(&p.folders.previous).unwrap();
        p.keep();
        assert_eq!(p.kept().as_deref(), Some("3"));
        assert!(!has_worked(&p.folders.previous));
    }

    #[test]
    fn programs_that_cannot_read_the_data_are_never_registered() {
        let p = Plant::new();
        p.keep();
        p.bring("2");
        p.folders.hold(&p.windows, false, &[]).unwrap();
        assert!(!p.is_held(SERVER) && !p.is_held(CARDS));
        let e = p.put_back(false).unwrap_err();
        assert!(e.text.contains("cannot read this database"), "{e}");
        assert_eq!(p.version(OWN).as_deref(), Some("2"));
    }

    #[test]
    fn a_new_server_is_stopped_before_anybody_looks_at_its_database() {
        let p = Plant::new();
        p.keep();
        let (runs, is_held) = (&p.windows.runs, Cell::new(false));
        let alone = |_: &Cell<bool>| {
            is_held.set(true);
            Ok(())
        };
        let look = |can_read| {
            assert!(!runs.get(), "it could still change the database");
            assert!(is_held.take(), "Windows could start it again");
            can_read
        };
        // The command that has registered it has crashed.
        p.bring("2");
        runs.set(true);
        let done = p.folders.put_back(&p.windows, || look(true), alone);
        assert_eq!(done, Ok(()));
        assert_eq!(p.version(OWN).as_deref(), Some("1"));
        assert!(!runs.get(), "the setup starts the earlier one");
        // With a new database there is no way back, so it goes on.
        p.bring("2");
        runs.set(true);
        let done = p.folders.put_back(&p.windows, || look(false), alone);
        assert!(done.is_err() && runs.get());
        // So it does when somebody else works with the data.
        let busy = |_: &Cell<bool>| Err::<(), _>(Failed::other("busy"));
        let done = p.folders.put_back(&p.windows, || look(true), busy);
        assert_eq!(done, Err(Failed::other("busy")));
        assert_eq!(p.version(OWN).as_deref(), Some("2"));
        assert!(runs.get());
        // The earlier one may watch the plant meanwhile.
        p.hold();
        assert!(
            !runs.get(),
            "one out of the usual place may just be starting"
        );
        runs.set(true);
        let nobody =
            |_: &Cell<bool>| -> Result<(), Failed> { panic!("the earlier server has the data") };
        let done = p.folders.put_back(&p.windows, || true, nobody);
        assert_eq!(done, Ok(()));
        assert!(runs.get() && !p.is_held(SERVER));
    }

    #[test]
    fn only_a_file_of_the_installation_makes_room() {
        let p = Plant::new();
        p.keep();
        let other = tempfile::tempdir().unwrap();
        let other = other.path().join(WINDOW);
        fs::write(&other, "x").unwrap();
        fs::write(p.dir.path().join("update"), "x").unwrap();
        let whole = other.to_str().unwrap();
        for path in [
            whole,
            r"previous\otcenter.exe",
            r"previous\..\update",
            "..",
            "",
        ] {
            let e = p.folders.hold(&p.windows, true, &[path.into()]);
            let e = e.unwrap_err();
            assert!(e.text.contains("not the name of a file"), "{path}: {e}");
            assert!(!p.is_held(SERVER), "nothing has begun");
        }
        assert!(other.exists() && p.dir.path().join("update").exists());
        assert_eq!(p.kept().as_deref(), Some("1"));
    }

    #[test]
    fn a_service_of_another_installation_is_left_alone() {
        let p = Plant::new();
        p.keep();
        let elsewhere = PathBuf::from(r"D:\other\otcenter.exe");
        p.windows
            .registered
            .borrow_mut()
            .insert(SERVER.into(), elsewhere.clone());
        // Never installed, or removed by hand
        p.windows.registered.borrow_mut().remove(CARDS);
        p.hold();
        p.put_back(true).unwrap();
        assert_eq!(p.windows.program(SERVER), Ok(Some(elsewhere)));
        assert_eq!(p.windows.program(CARDS), Ok(None));
    }

    #[test]
    fn a_program_that_is_still_open_makes_room() {
        let p = Plant::new();
        // Any program that runs until its input ends.
        let system = PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join("System32");
        let window = p.dir.path().join(WINDOW);
        fs::copy(system.join("cmd.exe"), &window).unwrap();
        p.keep();
        let open = |at: &Path| {
            let mut command = std::process::Command::new(at);
            command.stdin(std::process::Stdio::piped());
            command.stdout(std::process::Stdio::null()).spawn().unwrap()
        };
        let mut first = open(&window);
        p.folders.hold(&p.windows, true, &[WINDOW.into()]).unwrap();
        assert!(!window.exists());
        assert!(p.folders.previous.join(format!("{WINDOW}.1.old")).exists());
        // The new one is opened, too, and then the update is given up.
        fs::copy(system.join("cmd.exe"), &window).unwrap();
        let mut second = open(&window);
        p.put_back(true).unwrap();
        assert!(p.folders.previous.join(format!("{WINDOW}.2.old")).exists());
        assert!(window.exists());
        assert!(!window.with_file_name(format!("{WINDOW}.1.old")).exists());
        for open in [&mut first, &mut second] {
            assert!(open.try_wait().unwrap().is_none(), "nobody has ended it");
            drop(open.stdin.take());
            open.wait().unwrap();
        }
        assert!(
            p.folders
                .hold(&p.windows, true, &["gone.exe".into()])
                .is_ok()
        );
    }

    #[test]
    fn what_a_setup_leaves_behind_does_not_come_back_with_the_programs() {
        for left in [
            "x.exe.1.old",
            "x.exe.PART",
            "is-5LN25X4HP9.tmp",
            "otcenter-guard-1.exe",
        ] {
            assert!(is_left(left), "{left}");
        }
        for program in [OWN, CARD, WINDOW, MARK, "LICENSE"] {
            assert!(!is_left(program), "{program}");
        }
    }

    #[test]
    fn only_the_copy_of_the_same_program_is_the_same() {
        let p = Plant::new();
        p.keep();
        let (own, copy) = (p.dir.path().join(OWN), p.folders.previous.join(OWN));
        assert!(is_copy_of(&copy, &own));
        assert!(!is_copy_of(&own, &own));
        p.bring("2");
        assert!(!is_copy_of(&copy, &own));
        assert!(!is_copy_of(&p.folders.previous.join("gone.exe"), &own));
    }

    #[test]
    fn a_database_of_a_newer_program_is_recognised() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("otcenter.db");
        let folders = Folders::of(&dir.path().join(OWN), Some(dir.path())).unwrap();
        assert!(folders.can_read(), "there is none yet");
        drop(Db::open(&path).unwrap());
        assert!(folders.can_read());
        // The service has another account, so nothing of ours stays beside its database.
        assert_eq!(names(dir.path()).unwrap(), ["otcenter.db"]);
        let db = Db::open(&path).unwrap();
        db.run_blocking(|c| {
            let now: i64 = c.query_row("PRAGMA user_version", [], |r| r.get(0))?;
            Ok(c.pragma_update(None, "user_version", now + 1)?)
        })
        .unwrap();
        // Also while it is open, with the newest pages in the -wal.
        assert!(!folders.can_read());
        drop(db);
        assert!(!folders.can_read());
        // Damaged: nothing is tried with it.
        fs::write(&path, "no database at all, but long enough to be looked at").unwrap();
        assert!(!folders.can_read());
    }
}
