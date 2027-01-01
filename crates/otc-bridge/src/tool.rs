//! Programs of the makers that the owner of this computer has set up for OTCenter.
//!
//! Some controllers give their program only to the software of their maker. OTCenter can ask
//! for that software here, but only by the name of an entry in the settings of this bridge:
//! what is started and with which arguments is written on this computer and nowhere else.
//! A value from the server fills a place inside one argument. No command line is put together
//! as text and no shell reads it.

use std::{collections::BTreeMap, io, path::Path, path::PathBuf, process::Stdio, time::Duration};

use otc_core::{
    ErrorKind,
    bridge::{Purpose, RunFailure, ToolOffer},
};
use serde::{Deserialize, Serialize};
use tokio::{
    io::{AsyncBufReadExt, AsyncRead, BufReader},
    process::{Child, Command},
    sync::{mpsc, watch},
};

use crate::Result;

/// Places in the arguments and what stands there.
pub const PLACES: [(&str, &str); 6] = [
    (
        "folder",
        "empty folder for the result, or the files to load",
    ),
    ("project", "the project folder or file, only for `export`"),
    ("address", "IP address or name of the device"),
    ("port", "its port, if one is set in OTCenter"),
    ("name", "name of the device in OTCenter"),
    ("extra", "what the form of the device says, such as a slot"),
];

/// How a program says why it could not do its work. Everything else is a plain failure. A
/// program that loads says one of these only while it has not written anything.
const PROTECTED: i32 = 3;
const NO_ANSWER: i32 = 4;
const REFUSED: i32 = 5;
const NOTHING_DONE: i32 = 6;

const LONGEST: u32 = 12 * 60;
const MAX_VALUE: usize = 200;
/// Of what it wrote, only so much of a line is told.
const MAX_LINE: usize = 300;

/// How long a program may take when its owner does not say it.
pub fn usual_minutes(purpose: Purpose) -> u32 {
    match purpose {
        // Several hundred gigabytes at the speed of a disk.
        Purpose::Image => 6 * 60,
        _ => 30,
    }
}

fn half_an_hour() -> u32 {
    30
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tool {
    pub name: String,
    pub purpose: Purpose,
    pub program: PathBuf,
    #[serde(default)]
    pub arguments: Vec<String>,
    #[serde(default = "half_an_hour")]
    pub minutes: u32,
    /// Where its empty folder is made; without it in the folder for temporary files. An image
    /// of a disk needs room on another disk.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folder: Option<PathBuf>,
}

/// Everything between `{` and `}` in an argument.
fn places(argument: &str) -> impl Iterator<Item = &str> {
    argument
        .split('{')
        .skip(1)
        .filter_map(|rest| rest.split_once('}').map(|(place, _)| place))
}

impl Tool {
    /// Looks for what would only come out at night, when the program is needed.
    pub fn check(&self) -> Result<()> {
        if self.name.trim().is_empty() || self.name.chars().count() > 60 {
            return Err("the name needs 1 to 60 characters".into());
        }
        if self.minutes == 0 || self.minutes > LONGEST {
            return Err(format!("the time must be 1 to {LONGEST} minutes").into());
        }
        if !self.program.is_absolute() || !self.program.is_file() {
            return Err(format!(
                "{} is not the full path of a program",
                self.program.display()
            )
            .into());
        }
        if let Some(folder) = &self.folder
            && !(folder.is_absolute() && folder.is_dir())
        {
            return Err(format!("{} is not the full path of a folder", folder.display()).into());
        }
        let used: Vec<&str> = self.arguments.iter().flat_map(|a| places(a)).collect();
        for place in &used {
            if !PLACES.iter().any(|(known, _)| known == place) {
                let all = PLACES.map(|(p, _)| format!("{{{p}}}")).join(", ");
                return Err(format!("{{{place}}} is not known; there are {all}").into());
            }
            if *place == "project" && self.purpose != Purpose::Export {
                return Err("{project} exists only for a program that exports".into());
            }
        }
        Ok(())
    }

    /// Whether anything in its arguments is replaced. A shell can have eaten the braces.
    pub fn has_places(&self) -> bool {
        self.arguments.iter().any(|a| places(a).next().is_some())
    }

    pub fn offer(&self) -> ToolOffer {
        ToolOffer {
            name: self.name.clone(),
            purpose: self.purpose,
            minutes: self.minutes,
        }
    }

    /// The arguments with their values.
    fn filled(
        &self,
        values: &BTreeMap<String, String>,
    ) -> std::result::Result<Vec<String>, String> {
        let mut out = Vec::with_capacity(self.arguments.len());
        for argument in &self.arguments {
            let mut text = String::new();
            let mut rest = argument.as_str();
            while let Some((before, after)) = rest.split_once('{') {
                text.push_str(before);
                let Some((place, after)) = after.split_once('}') else {
                    text.push('{');
                    rest = after;
                    continue;
                };
                let value = values.get(place).filter(|v| !v.is_empty());
                text.push_str(value.ok_or_else(|| format!("no value for {{{place}}}"))?);
                rest = after;
            }
            text.push_str(rest);
            out.push(text);
        }
        Ok(out)
    }
}

/// Whether a value that came from the server may stand in an argument. A script may still
/// hand its arguments to a shell, so everything goes that means something there, and a value
/// must not look like a switch. It may stand in a path, such as `D:\Projects\{extra}.stu`, and
/// must not lead out of the folder that the owner has written before it.
pub fn is_plain(value: &str) -> bool {
    let leads_away = |part: &str| part.contains('.') && part.trim_matches(['.', ' ']).is_empty();
    value.len() <= MAX_VALUE
        && !value.starts_with(['-', '/', ' '])
        && !value.split('/').any(leads_away)
        && !value
            .chars()
            .any(|c| c.is_control() || "\"'`$%&|<>^;!*?(){}[]~#=@\\".contains(c))
}

/// How a program ended.
#[derive(Debug, PartialEq, Eq)]
pub enum Ended {
    /// With the last line it wrote.
    Done(String),
    Failed(RunFailure),
    /// The server does not want the result any more.
    Stopped,
}

fn failed(kind: ErrorKind, text: impl Into<String>) -> Ended {
    Ended::Failed(RunFailure {
        kind,
        text: text.into(),
    })
}

/// Waits until somebody asks to stop. Nobody is left to ask when the other end is gone.
pub async fn stopped(stop: &mut watch::Receiver<bool>) {
    if stop.wait_for(|s| *s).await.is_err() {
        std::future::pending::<()>().await;
    }
}

/// What a program is given besides its arguments.
pub struct Given<'a> {
    pub values: &'a BTreeMap<String, String>,
    pub username: &'a str,
    pub password: &'a str,
}

