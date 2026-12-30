//! Hands a checked setup over to the helper, which has the rights to run it. The server has
//! few rights on purpose, and the helper believes nothing that it says.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::trouble::Trouble;

/// Whether this OTCenter can install a release by itself, and if not, why.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum CanInstall {
    Yes,
    /// No key for releases is built in.
    NoKey,
    /// The server was started by a person and is no Windows service.
    ByHand,
    /// The service `OTCenterCard` is not installed.
    NoHelper,
    NotWindows,
}

/// What the helper gets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Handover {
    pub data: PathBuf,
    pub backups: PathBuf,
    /// Byte for byte as it was signed, in base64.
    pub manifest: String,
    /// In base64 as well.
    pub signature: String,
    /// The setup, in `updates` in the data folder.
    pub file: PathBuf,
}

/// Runs the setup of a release. Tests stand in for it.
#[async_trait::async_trait]
pub trait Installer: Send + Sync {
    /// Anything but [`CanInstall::NoKey`], which the server knows itself.
    async fn readiness(&self) -> CanInstall;

    /// Returns when the setup has been started. It stops this server soon after that.
    async fn start(&self, order: &Handover) -> Result<(), Trouble>;

    /// A setup is open on this computer.
    fn is_at_work(&self) -> bool {
        false
    }
}

/// The service `OTCenterCard`.
#[derive(Debug, Default)]
pub struct Helper {
    /// Another pipe than that of the service, for tests.
    #[cfg_attr(not(windows), expect(dead_code))]
    pipe: Option<String>,
}

#[cfg(not(windows))]
#[async_trait::async_trait]
impl Installer for Helper {
    async fn readiness(&self) -> CanInstall {
        CanInstall::NotWindows
    }

    async fn start(&self, _: &Handover) -> Result<(), Trouble> {
        Err(Trouble::new(Trouble::HELPER, "there is no helper here"))
    }
}

#[cfg(windows)]
#[async_trait::async_trait]
impl Installer for Helper {
    async fn readiness(&self) -> CanInstall {
        if !crate::serve::is_service() {
            return CanInstall::ByHand;
        }
        let look = || matches!(otc_service::state(otc_service::CARDS), Ok(Some(_)));
        match tokio::task::spawn_blocking(look).await {
            Ok(true) => CanInstall::Yes,
            _ => CanInstall::NoHelper,
        }
    }

    fn is_at_work(&self) -> bool {
        otc_service::is_setup_open()
    }

    async fn start(&self, order: &Handover) -> Result<(), Trouble> {
        pipe::start(self.pipe.as_deref(), order).await
    }
}

#[cfg(windows)]
mod pipe {
    use std::{
        fs::OpenOptions,
        io,
        os::windows::{
            fs::OpenOptionsExt,
            io::{AsRawHandle, IntoRawHandle},
        },
        time::Duration,
    };

    use otc_card::{Ask, Release, Request};
    use otc_service::{CARDS, PIPE_RIGHTS};
    use serde::Deserialize;
    use tokio::{
        io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
        net::windows::named_pipe::NamedPipeClient,
        time::{sleep, timeout},
    };
    use windows_sys::Win32::{
        Foundation::{ERROR_FILE_NOT_FOUND, ERROR_PIPE_BUSY},
        Storage::FileSystem::{FILE_FLAG_OVERLAPPED, SECURITY_IMPERSONATION},
        System::Pipes::GetNamedPipeServerProcessId,
    };

    use super::{Handover, Trouble};

    /// The pipe is there when the service says that it runs; between two clients it can be busy.
    const TRIES: u32 = 50;
    const PAUSE: Duration = Duration::from_millis(100);
    /// The helper copies up to 500 MB and looks at every byte before it answers.
    const PATIENCE: Duration = Duration::from_secs(5 * 60);
    /// Longest answer.
    const LINES: u64 = 64 * 1024;

    #[derive(Deserialize)]
    #[serde(tag = "event", rename_all = "snake_case")]
    enum Answer {
        /// The setup runs.
        Started {},
        Error {
            code: String,
            #[serde(default)]
            message: String,
        },
        #[serde(other)]
        Other,
    }

