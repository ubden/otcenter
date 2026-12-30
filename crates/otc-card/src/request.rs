//! What OTCenter can ask of the service, and the command line that work with cards becomes.
//!
//! The service has all rights on this computer and whoever asks has few, so nothing of a
//! request is handed on as it came: numbers are numbers, and every path is put together again
//! out of the folder that was fixed at the installation and names of letters and digits.

use std::{
    ffi::OsString,
    fs,
    path::{Component, Path, PathBuf},
};

use serde::{Deserialize, Serialize};

/// The first line that a client sends.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    /// The folders the client works with; they have to be the ones of the service.
    pub data: PathBuf,
    pub backups: PathBuf,
    pub ask: Ask,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Ask {
    List {},
    Show {
        disk: u32,
    },
    Read {
        disk: u32,
        image: PathBuf,
    },
    Write {
        disk: u32,
        image: PathBuf,
        token: String,
        /// Where the present content goes; `null` when it may be lost.
        save: Option<PathBuf>,
    },
    /// Start the setup of a newer OTCenter.
    Update(Release),
}

/// A release as the server has it from the internet. Nothing of it is believed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Release {
    /// Byte for byte as it was signed, in base64.
    pub manifest: String,
    /// In base64 as well.
    pub signature: String,
    /// The setup, in `updates` in the data folder.
    pub file: PathBuf,
}

/// Why a request is not carried out.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Refused {
    #[error("the card service was installed for the backup folder {0}")]
    Folder(String),
    #[error("not an image in the backup folder: {0}")]
    Path(String),
    #[error("{0} is a link to another place")]
    Link(String),
    #[error("the token is none")]
    Token,
    #[error("the request makes no sense: {0}")]
    Nonsense(String),
}

impl Refused {
    /// Stable word for OTCenter, like that of a `CardError`.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Folder(_) => "helper_folder",
            _ => "helper_refused",
        }
    }
}

/// Fixed when the service is installed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Folders {
    pub data: PathBuf,
    pub backups: PathBuf,
    /// Leaves the disks of this computer alone, for tests.
    pub trial_only: bool,
}

impl Ask {
    /// Work that takes long and is noted by OTCenter. It is told to stop and never killed at
    /// once; a question is simply dropped.
    pub fn is_work(&self) -> bool {
        matches!(self, Self::Read { .. } | Self::Write { .. })
    }

    pub fn changes_card(&self) -> bool {
        matches!(self, Self::Write { .. })
    }
}

impl Folders {
    fn other_folder(&self) -> Refused {
        Refused::Folder(self.backups.display().to_string())
    }

    /// Only the server that this service was installed for is served.
    pub(crate) fn check_data(&self, theirs: &Path) -> Result<(), Refused> {
        match plain(theirs) == plain(&self.data) {
            true => Ok(()),
            false => Err(self.other_folder()),
        }
    }

    /// The command line for `otcenter-card`, the same that OTCenter uses without this service.
    pub fn arguments(&self, request: &Request) -> Result<Vec<OsString>, Refused> {
        self.check_data(&request.data)?;
        if plain(&request.backups) != plain(&self.backups) {
            return Err(self.other_folder());
        }
        let mut args: Vec<OsString> = vec![];
        if self.trial_only {
            args.push("--trial-only".into());
        }
        for card in self.trial_cards() {
            args.extend(["--trial-card".into(), card.into()]);
        }
        if request.ask.is_work() {
            let lock = self.data.join("card.lock");
            args.extend(["--watch-input".into(), "--lock".into(), lock.into()]);
        }
        match &request.ask {
            Ask::List {} => args.push("list".into()),
            Ask::Show { disk } => args.extend(["show".into(), disk.to_string().into()]),
            Ask::Read { disk, image } => {
                let image = self.image(image, "part")?;
                args.extend(["read".into(), disk.to_string().into(), image.into()]);
            }
            Ask::Write {
                disk,
                image,
                token,
                save,
            } => {
                let image = self.image(image, "img")?;
                if token.len() != 64 || !token.bytes().all(|b| b.is_ascii_hexdigit()) {
                    return Err(Refused::Token);
                }
                args.extend(["write".into(), disk.to_string().into(), image.into()]);
                args.extend(["--token".into(), token.into()]);
                match save {
                    Some(path) => {
                        let path = self.image(path, "part")?;
                        args.extend(["--save-current".into(), path.into()]);
                    }
                    None => args.push("--discard-current".into()),
                }
            }
            Ask::Update(_) => return Err(Refused::Nonsense("an update is no card".into())),
        }
        Ok(args)
    }

