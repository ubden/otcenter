//! A virtual EtherNet/IP device: Logix in a rack, Micro800, SLC 500, MicroLogix and
//! PLC-5. Written from the Rockwell publications 1756-PM020 (Logix data access), the
//! guide to explicit messaging of 2001 and 1770-6.5.16 (PCCC commands).
//!
//! It carries out writes, resets and mode changes the way the manuals describe, so that
//! a test can show that nothing of the kind arrives.

mod objects;
mod pccc;

use std::{
    collections::BTreeMap,
    sync::{
        Mutex,
        atomic::{AtomicU32, Ordering},
    },
};

use crate::Wire;
pub use pccc::{Legacy, LegacyKind};

/// First session number, the one of the public recording of a 1769-L24ER.
const FIRST_SESSION: u32 = 0x1102_1E01;

/// What a module says about itself.
#[derive(Debug, Clone)]
pub struct Module {
    pub vendor: u16,
    pub kind: u16,
    pub code: u16,
    pub revision: (u8, u8),
    pub status: u16,
    pub serial: u32,
    pub name: String,
    /// Attribute 8.
    pub state: u8,
}

impl Module {
    pub fn new(vendor: u16, kind: u16, name: &str) -> Self {
        Self {
            vendor,
            kind,
            code: 0x95,
            revision: (27, 11),
            status: 0x0030,
            serial: 0xC01E_335E,
            name: name.into(),
            state: 3,
        }
    }

    /// Attributes 1 to 7.
    fn attributes(&self) -> Vec<u8> {
        let mut v = Vec::new();
        for word in [self.vendor, self.kind, self.code] {
            v.extend(word.to_le_bytes());
        }
        v.extend([self.revision.0, self.revision.1]);
        v.extend(self.status.to_le_bytes());
        v.extend(self.serial.to_le_bytes());
        v.push(self.name.len() as u8);
        v.extend(self.name.as_bytes());
        v
    }
}

/// How an Ethernet module passes on the answer of the controller. All three were seen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Relay {
    /// As the controller gave it.
    Plain,
    /// With the service code of Unconnected Send.
    Renamed,
    /// As data of an answer to Unconnected Send.
    Wrapped,
}

/// Spoils the next answers in one respect.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Twist {
    /// The context of another request.
    Context,
    Session,
    Command,
    /// Status in the header.
    Status(u32),
}

pub struct EnipState {
    /// Module at the Ethernet port, as ListIdentity shows it.
    pub port: Module,
    /// Modules by slot; empty for a controller without a rack.
    pub rack: BTreeMap<u8, Module>,
    /// Slot of the Logix controller, whose objects the fields below hold.
    pub cpu: u8,
    /// Attributes 1, 2, 3, 4 and 10 of class AC.
    pub changes: [u32; 5],
    /// CPU Lock with a password.
    pub locked: bool,
    pub downloading: bool,
    /// Type and value of each controller tag.
    pub tags: BTreeMap<String, (u16, Vec<u8>)>,
    pub relay: Relay,
    /// Whole CIP answers for the next messages with this service, each used once.
    pub refusals: Vec<(u8, Vec<u8>)>,
    pub twist: Option<Twist>,
    /// Data of the next answer to ListIdentity.
    pub listed: Option<Vec<u8>>,
    /// Processor that is asked with PCCC.
    pub legacy: Option<Legacy>,
}

pub struct EnipDevice {
    pub state: Mutex<EnipState>,
    /// Number of the next session.
    pub sessions: AtomicU32,
    /// Command of every frame.
    pub commands: Mutex<Vec<u16>>,
    /// CIP messages as their target got them, without the route.
    pub seen: Mutex<Vec<Vec<u8>>>,
    pub frames: Mutex<Vec<Vec<u8>>>,
}

#[derive(Default)]
pub struct EnipSession {
    /// 0 until the client has registered.
    handle: u32,
    closed: bool,
}