    pub async fn start(pipe: Option<&str>, order: &Handover) -> Result<(), Trouble> {
        let request = Request {
            data: order.data.clone(),
            backups: order.backups.clone(),
            ask: Ask::Update(Release {
                manifest: order.manifest.clone(),
                signature: order.signature.clone(),
                file: order.file.clone(),
            }),
        };
        let failed = |e: io::Error| Trouble::new(Trouble::HELPER, e.to_string());
        let mut line = serde_json::to_vec(&request).map_err(|e| failed(e.into()))?;
        line.push(b'\n');
        let asked = async {
            let mut client = connect(pipe).await?;
            client.write_all(&line).await?;
            client.flush().await?;
            let mut lines = BufReader::new(client.take(LINES)).lines();
            while let Some(line) = lines.next_line().await? {
                match serde_json::from_str(&line).unwrap_or(Answer::Other) {
                    Answer::Started {} => return Ok(Ok(())),
                    Answer::Error { code, message } => return Ok(Err((code, message))),
                    Answer::Other => {}
                }
            }
            Err(io::Error::other("it has not said that the setup runs"))
        };
        let silent = |_| Trouble::new(Trouble::HELPER, "no answer in time");
        let answer = timeout(PATIENCE, asked).await.map_err(silent)?;
        answer.map_err(failed)?.map_err(|(code, message)| {
            let text = format!("{code}: {message}");
            Trouble::new(known(&code), text)
        })
    }

