//! Virtual controllers and panels that offer their state at fixed Modbus addresses:
//! Schneider M241, M251, M262 and M221, Delta DVP, Weintek and FATEK FBs.
//!
//! Written from the manuals listed in `docs/protokol/modbus-haritalari.md`. Unlike the
//! generic device in [`crate::modbus`] they only know the addresses in those manuals,
//! keep to the limits of each brand, and carry out the writes that stop a machine, so
//! that a test can show that none of them arrives.

use std::{
    collections::BTreeMap,
    sync::{Mutex, MutexGuard},
};

use crate::Wire;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MapFamily {
    /// M241, M251 and M262.
    M2x1,
    M221,
    Dvp,
    Weintek,
    Fbs,
}

/// What a device does with function 43/14.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Naming {
    /// Exception 01.
    Unknown,
    /// Leaves the request without an answer.
    Ignored,
    /// Number and text of the objects, and how many of them fit into one answer.
    Objects(Vec<(u8, String)>, usize),
}

pub struct MapMemory {
    pub registers: BTreeMap<u16, u16>,
    pub coils: BTreeMap<u16, bool>,
    /// Only function 02 reads these.
    pub discrete: BTreeMap<u16, bool>,
    pub naming: Naming,
    /// Exception codes for the next requests, each used once.
    pub refusals: Vec<u8>,
    /// Sends the answer to an older request first.
    pub late_reply: bool,
    /// Sends replies in pieces of this size.
    pub piece: Option<usize>,
    /// Answers in the name of another unit.
    pub answers_as: Option<u8>,
    /// Answers as if one register or eight coils fewer had been asked.
    pub too_short: bool,
}

pub struct MapDevice {
    pub family: MapFamily,
    pub unit: u8,
    pub memory: Mutex<MapMemory>,
    /// Every request without its header, to prove that monitoring never writes.
    pub seen: Mutex<Vec<Vec<u8>>>,
}

/// Unknown function, address or value.
type Answer = Result<Vec<u8>, u8>;

fn word(data: &[u8], at: usize) -> u16 {
    u16::from_be_bytes([data[at], data[at + 1]])
}

fn schneider(product: &str) -> Naming {
    let texts = ["Schneider Electric", product, "05.01.12.06"];
    Naming::Objects((0..).zip(texts.map(Into::into)).collect(), 3)
}

impl MapDevice {
    fn new(family: MapFamily, unit: u8, naming: Naming) -> Self {
        Self {
            family,
            unit,
            memory: Mutex::new(MapMemory {
                registers: BTreeMap::new(),
                coils: BTreeMap::new(),
                discrete: BTreeMap::new(),
                naming,
                refusals: vec![],
                late_reply: false,
                piece: None,
                answers_as: None,
                too_short: false,
            }),
            seen: Mutex::default(),
        }
    }

    /// `PLC_R` and `ETH_R` as in the example of the note, in RUN and without errors.
    fn m2x1(product: &str, number: u16) -> Self {
        let plc = Self::new(MapFamily::M2x1, 255, schneider(product));
        plc.fill(0, 200, 0);
        plc.fill(60_000, 200, 0);
        // The table of the manual has a gap here.
        plc.memory().registers.remove(&60_027);
        plc.set(60_000, &[0x101A, number]);
        plc.set_bytes(60_002, &123_456u32.to_le_bytes());
        plc.set_bytes(60_004, &[5, 1, 12, 6]);
        plc.set(60_012, &[2, 0xFFFF, 4, 0]);
        plc.fill(60_016, 8, 0xFFFF);
        plc.set(60_024, &[0xFFFF, 0xFFFF, 100]);
        plc.set(
            60_028,
            &[
                0x1111, 0x2222, 0x3333, 0x4444, 0x5555, 0x6666, 0x7777, 0x8888,
            ],
        );
        plc.set_bytes(60_056, &[0x00, 0x80, 0xF4, 0x0A, 0x1B, 0x2C]);
        plc.set_bytes(60_059, b"dolum_hatti\0");
        plc
    }

    /// The manuals do not give the product number of an M241, so it is made up here.
    pub fn m241() -> Self {
        Self::m2x1("TM241CE24T", 0x0701)
    }

    /// Has no inputs and outputs of its own, so the registers about them are missing.
    pub fn m251() -> Self {
        let plc = Self::m2x1("TM251MESE", 0x0702);
        (plc.memory().registers).retain(|a, _| !(60_020..=60_024).contains(a));
        plc
    }

    pub fn m262() -> Self {
        Self::m2x1("TM262L20MESE8T", 0x0810)
    }

    /// The signature is the example of the manual.
    pub fn m221() -> Self {
        let plc = Self::new(MapFamily::M221, 255, schneider("TM221CE16R"));
        plc.fill(0, 200, 0);
        plc.set(60_012, &[3]);
        plc.set(60_028, &[0x91F3, 0, 0, 0, 0, 0, 0]);
        plc
    }

