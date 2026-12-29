//! A virtual Omron CPU that speaks FINS over UDP and TCP, written from the
//! communications manuals W342 (commands) and W421 (Ethernet units).
//!
//! It carries out RUN and STOP the way the manuals describe, including the frames
//! that are cut short, so that a test can show that nothing of the kind arrives.

use std::{collections::BTreeMap, sync::Mutex};

use crate::Wire;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FinsKind {
    /// CS, CJ and CP.
    Classic,
    /// Answers "normal" to some commands that it does not carry out.
    Nj,
}

pub struct FinsState {
    /// 0 PROGRAM, 2 MONITOR, 4 RUN.
    pub mode: u8,
    /// Bits of the status byte besides "running", such as 0x80 for standby, in which
    /// no program is executed.
    pub status: u8,
    pub fatal: u16,
    pub non_fatal: u16,
    pub error_code: u16,
    pub message: String,
    /// Average, longest and shortest cycle in 0.1 ms.
    pub cycle: [u32; 3],
    /// A90 to A99: date of the program, date of the parameters, A98, read locks.
    pub changes: [u16; 10],
    /// The program area up to its last address.
    pub program: Vec<u8>,
    /// Words of each parameter area.
    pub parameters: BTreeMap<u16, Vec<u16>>,
    /// CIO area: value and forced bits of each word.
    pub cio: Vec<u16>,
    pub forced: Vec<u16>,
    /// End codes for the next requests with this command, each used once.
    pub refusals: Vec<([u8; 2], Vec<u8>)>,
    /// Error of a FINS/TCP server that turns the client away.
    pub tcp_error: Option<u32>,
    /// Sends a connection check glued to the front of each TCP reply.
    pub probes: bool,
    /// Sends the answer to an older request first.
    pub late_reply: bool,
    /// Sends TCP replies in pieces of this size.
    pub piece: Option<usize>,
    /// Answers in the name of another node.
    pub answers_as: Option<u8>,
}

pub struct FinsPlc {
    pub model: String,
    pub versions: [String; 2],
    /// 40 bytes "for system use" of CPU UNIT DATA READ.
    pub system: [u8; 40],
    /// Program area in units of 2048 bytes.
    pub program_size: u16,
    pub dm_words: u16,
    /// Unit address and model on the CPU bus, in ascending order.
    pub units: Vec<(u8, String)>,
    pub node: u8,
    pub kind: FinsKind,
    pub state: Mutex<FinsState>,
    /// Command code and data of every request, to prove that monitoring never writes.
    pub seen: Mutex<Vec<([u8; 2], Vec<u8>)>>,
    /// The FINS frames themselves, without the TCP header.
    pub frames: Mutex<Vec<Vec<u8>>>,
}

#[derive(Default)]
pub struct FinsSession {
    /// Node number given to a TCP client.
    client: Option<u8>,
    closed: bool,
}

/// End code, and the data that comes with it.
type Answer = Result<Vec<u8>, (u8, u8)>;

fn word(data: &[u8], at: usize) -> u16 {
    u16::from_be_bytes([data[at], data[at + 1]])
}

fn padded(text: &str, len: usize, with: u8) -> Vec<u8> {
    let mut v = text.as_bytes().to_vec();
    v.resize(len, with);
    v
}

impl FinsPlc {
    fn new(model: &str, versions: [&str; 2], program_size: u16) -> Self {
        let sizes = [(0x8010, 512), (0x8012, 1280), (0x8013, 512), (0x8002, 5184)];
        Self {
            model: model.into(),
            versions: versions.map(Into::into),
            system: [0; 40],
            program_size,
            dm_words: 32_768,
            units: vec![(0, model.into())],
            node: 0xC8,
            kind: FinsKind::Classic,
            state: Mutex::new(FinsState {
                mode: 4,
                status: 0x04,
                fatal: 0,
                non_fatal: 0,
                error_code: 0,
                message: String::new(),
                cycle: [650, 700, 600],
                changes: [0x0530, 0x2914, 0x2612, 2, 0x1500, 0x0109, 0x2612, 2, 0, 0],
                // More than one block, and not a multiple of the block size.
                program: (0..2500u32).map(|i| (i * 7 % 251) as u8).collect(),
                parameters: sizes
                    .into_iter()
                    .map(|(area, len): (u16, u16)| (area, (0..len).map(|i| i ^ area).collect()))
                    .collect(),
                cio: vec![0; 6144],
                forced: vec![0; 6144],
                refusals: vec![],
                tcp_error: None,
                probes: false,
                late_reply: false,
                piece: None,
                answers_as: None,
            }),
            seen: Mutex::default(),
            frames: Mutex::default(),
        }
    }

