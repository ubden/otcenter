//! The allow-list, applied to the finished bytes just before they leave.
//!
//! The verb alone would not do. A name with a line break in it carries a second command,
//! `RETR` can reach the keys of the device, and a password must not go out before the
//! connection is encrypted. So verb, argument and the state of the session have to fit.
//! See section 5.1 of the protocol note.
//!
//! `STOR` and `DELE` have a gate of their own. They need a [`Goal`], which only the guided
//! restore can make, and even then they reach nothing but the files of the application.

use std::{collections::BTreeSet, sync::Arc};

use otc_core::{DriverError, DriverResult, MaintenancePermit};

use super::{
    place::{Place, class_of, join},
    profile::{BOOT, BOOT_CHECK, WRITABLE},
};
use crate::boards::text::clean;

const LONGEST_LINE: usize = 512;

/// How far the protection of the connection has come.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Shield {
    Wanted,
    Encrypted,
    Announced,
    /// Commands and files are encrypted, or a person chose to do without it.
    Settled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Login {
    Nobody,
    Named,
    /// The password is out. It is sent once.
    Asked,
    Done,
}

/// The files that this one restore replaces.
#[derive(Debug, Clone)]
pub struct Goal(Arc<BTreeSet<String>>);

impl Goal {
    pub fn of(_: &MaintenancePermit, paths: impl IntoIterator<Item = String>) -> Self {
        Self(Arc::new(paths.into_iter().collect()))
    }

    fn has(&self, folder: &str, name: &str) -> bool {
        WRITABLE.contains(&(folder, name)) && self.0.contains(&join(folder, name))
    }
}

/// What the device has agreed to in this session.
#[derive(Debug)]
pub struct Stage {
    pub shield: Shield,
    pub login: Login,
    /// A GOT2000 starts every session in its writing mode. `None`: no such panel.
    pub reads_only: Option<bool>,
    pub binary: bool,
    pub folder: Option<String>,
    /// The one argument `PORT` may have: where this computer listens.
    pub own_port: Option<String>,
    /// `None` in every session that monitors or makes a backup.
    pub goal: Option<Goal>,
}

pub fn check(frame: &[u8], stage: &Stage, places: &[Place]) -> DriverResult<()> {
    let line = frame
        .strip_suffix(b"\r\n")
        .and_then(|line| str::from_utf8(line).ok())
        .filter(|line| frame.len() <= LONGEST_LINE && !line.chars().any(char::is_control));
    let (verb, argument) = match line.map(|line| line.split_once(' ').ok_or(line)) {
        Some(Ok((verb, argument))) => (verb, Some(argument)),
        Some(Err(verb)) => (verb, None),
        None => return Err(DriverError::Blocked("FTP line of a wrong form".into())),
    };
    if only_reads(verb, argument, stage, places) || restores(verb, argument, stage) {
        return Ok(());
    }
    // Never the argument, which can be a password.
    Err(DriverError::Blocked(format!("FTP {}", clean(verb, 8))))
}

fn only_reads(verb: &str, argument: Option<&str>, stage: &Stage, places: &[Place]) -> bool {
    let is_in = stage.login == Login::Done;
    let may_read = |name: &str| {
        let folder = stage.folder.as_deref();
        is_in
            && stage.binary
            && stage.reads_only != Some(false)
            && folder.is_some_and(|folder| class_of(places, folder, name).is_some())
    };
    match (verb, argument) {
        ("QUIT", None) => true,
        ("AUTH", Some("TLS")) => stage.shield == Shield::Wanted,
        ("PBSZ", Some("0")) => stage.shield == Shield::Encrypted,
        ("PROT", Some("P")) => stage.shield == Shield::Announced,
        ("USER", Some(name)) => {
            stage.shield == Shield::Settled && stage.login == Login::Nobody && !name.is_empty()
        }
        ("PASS", Some(word)) => stage.login == Login::Named && !word.is_empty(),
        ("gtrd", None) => is_in && stage.reads_only == Some(false),
        ("TYPE", Some("I")) | ("PASV", None) => is_in,
        ("PORT", Some(own)) => is_in && stage.own_port.as_deref() == Some(own),
        ("CWD", Some(path)) => is_in && places.iter().any(|p| p.depth_of(path).is_some()),
        // Without a folder of ours the device would list another one.
        ("LIST" | "NLST", None) => is_in && stage.folder.is_some(),
        ("SIZE" | "RETR", Some(name)) => may_read(name),
        _ => false,
    }
}