    /// A DVP-SS2 in RUN with the values of a public recording and an empty program.
    pub fn dvp() -> Self {
        let plc = Self::new(MapFamily::Dvp, 1, Naming::Unknown);
        // D1000 to D1199, M1000 to M1199, Y0 to Y377 and X0 to X377.
        plc.fill(0x13E8, 200, 0);
        plc.fill_coils(0x0BE8, 200);
        plc.fill_coils(0x0500, 256);
        (plc.memory().discrete).extend((0x0400..0x0500).map(|a| (a, false)));
        plc.set(0x13E9, &[0x8840, 7920, 0u16.wrapping_sub(7920)]);
        plc.set(0x13F2, &[12, 8, 57]);
        plc.set(0x1474, &[1]);
        plc.set(0x1476, &[8, 6]);
        plc.set_coil(0x0BE8, true);
        plc
    }

    pub fn weintek() -> Self {
        let panel = Self::new(MapFamily::Weintek, 1, Naming::Unknown);
        // LW-0 to LW-9998 and LB-0 to LB-9998.
        panel.fill(0, 9999, 0);
        panel.fill_coils(0, 9999);
        panel.set(9025, &[17, 2024, 5, 14]);
        panel.set_long(9054, 0x0001_0203);
        panel.set_long(9072, 180_000);
        panel.set_bytes(9100, b"paketleme_2\0");
        panel.set_long(9116, 3_456_789);
        panel.set_long(9118, 3_375);
        panel.set_long(9120, 61_001);
        panel.set(9122, &[2026, 11, 3]);
        panel
    }

    /// An FBs-32MC in RUN.
    pub fn fbs() -> Self {
        let plc = Self::new(MapFamily::Fbs, 1, Naming::Unknown);
        plc.fill(0, 4168, 0);
        // Y0 to Y255, X0 to X255 and M0 to M2001.
        plc.fill_coils(0, 256);
        plc.fill_coils(1000, 256);
        plc.fill_coils(2000, 2002);
        plc.set(4055, &[1]);
        plc.set(4136, &[5, 11, 3]);
        // RUN, with a clock and as an MC main unit.
        plc.set(4139, &[0xC001]);
        plc.set(4167, &[0x0104]);
        plc
    }

    pub fn memory(&self) -> MutexGuard<'_, MapMemory> {
        self.memory.lock().unwrap()
    }

    fn fill(&self, first: u16, count: u16, value: u16) {
        (self.memory().registers).extend((first..first + count).map(|a| (a, value)));
    }

    fn fill_coils(&self, first: u16, count: u16) {
        (self.memory().coils).extend((first..first + count).map(|a| (a, false)));
    }

    pub fn set(&self, first: u16, words: &[u16]) {
        (self.memory().registers).extend((first..).zip(words.iter().copied()));
    }

    pub fn set_coil(&self, address: u16, on: bool) {
        self.memory().coils.insert(address, on);
    }

    /// Low word first. The manuals leave the order open.
    pub fn set_long(&self, first: u16, value: u32) {
        self.set(first, &[value as u16, (value >> 16) as u16]);
    }

    /// Low byte first, as a CODESYS controller keeps its memory.
    pub fn set_bytes(&self, first: u16, bytes: &[u8]) {
        let words: Vec<_> = (bytes.chunks(2))
            .map(|c| u16::from_le_bytes([c[0], c.get(1).copied().unwrap_or(0)]))
            .collect();
        self.set(first, &words);
    }

    /// Turns registers around, as a controller with the high byte first would have them.
    pub fn swap_bytes(&self, first: u16, count: u16) {
        let mut memory = self.memory();
        for (_, value) in memory.registers.range_mut(first..first + count) {
            *value = value.swap_bytes();
        }
    }

    /// Loads a slightly different program.
    pub fn edit_program(&self) {
        let mut memory = self.memory();
        let mut add = |address: u16, n: u16| {
            let value = memory.registers.entry(address).or_default();
            *value = value.wrapping_add(n);
        };
        match self.family {
            MapFamily::M2x1 | MapFamily::M221 => add(60_034, 1),
            MapFamily::Dvp => add(0x13EB, 0x0101),
            // Four bytes more, and the same number of KB.
            MapFamily::Weintek => add(9116, 4),
            // Nothing in an FBs tells.
            MapFamily::Fbs => {}
        }
    }

    /// Largest number of registers and of coils in one request.
    fn limits(&self) -> (u16, u16) {
        match self.family {
            MapFamily::Dvp => (100, 255),
            MapFamily::Fbs => (125, 255),
            _ => (125, 2000),
        }
    }

    fn answer(&self, memory: &mut MapMemory, pdu: &[u8]) -> Answer {
        let (registers, coils) = self.limits();
        let short = memory.too_short;
        let area = |limit: u16| -> Result<(u16, u16), u8> {
            if pdu.len() != 5 || !(1..=limit).contains(&word(pdu, 3)) {
                return Err(3);
            }
            Ok((word(pdu, 1), word(pdu, 3)))
        };
        let bits = |from: &BTreeMap<u16, bool>| -> Answer {
            let (first, count) = area(coils)?;
            let mut out = vec![0u8; usize::from(count).div_ceil(8)];
            for i in 0..count {
                let on = first.checked_add(i).and_then(|a| from.get(&a)).ok_or(2)?;
                out[usize::from(i) / 8] |= u8::from(*on) << (i % 8);
            }
            out.truncate(out.len() - usize::from(short));
            Ok([vec![pdu[0], out.len() as u8], out].concat())
        };
        match pdu[0] {
            1 => bits(&memory.coils),
            2 => bits(&memory.discrete),
            3 => {
                let (first, count) = area(registers)?;
                let mut out = vec![];
                for i in 0..count {
                    let address = first.checked_add(i).ok_or(2)?;
                    out.extend(memory.registers.get(&address).ok_or(2)?.to_be_bytes());
                }
                out.truncate(out.len() - 2 * usize::from(short));
                Ok([vec![3, out.len() as u8], out].concat())
            }
            5 if pdu.len() == 5 => {
                let on = match word(pdu, 3) {
                    0xFF00 => true,
                    0 => false,
                    _ => return Err(3),
                };
                *memory.coils.get_mut(&word(pdu, 1)).ok_or(2)? = on;
                // M1072 is RUN/STOP, M1000 shows it.
                if self.family == MapFamily::Dvp && word(pdu, 1) == 0x0C30 {
                    memory.coils.insert(0x0BE8, on);
                }
                Ok(pdu.to_vec())
            }
            6 if pdu.len() == 5 => {
                let (address, value) = (word(pdu, 1), word(pdu, 3));
                *memory.registers.get_mut(&address).ok_or(2)? = value;
                // R4049 = A55A forces an FBs to RUN.
                if self.family == MapFamily::Fbs && (address, value) == (4049, 0xA55A) {
                    *memory.registers.entry(4139).or_default() |= 1;
                }
                Ok(pdu.to_vec())
            }
            0x2B => names(&memory.naming, pdu),
            _ => Err(1),
        }
    }
}