    /// `<backups>/images/<device>/<image>.<ending>`, made again out of its two names.
    fn image(&self, path: &Path, ending: &str) -> Result<PathBuf, Refused> {
        let refused = || Refused::Path(path.display().to_string());
        let base = self.backups.components().count();
        let mut parts = path.components();
        let above: PathBuf = parts.by_ref().take(base).collect();
        let names: Vec<_> = parts
            .map(|part| match part {
                Component::Normal(name) => name.to_str(),
                _ => None,
            })
            .collect::<Option<_>>()
            .ok_or_else(refused)?;
        let [images, device, file] = names[..] else {
            return Err(refused());
        };
        let id = file
            .strip_suffix(ending)
            .and_then(|name| name.strip_suffix('.'));
        let id = id.ok_or_else(refused)?;
        let is_id =
            |name: &str| !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric());
        if plain(&above) != plain(&self.backups)
            || images != "images"
            || !is_id(device)
            || !is_id(id)
        {
            return Err(refused());
        }
        let mut made = self.backups.clone();
        not_a_link(&made)?;
        for name in ["images", device, &format!("{id}.{ending}")] {
            made.push(name);
            not_a_link(&made)?;
        }
        Ok(made)
    }

    /// The trial cards of OTCenter, found and ordered as OTCenter does it.
    fn trial_cards(&self) -> Vec<PathBuf> {
        let folder = self.data.join("trial-cards");
        if not_a_link(&folder).is_err() {
            return vec![];
        }
        let mut cards: Vec<_> = fs::read_dir(folder)
            .into_iter()
            .flatten()
            .filter_map(|e| Some(e.ok()?.path()))
            .filter(|p| p.extension().is_some_and(|e| e == "card") && not_a_link(p).is_ok())
            .collect();
        cards.sort();
        cards
    }
}