    /// Words of the helper that mean the same here. Anything else is only said in the log.
    fn known(code: &str) -> &'static str {
        [
            "update_no_key",
            "update_manifest",
            "update_signature",
            "update_file",
            Trouble::CARD,
            Trouble::NO_ROOM,
        ]
        .into_iter()
        .find(|known| *known == code)
        .unwrap_or(Trouble::HELPER_REFUSED)
    }

    /// As `helper.rs` of the cards does it.
    async fn connect(pipe: Option<&str>) -> io::Result<NamedPipeClient> {
        let Some(pipe) = pipe else {
            let started = tokio::task::spawn_blocking(|| otc_service::start(CARDS)).await?;
            let service = started.map_err(|e| io::Error::other(e.text))?;
            let client = open(otc_card::PIPE).await?;
            // Another program could have taken the name of the pipe.
            return match owner(&client)? == service {
                true => Ok(client),
                false => Err(io::Error::other("the pipe does not belong to the service")),
            };
        };
        open(pipe).await
    }

    async fn open(pipe: &str) -> io::Result<NamedPipeClient> {
        let mut tries = 0;
        loop {
            let opened = OpenOptions::new()
                .access_mode(PIPE_RIGHTS)
                .custom_flags(FILE_FLAG_OVERLAPPED)
                // The service may look at our files with our rights.
                .security_qos_flags(SECURITY_IMPERSONATION)
                .open(pipe);
            let e = match opened {
                // SAFETY: a pipe that was opened for overlapped use, and nobody else has it.
                Ok(file) => {
                    return unsafe { NamedPipeClient::from_raw_handle(file.into_raw_handle()) };
                }
                Err(e) => e,
            };
            let code = e.raw_os_error().unwrap_or(0) as u32;
            if tries == TRIES || ![ERROR_FILE_NOT_FOUND, ERROR_PIPE_BUSY].contains(&code) {
                return Err(e);
            }
            tries += 1;
            sleep(PAUSE).await;
        }
    }

    /// The process at the other end.
    fn owner(client: &NamedPipeClient) -> io::Result<u32> {
        let mut process = 0;
        // SAFETY: the pipe is open.
        match unsafe { GetNamedPipeServerProcessId(client.as_raw_handle(), &mut process) } {
            0 => Err(io::Error::last_os_error()),
            _ => Ok(process),
        }
    }

    #[cfg(test)]
    mod tests {
        use base64::{Engine, prelude::BASE64_STANDARD};
        use ring::signature::{Ed25519KeyPair, KeyPair};
        use serde_json::{Value, json};
        use sha2::{Digest, Sha256};
        use tokio::net::windows::named_pipe::ServerOptions;

        use super::*;

        /// Plays the helper: takes one line and answers with these.
        async fn ask(name: &str, answer: &'static str) -> (Value, Result<(), Trouble>) {
            let pipe = format!(r"\\.\pipe\otc-update-{name}-{}", std::process::id());
            let server = ServerOptions::new().create(&pipe).unwrap();
            let helper = tokio::spawn(async move {
                server.connect().await.unwrap();
                let mut server = BufReader::new(server);
                let mut line = String::new();
                server.read_line(&mut line).await.unwrap();
                server.write_all(answer.as_bytes()).await.unwrap();
                server.flush().await.unwrap();
                line
            });
            let order = Handover {
                data: r"C:\ProgramData\OTCenter".into(),
                backups: r"D:\Yedek".into(),
                manifest: "e30=".into(),
                signature: "AAAA".into(),
                file: r"C:\ProgramData\OTCenter\updates\OTCenter-0.2.0-setup.exe".into(),
            };
            let said = start(Some(&pipe), &order).await;
            (serde_json::from_str(&helper.await.unwrap()).unwrap(), said)
        }

        #[tokio::test]
        async fn the_helper_gets_one_line_and_says_that_the_setup_runs() {
            let started = "{\"event\":\"checking\"}\n{\"event\":\"started\"}\n";
            let (line, said) = ask("good", started).await;
            assert_eq!(
                line,
                json!({
                    "data": r"C:\ProgramData\OTCenter",
                    "backups": r"D:\Yedek",
                    "ask": { "update": {
                        "manifest": "e30=",
                        "signature": "AAAA",
                        "file": r"C:\ProgramData\OTCenter\updates\OTCenter-0.2.0-setup.exe",
                    } },
                })
            );
            assert_eq!(said, Ok(()));
        }

        /// Both ends as they are. Only the setup is played, by a program that waits.
        #[tokio::test]
        async fn the_real_helper_takes_what_the_server_sends() {
            if !otc_service::is_administrator() {
                eprintln!("not tried: needs administrator rights");
                return;
            }
            let dir = tempfile::tempdir().unwrap();
            let data = dir.path().join("data");
            let file = data.join("updates").join("OTCenter-9.0.0-setup.exe");
            std::fs::create_dir_all(data.join("updates")).unwrap();
            std::fs::write(&file, "the setup").unwrap();
            let sha256 = Sha256::digest("the setup");
            let sha256: String = sha256.iter().map(|b| format!("{b:02x}")).collect();
            let manifest = json!({
                "product": "OTCenter",
                "version": "9.0.0",
                "released": "2027-01-15",
                "windows": { "name": "OTCenter-9.0.0-setup.exe", "size": 9, "sha256": sha256 },
            });
            let manifest = manifest.to_string();
            let key = Ed25519KeyPair::from_seed_unchecked(&[7; 32]).unwrap();

            let pipe = format!(r"\\.\pipe\otc-update-real-{}", std::process::id());
            let helper = otc_card::Helper {
                pipe: pipe.clone(),
                access: otc_service::pipe_list(&otc_service::own_sid().unwrap()),
                program: "otcenter-card.exe".into(),
                folders: otc_card::Folders {
                    data: data.clone(),
                    backups: data.join("backups"),
                    trial_only: true,
                },
                updates: Some(otc_card::Updates {
                    folder: dir.path().join("update"),
                    version: "0.1.0".into(),
                    keys: otc_update::read_keys(&BASE64_STANDARD.encode(key.public_key())),
                    start: Box::new(|_, _| {
                        let mut wait = tokio::process::Command::new("ping");
                        let quiet = std::process::Stdio::null();
                        wait.args(["-n", "4", "127.0.0.1"]).stdout(quiet).spawn()
                    }),
                }),
                idle: Duration::from_secs(60),
            };
            let (stop, stopped) = tokio::sync::oneshot::channel::<()>();
            let runs = tokio::spawn(helper.run(|| {}, async { drop(stopped.await) }));
            let mut order = Handover {
                data: data.clone(),
                backups: data.join("another one"),
                manifest: BASE64_STANDARD.encode(&manifest),
                signature: BASE64_STANDARD.encode(key.sign(manifest.as_bytes())),
                file,
            };
            assert_eq!(start(Some(&pipe), &order).await, Ok(()));
            order.signature = BASE64_STANDARD.encode([0; 64]);
            let busy = start(Some(&pipe), &order).await.unwrap_err();
            assert_eq!(busy.code, Trouble::CARD);
            drop(stop);
            runs.await.unwrap().unwrap();
        }

        #[tokio::test]
        async fn its_refusal_is_understood() {
            let code = |said: Result<(), Trouble>| said.unwrap_err().code;
            let busy = "{\"event\":\"error\",\"code\":\"update_card\",\"message\":\"x\"}\n";
            assert_eq!(code(ask("busy", busy).await.1), Trouble::CARD);
            // A helper from before, which does not know this request.
            let old = "{\"event\":\"error\",\"code\":\"helper_refused\",\"message\":\"x\"}\n";
            let said = ask("old", old).await.1.unwrap_err();
            assert_eq!(said.code, Trouble::HELPER_REFUSED);
            assert!(!said.is_passing());
            let gone = "{\"event\":\"end\",\"ok\":true}\n";
            assert_eq!(code(ask("gone", gone).await.1), Trouble::HELPER);
        }
    }
}
