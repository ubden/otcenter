//! A virtual S7-300/400 CPU: identification, operating state, diagnostics and
//! block upload over classic S7 communication (ISO-on-TCP).

use std::sync::Mutex;

use otc_core::RunMode;

use crate::Wire;

/// One program block in load memory.
#[derive(Debug, Clone)]
pub struct Block {
    /// Block type letter as on the wire: `8` OB, `A` DB, `B` SDB, `C` FC, `D` SFC, `E` FB, `F` SFB.
    pub kind: u8,
    pub number: u16,
    /// 1 STL, 2 LAD, 3 FBD, 4 SCL, 5 DB.
    pub language: u8,
    pub author: String,
    pub code: Vec<u8>,
    /// Milliseconds since midnight and days since 1 January 1984.
    pub changed: (u32, u16),
    pub protected: bool,
}

impl Block {
    pub fn new(kind: u8, number: u16, code: &[u8]) -> Self {
        Self {
            kind,
            number,
            language: if kind == b'A' { 5 } else { 1 },
            author: "OTCSIM".into(),
            code: code.to_vec(),
            changed: (36_000_000, 15_000),
            protected: false,
        }
    }

    fn checksum(&self) -> u16 {
        self.code
            .iter()
            .fold(0u16, |s, b| s.wrapping_mul(31).wrapping_add(*b as u16))
    }

    /// Header, code and footer, laid out as the CPU stores them.
    pub fn image(&self) -> Vec<u8> {
        let total = 36 + self.code.len() + 36;
        let subtype = match self.kind {
            b'8' => 0x08,
            b'A' => 0x0A,
            b'B' => 0x0B,
            b'C' => 0x0C,
            b'D' => 0x0D,
            b'E' => 0x0E,
            _ => 0x0F,
        };
        let mut v = vec![0x70, 0x70, 0x01, 0x01, self.language, subtype];
        v.extend(self.number.to_be_bytes());
        v.extend((total as u32).to_be_bytes());
        v.extend(if self.protected { 3u32 } else { 0 }.to_be_bytes());
        for _ in 0..2 {
            v.extend(self.changed.0.to_be_bytes());
            v.extend(self.changed.1.to_be_bytes());
        }
        v.extend([0, 0, 0, 0, 0, 0]); // instance, additional and local data lengths
        v.extend((self.code.len() as u16).to_be_bytes());
        v.extend(&self.code);
        for text in [self.author.as_str(), "OTCENTER", "SIM"] {
            let mut field = text.as_bytes().to_vec();
            field.resize(8, 0);
            v.extend(field);
        }
        v.extend([0x10, 0]);
        v.extend(self.checksum().to_be_bytes());
        v.extend([0; 8]);
        v
    }
}

pub struct S7State {
    pub mode: RunMode,
    /// Group fault LED.
    pub fault: bool,
    /// Bus fault LED.
    pub bus_fault: bool,
    pub forced: bool,
    pub blocks: Vec<Block>,
    /// Read protection: block functions answer "protection level not sufficient".
    pub read_protected: bool,
    /// Process image of the inputs and outputs, 128 bytes each.
    pub inputs: Vec<u8>,
    pub outputs: Vec<u8>,
    /// S7-1200 and S7-1500 refuse to read variables until PUT/GET is allowed.
    pub put_get: bool,
    /// Whether it answers the list of its LEDs.
    pub tells_leds: bool,
}

pub struct S7Cpu {
    pub order_code: String,
    pub firmware: (u8, u8, u8),
    pub module_type: String,
    pub station: String,
    pub serial: String,
    /// Where the CPU sits. `None` answers everywhere, which no real rack does.
    pub slot: Option<u8>,
    pub state: Mutex<S7State>,
    /// (ROSCTR, function) pairs received, to prove that monitoring never writes.
    pub seen: Mutex<Vec<(u8, u8)>>,
}