/// For comparing: Windows does not tell large letters from small ones.
pub(crate) fn plain(path: &Path) -> PathBuf {
    let text = path.to_string_lossy();
    match cfg!(windows) {
        true => PathBuf::from(text.trim_start_matches(r"\\?\").to_lowercase()),
        false => path.into(),
    }
}

/// Symbolic links and junctions lead out of the folder. What is not there is no link.
pub(crate) fn not_a_link(path: &Path) -> Result<(), Refused> {
    match fs::symlink_metadata(path) {
        Ok(about) if about.file_type().is_symlink() => {
            Err(Refused::Link(path.display().to_string()))
        }
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(ask: &str) -> Result<Request, serde_json::Error> {
        serde_json::from_str(&format!(r#"{{"data":"d","backups":"b","ask":{ask}}}"#))
    }

    #[test]
    fn there_are_five_requests_and_no_other_options() {
        let token = "ab".repeat(32);
        for good in [
            r#"{"list":{}}"#,
            r#"{"show":{"disk":3}}"#,
            r#"{"read":{"disk":3,"image":"x"}}"#,
            &format!(r#"{{"write":{{"disk":3,"image":"x","token":"{token}","save":null}}}}"#),
            r#"{"update":{"manifest":"e30=","signature":"AA==","file":"x"}}"#,
        ] {
            assert!(parse(good).is_ok(), "{good}");
        }
        for bad in [
            r#""list""#,
            r#"{"list":{"trial_card":"x"}}"#,
            r#"{"list":{"allow_virtual":true}}"#,
            r#"{"show":{"disk":"3 --allow-virtual"}}"#,
            r#"{"show":{"disk":-1}}"#,
            r#"{"show":{}}"#,
            r#"{"read":{"disk":3,"image":"x","lock":"y"}}"#,
            r#"{"list":{},"show":{"disk":3}}"#,
            r#"{"inspect":{"image":"x"}}"#,
            r#"{"make_trial":{"card":"x"}}"#,
            r#"{"format":{"disk":3}}"#,
            r#"{"update":{"manifest":"e30=","signature":"AA=="}}"#,
            r#"{"update":{"manifest":"e30=","signature":"AA==","file":"x","version":"9.9.9"}}"#,
            r#"["list"]"#,
        ] {
            assert!(parse(bad).is_err(), "{bad}");
        }
        let more = r#"{"data":"d","backups":"b","ask":{"list":{}},"program":"calc"}"#;
        assert!(serde_json::from_str::<Request>(more).is_err());
    }

    struct Bench {
        _dir: tempfile::TempDir,
        folders: Folders,
    }

    impl Bench {
        fn new() -> Self {
            let dir = tempfile::tempdir().unwrap();
            let folders = Folders {
                data: dir.path().join("data"),
                backups: dir.path().join("backups"),
                trial_only: false,
            };
            fs::create_dir_all(folders.backups.join("images/d1")).unwrap();
            fs::create_dir_all(folders.data.join("trial-cards")).unwrap();
            Self { _dir: dir, folders }
        }

        fn line(&self, ask: Ask) -> Result<Vec<String>, Refused> {
            let request = Request {
                data: self.folders.data.clone(),
                backups: self.folders.backups.clone(),
                ask,
            };
            let args = self.folders.arguments(&request)?;
            Ok(args.into_iter().map(|a| a.into_string().unwrap()).collect())
        }

        fn read(&self, image: impl Into<PathBuf>) -> Result<Vec<String>, Refused> {
            let image = image.into();
            self.line(Ask::Read { disk: 3, image })
        }
    }

    #[test]
    fn the_command_line_is_the_one_of_the_server() {
        let b = Bench::new();
        let (data, images) = (&b.folders.data, b.folders.backups.join("images"));
        let text = |p: PathBuf| p.to_str().unwrap().to_owned();
        assert_eq!(b.line(Ask::List {}).unwrap(), ["list"]);
        assert_eq!(b.line(Ask::Show { disk: 3 }).unwrap(), ["show", "3"]);
        let (lock, part) = (
            text(data.join("card.lock")),
            text(images.join("d1").join("a.part")),
        );
        assert_eq!(
            b.read(&part).unwrap(),
            ["--watch-input", "--lock", &lock, "read", "3", &part]
        );
        let token = "aB".repeat(32);
        let write = |save: Option<PathBuf>, token: &str| {
            b.line(Ask::Write {
                disk: 3,
                image: images.join("d1/i1.img"),
                token: token.into(),
                save,
            })
        };
        let image = text(images.join("d1").join("i1.img"));
        assert_eq!(
            write(Some(part.clone().into()), &token).unwrap()[3..],
            [
                "write",
                "3",
                &image,
                "--token",
                &token,
                "--save-current",
                &part
            ]
        );
        let lost = write(None, &token).unwrap();
        assert_eq!(lost.last().unwrap(), "--discard-current");
        assert_eq!(write(None, "--discard-current"), Err(Refused::Token));
        // What is saved never takes the place of a finished image.
        assert!(write(Some(image.into()), &token).is_err());

        // Trial cards come from the folder and never from the request.
        for name in ["b.card", "a.card", "c.txt"] {
            fs::write(data.join("trial-cards").join(name), "x").unwrap();
        }
        let trial = |name: &str| text(data.join("trial-cards").join(name));
        assert_eq!(
            b.line(Ask::List {}).unwrap(),
            [
                "--trial-card",
                &trial("a.card"),
                "--trial-card",
                &trial("b.card"),
                "list"
            ]
        );
    }

    #[test]
    fn nothing_leads_out_of_the_backup_folder() {
        let b = Bench::new();
        let base = &b.folders.backups;
        assert!(b.read(base.join("images/d1/a.part")).is_ok());
        for bad in [
            "a.part",
            "images/a.part",
            "images/d1/a.img",
            "images/d1/a.part.json",
            "images/d1/.part",
            "images/d1/part",
            "images/d1/x/a.part",
            "images/d1/../../../a.part",
            "images/../images/d1/a.part",
            "images/../a.part",
            "objects/d1/a.part",
            "images/d1/a.part:hidden.part",
            "images/d1/a b.part",
            "images/d1/ä.part",
        ] {
            let refused = b.read(base.join(bad));
            assert!(matches!(refused, Err(Refused::Path(_))), "{bad}");
        }
        for bad in [
            "",
            "images/d1/a.part",
            r"C:\Windows\images\d1\a.part",
            r"\\server\share\images\d1\a.part",
            r"\\.\PhysicalDrive0",
        ] {
            assert!(matches!(b.read(bad), Err(Refused::Path(_))), "{bad}");
        }
    }

    #[test]
    fn a_server_with_other_folders_is_refused() {
        let b = Bench::new();
        let mut request = Request {
            data: b.folders.data.clone(),
            backups: b.folders.backups.join("more"),
            ask: Ask::List {},
        };
        let e = b.folders.arguments(&request).unwrap_err();
        assert_eq!(e.code(), "helper_folder");
        assert!(e.to_string().ends_with("backups"), "{e}");
        request.backups = b.folders.backups.clone();
        request.data = "C:/other".into();
        assert!(b.folders.arguments(&request).is_err());
        if cfg!(windows) {
            request.data = b.folders.data.to_str().unwrap().to_uppercase().into();
            assert!(b.folders.arguments(&request).is_ok());
        }
    }

    #[test]
    #[cfg(windows)]
    fn a_junction_is_refused() {
        let b = Bench::new();
        let images = b.folders.backups.join("images");
        let other = b.folders.data.join("other");
        fs::create_dir_all(&other).unwrap();
        let link = |at: &Path| {
            let made = std::process::Command::new("cmd")
                .args(["/c", "mklink", "/J"])
                .args([at, &other])
                .output();
            assert!(made.unwrap().status.success());
        };
        link(&images.join("d2"));
        let e = b.read(images.join("d2/a.part")).unwrap_err();
        assert!(matches!(e, Refused::Link(_)), "{e}");
        assert_eq!(e.code(), "helper_refused");
        fs::remove_dir_all(&images).unwrap();
        link(&images);
        assert!(matches!(
            b.read(images.join("d1/a.part")),
            Err(Refused::Link(_))
        ));
        fs::remove_dir(b.folders.data.join("trial-cards")).unwrap();
        fs::write(other.join("x.card"), "x").unwrap();
        link(&b.folders.data.join("trial-cards"));
        assert_eq!(b.line(Ask::List {}).unwrap(), ["list"]);
    }
}