    /// The compact CPU of the public network recording.
    pub fn cp1l() -> Self {
        let mut plc = Self::new("CP1L-EL20DR-D", ["01.00", "01.06"], 10);
        (plc.system[19], plc.system[37], plc.system[39]) = (1, 1, 3);
        plc.dm_words = 10_768;
        plc
    }

    /// A rack CPU with its built-in EtherNet/IP port as CPU bus unit 0.
    pub fn cj2m() -> Self {
        let mut plc = Self::new("CJ2M-CPU32", ["02.00", ""], 20);
        plc.units.push((0x10, "CJ2M-EIP21".into()));
        plc
    }

    /// A rack CPU for which the manuals describe the read locks in A99.
    pub fn cs1g() -> Self {
        Self::new("CS1G_CPU44H", ["04.00", ""], 60)
    }

    pub fn nj501() -> Self {
        Self {
            kind: FinsKind::Nj,
            ..Self::new("NJ501-1300", ["01.01", ""], 20)
        }
    }

    /// Overwrites part of the program the way an online edit does.
    pub fn edit_program(&self, at: usize, code: &[u8]) {
        let mut s = self.state.lock().unwrap();
        s.program[at..at + code.len()].copy_from_slice(code);
        s.changes[0] += 0x0100;
    }

    pub fn edit_parameter(&self, area: u16, at: usize, value: u16) {
        let mut s = self.state.lock().unwrap();
        if let Some(words) = s.parameters.get_mut(&area) {
            words[at] = value;
        }
        s.changes[4] += 0x0100;
    }

    pub fn set_input(&self, word: usize, bit: u8, on: bool, forced: bool) {
        let s = &mut *self.state.lock().unwrap();
        for (words, on) in [(&mut s.cio, on), (&mut s.forced, forced)] {
            words[word] = words[word] & !(1 << bit) | u16::from(on) << bit;
        }
    }

    fn cpu_data(&self) -> Vec<u8> {
        let mut v = padded(&self.model, 16, 0);
        v.extend(b"    ");
        for version in &self.versions {
            v.extend(padded(version, 10, 0));
        }
        v.extend(self.system);
        v.extend(self.program_size.to_be_bytes());
        v.push(0x17);
        v.extend(self.dm_words.to_be_bytes());
        v.extend([8, 0, 0, 0, 0, 0, 0]);
        v
    }

    fn memory(s: &FinsState, data: &[u8]) -> Answer {
        if data.len() != 6 {
            return Err((0x10, if data.len() < 6 { 2 } else { 1 }));
        }
        let (start, count) = (word(data, 1) as usize, word(data, 4) as usize);
        let auxiliary: Vec<u16> = (0..960)
            .map(|a: usize| {
                let at = a.checked_sub(90).filter(|i| *i < 10);
                at.map_or(0, |i| s.changes[i])
            })
            .collect();
        let area = match data[0] {
            0xB0 | 0xF0 => &s.cio,
            0xB3 => &auxiliary,
            _ => return Err((0x11, 1)),
        };
        if data[3] != 0 || start >= area.len() {
            return Err((0x11, 3));
        }
        let words = area.get(start..start + count).ok_or((0x11, 4))?;
        Ok((start..)
            .zip(words)
            .flat_map(|(at, value)| {
                // Forced bits come first, then the present values.
                let forced = (data[0] == 0xF0).then(|| s.forced[at].to_be_bytes());
                forced.into_iter().flatten().chain(value.to_be_bytes())
            })
            .collect())
    }