impl S7Cpu {
    pub fn cpu_315(station: &str) -> Self {
        let blocks = vec![
            Block::new(b'8', 1, &[0xFB, 0x70, 0x00, 0x01, 0x65, 0x00]),
            Block::new(b'8', 100, &[0x65, 0x00]),
            Block::new(b'C', 1, &[0xC0, 0x00, 0xD8, 0x80, 0x65, 0x00]),
            Block::new(b'C', 105, &[0x7E, 0x62, 0x00, 0x04, 0x65, 0x00]),
            Block::new(b'E', 10, &[0x41, 0x60, 0x00, 0x14, 0x65, 0x00]),
            Block::new(b'A', 1, &[0u8; 600]),
            Block::new(b'A', 10, &[0x00, 0x64, 0x01, 0x2C]),
            Block::new(b'B', 0, &[0x0A; 48]),
            Block::new(b'D', 14, &[]),
        ];
        Self {
            order_code: "6ES7 315-2EH14-0AB0".into(),
            firmware: (3, 2, 14),
            module_type: "CPU 315-2 PN/DP".into(),
            station: station.into(),
            serial: "S C-X4U421302009".into(),
            slot: None,
            state: Mutex::new(S7State {
                mode: RunMode::Run,
                fault: false,
                bus_fault: false,
                forced: false,
                blocks,
                read_protected: false,
                inputs: vec![0; 128],
                outputs: vec![0; 128],
                put_get: true,
                tells_leds: true,
            }),
            seen: Mutex::default(),
        }
    }

    /// Changes one block the way an online edit from STEP 7 would.
    pub fn edit_block(&self, kind: u8, number: u16, code: &[u8]) {
        let mut s = self.state.lock().unwrap();
        if let Some(b) = s
            .blocks
            .iter_mut()
            .find(|b| b.kind == kind && b.number == number)
        {
            b.code = code.to_vec();
            b.changed.0 = b.changed.0.wrapping_add(60_000);
        }
    }

    fn szl(&self, id: u16, index: u16) -> Option<Vec<u8>> {
        let s = self.state.lock().unwrap();
        let text = |i: u16, t: &str| {
            let mut r = i.to_be_bytes().to_vec();
            let mut b = t.as_bytes().to_vec();
            b.resize(32, 0);
            r.extend(b);
            r
        };
        let records: Vec<Vec<u8>> = match id {
            0x0011 => [
                (1u16, [0u8, 0xC0, 0, 6, 0, 1]),
                (6, [0, 0xC0, 0, 6, 0, 1]),
                (
                    7,
                    [
                        0,
                        0xC0,
                        b'V',
                        self.firmware.0,
                        self.firmware.1,
                        self.firmware.2,
                    ],
                ),
            ]
            .iter()
            .map(|(i, tail)| {
                let mut r = i.to_be_bytes().to_vec();
                let mut code = if *i == 7 {
                    vec![]
                } else {
                    self.order_code.as_bytes().to_vec()
                };
                code.resize(20, b' ');
                r.extend(code);
                r.extend(tail);
                r
            })
            .collect(),
            0x001C => vec![
                text(1, &self.station),
                text(2, &self.module_type),
                text(3, ""),
                text(4, "Original Siemens Equipment"),
                text(5, &self.serial),
                text(7, &self.module_type),
                text(8, "MMC 0A2F5C11"),
            ],
            0x0424 => {
                let code = match s.mode {
                    RunMode::Run | RunMode::Monitor => 8,
                    RunMode::Startup => 6,
                    RunMode::Pause => 0x0A,
                    _ => 4,
                };
                let mut r = vec![0x43, 0x02, 0xFF, 0x40 | code];
                r.resize(20, 0);
                vec![r]
            }
            0x0019 if s.tells_leds => {
                let running = matches!(s.mode, RunMode::Run | RunMode::Monitor);
                [
                    (1u16, s.fault),
                    (4, running),
                    (5, !running),
                    (6, s.forced),
                    (0x0B, s.bus_fault),
                    (0x15, false),
                ]
                .iter()
                .map(|(i, on)| [&i.to_be_bytes()[..], &[*on as u8, 0]].concat())
                .collect()
            }
            0x0232 if index == 4 => {
                let level = if s.read_protected { 3u16 } else { 1 };
                let mut r = [4u16, level, 0, level, 1, 0]
                    .iter()
                    .flat_map(|v| v.to_be_bytes())
                    .collect::<Vec<_>>();
                r.resize(40, 0);
                vec![r]
            }
            _ => return None,
        };
        let mut out = [id, index, records[0].len() as u16, records.len() as u16]
            .iter()
            .flat_map(|v| v.to_be_bytes())
            .collect::<Vec<_>>();
        records.iter().for_each(|r| out.extend(r));
        Some(out)
    }

