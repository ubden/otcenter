use std::{
    io,
    net::SocketAddr,
    sync::{
        Arc,
        atomic::{AtomicU8, AtomicU32, Ordering},
    },
};

use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream, UdpSocket},
    task::{JoinHandle, JoinSet},
};

/// How a virtual device misbehaves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum Behavior {
    #[default]
    Normal = 0,
    /// Accepts the connection and never answers.
    Silent = 1,
    /// Sends half of each reply, then closes.
    Truncated = 2,
    /// Closes every new connection at once.
    Refusing = 3,
}

impl Behavior {
    fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Silent,
            2 => Self::Truncated,
            3 => Self::Refusing,
            _ => Self::Normal,
        }
    }
}

/// One protocol spoken by a virtual device: splitting the byte stream and answering a frame.
pub trait Wire: Send + Sync + 'static {
    /// Per-connection state, such as a negotiated size or an upload in progress.
    type Session: Default + Send;

    /// Total length of the frame at the start of `buf`, or `None` until enough of it has arrived.
    fn frame_len(buf: &[u8]) -> Option<usize>;

    /// Zero or more replies. Zero means the device ignores the request.
    fn reply(&self, session: &mut Self::Session, frame: &[u8]) -> Vec<Vec<u8>>;
}

/// A running simulator. Dropping it closes the port and all connections.
pub struct Sim<W> {
    pub device: Arc<W>,
    pub addr: SocketAddr,
    behavior: Arc<AtomicU8>,
    requests: Arc<AtomicU32>,
    task: JoinHandle<()>,
}

impl<W> Drop for Sim<W> {
    fn drop(&mut self) {
        self.task.abort();
    }
}

impl<W> Sim<W> {
    pub fn set_behavior(&self, b: Behavior) {
        self.behavior.store(b as u8, Ordering::Relaxed);
    }

    /// Frames received so far, to check that a driver does not flood a device.
    pub fn requests(&self) -> u32 {
        self.requests.load(Ordering::Relaxed)
    }
}

impl<W: Wire> Sim<W> {
    /// `127.0.0.1:0` picks a free port.
    pub async fn tcp(addr: impl Into<SocketAddr>, device: W) -> io::Result<Self> {
        let listener = TcpListener::bind(addr.into()).await?;
        let addr = listener.local_addr()?;
        let device = Arc::new(device);
        let behavior = Arc::new(AtomicU8::new(0));
        let requests = Arc::new(AtomicU32::new(0));
        let ctx = Ctx {
            device: device.clone(),
            behavior: behavior.clone(),
            requests: requests.clone(),
        };
        let task = tokio::spawn(async move {
            // Owned by this task, so aborting it also ends every connection.
            let mut connections = JoinSet::new();
            loop {
                tokio::select! {
                    accepted = listener.accept() => match accepted {
                        Ok((stream, _)) => { connections.spawn(ctx.clone().serve_stream(stream)); }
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
            requests,
            task,
        })
    }

    pub async fn udp(addr: impl Into<SocketAddr>, device: W) -> io::Result<Self> {
        let socket = UdpSocket::bind(addr.into()).await?;
        let addr = socket.local_addr()?;
        let device = Arc::new(device);
        let behavior = Arc::new(AtomicU8::new(0));
        let requests = Arc::new(AtomicU32::new(0));
        let ctx = Ctx {
            device: device.clone(),
            behavior: behavior.clone(),
            requests: requests.clone(),
        };
        let task = tokio::spawn(async move {
            let mut buf = vec![0u8; 65_536];
            let mut session = W::Session::default();
            loop {
                let Ok((n, peer)) = socket.recv_from(&mut buf).await else {
                    continue;
                };
                for out in ctx.answer(&mut session, &buf[..n]) {
                    let _ = socket.send_to(&out, peer).await;
                }
            }
        });
        Ok(Self {
            device,
            addr,
            behavior,
            requests,
            task,
        })
    }
}

struct Ctx<W> {
    device: Arc<W>,
    behavior: Arc<AtomicU8>,
    requests: Arc<AtomicU32>,
}

impl<W> Clone for Ctx<W> {
    fn clone(&self) -> Self {
        Self {
            device: self.device.clone(),
            behavior: self.behavior.clone(),
            requests: self.requests.clone(),
        }
    }
}

impl<W: Wire> Ctx<W> {
    fn behavior(&self) -> Behavior {
        Behavior::from_u8(self.behavior.load(Ordering::Relaxed))
    }

    fn answer(&self, session: &mut W::Session, frame: &[u8]) -> Vec<Vec<u8>> {
        self.requests.fetch_add(1, Ordering::Relaxed);
        match self.behavior() {
            Behavior::Silent | Behavior::Refusing => vec![],
            Behavior::Truncated => self
                .device
                .reply(session, frame)
                .into_iter()
                .map(|f| f[..f.len() / 2].to_vec())
                .collect(),
            Behavior::Normal => self.device.reply(session, frame),
        }
    }

    async fn serve_stream(self, mut stream: TcpStream) {
        if self.behavior() == Behavior::Refusing {
            return;
        }
        let mut session = W::Session::default();
        let mut buf = Vec::new();
        let mut chunk = [0u8; 4096];
        loop {
            while let Some(len) = W::frame_len(&buf).filter(|&n| n > 0 && n <= buf.len()) {
                let frame: Vec<u8> = buf.drain(..len).collect();
                for out in self.answer(&mut session, &frame) {
                    if stream.write_all(&out).await.is_err() {
                        return;
                    }
                }
                if self.behavior() == Behavior::Truncated {
                    return;
                }
            }
            match stream.read(&mut chunk).await {
                Ok(0) | Err(_) => return,
                Ok(n) => buf.extend_from_slice(&chunk[..n]),
            }
        }
    }
}
