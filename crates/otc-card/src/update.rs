//! Starts the setup of a newer OTCenter for a server that has no rights to do that.
//!
//! Whoever has taken over the server could ask here as well, and this program may do everything
//! on the computer. So nothing that comes from the server is believed: the signature, the
//! version and every byte are checked here again. The setup is read with the rights of the
//! server, and only a copy is started that nobody but an administrator could reach.

use std::{
    ffi::OsStr,
    fs::{self, File},
    io::{self, Read, Write},
    os::windows::{ffi::OsStrExt, fs::OpenOptionsExt},
    path::{Path, PathBuf},
    process::Stdio,
    ptr::null_mut,
    sync::atomic::{AtomicBool, Ordering},
};

use base64::{Engine, prelude::BASE64_STANDARD};
use otc_service::{Held, home, make_for, owner, service_sid};
use otc_update::{Check, Key, Manifest, Setup, built_in};
use tokio::process::{Child, Command};
use windows_sys::Win32::Storage::FileSystem::{
    FILE_FLAG_OPEN_REPARSE_POINT, FILE_SHARE_READ, GetDiskFreeSpaceExW,
};

use crate::{
    request::{Refused, Release, not_a_link, plain},
    rights::Client,
};

/// Where the server puts what it has downloaded, in its data folder.
const DOWNLOADS: &str = "updates";
/// Stays free beside the setup: Windows unpacks it, and the earlier programs are kept.
const RESERVE: u64 = 512 << 20;
/// LocalSystem, as which the service runs.
const SYSTEM: &str = "S-1-5-18";
const ADMINISTRATORS: &str = "S-1-5-32-544";

/// Starts the setup. The second path is its log file.
pub type Start = Box<dyn Fn(&Path, &Path) -> io::Result<Child> + Send + Sync>;

/// How this program takes a newer OTCenter.
pub struct Updates {
    /// Only administrators get into this folder. The setup is started from there.
    pub folder: PathBuf,
    /// Of this program. Only a newer one is taken.
    pub version: String,
    pub keys: Vec<Key>,
    /// Tests stand in for it.
    pub start: Start,
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum Failed {
    #[error(transparent)]
    Release(#[from] otc_update::Refused),
    #[error(transparent)]
    Request(#[from] Refused),
    #[error("{} is not the setup in the data folder", .0.display())]
    Place(PathBuf),
    #[error("OTCenter {new} is not newer than {own}")]
    NotNewer { new: String, own: String },
    #[error("the folder {} cannot be used: {why}", at.display())]
    Folder { at: PathBuf, why: String },
    #[error("{needed} MB are needed for the setup, {free} MB are free")]
    NoRoom { needed: u64, free: u64 },
    #[error("nobody waits for the setup any more")]
    Stopped,
    #[error("{what}: {source}")]
    File {
        what: &'static str,
        source: io::Error,
    },
}

impl Failed {
    /// Stable word for OTCenter.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Release(refused) => refused.code(),
            Self::Request(refused) => refused.code(),
            Self::NoRoom { .. } => "update_no_room",
            Self::File { source, .. } if source.kind() == io::ErrorKind::StorageFull => {
                "update_no_room"
            }
            Self::Stopped => "stopped",
            Self::Place(_) | Self::NotNewer { .. } | Self::Folder { .. } => "helper_refused",
            Self::File { .. } => "helper_failed",
        }
    }

    fn file(what: &'static str) -> impl FnOnce(io::Error) -> Self {
        move |source| Self::File { what, source }
    }
}

/// A checked setup. Nobody can change it or put another one in its place while this lives.
pub(crate) struct Ready {
    pub program: PathBuf,
    pub log: PathBuf,
    _file: File,
    _folder: Held,
}

impl Updates {
    /// For the program that lies here. It has to be a place where only administrators can
    /// change something.
    pub fn beside(program: &Path) -> Option<Self> {
        Some(Self {
            folder: home(program)?.join("update"),
            version: env!("CARGO_PKG_VERSION").into(),
            keys: built_in(),
            start: Box::new(|program, log| command(program, log).spawn()),
        })
    }