impl EnipDevice {
    fn new(port: Module, rack: BTreeMap<u8, Module>, cpu: u8) -> Self {
        Self {
            state: Mutex::new(EnipState {
                port,
                rack,
                cpu,
                changes: [5, 1, 0xC580_B203, 0xC580_B203, 0xB847_DEF8],
                locked: false,
                downloading: false,
                tags: BTreeMap::new(),
                relay: Relay::Plain,
                refusals: vec![],
                twist: None,
                listed: None,
                legacy: None,
            }),
            sessions: AtomicU32::new(FIRST_SESSION),
            commands: Mutex::default(),
            seen: Mutex::default(),
            frames: Mutex::default(),
        }
    }

    /// The controller of the public recording, in REMOTE RUN.
    pub fn compactlogix() -> Self {
        let port = Module::new(1, 0x0E, "1769-L24ER-QB1B/A LOGIX5324ER");
        let cpu = Module {
            status: 0x3060,
            ..port.clone()
        };
        Self::new(port, [(0, cpu)].into(), 0)
    }

    /// An Ethernet module in slot 0, an input module in 1 and the controller in 2.
    pub fn controllogix() -> Self {
        let port = Module {
            serial: 0x00A1_B2C3,
            ..Module::new(1, 0x0C, "1756-EN2T/D")
        };
        let cpu = Module {
            code: 56,
            revision: (20, 19),
            status: 0x1060,
            ..Module::new(1, 0x0E, "1756-L63/A LOGIX5563")
        };
        let input = Module::new(1, 0x07, "1756-IB16/A");
        Self::new(port.clone(), [(0, port), (1, input), (2, cpu)].into(), 2)
    }

    pub fn micro850() -> Self {
        let port = Module {
            status: 0x0034,
            ..Module::new(1, 0x0E, "2080-L50E-24QBB")
        };
        Self::new(port, BTreeMap::new(), 0)
    }

    /// Any other device; it answers for itself only.
    pub fn other(vendor: u16, kind: u16, name: &str) -> Self {
        Self::new(Module::new(vendor, kind, name), BTreeMap::new(), 0)
    }

    /// The SLC 5/05 of the explicit messaging guide with the answers of a 5/03.
    pub fn slc() -> Self {
        let port = Module {
            code: 0x13,
            revision: (1, 6),
            status: 0x0060,
            serial: 0xBC1D_3200,
            ..Module::new(1, 0x0E, "1747-L551 A/F - DC 2.19 ")
        };
        Self::new(port, BTreeMap::new(), 0).with(Legacy::slc())
    }

    /// A MicroLogix 1100 with the firmware that a wrong file type stops.
    pub fn micrologix() -> Self {
        Self::other(1, 0x0E, "1763-L16BWA B/14.00").with(Legacy::micrologix())
    }

    pub fn plc5() -> Self {
        Self::other(1, 0x0E, "1785-L40E").with(Legacy::plc5())
    }

    fn with(self, legacy: Legacy) -> Self {
        self.state.lock().unwrap().legacy = Some(legacy);
        self
    }

    pub fn legacy<T>(&self, change: impl FnOnce(&mut Legacy) -> T) -> T {
        change(self.state.lock().unwrap().legacy.as_mut().unwrap())
    }

    pub fn set_status(&self, status: u16) {
        let s = &mut *self.state.lock().unwrap();
        s.rack.get_mut(&s.cpu).unwrap_or(&mut s.port).status = status;
    }

    /// Adds a tag to the program, which moves the values of class AC.
    pub fn edit_tags(&self) {
        let s = &mut *self.state.lock().unwrap();
        s.changes[0] += 1;
        s.changes[2] += 0x100;
    }

    /// Changes the logic alone: only the copy of the AuditValue shows it.
    pub fn edit_logic(&self) {
        for (kind, value) in self.state.lock().unwrap().tags.values_mut() {
            if *kind == 0xC4 {
                value[0] = value[0].wrapping_add(1);
            }
        }
    }

