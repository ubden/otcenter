//! The SSH server in front of the virtual computer.

use std::{
    collections::{HashMap, HashSet},
    io,
    net::SocketAddr,
    sync::{Arc, Mutex, PoisonError},
    time::Duration,
};

use russh::{
    Channel, ChannelId, MethodKind, MethodSet, Pty, SshId,
    keys::{HashAlg, PrivateKey, ssh_key::private::Ed25519Keypair},
    server::{self, Auth, ChannelOpenHandle, Msg, Session, VerifiedPublicKey},
};
use tokio::{
    net::{TcpListener, TcpStream},
    task::{JoinHandle, JoinSet},
};

use super::{
    Raspberry, RaspberryState, Received, answers,
    transfer::{Transfer, TransferTrouble},
};
use crate::Behavior;

/// A virtual computer that listens. Dropping it closes the port and all connections.
pub struct RaspberrySim {
    pub device: Arc<Raspberry>,
    pub addr: SocketAddr,
    behavior: Arc<Mutex<Behavior>>,
    task: JoinHandle<()>,
}

impl Drop for RaspberrySim {
    fn drop(&mut self) {
        self.task.abort();
    }
}

impl RaspberrySim {
    /// Port 0 picks a free one.
    pub async fn start(addr: impl Into<SocketAddr>, device: Raspberry) -> io::Result<Self> {
        let listener = TcpListener::bind(addr.into()).await?;
        let addr = listener.local_addr()?;
        let device = Arc::new(device);
        let behavior = Arc::new(Mutex::new(Behavior::Normal));
        let ctx = (device.clone(), behavior.clone());
        let task = tokio::spawn(async move {
            // Owned by this task, so aborting it also ends every connection.
            let mut connections = JoinSet::new();
            loop {
                tokio::select! {
                    accepted = listener.accept() => match accepted {
                        Ok((stream, _)) => {
                            let (device, behavior) = ctx.clone();
                            connections.spawn(serve(stream, device, behavior));
                        }
                        Err(_) => tokio::task::yield_now().await,
                    },
                    Some(_) = connections.join_next() => {}
                }
            }
        });
        Ok(Self {
            device,
            addr,
            behavior,
            task,
        })
    }

    /// `Refusing` and `Silent` apply to new connections, `Silent` and `Truncated` also to
    /// each command on an open one.
    pub fn set_behavior(&self, b: Behavior) {
        *self.behavior.lock().unwrap_or_else(PoisonError::into_inner) = b;
    }
}

fn now(behavior: &Mutex<Behavior>) -> Behavior {
    *behavior.lock().unwrap_or_else(PoisonError::into_inner)
}

fn ways(state: &RaspberryState) -> MethodSet {
    let mut ways = MethodSet::empty();
    if state.key.is_some() {
        ways.push(MethodKind::PublicKey);
    }
    if state.password.is_some() {
        ways.push(MethodKind::Password);
    }
    ways
}

fn host_key(seed: u8) -> PrivateKey {
    PrivateKey::from(Ed25519Keypair::from_seed(&[seed; 32]))
}

pub fn fingerprint(seed: u8) -> String {
    host_key(seed).fingerprint(HashAlg::Sha256).to_string()
}

async fn serve(stream: TcpStream, device: Arc<Raspberry>, behavior: Arc<Mutex<Behavior>>) {
    match now(&behavior) {
        Behavior::Refusing => return,
        Behavior::Silent => {
            // Listens until the other side lets go.
            let (mut stream, mut ignored) = (stream, tokio::io::sink());
            let _ = tokio::io::copy(&mut stream, &mut ignored).await;
            return;
        }
        Behavior::Normal | Behavior::Truncated => {}
    }
    let config = {
        let state = device.state();
        let mut config = server::Config::default();
        config.server_id = SshId::Standard("SSH-2.0-OpenSSH_9.2p1 Debian-2+deb12u3".into());
        config.methods = ways(&state);
        config.keys = vec![host_key(state.host_seed)];
        // A real computer lets a wrong password wait.
        config.auth_rejection_time = Duration::from_millis(50);
        config.auth_rejection_time_initial = Some(Duration::ZERO);
        config.nodelay = true;
        config
    };
    let connection = Connection {
        device,
        behavior,
        open: HashSet::new(),
        transfers: HashMap::new(),
    };
    if let Ok((_handle, session)) = server::start_stream(Arc::new(config), stream, connection).await
    {
        let _ = session.await;
    }
}

/// `MaxSessions` of OpenSSH as it comes.
const MAX_SESSIONS: usize = 10;

struct Connection {
    device: Arc<Raspberry>,
    behavior: Arc<Mutex<Behavior>>,
    /// Channels that neither side has closed.
    open: HashSet<ChannelId>,
    transfers: HashMap<ChannelId, Transfer>,
}

impl Connection {
    fn note(&self, what: Received) {
        self.device.state().received.push(what);
    }

    fn judge(&self, user: &str, fits: impl Fn(&RaspberryState) -> bool) -> Auth {
        let mut state = self.device.state();
        let accepted = user == state.user && fits(&state);
        state.received.push(Received::SignIn {
            user: user.into(),
            accepted,
        });
        match accepted {
            true => Auth::Accept,
            false => Auth::Reject {
                proceed_with_methods: Some(match state.one_attempt {
                    true => MethodSet::empty(),
                    false => ways(&state),
                }),
                partial_success: false,
            },
        }
    }

