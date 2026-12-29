//! The connection of a virtual device to a broker.

use std::{io, net::SocketAddr, time::Duration};

use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{
        TcpStream,
        tcp::{OwnedReadHalf, OwnedWriteHalf},
    },
    time::Instant,
};

use super::packet::{Connect, Packet, Publish, Will, decode, encode};

const KEEP_ALIVE: Duration = Duration::from_secs(30);

pub struct Station {
    read: OwnedReadHalf,
    write: OwnedWriteHalf,
    buf: Vec<u8>,
    next_id: u16,
    spoke: Instant,
}

impl Station {
    /// Signs in with a retained will and subscribes to `filter`.
    pub async fn connect(
        broker: SocketAddr,
        client: &str,
        login: Option<(String, String)>,
        will: (String, Vec<u8>),
        filter: String,
    ) -> io::Result<Self> {
        let stream = TcpStream::connect(broker).await?;
        stream.set_nodelay(true)?;
        let (read, write) = stream.into_split();
        let mut s = Self {
            read,
            write,
            buf: Vec::new(),
            next_id: 0,
            spoke: Instant::now(),
        };
        let (user, password) = login.unzip();
        s.send(&Packet::Connect(Connect {
            client: client.into(),
            keep_alive: KEEP_ALIVE.as_secs() as u16,
            clean: true,
            will: Some(Will {
                topic: will.0,
                payload: will.1,
                qos: 1,
                retain: true,
            }),
            user,
            password: password.map(String::into_bytes),
        }))
        .await?;
        if s.next().await? != Packet::ConnAck(0) {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        s.send(&Packet::Subscribe(1, vec![(filter, 1)])).await?;
        Ok(s)
    }

    async fn send(&mut self, packet: &Packet) -> io::Result<()> {
        self.spoke = Instant::now();
        self.write.write_all(&encode(packet)).await
    }

    pub async fn publish(
        &mut self,
        topic: String,
        payload: impl Into<Vec<u8>>,
        qos: u8,
        retain: bool,
    ) -> io::Result<()> {
        self.next_id = self.next_id.checked_add(1).unwrap_or(1);
        let id = self.next_id;
        self.send(&Packet::Publish(Publish {
            topic,
            payload: payload.into(),
            qos,
            retain,
            id,
        }))
        .await
    }

    /// Safe to abandon: what has arrived stays in the buffer.
    async fn next(&mut self) -> io::Result<Packet> {
        let mut chunk = [0u8; 4096];
        loop {
            match decode(&mut self.buf) {
                Ok(Some(p)) => return Ok(p),
                Ok(None) => {}
                Err(_) => return Err(io::ErrorKind::InvalidData.into()),
            }
            match self.read.read(&mut chunk).await? {
                0 => return Err(io::ErrorKind::UnexpectedEof.into()),
                n => self.buf.extend_from_slice(&chunk[..n]),
            }
        }
    }

    /// The next command, or `None` when `wait` is over.
    pub async fn command(&mut self, wait: Duration) -> io::Result<Option<Publish>> {
        if self.spoke.elapsed() > KEEP_ALIVE / 2 {
            self.send(&Packet::PingReq).await?;
        }
        let until = Instant::now() + wait;
        loop {
            match tokio::time::timeout_at(until, self.next()).await {
                Err(_) => return Ok(None),
                Ok(packet) => {
                    if let Packet::Publish(p) = packet? {
                        if p.qos > 0 {
                            self.send(&Packet::PubAck(p.id)).await?;
                        }
                        return Ok(Some(p));
                    }
                }
            }
        }
    }
}
