//! The reading half of the SSH file transfer, version 3 (draft-ietf-secsh-filexfer-02),
//! which is what OpenSSH speaks. Other packets do not exist here.

use std::time::Duration;

use otc_core::{DriverError, DriverResult};
use tokio::{
    io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt},
    time::{Instant, timeout_at},
};

use super::permit::{self, Request, file};

const VERSION: u8 = 2;
const STATUS: u8 = 101;
const HANDLE: u8 = 102;
const DATA: u8 = 103;
const NAME: u8 = 104;
const ATTRS: u8 = 105;

const END_OF_FILE: u32 = 1;
const NO_SUCH_FILE: u32 = 2;
const PERMISSION_DENIED: u32 = 3;

/// Longest packet that OpenSSH sends.
const MAX_PACKET: usize = 256 * 1024;
const PART: u32 = 32 * 1024;
const MAX_HANDLE: usize = 256;
const MAX_NAME: usize = 255;
const MAX_TARGET: usize = 4096;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    File,
    Folder,
    Link,
    /// A device, a pipe or a socket.
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Attributes {
    pub kind: Kind,
    pub size: u64,
    pub mode: u32,
    pub owner: Option<(u32, u32)>,
    pub modified: Option<u32>,
}

/// Why one file or folder cannot be read, while the connection stays usable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    Absent,
    NoRight,
    TooLarge,
    /// Any other status: a fault of the card or a file system without an answer.
    Failed,
}

pub type Answer<T> = DriverResult<Result<T, Refusal>>;

pub struct Files<S> {
    stream: S,
    next: u32,
    wait: Duration,
    end: Instant,
}

impl<S: AsyncRead + AsyncWrite + Unpin + Send> Files<S> {
    /// `wait` applies to each request, `end` to everything together.
    pub async fn start(stream: S, wait: Duration, end: Instant) -> DriverResult<Self> {
        let mut files = Self {
            stream,
            next: 0,
            wait,
            end,
        };
        files.send(file::INIT, &3u32.to_be_bytes()).await?;
        let (kind, body) = files.receive().await?;
        match (kind, Fields(&body).number()?) {
            (VERSION, 3..) => Ok(files),
            _ => Err(DriverError::protocol(
                "the file transfer did not start as version 3",
            )),
        }
    }

    pub async fn look(&mut self, path: &[u8]) -> Answer<Attributes> {
        let (kind, body) = self.ask(file::LSTAT, &text(path)).await?;
        match kind {
            ATTRS => Ok(Ok(Fields(&body).attributes()?)),
            _ => refusal(kind, &body),
        }
    }