    fn end(&mut self, channel: ChannelId, session: &mut Session) -> Result<(), russh::Error> {
        self.open.remove(&channel);
        session.close(channel)
    }

    fn other(
        &self,
        what: &'static str,
        channel: ChannelId,
        session: &mut Session,
    ) -> Result<(), russh::Error> {
        self.note(Received::Other(what));
        session.channel_failure(channel)
    }
}

impl server::Handler for Connection {
    type Error = russh::Error;

    async fn auth_password(&mut self, user: &str, password: &str) -> Result<Auth, Self::Error> {
        Ok(self.judge(user, |s| s.password.as_deref() == Some(password)))
    }

    async fn auth_publickey(
        &mut self,
        user: &str,
        key: VerifiedPublicKey<'_>,
    ) -> Result<Auth, Self::Error> {
        let key = key.public_key.key_data().ed25519().map(|k| k.0);
        Ok(self.judge(user, |s| s.key.is_some() && s.key == key))
    }

    async fn channel_open_session(
        &mut self,
        channel: Channel<Msg>,
        reply: ChannelOpenHandle,
        _session: &mut Session,
    ) -> Result<(), Self::Error> {
        if self.open.len() >= MAX_SESSIONS {
            reply.reject(russh::ChannelOpenFailure::ConnectFailed).await;
            return Ok(());
        }
        self.open.insert(channel.id());
        reply.accept().await;
        Ok(())
    }

    async fn channel_close(
        &mut self,
        channel: ChannelId,
        _session: &mut Session,
    ) -> Result<(), Self::Error> {
        self.open.remove(&channel);
        self.transfers.remove(&channel);
        Ok(())
    }

    async fn exec_request(
        &mut self,
        channel: ChannelId,
        data: &[u8],
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        let line = String::from_utf8_lossy(data).into_owned();
        self.note(Received::Command(line.clone()));
        let answer = answers::answer(&self.device.state(), &line);
        session.channel_success(channel)?;
        if self.device.state().unanswered.contains(&line) {
            return Ok(());
        }
        match now(&self.behavior) {
            Behavior::Silent | Behavior::Refusing => return Ok(()),
            Behavior::Truncated => {
                let half = answer.out.len() / 2;
                session.data(channel, answer.out[..half].to_vec())?;
                return self.end(channel, session);
            }
            Behavior::Normal => {}
        }
        if !answer.err.is_empty() {
            session.extended_data(channel, 1, answer.err.into_bytes())?;
        }
        session.data(channel, answer.out)?;
        session.exit_status_request(channel, answer.status)?;
        session.eof(channel)?;
        self.end(channel, session)
    }

    async fn subsystem_request(
        &mut self,
        channel: ChannelId,
        name: &str,
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        self.note(Received::Subsystem(name.into()));
        if name != "sftp" || self.device.state().transfer == TransferTrouble::Refused {
            return session.channel_failure(channel);
        }
        session.channel_success(channel)?;
        if self.device.state().transfer == TransferTrouble::NotInstalled {
            let words = "bash: line 1: /usr/lib/openssh/sftp-server: No such file or directory\n";
            session.extended_data(channel, 1, words.as_bytes().to_vec())?;
            session.exit_status_request(channel, 127)?;
            return self.end(channel, session);
        }
        self.transfers.insert(channel, Transfer::default());
        Ok(())
    }

    async fn data(
        &mut self,
        channel: ChannelId,
        data: &[u8],
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        let Some(transfer) = self.transfers.get_mut(&channel) else {
            return Ok(());
        };
        let reply = transfer.receive(&mut self.device.state(), data);
        session.data(channel, reply.bytes)?;
        match reply.hang_up {
            true => self.end(channel, session),
            false => Ok(()),
        }
    }

    async fn channel_eof(
        &mut self,
        channel: ChannelId,
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        match self.transfers.remove(&channel) {
            Some(_) => self.end(channel, session),
            None => Ok(()),
        }
    }

    // Nothing below belongs to a client that only reads: it is noted and refused.

    async fn pty_request(
        &mut self,
        channel: ChannelId,
        _term: &str,
        _col_width: u32,
        _row_height: u32,
        _pix_width: u32,
        _pix_height: u32,
        _modes: &[(Pty, u32)],
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        self.other("terminal", channel, session)
    }

    async fn env_request(
        &mut self,
        channel: ChannelId,
        _name: &str,
        _value: &str,
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        self.other("environment", channel, session)
    }

    async fn shell_request(
        &mut self,
        channel: ChannelId,
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        self.other("shell", channel, session)
    }

    async fn agent_request(
        &mut self,
        _channel: ChannelId,
        _session: &mut Session,
    ) -> Result<bool, Self::Error> {
        self.note(Received::Other("agent"));
        Ok(false)
    }

    async fn tcpip_forward(
        &mut self,
        _address: &str,
        _port: &mut u32,
        _session: &mut Session,
    ) -> Result<bool, Self::Error> {
        self.note(Received::Other("forwarding"));
        Ok(false)
    }

    async fn channel_open_direct_tcpip(
        &mut self,
        _channel: Channel<Msg>,
        _host: &str,
        _port: u32,
        _from: &str,
        _from_port: u32,
        reply: ChannelOpenHandle,
        _session: &mut Session,
    ) -> Result<(), Self::Error> {
        self.note(Received::Other("forwarding"));
        reply
            .reject(russh::ChannelOpenFailure::AdministrativelyProhibited)
            .await;
        Ok(())
    }
}
