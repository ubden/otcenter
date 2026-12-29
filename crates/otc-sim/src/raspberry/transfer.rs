//! The server side of the file transfer, version 3 (draft-ietf-secsh-filexfer-02), over
//! the virtual files. It answers reading requests only and notes every packet.

use std::collections::{BTreeMap, HashMap};

use super::{RaspberryState, Received, SimFile};

/// How the file transfer misbehaves.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TransferTrouble {
    #[default]
    None,
    /// The account has no file transfer at all.
    Refused,
    /// The program behind the file transfer is not installed.
    NotInstalled,
    /// Takes requests and says nothing.
    Silent,
    /// Announces a packet of nearly four gigabytes.
    HugePacket,
    /// Ends the connection in the middle of a packet.
    CutOff,
    /// Answers with the number of another request.
    WrongNumber,
    /// A folder with names such as `../../etc/passwd`.
    BadNames,
    /// Every folder holds another folder.
    Bottomless,
    /// Folders without an end.
    EndlessFolder,
    /// Files without an end, whatever size they claim.
    EndlessFile,
}

const STATUS_OK: u32 = 0;
const STATUS_EOF: u32 = 1;
const STATUS_NO_FILE: u32 = 2;
const STATUS_DENIED: u32 = 3;
const STATUS_UNSUPPORTED: u32 = 8;

const FOLDER: u32 = 0o040_000;
const REGULAR: u32 = 0o100_000;
const LINK: u32 = 0o120_000;
/// Entries that one answer about a folder carries.
const PER_ANSWER: usize = 50;

#[derive(Default)]
pub struct Transfer {
    received: Vec<u8>,
    open: HashMap<u32, Open>,
    next: u32,
}

enum Open {
    File(String),
    Folder {
        path: String,
        rest: Vec<(String, Meta)>,
        endless: u64,
    },
}

#[derive(Clone, Copy)]
struct Meta {
    size: u64,
    mode: u32,
    owner: u32,
    modified: u32,
}

/// What to send, and whether to hang up afterwards.
pub struct Reply {
    pub bytes: Vec<u8>,
    pub hang_up: bool,
}

impl Transfer {
    pub fn receive(&mut self, state: &mut RaspberryState, data: &[u8]) -> Reply {
        self.received.extend_from_slice(data);
        let mut reply = Reply {
            bytes: Vec::new(),
            hang_up: false,
        };
        while let Some(packet) = self.next_packet() {
            let answer = self.answer(state, &packet);
            match state.transfer {
                TransferTrouble::Silent => {}
                TransferTrouble::HugePacket => {
                    reply.bytes.extend([0xff, 0xff, 0xff, 0xf0, 2]);
                }
                TransferTrouble::CutOff => {
                    reply.bytes.extend(&answer[..answer.len() / 2]);
                    reply.hang_up = true;
                }
                _ => reply.bytes.extend(answer),
            }
        }
        reply
    }

    fn next_packet(&mut self) -> Option<Vec<u8>> {
        let len = u32::from_be_bytes(self.received.get(..4)?.try_into().ok()?) as usize;
        if self.received.len() < 4 + len || len == 0 {
            return None;
        }
        let packet = self.received[4..4 + len].to_vec();
        self.received.drain(..4 + len);
        Some(packet)
    }

    fn answer(&mut self, state: &mut RaspberryState, packet: &[u8]) -> Vec<u8> {
        let kind = packet[0];
        let mut body = Reader(&packet[1..]);
        if kind == 1 {
            state.received.push(Received::File { kind, flags: None });
            return Writer::new(2).u32(3).done();
        }
        let mut id = body.u32();
        let first = body.text();
        let flags = (kind == 3).then(|| body.u32());
        state.received.push(Received::File { kind, flags });
        if state.transfer == TransferTrouble::WrongNumber {
            id += 1;
        }
        let path = String::from_utf8_lossy(first).into_owned();
        match kind {
            // OPEN
            3 if flags == Some(1) => match find(state, &path) {
                Found::File(f) if f.mode & 0o004 == 0 => status(id, STATUS_DENIED),
                Found::File(f) if f.link.is_none() => self.handle(id, Open::File(path)),
                _ => status(id, STATUS_NO_FILE),
            },
            // CLOSE
            4 => {
                let known = number(first).and_then(|n| self.open.remove(&n));
                status(
                    id,
                    if known.is_some() {
                        STATUS_OK
                    } else {
                        STATUS_NO_FILE
                    },
                )
            }
            // READ
            5 => {
                let offset = body.u64() as usize;
                let len = body.u32() as usize;
                let Some(Open::File(path)) = number(first).and_then(|n| self.open.get(&n)) else {
                    return status(id, STATUS_NO_FILE);
                };
                if state.transfer == TransferTrouble::EndlessFile {
                    return Writer::new(103).u32(id).text(&vec![b'x'; len]).done();
                }
                match find(state, path) {
                    Found::File(f) if offset < f.bytes.len() => {
                        let end = (offset + len).min(f.bytes.len());
                        Writer::new(103).u32(id).text(&f.bytes[offset..end]).done()
                    }
                    Found::File(_) => status(id, STATUS_EOF),
                    _ => status(id, STATUS_NO_FILE),
                }
            }
            // LSTAT
            7 => match find(state, &path) {
                Found::File(f) => Writer::new(105).u32(id).attributes(meta(f)).done(),
                Found::Folder(_) => Writer::new(105).u32(id).attributes(FOLDER_META).done(),
                Found::Nothing => status(id, STATUS_NO_FILE),
            },
            // OPENDIR
            11 => match find(state, &path) {
                Found::Folder(entries) => {
                    let mut rest = vec![(".".into(), FOLDER_META), ("..".into(), FOLDER_META)];
                    match state.transfer {
                        TransferTrouble::BadNames => {
                            rest.push(("../../etc/passwd".into(), FOLDER_META));
                        }
                        TransferTrouble::Bottomless => rest.push(("deeper".into(), FOLDER_META)),
                        _ => rest.extend(entries),
                    }
                    let folder = Open::Folder {
                        path,
                        rest,
                        endless: 0,
                    };
                    self.handle(id, folder)
                }
                _ => status(id, STATUS_NO_FILE),
            },
            // READDIR
            12 => {
                let open = number(first).and_then(|n| self.open.get_mut(&n));
                let Some(Open::Folder {
                    path,
                    rest,
                    endless,
                }) = open
                else {
                    return status(id, STATUS_NO_FILE);
                };
                if state.transfer == TransferTrouble::EndlessFolder {
                    *rest = (0..PER_ANSWER as u64)
                        .map(|n| (format!("f{}", *endless * 100 + n), FILE_META))
                        .collect();
                    *endless += 1;
                }
                if rest.is_empty() {
                    return status(id, STATUS_EOF);
                }
                let part: Vec<_> = rest.drain(..rest.len().min(PER_ANSWER)).collect();
                let mut out = Writer::new(104).u32(id).u32(part.len() as u32);
                for (name, meta) in part {
                    let long = format!("-rw-r--r-- 1 root root {} Jan 1 {path}/{name}", meta.size);
                    out = out
                        .text(name.as_bytes())
                        .text(long.as_bytes())
                        .attributes(meta);
                }
                out.done()
            }
            // READLINK
            19 => match find(state, &path) {
                Found::File(SimFile {
                    link: Some(target), ..
                }) => Writer::new(104)
                    .u32(id)
                    .u32(1)
                    .text(target.as_bytes())
                    .text(target.as_bytes())
                    .u32(0)
                    .done(),
                _ => status(id, STATUS_NO_FILE),
            },
            _ => status(id, STATUS_UNSUPPORTED),
        }
    }