    /// Names in a folder, without `.` and `..`, sorted. At most `most` of them.
    pub async fn list(&mut self, path: &[u8], most: usize) -> Answer<Vec<(Vec<u8>, Attributes)>> {
        let handle = match self.open(file::OPEN_DIR, path).await? {
            Ok(handle) => handle,
            Err(why) => return Ok(Err(why)),
        };
        let mut found: Vec<(Vec<u8>, Attributes)> = Vec::new();
        let mut received = 0;
        let result = 'all: loop {
            let (kind, body) = self.ask(file::READ_DIR, &text(&handle)).await?;
            if kind != NAME {
                match refusal::<()>(kind, &body)? {
                    Err(Refusal::Absent) if status(&body) == Some(END_OF_FILE) => break Ok(()),
                    Err(why) => break Err(why),
                    Ok(()) => {}
                }
            }
            let mut fields = Fields(&body);
            let count = fields.number()?;
            if count == 0 {
                return Err(DriverError::protocol("a list of files without an entry"));
            }
            for _ in 0..count {
                // The two dots count as well, or a folder of nothing else would never end.
                received += 1;
                if received > most + 2 {
                    break 'all Err(Refusal::TooLarge);
                }
                let name = fields.text()?;
                fields.text()?;
                let attributes = fields.attributes()?;
                if name == b"." || name == b".." {
                    continue;
                }
                if name.is_empty()
                    || name.len() > MAX_NAME
                    || name.contains(&b'/')
                    || name.contains(&0)
                {
                    return Err(DriverError::protocol("an impossible file name"));
                }
                found.push((name.to_vec(), attributes));
            }
        };
        self.close(&handle).await?;
        if let Err(why) = result {
            return Ok(Err(why));
        }
        found.sort_by(|a, b| a.0.cmp(&b.0));
        if found.windows(2).any(|w| w[0].0 == w[1].0) {
            return Err(DriverError::protocol("a folder names a file twice"));
        }
        Ok(Ok(found))
    }

    /// The whole file, or `TooLarge` once it proves longer than `most`.
    pub async fn read(&mut self, path: &[u8], most: usize) -> Answer<Vec<u8>> {
        let handle = match self.open(file::OPEN, path).await? {
            Ok(handle) => handle,
            Err(why) => return Ok(Err(why)),
        };
        let mut bytes: Vec<u8> = Vec::new();
        let result = loop {
            let mut request = text(&handle);
            request.extend((bytes.len() as u64).to_be_bytes());
            request.extend(PART.to_be_bytes());
            let (kind, body) = self.ask(file::READ, &request).await?;
            if kind != DATA {
                match refusal::<()>(kind, &body)? {
                    Err(Refusal::Absent) if status(&body) == Some(END_OF_FILE) => break Ok(()),
                    Err(why) => break Err(why),
                    Ok(()) => {}
                }
            }
            let part = Fields(&body).text()?;
            if part.is_empty() || part.len() > PART as usize {
                return Err(DriverError::protocol("a part of a file has a wrong length"));
            }
            bytes.extend_from_slice(part);
            if bytes.len() > most {
                break Err(Refusal::TooLarge);
            }
        };
        self.close(&handle).await?;
        Ok(result.map(|()| bytes))
    }

    pub async fn target(&mut self, path: &[u8]) -> Answer<Vec<u8>> {
        let (kind, body) = self.ask(file::READ_LINK, &text(path)).await?;
        if kind != NAME {
            return refusal(kind, &body);
        }
        let mut fields = Fields(&body);
        let count = fields.number()?;
        let target = fields.text()?;
        match count == 1 && target.len() <= MAX_TARGET {
            true => Ok(Ok(target.to_vec())),
            false => Err(DriverError::protocol("an impossible target of a link")),
        }
    }

    async fn open(&mut self, kind: u8, path: &[u8]) -> Answer<Vec<u8>> {
        let mut request = text(path);
        if kind == file::OPEN {
            request.extend(file::FOR_READING.to_be_bytes());
            // No attributes: they would only matter for a new file.
            request.extend(0u32.to_be_bytes());
        }
        let (kind, body) = self.ask(kind, &request).await?;
        if kind != HANDLE {
            return refusal(kind, &body);
        }
        match Fields(&body).text()? {
            handle if handle.len() <= MAX_HANDLE => Ok(Ok(handle.to_vec())),
            _ => Err(DriverError::protocol("an impossible file handle")),
        }
    }

    async fn close(&mut self, handle: &[u8]) -> DriverResult<()> {
        self.ask(file::CLOSE, &text(handle)).await.map(|_| ())
    }

    /// One request and its reply, without the number that ties them together.
    async fn ask(&mut self, kind: u8, request: &[u8]) -> DriverResult<(u8, Vec<u8>)> {
        self.next = self.next.wrapping_add(1);
        let id = self.next.to_be_bytes();
        self.send(kind, &[&id, request].concat()).await?;
        let (kind, body) = self.receive().await?;
        match body.strip_prefix(&id) {
            Some(rest) => Ok((kind, rest.to_vec())),
            None => Err(DriverError::protocol(
                "the file transfer answered another request",
            )),
        }
    }

    /// The one place that sends a packet.
    async fn send(&mut self, kind: u8, body: &[u8]) -> DriverResult<()> {
        permit::check(match kind {
            file::OPEN => Request::Open {
                flags: flags_of(body),
            },
            _ => Request::File(kind),
        })?;
        let mut packet = Vec::with_capacity(body.len() + 5);
        packet.extend((body.len() as u32 + 1).to_be_bytes());
        packet.push(kind);
        packet.extend_from_slice(body);
        let until = self.until()?;
        timeout_at(until, async {
            self.stream.write_all(&packet).await?;
            self.stream.flush().await
        })
        .await
        .map_err(|_| DriverError::Timeout)??;
        Ok(())
    }

    async fn receive(&mut self) -> DriverResult<(u8, Vec<u8>)> {
        let until = self.until()?;
        let read = async {
            let first = match self.stream.read_u8().await {
                // The computer takes the request even when no program stands behind it.
                Err(_) if self.next == 0 => {
                    return Err(DriverError::Unsupported(
                        "the computer offers this account no file transfer; is sftp-server installed?"
                            .into(),
                    ));
                }
                first => first?,
            };
            let mut rest = [0; 3];
            self.stream.read_exact(&mut rest).await?;
            let len = u32::from_be_bytes([first, rest[0], rest[1], rest[2]]) as usize;
            if len == 0 || len > MAX_PACKET {
                return Err(DriverError::protocol(format!(
                    "impossible length {len} in the file transfer"
                )));
            }
            let kind = self.stream.read_u8().await?;
            let mut body = Vec::new();
            let mut rest = (&mut self.stream).take(len as u64 - 1);
            rest.read_to_end(&mut body).await?;
            match body.len() == len - 1 {
                true => Ok((kind, body)),
                false => Err(DriverError::protocol("the file transfer was cut short")),
            }
        };
        timeout_at(until, read)
            .await
            .map_err(|_| DriverError::Timeout)?
    }

    fn until(&self) -> DriverResult<Instant> {
        let now = Instant::now();
        if now >= self.end {
            return Err(DriverError::protocol(
                "reading the files takes longer than allowed; choose fewer folders",
            ));
        }
        Ok((now + self.wait).min(self.end))
    }
}

