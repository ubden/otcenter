//! Folders and names. What a device lists is not trusted: a name can only stand for a
//! file directly in the folder that was entered.

use otc_core::{ArtifactClass, DriverError, DriverResult};

use super::profile::{Brand, Folder, Profile};

/// How many levels below a folder of the table are looked at.
const DEPTH: usize = 3;
const LONGEST_NAME: usize = 200;
/// GOT2000 takes no longer path.
const LONGEST_ROOT: usize = 78;

/// A folder of the table where this device has it.
pub struct Place {
    pub path: String,
    pub folder: &'static Folder,
}

impl Place {
    /// Levels below this place, or `None` when the path lies somewhere else.
    pub fn depth_of(&self, path: &str) -> Option<usize> {
        if path == self.path {
            return Some(0);
        }
        let below = path.strip_prefix(&join(&self.path, ""))?;
        let is_open = self.folder.deep && below.split('/').all(is_plain);
        let depth = below.split('/').count();
        (is_open && depth <= DEPTH).then_some(depth)
    }
}

/// What a file is, or `None` when it must not be read.
pub fn class_of(places: &[Place], folder: &str, name: &str) -> Option<ArtifactClass> {
    let place = places.iter().find(|p| p.depth_of(folder).is_some())?;
    is_plain(name)
        .then(|| place.folder.class_of(name))
        .flatten()
}

pub fn join(folder: &str, name: &str) -> String {
    match folder.ends_with('/') {
        true => format!("{folder}{name}"),
        false => format!("{folder}/{name}"),
    }
}

/// A single name that stays inside its folder on the device and in the backup.
pub fn is_plain(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= LONGEST_NAME
        && !name.starts_with(' ')
        && !name.ends_with([' ', '.'])
        && !name.eq_ignore_ascii_case(".git")
        && !name
            .chars()
            .any(|c| c.is_control() || r#"/\:*?"<>|"#.contains(c))
}

/// `chosen` is the folder that a person named, where the family has room for one.
pub fn places(profile: &'static Profile, chosen: &str) -> DriverResult<Vec<Place>> {
    let mut places: Vec<Place> = (profile.folders.iter())
        .map(|folder| Place {
            path: folder.path.into(),
            folder,
        })
        .collect();
    let chosen = chosen.trim().replace('\\', "/");
    if chosen.is_empty() || !matches!(profile.brand, Brand::Omron | Brand::Got2000) {
        return Ok(places);
    }
    let path = match chosen.trim_end_matches('/') {
        drive if drive.ends_with(':') => format!("{drive}/"),
        path => path.to_owned(),
    };
    let below = match profile.brand {
        Brand::Omron => path.strip_prefix(profile.folders[0].path),
        _ => (path.split_once(':'))
            .filter(|(drive, _)| ["A", "B", "C", "E", "F", "G", "V"].contains(drive))
            .map(|(_, below)| below),
    };
    let is_below = |rest: &str| match rest.strip_prefix('/') {
        None | Some("") => matches!(rest, "" | "/"),
        Some(rest) => rest.split('/').all(is_plain) && rest.split('/').count() <= DEPTH,
    };
    if path.len() > LONGEST_ROOT || !below.is_some_and(is_below) {
        return Err(DriverError::Precondition(match profile.brand {
            Brand::Omron => "option folder: only the card is open, such as /MEMCARD1/backup".into(),
            _ => "option folder: a drive A, B, C, E, F, G or V is needed, such as A:/snapshot"
                .to_owned(),
        }));
    }
    places[0].path = path;
    Ok(places)
}

#[cfg(test)]
mod tests {
    use super::{
        super::profile::{DOP100, GOT2000, OMRON, SCHNEIDER, WEINTEK},
        *,
    };

    fn root(profile: &'static Profile, chosen: &str) -> Option<String> {
        places(profile, chosen).ok().map(|p| p[0].path.clone())
    }

    #[test]
    fn only_the_card_and_the_drives_can_be_named() {
        let omron = |chosen| root(&OMRON, chosen);
        assert_eq!(omron("").as_deref(), Some("/MEMCARD1"));
        assert_eq!(omron("/MEMCARD1/").as_deref(), Some("/MEMCARD1"));
        assert_eq!(omron("/MEMCARD1/a/b").as_deref(), Some("/MEMCARD1/a/b"));
        for wrong in ["/", "/usr", "MEMCARD1", "/MEMCARD12", "/MEMCARD1/../usr"] {
            assert_eq!(omron(wrong), None, "{wrong}");
        }
        let got = |chosen| root(&GOT2000, chosen);
        assert_eq!(got("").as_deref(), Some("A:/"));
        assert_eq!(got(r"B:\").as_deref(), Some("B:/"));
        assert_eq!(got(r"E:\snapshot\").as_deref(), Some("E:/snapshot"));
        for wrong in ["D:/", "A", "snapshot", "A:snapshot", "A:/..", "A:/a//b"] {
            assert_eq!(got(wrong), None, "{wrong}");
        }
        assert_eq!(got(&format!("A:/{}", "x".repeat(76))), None);
        // The others have fixed folders, whatever is entered.
        assert_eq!(root(&DOP100, "/usr").as_deref(), Some("/"));
    }

    #[test]
    fn a_path_outside_the_table_has_no_class() {
        let class = |profile, folder: &str, name: &str| {
            class_of(&places(profile, "").unwrap(), folder, name).is_some()
        };
        assert!(class(&SCHNEIDER, "/usr/App", "application.APP"));
        assert!(class(&SCHNEIDER, "/usr/Log/a/b/c", "x.log"));
        assert!(class(&SCHNEIDER, "/usr/Syslog", "LoggerFile_01.mel"));
        assert!(class(&WEINTEK, "/datalog/line 1", "20260101.dtl"));
        assert!(class(&DOP100, "/", "HISTORY.CSV"));
        for (folder, name) in [
            ("/usr/App", "Application.err"),
            ("/usr/App", "../pki/key.pem"),
            ("/usr/App/more", "Application.app"),
            ("/usr/App/", "Application.app"),
            ("/usr/Application", "Application.app"),
            ("/usr/Log/a/b/c/d", "x.log"),
            ("/usr/Log/..", "x.log"),
            ("/usr/Log/../pki", "x.log"),
            ("/usr/Log//a", "x.log"),
            ("/usr/Log", ".."),
            ("/usr/Log", "a\\b"),
            ("/usr/Log", "a\r\nDELE b"),
            ("/usr/pki", "Version.ini"),
            ("/sys", "Version.ini"),
            ("/", "Version.ini"),
        ] {
            assert!(!class(&SCHNEIDER, folder, name), "{folder} {name:?}");
        }
        assert!(!class(&GOT2000, "A:/", "log.G2L"));
        assert!(!class(&WEINTEK, "/recipe", "other.rcp"));
    }
}