    fn handle(&mut self, id: u32, open: Open) -> Vec<u8> {
        self.next += 1;
        self.open.insert(self.next, open);
        Writer::new(102)
            .u32(id)
            .text(&self.next.to_be_bytes())
            .done()
    }
}

const FOLDER_META: Meta = Meta {
    size: 4096,
    mode: FOLDER | 0o755,
    owner: 0,
    modified: 1_760_000_000,
};
const FILE_META: Meta = Meta {
    size: 1,
    mode: REGULAR | 0o644,
    ..FOLDER_META
};

enum Found<'a> {
    File(&'a SimFile),
    Folder(BTreeMap<String, Meta>),
    Nothing,
}

/// The state holds files only; a folder is whatever stands in front of one.
fn find<'a>(state: &'a RaspberryState, path: &str) -> Found<'a> {
    if state.transfer == TransferTrouble::Bottomless && path.contains("deeper") {
        return Found::Folder(BTreeMap::new());
    }
    if let Some(file) = state.files.get(path) {
        return Found::File(file);
    }
    let front = format!("{}/", path.trim_end_matches('/'));
    let mut entries = BTreeMap::new();
    for (name, file) in &state.files {
        if let Some(rest) = name.strip_prefix(&front) {
            match rest.split_once('/') {
                Some((folder, _)) => entries.insert(folder.to_owned(), FOLDER_META),
                None => entries.insert(rest.to_owned(), meta(file)),
            };
        }
    }
    match entries.is_empty() {
        true => Found::Nothing,
        false => Found::Folder(entries),
    }
}

fn meta(file: &SimFile) -> Meta {
    Meta {
        size: file.bytes.len() as u64,
        mode: file.mode | if file.link.is_some() { LINK } else { REGULAR },
        owner: file.owner,
        modified: file.modified,
    }
}

fn number(handle: &[u8]) -> Option<u32> {
    Some(u32::from_be_bytes(handle.try_into().ok()?))
}

fn status(id: u32, code: u32) -> Vec<u8> {
    Writer::new(101)
        .u32(id)
        .u32(code)
        .text(b"virtual")
        .text(b"en")
        .done()
}

struct Writer(Vec<u8>);

impl Writer {
    fn new(kind: u8) -> Self {
        Self(vec![0, 0, 0, 0, kind])
    }

    fn u32(mut self, v: u32) -> Self {
        self.0.extend(v.to_be_bytes());
        self
    }

    fn text(mut self, v: &[u8]) -> Self {
        self.0.extend((v.len() as u32).to_be_bytes());
        self.0.extend(v);
        self
    }

    /// Size, owner, mode and times, as OpenSSH sends them.
    fn attributes(mut self, m: Meta) -> Self {
        self.0.extend(0xfu32.to_be_bytes());
        self.0.extend(m.size.to_be_bytes());
        for v in [m.owner, m.owner, m.mode, m.modified, m.modified] {
            self.0.extend(v.to_be_bytes());
        }
        self
    }

    fn done(mut self) -> Vec<u8> {
        let len = (self.0.len() - 4) as u32;
        self.0[..4].copy_from_slice(&len.to_be_bytes());
        self.0
    }
}

/// Reads fields; what is missing counts as zero or empty.
struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> &'a [u8] {
        let (head, rest) = self.0.split_at(n.min(self.0.len()));
        self.0 = rest;
        head
    }

    fn u32(&mut self) -> u32 {
        self.take(4).iter().fold(0, |v, b| v << 8 | u32::from(*b))
    }

    fn u64(&mut self) -> u64 {
        u64::from(self.u32()) << 32 | u64::from(self.u32())
    }

    fn text(&mut self) -> &'a [u8] {
        let len = self.u32() as usize;
        self.take(len)
    }
}