fn text(bytes: &[u8]) -> Vec<u8> {
    let mut out = (bytes.len() as u32).to_be_bytes().to_vec();
    out.extend_from_slice(bytes);
    out
}

/// Flags of a request to open a file: number, path, flags. A request that does not have
/// this form gets flags that no permit allows.
fn flags_of(body: &[u8]) -> u32 {
    let mut fields = Fields(body);
    let mut read = || {
        fields.number()?;
        fields.text()?;
        fields.number()
    };
    read().unwrap_or(u32::MAX)
}

fn status(body: &[u8]) -> Option<u32> {
    Fields(body).number().ok()
}

fn refusal<T>(kind: u8, body: &[u8]) -> Answer<T> {
    if kind != STATUS {
        return Err(DriverError::protocol(format!(
            "unexpected packet {kind} in the file transfer"
        )));
    }
    Ok(Err(match Fields(body).number()? {
        0 => return Err(DriverError::protocol("a file request got no answer")),
        END_OF_FILE | NO_SUCH_FILE => Refusal::Absent,
        PERMISSION_DENIED => Refusal::NoRight,
        _ => Refusal::Failed,
    }))
}

struct Fields<'a>(&'a [u8]);

impl<'a> Fields<'a> {
    fn take(&mut self, n: usize) -> DriverResult<&'a [u8]> {
        let (head, rest) = self
            .0
            .split_at_checked(n)
            .ok_or_else(|| DriverError::protocol("a packet of the file transfer is too short"))?;
        self.0 = rest;
        Ok(head)
    }

    fn number(&mut self) -> DriverResult<u32> {
        let b = self.take(4)?;
        Ok(u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn text(&mut self) -> DriverResult<&'a [u8]> {
        let len = self.number()? as usize;
        self.take(len)
    }

    fn attributes(&mut self) -> DriverResult<Attributes> {
        let has = self.number()?;
        let size = match has & 1 {
            0 => 0,
            _ => u64::from(self.number()?) << 32 | u64::from(self.number()?),
        };
        let owner = match has & 2 {
            0 => None,
            _ => Some((self.number()?, self.number()?)),
        };
        let mode = match has & 4 {
            0 => 0,
            _ => self.number()?,
        };
        let modified = match has & 8 {
            0 => None,
            _ => {
                self.number()?;
                Some(self.number()?)
            }
        };
        if has & 0x8000_0000 != 0 {
            for _ in 0..self.number()? {
                self.text()?;
                self.text()?;
            }
        }
        Ok(Attributes {
            kind: match mode & 0o170_000 {
                0o100_000 => Kind::File,
                0o040_000 => Kind::Folder,
                0o120_000 => Kind::Link,
                _ => Kind::Other,
            },
            size,
            mode: mode & 0o7777,
            owner,
            modified,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_request_to_write_never_leaves() {
        let open = |flags: u32| {
            let mut body = 1u32.to_be_bytes().to_vec();
            body.extend(text(b"/etc/hosts"));
            body.extend(flags.to_be_bytes());
            body.extend(0u32.to_be_bytes());
            permit::check(Request::Open {
                flags: flags_of(&body),
            })
        };
        assert_eq!(open(1), Ok(()));
        // Write, append, create, empty, only new, and all of them with reading.
        for flags in [0, 2, 3, 4, 5, 8, 9, 0x10, 0x11, 0x1a, 0x20, 0x3f] {
            assert!(matches!(open(flags), Err(DriverError::Blocked(_))));
        }
        assert_eq!(flags_of(b"short"), u32::MAX);
    }

    #[tokio::test]
    async fn packets_outside_the_list_are_blocked_before_a_byte_leaves() {
        let (ours, mut theirs) = tokio::io::duplex(1024);
        let end = Instant::now() + Duration::from_secs(5);
        let mut files = Files {
            stream: ours,
            next: 0,
            wait: Duration::from_secs(1),
            end,
        };
        // Write, set attributes, remove, make, delete a folder, rename, link, extensions.
        for kind in [6, 9, 10, 13, 14, 15, 18, 20, 200] {
            let sent = files.send(kind, b"\0\0\0\x01").await;
            assert!(matches!(sent, Err(DriverError::Blocked(_))), "{kind}");
        }
        drop(files);
        let mut received = Vec::new();
        theirs.read_to_end(&mut received).await.unwrap();
        assert_eq!(received, b"");
    }

    #[test]
    fn short_and_senseless_packets_are_errors() {
        assert!(Fields(b"\0\0\0").number().is_err());
        assert!(Fields(b"\xff\xff\xff\xffab").text().is_err());
        assert!(Fields(b"\0\0\0\x0f\0\0").attributes().is_err());
        // Four thousand million extensions of which none follows.
        assert!(Fields(b"\x80\0\0\0\xff\xff\xff\xff").attributes().is_err());
        assert!(refusal::<()>(STATUS, &[0; 4]).is_err());
        assert!(refusal::<()>(99, &[0; 4]).is_err());
    }
}