    /// Answers block list requests; `Err` carries the S7 error code.
    fn block_function(&self, sub: u8, data: &[u8]) -> Result<Vec<u8>, u16> {
        let s = self.state.lock().unwrap();
        if s.read_protected {
            return Err(0xD241);
        }
        match sub {
            1 => Ok(b"8ECABDF"
                .iter()
                .flat_map(|k| {
                    let n = s.blocks.iter().filter(|b| b.kind == *k).count() as u16;
                    [&[0x30, *k][..], &n.to_be_bytes()].concat()
                })
                .collect()),
            2 => {
                let kind = *data.get(5).ok_or(0x8500u16)?;
                let list: Vec<u8> = s
                    .blocks
                    .iter()
                    .filter(|b| b.kind == kind)
                    .flat_map(|b| [&b.number.to_be_bytes()[..], &[0x22, b.language]].concat())
                    .collect();
                if list.is_empty() {
                    Err(0xD20E)
                } else {
                    Ok(list)
                }
            }
            3 => {
                let kind = *data.get(5).ok_or(0x8500u16)?;
                let number: u16 = data
                    .get(6..11)
                    .and_then(|d| std::str::from_utf8(d).ok())
                    .and_then(|t| t.parse().ok())
                    .ok_or(0x8500u16)?;
                let b = s
                    .blocks
                    .iter()
                    .find(|b| b.kind == kind && b.number == number)
                    .ok_or(0xD209u16)?;
                let image = b.image();
                let mut out = vec![0x01, 0x00, 0x00, 0x4A, 0x00, 0x22];
                out.extend(&image[..36]);
                out.extend(&image[image.len() - 36..]);
                Ok(out)
            }
            _ => Err(0x8104),
        }
    }
}

#[derive(Default)]
pub struct S7Session {
    /// Fragments still to be fetched with a follow-up request.
    pending: Vec<Vec<u8>>,
    upload: Vec<u8>,
}

const FRAGMENT: usize = 200;

fn cotp_data(s7: Vec<u8>) -> Vec<u8> {
    let len = (s7.len() + 7) as u16;
    [&[3, 0][..], &len.to_be_bytes(), &[2, 0xF0, 0x80], &s7].concat()
}

fn ack(pdu_ref: &[u8], param: &[u8], data: &[u8], error: u16) -> Vec<u8> {
    let mut v = vec![0x32, 3, 0, 0, pdu_ref[0], pdu_ref[1]];
    v.extend((param.len() as u16).to_be_bytes());
    v.extend((data.len() as u16).to_be_bytes());
    v.extend(error.to_be_bytes());
    v.extend(param);
    v.extend(data);
    cotp_data(v)
}

fn userdata(
    pdu_ref: &[u8],
    group: u8,
    sub: u8,
    seq: u8,
    more: bool,
    error: u16,
    payload: &[u8],
) -> Vec<u8> {
    let mut param = vec![0, 1, 0x12, 8, 0x12, 0x80 | group, sub, seq, 0, more as u8];
    param.extend(error.to_be_bytes());
    let mut data = if error == 0 {
        vec![0xFF, 9]
    } else {
        vec![0x0A, 0]
    };
    data.extend((payload.len() as u16).to_be_bytes());
    data.extend(payload);
    let mut v = vec![0x32, 7, 0, 0, pdu_ref[0], pdu_ref[1]];
    v.extend((param.len() as u16).to_be_bytes());
    v.extend((data.len() as u16).to_be_bytes());
    v.extend(param);
    v.extend(data);
    cotp_data(v)
}

impl Wire for S7Cpu {
    type Session = S7Session;

    fn frame_len(buf: &[u8]) -> Option<usize> {
        buf.get(2..4)
            .map(|b| u16::from_be_bytes([b[0], b[1]]) as usize)
    }

