//! Small socket helpers with a deadline on every operation.

use std::{net::SocketAddr, time::Duration};

use otc_core::{DriverError, DriverResult, Endpoint};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpStream, UdpSocket, lookup_host},
    time::timeout,
};

/// Upper bound for one reply, so a broken peer cannot make us allocate without limit.
const MAX_FRAME: usize = 1 << 20;

pub async fn resolve(ep: &Endpoint, default_port: u16) -> DriverResult<SocketAddr> {
    let port = ep.port.unwrap_or(default_port);
    let mut found = timeout(ep.timeout, lookup_host((ep.host.as_str(), port)))
        .await
        .map_err(|_| DriverError::Timeout)?
        .map_err(|e| DriverError::Unreachable(format!("{}: {e}", ep.host)))?;
    found
        .next()
        .ok_or_else(|| DriverError::Unreachable(format!("{} has no address", ep.host)))
}

pub async fn connect(ep: &Endpoint, default_port: u16) -> DriverResult<TcpStream> {
    let addr = resolve(ep, default_port).await?;
    let stream = timeout(ep.timeout, TcpStream::connect(addr))
        .await
        .map_err(|_| DriverError::Timeout)??;
    stream.set_nodelay(true)?;
    Ok(stream)
}

/// Runs the job in a task of its own. A caller who goes away must not leave a session, an open
/// ticket or half a file behind in the device.
pub async fn to_the_end<T: Send + 'static>(
    job: impl Future<Output = DriverResult<T>> + Send + 'static,
) -> DriverResult<T> {
    let done = tokio::spawn(job).await;
    done.unwrap_or_else(|e| Err(DriverError::Io(e.to_string())))
}

/// A TCP connection that exchanges length-delimited frames.
pub struct TcpLink {
    stream: TcpStream,
    buf: Vec<u8>,
    timeout: Duration,
}

impl TcpLink {
    pub async fn open(ep: &Endpoint, default_port: u16) -> DriverResult<Self> {
        Ok(Self {
            stream: connect(ep, default_port).await?,
            buf: Vec::new(),
            timeout: ep.timeout,
        })
    }

    pub async fn send(&mut self, frame: &[u8]) -> DriverResult<()> {
        timeout(self.timeout, self.stream.write_all(frame))
            .await
            .map_err(|_| DriverError::Timeout)??;
        Ok(())
    }

    /// Reads one frame. `len_of` returns the total length once the header has arrived.
    pub async fn receive(
        &mut self,
        len_of: impl Fn(&[u8]) -> Option<usize>,
    ) -> DriverResult<Vec<u8>> {
        let read = async {
            loop {
                if let Some(len) = len_of(&self.buf) {
                    if len == 0 || len > MAX_FRAME {
                        return Err(DriverError::protocol(format!(
                            "impossible frame length {len}"
                        )));
                    }
                    if self.buf.len() >= len {
                        return Ok(self.buf.drain(..len).collect());
                    }
                }
                let mut chunk = [0u8; 4096];
                match self.stream.read(&mut chunk).await? {
                    0 if self.buf.is_empty() => {
                        return Err(DriverError::protocol("device closed the connection"));
                    }
                    0 => return Err(DriverError::protocol("reply was cut short")),
                    n => self.buf.extend_from_slice(&chunk[..n]),
                }
            }
        };
        timeout(self.timeout, read)
            .await
            .map_err(|_| DriverError::Timeout)?
    }
}

/// One UDP request and its reply, with a single repeat because datagrams get lost.
pub struct UdpLink {
    socket: UdpSocket,
    timeout: Duration,
}

impl UdpLink {
    pub async fn open(ep: &Endpoint, default_port: u16) -> DriverResult<Self> {
        let addr = resolve(ep, default_port).await?;
        let socket = UdpSocket::bind(if addr.is_ipv4() {
            "0.0.0.0:0"
        } else {
            "[::]:0"
        })
        .await?;
        socket.connect(addr).await?;
        Ok(Self {
            socket,
            timeout: ep.timeout,
        })
    }

    /// `matches` rejects late replies to an earlier request.
    pub async fn exchange(
        &self,
        frame: &[u8],
        matches: impl Fn(&[u8]) -> bool,
    ) -> DriverResult<Vec<u8>> {
        let mut buf = vec![0u8; 65_536];
        for _ in 0..2 {
            self.socket.send(frame).await?;
            let wait = async {
                loop {
                    let n = self.socket.recv(&mut buf).await?;
                    if matches(&buf[..n]) {
                        return Ok::<_, std::io::Error>(n);
                    }
                }
            };
            match timeout(self.timeout / 2, wait).await {
                Ok(Ok(n)) => return Ok(buf[..n].to_vec()),
                // Windows reports a closed UDP port as a reset on the next receive.
                Ok(Err(e)) if e.kind() == std::io::ErrorKind::ConnectionReset => {
                    return Err(DriverError::Unreachable("UDP port is closed".into()));
                }
                Ok(Err(e)) => return Err(e.into()),
                Err(_) => {}
            }
        }
        Err(DriverError::Timeout)
    }
}

/// Big- and little-endian reads that report a short reply instead of panicking.
pub trait Bytes {
    fn u8_at(&self, i: usize) -> DriverResult<u8>;
    fn be16(&self, i: usize) -> DriverResult<u16>;
    fn le16(&self, i: usize) -> DriverResult<u16>;
    fn be32(&self, i: usize) -> DriverResult<u32>;
    fn le32(&self, i: usize) -> DriverResult<u32>;
    fn slice(&self, from: usize, len: usize) -> DriverResult<&[u8]>;
}

impl Bytes for [u8] {
    fn u8_at(&self, i: usize) -> DriverResult<u8> {
        self.get(i).copied().ok_or_else(short)
    }
    fn be16(&self, i: usize) -> DriverResult<u16> {
        self.slice(i, 2).map(|b| u16::from_be_bytes([b[0], b[1]]))
    }
    fn le16(&self, i: usize) -> DriverResult<u16> {
        self.slice(i, 2).map(|b| u16::from_le_bytes([b[0], b[1]]))
    }
    fn be32(&self, i: usize) -> DriverResult<u32> {
        self.slice(i, 4)
            .map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
    }
    fn le32(&self, i: usize) -> DriverResult<u32> {
        self.slice(i, 4)
            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }
    fn slice(&self, from: usize, len: usize) -> DriverResult<&[u8]> {
        from.checked_add(len)
            .and_then(|to| self.get(from..to))
            .ok_or_else(short)
    }
}

fn short() -> DriverError {
    DriverError::protocol("reply is shorter than the protocol requires")
}

/// Text field from a device: cut at NUL, trimmed, `None` when empty.
pub fn text(bytes: &[u8]) -> Option<String> {
    let end = bytes.iter().position(|b| *b == 0).unwrap_or(bytes.len());
    let s: String = String::from_utf8_lossy(&bytes[..end])
        .chars()
        .filter(|c| !c.is_control())
        .collect();
    let s = s.trim();
    (!s.is_empty()).then(|| s.to_string())
}