    /// Looks at everything and copies the setup. `data` is the folder of the server and
    /// `client` has its rights. Ends early when `stop` becomes true.
    pub(crate) fn prepare(
        &self,
        release: &Release,
        data: &Path,
        client: &Client,
        stop: &AtomicBool,
    ) -> Result<Ready, Failed> {
        let manifest = BASE64_STANDARD.decode(&release.manifest);
        let manifest = manifest.map_err(|e| otc_update::Refused::Content(e.to_string()))?;
        let manifest = Manifest::open(&manifest, &release.signature, &self.keys)?;
        if !manifest.is_newer_than(&self.version) {
            return Err(Failed::NotNewer {
                new: manifest.version.to_string(),
                own: self.version.clone(),
            });
        }
        let setup = &manifest.setup;
        let file = data.join(DOWNLOADS).join(&setup.name);
        if plain(&release.file) != plain(&file) {
            return Err(Failed::Place(release.file.clone()));
        }
        let opened = client.lend(|| open(data, &file));
        let mut source = opened.map_err(Failed::file("taking the rights of the server"))??;

        let folder = self.empty_folder()?;
        has_room(setup.size, free(folder.path()))?;
        let program = folder.path().join(&setup.name);
        copy(&mut source, &program, setup, stop)?;
        // Once more, now that nobody can write to it any more: what was checked is started.
        let opening = File::options()
            .read(true)
            .share_mode(FILE_SHARE_READ)
            .open(&program);
        let mut copied = opening.map_err(Failed::file("opening the copy"))?;
        pass(&mut copied, setup, stop, |_| Ok(()))?;
        Ok(Ready {
            log: folder.path().join("setup.log"),
            program,
            _file: copied,
            _folder: folder,
        })
    }

    /// The folder for the setup, closed to everybody else and without anything in it: Windows
    /// looks for libraries beside a program, and the log must not follow a link.
    fn empty_folder(&self) -> Result<Held, Failed> {
        let refused = |why: String| Failed::Folder {
            at: self.folder.clone(),
            why,
        };
        let wrong = |e: io::Error| refused(e.to_string());
        make_for(&self.folder, SYSTEM).map_err(wrong)?;
        // From here on it stays where it is. A link is refused.
        let held = Held::open(&self.folder).map_err(wrong)?;
        // Whoever owns it could let himself in again at any time.
        let owner = owner(held.path()).map_err(wrong)?;
        if ![SYSTEM, ADMINISTRATORS, &service_sid("TrustedInstaller")].contains(&&*owner) {
            return Err(refused(format!("it belongs to {owner}")));
        }
        held.close_for(SYSTEM).map_err(wrong)?;
        clear(held.path()).map_err(wrong)?;
        Ok(held)
    }
}

fn command(program: &Path, log: &Path) -> Command {
    const DETACHED_PROCESS: u32 = 0x0000_0008;
    const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
    let folder = program.parent().unwrap_or(program);
    let mut command = Command::new(program);
    command
        .args(["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/UPDATE"])
        .arg(format!("/LOG={}", log.display()))
        .current_dir(folder)
        // Everybody may put files into the usual one of an older Windows.
        .env("TEMP", folder)
        .env("TMP", folder)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        // It ends this service and has to go on without it.
        .kill_on_drop(false)
        .creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
    command
}

/// To be called with the rights of the server. The file cannot be written while it is open.
fn open(data: &Path, file: &Path) -> Result<File, Failed> {
    for at in [data, &data.join(DOWNLOADS), file] {
        not_a_link(at)?;
    }
    let opened = File::options()
        .read(true)
        .share_mode(FILE_SHARE_READ)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(file)
        .map_err(Failed::file("opening the setup"))?;
    // Not a device, and not a link that has just been put there.
    let about = opened
        .metadata()
        .map_err(Failed::file("opening the setup"))?;
    match about.is_file() {
        true => Ok(opened),
        false => Err(Failed::Place(file.into())),
    }
}

fn copy(source: &mut File, program: &Path, setup: &Setup, stop: &AtomicBool) -> Result<(), Failed> {
    let copying = || Failed::file("copying the setup");
    let mut out = File::options()
        .write(true)
        .create_new(true)
        .share_mode(0)
        .open(program)
        .map_err(copying())?;
    pass(source, setup, stop, |piece| out.write_all(piece))?;
    out.sync_all().map_err(copying())
}

/// Reads not one byte more than the manifest promises, and compares the content with it.
fn pass(
    source: &mut impl Read,
    setup: &Setup,
    stop: &AtomicBool,
    mut keep: impl FnMut(&[u8]) -> io::Result<()>,
) -> Result<(), Failed> {
    let mut check = Check::new(setup);
    let mut piece = vec![0; 1 << 20];
    loop {
        if stop.load(Ordering::Relaxed) {
            return Err(Failed::Stopped);
        }
        match source.read(&mut piece) {
            Ok(0) => return Ok(check.finish()?),
            Ok(n) => {
                check.take(&piece[..n])?;
                keep(&piece[..n]).map_err(Failed::file("copying the setup"))?;
            }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(Failed::file("reading the setup")(e)),
        }
    }
}

/// Removes what is in a folder. Links go, and what they lead to stays.
fn clear(folder: &Path) -> io::Result<()> {
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let (path, kind) = (entry.path(), entry.file_type()?);
        if kind.is_dir() {
            fs::remove_dir_all(path)?;
        } else if kind.is_symlink() {
            fs::remove_dir(&path).or_else(|_| fs::remove_file(&path))?;
        } else {
            fs::remove_file(path)?;
        }
    }
    Ok(())
}

