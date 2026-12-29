//! One signed-in SSH connection. The host key is judged before any credentials leave.

use std::{
    borrow::Cow,
    net::Shutdown,
    sync::{
        Arc, Mutex, PoisonError,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

use otc_core::{DriverError, DriverResult, Endpoint};
use russh::{
    ChannelMsg, ChannelStream, ChannelWriteHalf, Preferred, SshId, cipher,
    client::{self, AuthResult, DisconnectReason, Handle},
    kex,
    keys::{Algorithm, HashAlg, PrivateKeyWithHashAlg, PublicKeyOrCertificate},
};
use tokio::{net::TcpStream, time::timeout};

use super::{
    PORT,
    permit::{self, Command, Request, file},
    settings::{Login, Settings},
    text::clean,
    trouble::{Trouble, gone, of_ssh},
};
use crate::net;

/// An unused connection ends after this time.
const IDLE: Duration = Duration::from_secs(90);
/// A computer waits a while before it says no, so that guessing stays slow.
const SIGN_IN_PATIENCE: u32 = 5;
const MAX_ERROR_TEXT: usize = 2048;

/// First words of the script in `tools/raspberry`, with the version of its list.
const SCRIPT: &str = "otcenter-read";
const SCRIPT_VERSION: &str = "1";
/// Exit status of the script for a command that is not on its list.
const SCRIPT_REFUSES: u32 = 77;
/// Exit status of a shell that does not find the program.
const NOT_INSTALLED: u32 = 127;

pub struct Session {
    handle: Handle<Guard>,
    /// The account is limited to the script in `tools/raspberry`.
    pub limited: bool,
    /// Set once the computer turned out to have no `gpioinfo`.
    pub no_line_names: AtomicBool,
    pub timeout: Duration,
    _plug: Plug,
}

/// Closes the connection at once when nobody needs it any more.
struct Plug(std::net::TcpStream);

impl Drop for Plug {
    fn drop(&mut self) {
        let _ = self.0.shutdown(Shutdown::Both);
    }
}

/// Closes a channel however its exchange ends. A refused or abandoned one stays open
/// otherwise, and a computer allows ten at a time on one connection.
struct CloseOnDrop(Option<ChannelWriteHalf<client::Msg>>);

impl Drop for CloseOnDrop {
    fn drop(&mut self) {
        if let Some(channel) = self.0.take()
            && let Ok(runtime) = tokio::runtime::Handle::try_current()
        {
            runtime.spawn(async move { channel.close().await });
        }
    }
}

#[derive(Default)]
struct Seen {
    host_key: Mutex<Option<String>>,
    /// The computer ended the connection on purpose, not the network.
    said_goodbye: AtomicBool,
}

struct Guard {
    known: Option<String>,
    seen: Arc<Seen>,
}

impl client::Handler for Guard {
    type Error = russh::Error;

    async fn check_server_key(
        &mut self,
        key: &PublicKeyOrCertificate,
    ) -> Result<bool, Self::Error> {
        let PublicKeyOrCertificate::PublicKey { key, .. } = key else {
            return Ok(false);
        };
        let print = key.fingerprint(HashAlg::Sha256).to_string();
        let fits = self.known.as_deref() == Some(print.as_str());
        let mut seen = self
            .seen
            .host_key
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        *seen = Some(print);
        Ok(fits)
    }

    async fn disconnected(
        &mut self,
        reason: DisconnectReason<Self::Error>,
    ) -> Result<(), Self::Error> {
        // `NoAuthMethod`: a refusal that leaves no other way to sign in.
        let on_purpose = matches!(
            reason,
            DisconnectReason::ReceivedDisconnect(_)
                | DisconnectReason::Error(russh::Error::NoAuthMethod)
        );
        if on_purpose {
            self.seen.said_goodbye.store(true, Ordering::Release);
        }
        match reason {
            DisconnectReason::ReceivedDisconnect(_) => Ok(()),
            DisconnectReason::Error(e) => Err(e),
        }
    }
}

/// What a command printed.
#[derive(Default)]
pub struct Output {
    status: u32,
    pub out: Vec<u8>,
    err: Vec<u8>,
}

impl Output {
    pub fn text(&self) -> Cow<'_, str> {
        String::from_utf8_lossy(&self.out)
    }

    pub fn worked(&self) -> bool {
        self.status == 0
    }

    pub fn is_missing(&self) -> bool {
        self.status == NOT_INSTALLED
    }

    /// Last words of a command that failed.
    pub fn complaint(&self) -> String {
        let err = String::from_utf8_lossy(&self.err);
        let out = self.text();
        let last = |t: &str| {
            let line = t.lines().rev().find(|l| !l.trim().is_empty());
            clean(line.unwrap_or(""), 160)
        };
        match last(&err) {
            words if words.is_empty() => last(&out),
            words => words,
        }
    }
}

fn config() -> Arc<client::Config> {
    let mut c = client::Config::default();
    c.client_id = SshId::Standard("SSH-2.0-otc".into());
    c.preferred = Preferred {
        kex: Cow::Borrowed(&[
            kex::CURVE25519,
            kex::CURVE25519_PRE_RFC_8731,
            kex::EXTENSION_SUPPORT_AS_CLIENT,
            kex::EXTENSION_OPENSSH_STRICT_KEX_AS_CLIENT,
        ]),
        key: Cow::Borrowed(&[Algorithm::Ed25519]),
        cipher: Cow::Borrowed(&[cipher::CHACHA20_POLY1305, cipher::AES_256_GCM]),
        ..Preferred::default()
    };
    c.window_size = 1 << 20;
    c.max_channels = 8;
    c.inactivity_timeout = Some(IDLE);
    c.nodelay = true;
    Arc::new(c)
}

impl Session {
    pub async fn open(ep: &Endpoint, settings: &Settings) -> Result<Self, Trouble> {
        let stream = net::connect(ep, PORT).await?;
        let stream = stream.into_std().map_err(DriverError::from)?;
        let plug = Plug(stream.try_clone().map_err(DriverError::from)?);
        let stream = TcpStream::from_std(stream).map_err(DriverError::from)?;

        let seen = Arc::new(Seen::default());
        let guard = Guard {
            known: settings.host_key.clone(),
            seen: seen.clone(),
        };
        // Greeting, algorithms and keys: three exchanges.
        let greeted = timeout(
            ep.timeout * 3,
            client::connect_stream(config(), stream, guard),
        )
        .await;
        let print = seen
            .host_key
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        let mut handle = match greeted {
            Ok(Ok(handle)) => handle,
            Ok(Err(e)) => {
                return Err(match (print, &settings.host_key) {
                    (Some(seen), None) => Trouble::NewHost { seen },
                    (Some(seen), Some(known)) if seen != *known => Trouble::ChangedHost {
                        known: known.clone(),
                        seen,
                    },
                    _ => of_ssh(e).into(),
                });
            }
            Err(_) => return Err(DriverError::Timeout.into()),
        };
        sign_in(&mut handle, settings, &seen, ep.timeout).await?;

        let mut session = Self {
            handle,
            limited: false,
            no_line_names: AtomicBool::new(false),
            timeout: ep.timeout,
            _plug: plug,
        };
        session.limited = session.is_limited().await?;
        Ok(session)
    }

    async fn is_limited(&self) -> DriverResult<bool> {
        let answer = self.run(Command::Probe).await?;
        let answer = answer.text();
        let answer = answer.trim();
        if answer == "Linux" {
            return Ok(false);
        }
        match answer.split_once(' ') {
            Some((SCRIPT, SCRIPT_VERSION)) => Ok(true),
            Some((SCRIPT, _)) => Err(DriverError::Unsupported(
                "the script otcenter-read on the computer has another version; copy the present one"
                    .into(),
            )),
            _ => Err(DriverError::Unsupported(
                "this is no Linux computer, or the account prints other text before its answers"
                    .into(),
            )),
        }
    }

    pub fn is_closed(&self) -> bool {
        self.handle.is_closed()
    }

    pub async fn run(&self, command: Command) -> DriverResult<Output> {
        let patience = self.timeout * command.patience();
        self.send(command.line(), command.limit(), patience).await
    }

    /// The one place that sends a command.
    pub async fn send(&self, line: &str, limit: usize, patience: Duration) -> DriverResult<Output> {
        permit::check(Request::Command(line))?;
        timeout(patience, self.exchange(line, limit))
            .await
            .map_err(|_| DriverError::Timeout)?
    }

    async fn exchange(&self, line: &str, limit: usize) -> DriverResult<Output> {
        let channel = self.handle.channel_open_session().await.map_err(of_ssh)?;
        let (mut messages, channel) = channel.split();
        let sent = channel.exec(true, line).await;
        let _channel = CloseOnDrop(Some(channel));
        sent.map_err(of_ssh)?;
        let mut answer = Output::default();
        let mut status = None;
        while let Some(message) = messages.wait().await {
            match message {
                ChannelMsg::Data { data } => {
                    if answer.out.len() + data.len() > limit {
                        return Err(DriverError::protocol(format!(
                            "an answer is longer than {limit} bytes"
                        )));
                    }
                    answer.out.extend_from_slice(&data);
                }
                ChannelMsg::ExtendedData { data, .. } => {
                    let room = MAX_ERROR_TEXT.saturating_sub(answer.err.len());
                    answer.err.extend_from_slice(&data[..data.len().min(room)]);
                }
                ChannelMsg::ExitStatus { exit_status } => status = Some(exit_status),
                ChannelMsg::ExitSignal { .. } => {
                    return Err(DriverError::protocol("the computer stopped a command"));
                }
                ChannelMsg::Failure => return Err(refused()),
                ChannelMsg::Close => break,
                _ => {}
            }
        }
        answer.status = match status {
            Some(status) => status,
            None if self.is_closed() => return Err(gone()),
            None => return Err(DriverError::protocol("an answer was cut short")),
        };
        if self.limited && answer.status == SCRIPT_REFUSES {
            return Err(DriverError::Protected(
                "the script on the computer does not allow this".into(),
            ));
        }
        Ok(answer)
    }

    /// The raw stream of the file transfer.
    pub async fn files(&self) -> DriverResult<ChannelStream<client::Msg>> {
        permit::check(Request::Subsystem(file::SUBSYSTEM))?;
        let open = async {
            let mut channel = self.handle.channel_open_session().await.map_err(of_ssh)?;
            channel
                .request_subsystem(true, file::SUBSYSTEM)
                .await
                .map_err(of_ssh)?;
            while let Some(message) = channel.wait().await {
                match message {
                    ChannelMsg::Success => return Ok(channel.into_stream()),
                    ChannelMsg::Failure | ChannelMsg::Close => {
                        let _ = channel.close().await;
                        return Err(refused());
                    }
                    _ => {}
                }
            }
            Err(gone())
        };
        timeout(self.timeout * 2, open)
            .await
            .map_err(|_| DriverError::Timeout)?
    }
}

fn refused() -> DriverError {
    DriverError::Protected("the computer does not let this account do it".into())
}

/// One attempt with the credentials as they are.
async fn sign_in(
    handle: &mut Handle<Guard>,
    settings: &Settings,
    seen: &Seen,
    wait: Duration,
) -> Result<(), Trouble> {
    let user = settings.user.as_str();
    let attempt = async {
        match &settings.login {
            None => Err(DriverError::Auth),
            Some(Login::Password(p)) => handle.authenticate_password(user, p).await.map_err(of_ssh),
            Some(Login::Key(k)) => handle
                .authenticate_publickey(user, PrivateKeyWithHashAlg::new(k.clone(), None))
                .await
                .map_err(of_ssh),
        }
    };
    let result = timeout(wait * SIGN_IN_PATIENCE, attempt)
        .await
        .map_err(|_| DriverError::protocol("the computer did not answer the sign-in"))??;
    let AuthResult::Failure {
        remaining_methods: ways,
        partial_success,
    } = result
    else {
        return Ok(());
    };
    if partial_success {
        return Err(Trouble::Refused(DriverError::Protected(
            "the computer asks for a second proof besides this one".into(),
        )));
    }
    let password = matches!(settings.login, Some(Login::Password(_)));
    if password && !ways.is_empty() && !ways.contains(&russh::MethodKind::Password) {
        return Err(Trouble::Refused(DriverError::Protected(
            "the computer takes no passwords; use a key".into(),
        )));
    }
    // A server with a low limit of attempts says goodbye instead of no.
    let lost = ways.is_empty() && !seen.said_goodbye.load(Ordering::Acquire);
    if lost && handle.is_closed() {
        return Err(gone().into());
    }
    Err(Trouble::Refused(DriverError::Auth))
}