/// Function 43/14, objects 0 to 2 for code 01.
fn names(naming: &Naming, pdu: &[u8]) -> Answer {
    let Naming::Objects(objects, per_answer) = naming else {
        return Err(1);
    };
    let &[_, 0x0E, code, first] = pdu else {
        return Err(if pdu.get(1) == Some(&0x0E) { 3 } else { 1 });
    };
    let last = match code {
        1 => 2,
        2 => 0x7F,
        _ => return Err(3),
    };
    let mut list = objects.iter().filter(|o| (first..=last).contains(&o.0));
    let now: Vec<_> = list.by_ref().take(*per_answer).collect();
    if now.is_empty() {
        return Err(2);
    }
    let (more, next) = list.next().map_or((0, 0), |o| (0xFF, o.0));
    let mut out = vec![0x2B, 0x0E, code, 1, more, next, now.len() as u8];
    for (number, text) in now {
        out.extend([*number, text.len() as u8]);
        out.extend(text.as_bytes());
    }
    Ok(out)
}

impl Wire for MapDevice {
    type Session = ();

    fn frame_len(buf: &[u8]) -> Option<usize> {
        (buf.len() >= 6).then(|| 6 + usize::from(word(buf, 4)))
    }

    fn reply(&self, _: &mut (), frame: &[u8]) -> Vec<Vec<u8>> {
        // Transaction, protocol 0, length, unit, and at least a function code.
        if frame.len() < 8 || word(frame, 2) != 0 || usize::from(word(frame, 4)) != frame.len() - 6
        {
            return vec![];
        }
        let (unit, pdu) = (frame[6], &frame[7..]);
        self.seen.lock().unwrap().push(pdu.to_vec());
        // An M221 takes every number for its own.
        if unit != self.unit && self.family != MapFamily::M221 {
            return vec![];
        }
        let mut memory = self.memory();
        if pdu[0] == 0x2B && memory.naming == Naming::Ignored {
            return vec![];
        }
        let answer = if memory.refusals.is_empty() {
            self.answer(&mut memory, pdu)
        } else {
            Err(memory.refusals.remove(0))
        };
        let body = answer.unwrap_or_else(|code| vec![pdu[0] | 0x80, code]);
        let packed = |transaction: u16| {
            let mut out = transaction.to_be_bytes().to_vec();
            out.extend([0, 0]);
            out.extend((body.len() as u16 + 1).to_be_bytes());
            out.push(memory.answers_as.unwrap_or(unit));
            out.extend(&body);
            out
        };
        let mut replies = vec![];
        if memory.late_reply {
            replies.push(packed(word(frame, 0).wrapping_sub(1)));
        }
        replies.push(packed(word(frame, 0)));
        match memory.piece {
            Some(size) => (replies.concat().chunks(size))
                .map(<[u8]>::to_vec)
                .collect(),
            None => replies,
        }
    }
}