/// Bytes that are free on the disk of this folder, if Windows says so.
fn free(folder: &Path) -> Option<u64> {
    let name: Vec<u16> = OsStr::new(folder).encode_wide().chain([0]).collect();
    let mut free = 0;
    // SAFETY: the text ends with a zero, and the number is ours.
    let ok = unsafe { GetDiskFreeSpaceExW(name.as_ptr(), &mut free, null_mut(), null_mut()) };
    (ok != 0).then_some(free)
}

fn has_room(size: u64, free: Option<u64>) -> Result<(), Failed> {
    let needed = size + RESERVE;
    match free {
        Some(free) if free < needed => Err(Failed::NoRoom {
            needed: needed >> 20,
            free: free >> 20,
        }),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use sha2::{Digest, Sha256};

    use super::*;

    fn setup(content: &[u8]) -> Setup {
        Setup {
            name: "OTCenter-1.0.0-setup.exe".into(),
            size: content.len() as u64,
            sha256: Sha256::digest(content).into(),
        }
    }

    #[test]
    fn the_setup_runs_silently_beside_itself_and_writes_its_log_there() {
        let program = Path::new(r"C:\Program Files\OTCenter\update\OTCenter-1.0.0-setup.exe");
        let log = program.with_file_name("setup.log");
        let command = command(program, &log);
        let command = command.as_std();
        assert_eq!(command.get_program(), program);
        assert_eq!(command.get_current_dir(), program.parent());
        for (_, value) in command.get_envs() {
            assert_eq!(value.map(Path::new), program.parent());
        }
        assert_eq!(command.get_envs().count(), 2);
        let words: Vec<_> = command.get_args().map(|a| a.to_str().unwrap()).collect();
        assert_eq!(
            words,
            [
                "/VERYSILENT",
                "/SUPPRESSMSGBOXES",
                "/NORESTART",
                "/UPDATE",
                r"/LOG=C:\Program Files\OTCenter\update\setup.log",
            ]
        );
    }

    #[test]
    fn it_belongs_beside_the_program_and_knows_its_version() {
        let program = Path::new(r"C:\Program Files\OTCenter\otcenter-card.exe");
        let updates = Updates::beside(program).unwrap();
        assert_eq!(
            updates.folder,
            Path::new(r"C:\Program Files\OTCenter\update")
        );
        assert_eq!(updates.version, env!("CARGO_PKG_VERSION"));
        assert_eq!(updates.keys, built_in());
        // After an update that was cut off this service runs as the copy from before it.
        let kept = Path::new(r"C:\Program Files\OTCenter\previous\otcenter-card.exe");
        assert_eq!(Updates::beside(kept).unwrap().folder, updates.folder);
    }

    #[test]
    fn an_endless_file_fills_no_disk() {
        let mut kept = 0;
        let stop = AtomicBool::new(false);
        let done = pass(&mut io::repeat(0), &setup(&[0; 3 << 20]), &stop, |piece| {
            kept += piece.len();
            Ok(())
        });
        assert_eq!(done.unwrap_err().code(), "update_file");
        assert!(kept <= 3 << 20);
    }

    #[test]
    fn nothing_goes_on_when_nobody_waits_any_more() {
        let done = pass(&mut &b"x"[..], &setup(b"x"), &AtomicBool::new(true), |_| {
            panic!("nothing may be written")
        });
        assert_eq!(done.unwrap_err().code(), "stopped");
    }

    #[test]
    fn a_full_disk_has_a_word_of_its_own() {
        assert!(has_room(1, None).is_ok());
        assert!(has_room(1, Some(RESERVE + 1)).is_ok());
        let e = has_room(1, Some(RESERVE)).unwrap_err();
        assert_eq!(e.code(), "update_no_room");
        let stop = AtomicBool::new(false);
        let full = |_: &[u8]| Err(io::ErrorKind::StorageFull.into());
        let e = pass(&mut &b"x"[..], &setup(b"x"), &stop, full).unwrap_err();
        assert_eq!(e.code(), "update_no_room");
        assert!(free(&std::env::temp_dir()).unwrap() > 0);
    }

    #[test]
    fn clearing_a_folder_leaves_what_links_lead_to() {
        let dir = tempfile::tempdir().unwrap();
        let (folder, other) = (dir.path().join("update"), dir.path().join("other"));
        fs::create_dir_all(folder.join("sub")).unwrap();
        fs::create_dir(&other).unwrap();
        for file in [
            other.join("x"),
            folder.join("version.dll"),
            folder.join("sub/y"),
        ] {
            fs::write(file, "x").unwrap();
        }
        let made = std::process::Command::new("cmd")
            .args(["/c", "mklink", "/J"])
            .args([&folder.join("link"), &other])
            .output();
        assert!(made.unwrap().status.success());
        clear(&folder).unwrap();
        assert_eq!(fs::read_dir(&folder).unwrap().count(), 0);
        assert!(other.join("x").exists());
    }
}