    fn list_identity(s: &mut EnipState) -> Vec<u8> {
        if let Some(data) = s.listed.take() {
            return data;
        }
        // Version, socket address (the only big-endian part), attributes, state.
        let address = [0, 2, 0xAF, 0x12, 10, 161, 1, 3, 0, 0, 0, 0, 0, 0, 0, 0];
        let item = [&[1, 0][..], &address, &s.port.attributes(), &[s.port.state]].concat();
        let len = (item.len() as u16).to_le_bytes();
        [&[1, 0, 0x0C, 0][..], &len, &item].concat()
    }

    /// Unwraps SendRRData. `None` stands for data that is not laid out as it should be.
    fn send(&self, s: &mut EnipState, data: &[u8]) -> Option<Vec<Vec<u8>>> {
        let (head, message) = data.split_at_checked(16)?;
        let len = usize::from(u16::from_le_bytes([head[14], head[15]]));
        let items = [2, 0, 0, 0, 0, 0, 0xB2, 0];
        if head[..4] != [0; 4] || head[6..14] != items || len != message.len() {
            return None;
        }
        let answer = self.object(s, message);
        Some(
            answer
                .map(|a| {
                    let len = (a.len() as u16).to_le_bytes();
                    [&[0; 6][..], &items, &len, &a].concat()
                })
                .into_iter()
                .collect(),
        )
    }
}

impl Wire for EnipDevice {
    type Session = EnipSession;

    fn frame_len(buf: &[u8]) -> Option<usize> {
        buf.get(2..4)
            .map(|b| 24 + usize::from(u16::from_le_bytes([b[0], b[1]])))
    }

    fn reply(&self, session: &mut EnipSession, frame: &[u8]) -> Vec<Vec<u8>> {
        let Some((head, data)) = frame.split_at_checked(24) else {
            return vec![];
        };
        let command = u16::from_le_bytes([head[0], head[1]]);
        let handle = u32::from_le_bytes([head[4], head[5], head[6], head[7]]);
        self.commands.lock().unwrap().push(command);
        self.frames.lock().unwrap().push(frame.to_vec());
        // A packet with unknown options is dropped.
        if session.closed || head[20..] != [0; 4] {
            return vec![];
        }
        let s = &mut *self.state.lock().unwrap();
        let answers = match (command, data) {
            (0x63, []) => Ok(vec![Self::list_identity(s)]),
            (0x65, [1, 0, 0, 0]) if session.handle == 0 => {
                session.handle = self.sessions.fetch_add(1, Ordering::Relaxed);
                Ok(vec![data.to_vec()])
            }
            (0x65, [_, _, 0, 0]) if session.handle == 0 => Err(0x69),
            (0x66, []) => {
                session.closed = true;
                return vec![];
            }
            (0x6F, _) if handle != session.handle || handle == 0 => Err(0x64),
            (0x6F, _) => self.send(s, data).ok_or(0x03),
            (0x63, _) => Err(0x65),
            _ => Err(0x01),
        };
        let (status, bodies): (u32, _) = match answers {
            Ok(bodies) => (0, bodies),
            Err(status) => (status, vec![vec![]]),
        };
        let handle = if command == 0x65 {
            session.handle
        } else {
            handle
        };
        bodies
            .into_iter()
            .map(|body| {
                let mut out = head.to_vec();
                out[2..4].copy_from_slice(&(body.len() as u16).to_le_bytes());
                out[4..8].copy_from_slice(&handle.to_le_bytes());
                out[8..12].copy_from_slice(&status.to_le_bytes());
                match s.twist {
                    Some(Twist::Context) => out[16] ^= 1,
                    Some(Twist::Session) if command == 0x6F => out[4] ^= 1,
                    Some(Twist::Command) => out[0] ^= 0x0C,
                    Some(Twist::Status(status)) if command == 0x6F => {
                        out[2..4].fill(0);
                        out[8..12].copy_from_slice(&status.to_le_bytes());
                        return out;
                    }
                    _ => {}
                }
                out.extend(body);
                out
            })
            .collect()
    }
}