    fn reply(&self, session: &mut S7Session, frame: &[u8]) -> Vec<Vec<u8>> {
        if frame.get(5) == Some(&0xE0) {
            let asked = frame.last().map(|tsap| tsap & 0x1F);
            if self.slot.is_some() && self.slot != asked {
                // Disconnect request: nobody sits there.
                return vec![vec![3, 0, 0, 11, 6, 0x80, 0, 1, 0, 0, 0]];
            }
            let mut cc = frame.to_vec();
            cc[5] = 0xD0;
            return vec![cc];
        }
        let Some(s7) = frame.get(7..).filter(|s| s.len() >= 10 && s[0] == 0x32) else {
            return vec![];
        };
        let pdu_ref = &s7[4..6];
        let plen = u16::from_be_bytes([s7[6], s7[7]]) as usize;
        let (Some(param), data) = (s7.get(10..10 + plen), s7.get(10 + plen..).unwrap_or(&[]))
        else {
            return vec![];
        };
        let function = if s7[1] == 7 {
            param.get(5).copied().unwrap_or(0)
        } else {
            param[0]
        };
        self.seen.lock().unwrap().push((s7[1], function));
        match (s7[1], function) {
            (1, 0xF0) => vec![ack(pdu_ref, &[0xF0, 0, 0, 1, 0, 1, 0x00, 0xF0], &[], 0)],
            (1, 0x04) => {
                let word = |i: usize| {
                    param
                        .get(i..i + 2)
                        .map_or(0, |b| u16::from_be_bytes([b[0], b[1]]) as usize)
                };
                let (len, start) = (word(6), word(12) / 8);
                let state = self.state.lock().unwrap();
                let area = match param.get(10) {
                    Some(0x81) => &state.inputs,
                    Some(0x82) => &state.outputs,
                    _ => return vec![ack(pdu_ref, &[0x04, 1], &[0x0A, 0, 0, 0], 0)],
                };
                if !state.put_get {
                    return vec![ack(pdu_ref, &[0x04], &[], 0x8104)];
                }
                let data = match area.get(start..start + len) {
                    Some(bytes) => {
                        [&[0xFF, 4][..], &(len as u16 * 8).to_be_bytes(), bytes].concat()
                    }
                    None => vec![0x05, 0, 0, 0],
                };
                vec![ack(pdu_ref, &[0x04, 1], &data, 0)]
            }
            (1, 0x1D) => {
                let name = param.get(9..18).unwrap_or(&[]);
                let state = self.state.lock().unwrap();
                if state.read_protected {
                    return vec![ack(pdu_ref, &[0x1D], &[], 0xD241)];
                }
                let number = name
                    .get(3..8)
                    .and_then(|d| std::str::from_utf8(d).ok())
                    .and_then(|t| t.parse::<u16>().ok());
                match state
                    .blocks
                    .iter()
                    .find(|b| Some(&b.kind) == name.get(2) && Some(b.number) == number)
                {
                    None => vec![ack(pdu_ref, &[0x1D], &[], 0xD209)],
                    Some(b) => {
                        session.upload = b.image();
                        let mut p = vec![0x1D, 0, 1, 0, 0, 0, 0, 7, 7];
                        p.extend(format!("0{:06}", session.upload.len()).bytes());
                        vec![ack(pdu_ref, &p, &[], 0)]
                    }
                }
            }
            (1, 0x1E) => {
                let n = session.upload.len().min(FRAGMENT);
                let part: Vec<u8> = session.upload.drain(..n).collect();
                let more = !session.upload.is_empty();
                let data = [&(part.len() as u16).to_be_bytes()[..], &[0x00, 0xFB], &part].concat();
                vec![ack(pdu_ref, &[0x1E, more as u8], &data, 0)]
            }
            (1, 0x1F) => vec![ack(pdu_ref, &[0x1F], &[], 0)],
            (1, _) => vec![ack(pdu_ref, &[function], &[], 0x8104)],
            (7, 0x44 | 0x43) => {
                let (group, sub) = (function & 0x0F, param[6]);
                if param.get(4) == Some(&0x12) {
                    let part = if session.pending.is_empty() {
                        vec![]
                    } else {
                        session.pending.remove(0)
                    };
                    let more = !session.pending.is_empty();
                    return vec![userdata(pdu_ref, group, sub, 1, more, 0, &part)];
                }
                let result = if group == 4 {
                    let w = |i: usize| {
                        data.get(i..i + 2)
                            .map_or(0, |b| u16::from_be_bytes([b[0], b[1]]))
                    };
                    self.szl(w(4), w(6)).ok_or(0xD401)
                } else {
                    self.block_function(sub, data)
                };
                match result {
                    Err(code) => vec![userdata(pdu_ref, group, sub, 0, false, code, &[])],
                    Ok(all) => {
                        session.pending = all.chunks(FRAGMENT).map(<[u8]>::to_vec).collect();
                        let first = if session.pending.is_empty() {
                            vec![]
                        } else {
                            session.pending.remove(0)
                        };
                        let more = !session.pending.is_empty();
                        vec![userdata(pdu_ref, group, sub, 1, more, 0, &first)]
                    }
                }
            }
            (7, f) => vec![userdata(pdu_ref, f & 0x0F, param[6], 0, false, 0x8104, &[])],
            _ => vec![],
        }
    }
}