/// Starts the program and waits for its end. `said` learns every line it writes.
pub async fn run(
    tool: &Tool,
    given: &Given<'_>,
    folder: &Path,
    said: &watch::Sender<String>,
    stop: &mut watch::Receiver<bool>,
) -> Ended {
    let mut values = given.values.clone();
    values.insert("folder".into(), folder.display().to_string());
    let arguments = match tool.filled(&values) {
        Ok(a) => a,
        Err(e) => return failed(ErrorKind::Precondition, e),
    };
    let mut command = Command::new(&tool.program);
    command
        .args(arguments)
        .current_dir(folder)
        // Arguments can be seen by everybody who is logged in at this computer.
        .env("OTC_USER", given.username)
        .env("OTC_PASSWORD", given.password)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    for (place, value) in &values {
        command.env(format!("OTC_{}", place.to_uppercase()), value);
    }
    #[cfg(windows)]
    {
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(unix)]
    command.process_group(0);
    let mut child = match command.spawn() {
        Ok(c) => c,
        Err(e) => {
            // Without a program nothing was loaded.
            let kind = match tool.purpose {
                Purpose::Write => ErrorKind::Precondition,
                _ => ErrorKind::Io,
            };
            return failed(kind, format!("{}: {e}", tool.program.display()));
        }
    };
    let (tell, mut lines) = mpsc::unbounded_channel();
    listen(child.stdout.take(), tell.clone(), false);
    listen(child.stderr.take(), tell, true);
    let hide = |line: String| match given.password.is_empty() {
        true => line,
        false => line.replace(given.password, "***"),
    };
    // Its last complaint, else its last word.
    let (mut complaint, mut word) = (String::new(), String::new());
    let mut note = |line: String, is_error: bool| {
        let line: String = hide(line).trim().chars().take(MAX_LINE).collect();
        if !line.is_empty() {
            said.send_replace(line.clone());
            *(if is_error { &mut complaint } else { &mut word }) = line;
        }
    };
    let time = tokio::time::sleep(Duration::from_secs(u64::from(tool.minutes) * 60));
    tokio::pin!(time);
    let status = loop {
        tokio::select! {
            Some((line, is_error)) = lines.recv() => note(line, is_error),
            status = child.wait() => break status,
            () = &mut time => {
                end(&mut child).await;
                return failed(
                    ErrorKind::Timeout,
                    format!("it did not end within {} minutes", tool.minutes),
                );
            }
            () = stopped(stop) => {
                end(&mut child).await;
                return Ended::Stopped;
            }
        }
    };
    // What it wrote last is often the reason. A child it left behind keeps the pipe open.
    let rest = async {
        while let Some((line, is_error)) = lines.recv().await {
            note(line, is_error);
        }
    };
    let _ = tokio::time::timeout(Duration::from_secs(2), rest).await;
    if matches!(&status, Ok(s) if s.success()) {
        return Ended::Done(if word.is_empty() { complaint } else { word });
    }
    let words = if complaint.is_empty() {
        word
    } else {
        complaint
    };
    let because = |fallback: &str| match words.is_empty() {
        true => fallback.to_owned(),
        false => words.clone(),
    };
    match status {
        Ok(s) => match s.code() {
            Some(PROTECTED) => failed(ErrorKind::Protected, because("the program is protected")),
            Some(NO_ANSWER) => failed(
                ErrorKind::Unreachable,
                because("the device does not answer"),
            ),
            Some(REFUSED) => failed(ErrorKind::Auth, because("the sign-in was refused")),
            Some(NOTHING_DONE) => failed(
                ErrorKind::Precondition,
                because("it refused before it touched the device"),
            ),
            _ => failed(ErrorKind::Io, because(&format!("it ended with {s}"))),
        },
        Err(e) => failed(ErrorKind::Io, e.to_string()),
    }
}