    fn parameters(&self, s: &FinsState, data: &[u8]) -> Answer {
        if self.kind == FinsKind::Nj {
            return Ok(vec![]);
        }
        if data.len() != 6 {
            return Err((0x10, if data.len() < 6 { 2 } else { 1 }));
        }
        let (start, count) = (word(data, 2) as usize, word(data, 4) as usize);
        let area = s.parameters.get(&word(data, 0)).ok_or((0x11, 1))?;
        if start >= area.len() {
            return Err((0x11, 3));
        }
        if count > 498 {
            return Err((0x11, 8));
        }
        let words = area.get(start..start + count).ok_or((0x11, 4))?;
        let last = if start + count == area.len() {
            0x8000
        } else {
            0
        };
        let mut out = data[..4].to_vec();
        out.extend((count as u16 | last).to_be_bytes());
        out.extend(words.iter().flat_map(|w| w.to_be_bytes()));
        Ok(out)
    }

    fn program(&self, s: &FinsState, data: &[u8]) -> Answer {
        if self.kind == FinsKind::Nj {
            return Err((0x04, 1));
        }
        if data.len() != 8 {
            return Err((0x10, if data.len() < 8 { 2 } else { 1 }));
        }
        if s.changes[9] & 0b1001 != 0 {
            return Err((0x20, 2));
        }
        if data[..2] != [0xFF, 0xFF] {
            return Err((0x11, 6));
        }
        let start = u32::from_be_bytes([data[2], data[3], data[4], data[5]]) as usize;
        let count = word(data, 6) as usize;
        if !start.is_multiple_of(4) || !count.is_multiple_of(4) || count > 992 {
            return Err((0x11, 0x0C));
        }
        let rest = s.program.get(start..).filter(|r| !r.is_empty());
        let rest = rest.ok_or((0x11, 3))?;
        let part = &rest[..count.min(rest.len())];
        let last = if part.len() == rest.len() { 0x8000 } else { 0 };
        let mut out = data[..6].to_vec();
        out.extend((part.len() as u16 | last).to_be_bytes());
        out.extend(part);
        Ok(out)
    }

    /// Without its data RUN means MONITOR; an NJ reports an error and starts anyway.
    fn run(&self, s: &mut FinsState, data: &[u8]) -> Answer {
        match (self.kind, data) {
            (_, [0xFF, 0xFF, mode @ (2 | 4)]) => s.mode = *mode,
            (FinsKind::Classic, [] | [_, _]) => s.mode = 2,
            (FinsKind::Nj, [] | [_, _]) => {
                s.mode = 4;
                return Err((0x04, 1));
            }
            _ => return Err((0x10, 4)),
        }
        Ok(vec![])
    }

    fn units(&self, data: &[u8]) -> Answer {
        let (from, count) = match data {
            [from] => (*from, 25),
            [from, count @ 1..=25] => (*from, usize::from(*count)),
            _ => return Err((0x11, 0x0C)),
        };
        let all: Vec<_> = self.units.iter().filter(|(a, _)| *a >= from).collect();
        let shown = &all[..count.min(all.len())];
        let last = if shown.len() == all.len() { 0x80 } else { 0 };
        let mut out = vec![shown.len() as u8 | last];
        for (address, model) in shown {
            out.push(*address);
            out.extend(padded(model, 20, b' '));
        }
        Ok(out)
    }

    fn status(s: &FinsState) -> Vec<u8> {
        let running = s.mode != 0 && s.fatal == 0 && s.status & 0x80 == 0;
        let mut v = vec![s.status | u8::from(running), s.mode];
        for w in [s.fatal, s.non_fatal, 0, s.error_code] {
            v.extend(w.to_be_bytes());
        }
        v.extend(padded(&s.message, 16, b' '));
        v
    }

    fn execute(&self, command: [u8; 2], data: &[u8]) -> Vec<u8> {
        let mut s = self.state.lock().unwrap();
        if let Some(i) = s.refusals.iter().position(|(c, _)| *c == command) {
            return s.refusals.remove(i).1;
        }
        let answer = match (command, data) {
            ([0x01, 0x01], _) => Self::memory(&s, data),
            ([0x02, 0x01], _) => self.parameters(&s, data),
            ([0x03, 0x06], _) => self.program(&s, data),
            ([0x04, 0x01], _) => self.run(&mut s, data),
            ([0x04, 0x02], _) => {
                s.mode = 0;
                Ok(vec![])
            }
            ([0x05, 0x01], [0]) => Ok(self.cpu_data()),
            ([0x05, 0x02], _) => self.units(data),
            ([0x06, 0x01], []) => Ok(Self::status(&s)),
            ([0x06, 0x20], _) if s.mode == 0 => Err((0x22, 3)),
            ([0x06, 0x20], [0]) => {
                s.cycle = [0; 3];
                Ok(vec![])
            }
            ([0x06, 0x20], [1]) => Ok(s.cycle.iter().flat_map(|c| c.to_be_bytes()).collect()),
            ([0x05 | 0x06, 0x01] | [0x06, 0x20], _) => Err((0x10, 1)),
            _ => Err((0x04, 1)),
        };
        let flags = u8::from(s.fatal != 0) << 7 | u8::from(s.non_fatal != 0) << 6;
        match answer {
            Ok(data) => [vec![0, flags], data].concat(),
            Err((main, sub)) => vec![main, sub | flags],
        }
    }