fn restores(verb: &str, argument: Option<&str>, stage: &Stage) -> bool {
    let (Some(goal), Some(folder), Some(name)) = (&stage.goal, &stage.folder, argument) else {
        return false;
    };
    let may_change = stage.login == Login::Done
        && stage.binary
        && stage.reads_only.is_none()
        && goal.has(folder, name);
    match verb {
        "STOR" => may_change,
        // The application itself is only ever replaced.
        "DELE" => may_change && ![BOOT, BOOT_CHECK].contains(&name),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::{
        super::{
            place::places,
            profile::{APPLICATION, GOT2000, SCHNEIDER},
        },
        *,
    };

    #[test]
    fn a_file_is_replaced_only_by_its_restore() {
        let gates = otc_core::PermitGates {
            job_id: "j".into(),
            device_id: "d".into(),
            typed_name_matches: true,
            safety_acknowledged: true,
            current_state_saved: true,
            identity_matches: true,
            no_safety_program: true,
        };
        let permit = MaintenancePermit::issue(gates).unwrap();
        let places = places(&SCHNEIDER, "").unwrap();
        let mut stage = Stage {
            shield: Shield::Settled,
            login: Login::Done,
            reads_only: None,
            binary: true,
            folder: Some(APPLICATION.into()),
            own_port: None,
            goal: None,
        };
        let is_open = |line: &str, stage: &Stage| {
            check(format!("{line}\r\n").as_bytes(), stage, &places).is_ok()
        };
        assert!(!is_open("STOR Application.app", &stage), "without a permit");
        let paths = [
            "/usr/App/Application.app",
            "/usr/App/Archive.prj",
            "/usr/pki/own.key",
        ];
        stage.goal = Some(Goal::of(&permit, paths.map(String::from)));
        assert!(is_open("STOR Application.app", &stage));
        assert!(is_open("STOR Archive.prj", &stage));
        assert!(is_open("DELE Archive.prj", &stage));
        for line in [
            "DELE Application.app",
            "STOR Application.crc",
            "STOR ../pki/own.key",
            "STOR /usr/App/Application.app",
            "STOR",
            "APPE Application.app",
            "RNFR Archive.prj",
            "SITE REBOOT",
        ] {
            assert!(!is_open(line, &stage), "{line}");
        }
        for folder in ["/usr/pki", "/usr/Cfg", "/"] {
            stage.folder = Some(folder.into());
            assert!(!is_open("STOR own.key", &stage), "{folder}");
            assert!(!is_open("STOR Application.app", &stage), "{folder}");
        }
        stage.folder = Some(APPLICATION.into());
        stage.binary = false;
        assert!(!is_open("STOR Application.app", &stage), "text mode");
    }

    const LINES: [&str; 15] = [
        "AUTH TLS",
        "PBSZ 0",
        "PROT P",
        "USER otc-oku",
        "PASS x",
        "gtrd",
        "TYPE I",
        "CWD A:/snapshot",
        "PASV",
        "PORT 127,0,0,1,4,1",
        "LIST",
        "NLST",
        "SIZE 1.bmp",
        "RETR 1.bmp",
        "QUIT",
    ];

    #[test]
    fn each_line_has_its_time() {
        let places = places(&GOT2000, "").unwrap();
        let open = |stage: &Stage| -> Vec<&str> {
            let is_open = |line: &&str| check(format!("{line}\r\n").as_bytes(), stage, &places);
            let lines = LINES.into_iter().filter(|line| is_open(line).is_ok());
            lines.filter(|line| *line != "QUIT").collect()
        };
        let mut stage = Stage {
            shield: Shield::Wanted,
            login: Login::Nobody,
            reads_only: Some(false),
            binary: false,
            folder: None,
            own_port: None,
            goal: None,
        };
        assert_eq!(open(&stage), ["AUTH TLS"]);
        stage.shield = Shield::Encrypted;
        assert_eq!(open(&stage), ["PBSZ 0"]);
        stage.shield = Shield::Announced;
        assert_eq!(open(&stage), ["PROT P"]);
        stage.shield = Shield::Settled;
        assert_eq!(open(&stage), ["USER otc-oku"]);
        stage.login = Login::Named;
        assert_eq!(open(&stage), ["PASS x"]);
        stage.login = Login::Asked;
        assert_eq!(open(&stage), [""; 0], "the password goes out once");
        stage.login = Login::Done;
        let ready = ["gtrd", "TYPE I", "CWD A:/snapshot", "PASV"];
        assert_eq!(open(&stage), ready);
        stage.folder = Some("A:/snapshot".into());
        assert_eq!(open(&stage)[4..], ["LIST", "NLST"]);
        stage.binary = true;
        assert_eq!(open(&stage)[4..], ["LIST", "NLST"], "still in writing mode");
        stage.reads_only = Some(true);
        let reading = ["LIST", "NLST", "SIZE 1.bmp", "RETR 1.bmp"];
        assert_eq!(open(&stage)[3..], reading);
        stage.binary = false;
        assert_eq!(open(&stage)[3..], reading[..2], "text mode spoils files");
        stage.own_port = Some("127,0,0,1,4,1".into());
        assert_eq!(open(&stage)[3], "PORT 127,0,0,1,4,1");
    }
}