fn listen(
    from: Option<impl AsyncRead + Unpin + Send + 'static>,
    tell: mpsc::UnboundedSender<(String, bool)>,
    is_error: bool,
) {
    let Some(from) = from else { return };
    tokio::spawn(async move {
        let mut from = BufReader::new(from);
        let mut line = vec![];
        while let Ok(n) = from.read_until(b'\n', &mut line).await {
            let text = String::from_utf8_lossy(&line).into_owned();
            if n == 0 || tell.send((text, is_error)).is_err() {
                return;
            }
            line.clear();
        }
    });
}

/// Ends the program together with everything it has started.
async fn end(child: &mut Child) {
    if let Some(id) = child.id() {
        let id = id.to_string();
        let killed = if cfg!(windows) {
            Command::new("taskkill")
                .args(["/PID", &id, "/T", "/F"])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
        } else {
            Command::new("kill")
                .args(["-KILL", "--", &format!("-{id}")])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
        };
        let _ = killed.await;
    }
    let _ = child.kill().await;
}

/// Where a file from the server belongs inside the folder of a run. Nothing leads out of it.
pub fn inside(folder: &Path, path: &str) -> io::Result<PathBuf> {
    let is_name = |part: &str| {
        !part.is_empty()
            && part != "."
            && part != ".."
            && !part.contains(['\\', ':'])
            && !part.chars().any(char::is_control)
    };
    if !path.split('/').all(is_name) {
        return Err(io::Error::other(format!(
            "{path:?} is no path inside a folder"
        )));
    }
    Ok(path
        .split('/')
        .fold(folder.to_path_buf(), |p, part| p.join(part)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tool(arguments: &[&str]) -> Tool {
        Tool {
            name: "Okuma".into(),
            purpose: Purpose::Read,
            program: std::env::current_exe().unwrap(),
            arguments: arguments.iter().map(|a| a.to_string()).collect(),
            minutes: 1,
            folder: None,
        }
    }

    fn values() -> BTreeMap<String, String> {
        [("address", "10.0.0.5"), ("folder", "C:\\t"), ("port", "")]
            .map(|(k, v)| (k.into(), v.into()))
            .into()
    }

    #[test]
    fn values_fill_their_places_and_stay_one_argument() {
        let t = tool(&["--to={folder}", "{address}", "a{b", "x y"]);
        let filled = t.filled(&values()).unwrap();
        assert_eq!(filled, ["--to=C:\\t", "10.0.0.5", "a{b", "x y"]);
        let e = tool(&["{port}"]).filled(&values()).unwrap_err();
        assert_eq!(e, "no value for {port}");
    }

    #[test]
    fn a_mistake_in_the_settings_is_told_at_once() {
        assert!(tool(&["{address}"]).check().is_ok());
        assert!(tool(&["{adress}"]).check().is_err());
        assert!(tool(&["{project}"]).check().is_err());
        let broken = [
            Tool {
                name: " ".into(),
                ..tool(&[])
            },
            Tool {
                minutes: 0,
                ..tool(&[])
            },
            Tool {
                program: "nothing.exe".into(),
                ..tool(&[])
            },
            Tool {
                folder: Some("nowhere".into()),
                ..tool(&[])
            },
        ];
        assert!(broken.iter().all(|t| t.check().is_err()));
    }

    #[test]
    fn a_value_cannot_become_a_switch_or_a_command() {
        for good in [
            "10.0.0.5",
            "plc-3.fabrika.local",
            "Dolum PLC",
            "1,0",
            "fe80::1",
            "Şişe 2",
            "Hat 1/Pres",
            "v1.2/a..b",
        ] {
            assert!(is_plain(good), "{good}");
        }
        for bad in [
            "-o",
            "/x",
            "a\" b",
            "a & del",
            "$(x)",
            "%PATH%",
            "a\nb",
            "..\\x",
            "`x`",
            "../x",
            "a/../../x",
            "a/.. /x",
            "..",
        ] {
            assert!(!is_plain(bad), "{bad}");
        }
        assert!(!is_plain(&"a".repeat(MAX_VALUE + 1)));
    }

    #[test]
    fn no_file_leaves_the_folder() {
        let root = Path::new("root");
        assert_eq!(
            inside(root, "a/b.txt").unwrap(),
            root.join("a").join("b.txt")
        );
        for bad in [
            "",
            "/a",
            "a//b",
            "../a",
            "a/../../b",
            "C:/a",
            "a\\..\\b",
            "a/.",
        ] {
            assert!(inside(root, bad).is_err(), "{bad}");
        }
    }
}