    /// Answers one FINS frame. `client` replaces an unknown source node.
    fn frame(&self, frame: &[u8], client: u8) -> Vec<Vec<u8>> {
        self.frames.lock().unwrap().push(frame.to_vec());
        let [
            0x80,
            0,
            0..=7,
            dna,
            da1,
            da2,
            sna,
            sa1,
            sa2,
            sid,
            main,
            sub,
            data @ ..,
        ] = frame
        else {
            return vec![];
        };
        self.seen
            .lock()
            .unwrap()
            .push(([*main, *sub], data.to_vec()));
        let end = if ![0, self.node].contains(da1) || *dna != 0 {
            // Nobody answers for the other node.
            vec![0x82, 0x05, *dna, *da1]
        } else if *da2 != 0 {
            vec![0x02, 0x02]
        } else {
            self.execute([*main, *sub], data)
        };
        let s = self.state.lock().unwrap();
        let (source, target) = (
            s.answers_as
                .unwrap_or(if *da1 == 0 { self.node } else { *da1 }),
            if *sa1 == 0 { client } else { *sa1 },
        );
        let reply = |sid: u8| {
            let head = [0xC0, 0, 2, *sna, target, *sa2, *dna, source, *da2, sid];
            [&head[..], &[*main, *sub], &end].concat()
        };
        if s.late_reply {
            vec![reply(sid.wrapping_sub(1)), reply(*sid)]
        } else {
            vec![reply(*sid)]
        }
    }

    fn tcp(&self, session: &mut FinsSession, packet: &[u8]) -> Vec<Vec<u8>> {
        let error = |code: u32| packet_of(3, code, &[]);
        if session.closed || packet.len() < 16 {
            return vec![];
        }
        if let Some(code) = self.state.lock().unwrap().tcp_error {
            session.closed = true;
            return vec![error(code)];
        }
        let (command, body) = (packet[11], &packet[16..]);
        let replies = match (command, session.client) {
            (0, None) if body.len() == 4 => {
                let client = if body[3] == 0 { 0xFB } else { body[3] };
                session.client = Some(client);
                let nodes = [0, 0, 0, client, 0, 0, 0, self.node];
                return vec![packet_of(1, 0, &nodes)];
            }
            (2, Some(client)) => self.frame(body, client),
            _ => {
                session.closed = true;
                return vec![error(3)];
            }
        };
        let s = self.state.lock().unwrap();
        let mut stream = Vec::new();
        for reply in replies {
            if s.probes {
                stream.extend(packet_of(6, 0, &[]));
            }
            stream.extend(packet_of(2, 0, &reply));
        }
        match s.piece {
            Some(size) => stream.chunks(size).map(<[u8]>::to_vec).collect(),
            None => vec![stream],
        }
    }
}

fn packet_of(command: u8, error: u32, body: &[u8]) -> Vec<u8> {
    let mut v = b"FINS".to_vec();
    v.extend((8 + body.len() as u32).to_be_bytes());
    v.extend([0, 0, 0, command]);
    v.extend(error.to_be_bytes());
    v.extend(body);
    v
}

impl Wire for FinsPlc {
    type Session = FinsSession;

    fn frame_len(buf: &[u8]) -> Option<usize> {
        let len = buf.get(4..8)?;
        Some(8 + u32::from_be_bytes([len[0], len[1], len[2], len[3]]) as usize)
    }

    /// A datagram is a bare frame, a TCP packet starts with the letters FINS.
    fn reply(&self, session: &mut FinsSession, frame: &[u8]) -> Vec<Vec<u8>> {
        if frame.starts_with(b"FINS") {
            self.tcp(session, frame)
        } else {
            self.frame(frame, 0)
        }
    }
}
