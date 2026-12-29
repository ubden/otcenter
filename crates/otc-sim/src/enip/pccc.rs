//! The processors behind the PCCC object: SLC 500, MicroLogix and PLC-5.

use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LegacyKind {
    Slc,
    /// Stops when a file up to number 8 is read as type 47 or 48.
    MicroLogix,
    Plc5,
}

pub struct Legacy {
    pub kind: LegacyKind,
    /// Processor type in the answer to "diagnostic status".
    pub code: u8,
    pub name: String,
    /// Bits 6 and 7: online edits.
    pub edits: u8,
    pub program_id: u16,
    /// 3F: nobody.
    pub owner: u8,
    /// Mode of a PLC-5; an SLC keeps it in S:1.
    pub mode: u8,
    pub memory_protected: bool,
    /// Second, minute, hour, day, month, year.
    pub edited: [u16; 6],
    /// Words of each data file, by number and type.
    pub files: BTreeMap<(u16, u8), Vec<u16>>,
    /// Status and extended status with which every read of a file is refused.
    pub refusal: Option<(u8, u8)>,
    /// Cuts the answer to "diagnostic status" to this length.
    pub short: Option<usize>,
    /// No answer until somebody switches the power off and on.
    pub dead: bool,
    /// Requests that have changed something.
    pub written: u32,
}

const STATUS: (u16, u8) = (2, 0x84);

/// Status byte and extended status.
type Refused = (u8, u8);
const REFUSED: Refused = (0x10, 0);

/// A number of one byte, or FF and two bytes.
fn number(d: &mut &[u8]) -> Option<u16> {
    let (value, rest) = match *d {
        [0xFF, low, high, rest @ ..] => (u16::from_le_bytes([*low, *high]), rest),
        [0xFF, ..] | [] => return None,
        [n, rest @ ..] => (u16::from(*n), rest),
    };
    *d = rest;
    Some(value)
}

impl Legacy {
    /// Answers of an SLC 5/03, the newest one in the manual: series A, FRN 3.
    pub fn slc() -> Self {
        let mut status = vec![0; 83];
        status[1] = 0x0006;
        Self {
            kind: LegacyKind::Slc,
            code: 0x49,
            name: "5/03".into(),
            edits: 0,
            program_id: 0x1234,
            owner: 0x3F,
            mode: 0,
            memory_protected: false,
            edited: [0; 6],
            files: [(STATUS, status), ((7, 0x89), vec![0; 256])].into(),
            refusal: None,
            short: None,
            dead: false,
            written: 0,
        }
    }

    pub fn micrologix() -> Self {
        Self {
            kind: LegacyKind::MicroLogix,
            code: 0x58,
            name: "1763-LEC".into(),
            ..Self::slc()
        }
    }

    /// A PLC-5/40E in REMOTE RUN whose program checksum is worked out.
    pub fn plc5() -> Self {
        let mut status = vec![0; 128];
        (status[1], status[2], status[57]) = (0x2082, 0x8000, 0x1234);
        (status[8], status[9]) = (12, 31);
        Self {
            kind: LegacyKind::Plc5,
            code: 0x4B,
            mode: 6,
            edited: [12, 11, 10, 29, 12, 1999],
            files: [(STATUS, status)].into(),
            ..Self::slc()
        }
    }

    pub fn status(&mut self) -> &mut Vec<u16> {
        self.files.entry(STATUS).or_default()
    }

    /// Sets the word that the instruction RPC writes, or any other integer.
    pub fn set_integer(&mut self, file: u16, element: usize, value: u16) {
        let words = self.files.entry((file, 0x89)).or_insert(vec![0; 256]);
        words[element] = value;
    }

    pub fn edit_program(&mut self) {
        self.program_id += 1;
        if self.kind == LegacyKind::Plc5 {
            self.status()[57] ^= 0x0101;
            self.edited[1] += 1;
        }
    }

    /// Runs one request, from the requester on. `Err` is a CIP status, `None` silence.
    pub fn execute(&mut self, d: &[u8]) -> Option<Result<Vec<u8>, u8>> {
        if self.dead {
            return None;
        }
        // The first byte counts itself; vendor and serial number follow.
        let len = usize::from(d.first().copied().unwrap_or(0));
        let Some((requester, command)) = d.split_at_checked(len).filter(|_| len >= 7) else {
            return Some(Err(0x13));
        };
        let [cmd, 0, t1, t2, function, data @ ..] = command else {
            return Some(Err(0x13));
        };
        let result = self.run(*cmd, *function, data);
        if self.dead {
            return None;
        }
        let mut out = [requester, &[cmd | 0x40]].concat();
        match result {
            Ok(data) => {
                out.extend([0, *t1, *t2]);
                out.extend(data);
            }
            Err((status, extended)) => {
                out.extend([status, *t1, *t2]);
                if status == 0xF0 {
                    out.push(extended);
                }
            }
        }
        Some(Ok(out))
    }

    fn run(&mut self, command: u8, function: u8, data: &[u8]) -> Result<Vec<u8>, Refused> {
        let plc5 = self.kind == LegacyKind::Plc5;
        match (command, function, data) {
            (0x06, 0x03, []) => {
                let mut out = if plc5 {
                    self.plc5_state()
                } else {
                    self.slc_state()
                };
                out.truncate(self.short.unwrap_or(usize::MAX));
                Ok(out)
            }
            (0x0F, 0xA2 | 0x01, _) if self.refusal.is_some() => {
                Err(self.refusal.unwrap_or(REFUSED))
            }
            (0x0F, 0xA2 | 0xAA, _) if !plc5 => self.typed(function == 0xAA, data),
            (0x0F, 0x00 | 0x01, _) if plc5 => self.word_range(function == 0x00, data),
            // Change mode, and set CPU mode of a PLC-5.
            (0x0F, 0x80 | 0x3A, [mode, ..]) => {
                self.mode = *mode;
                self.status()[1] = u16::from(*mode);
                self.written += 1;
                Ok(vec![])
            }
            _ => Err(REFUSED),
        }
    }

    fn slc_state(&mut self) -> Vec<u8> {
        let mut out = vec![self.edits, 0xEE, 0x34, self.code, 0x02];
        let mut name = self.name.clone().into_bytes();
        name.resize(11, b' ');
        out.extend(name);
        let (s1, s6) = (self.status()[1], self.status()[6]);
        for word in [s6, s1, self.program_id] {
            out.extend(word.to_le_bytes());
        }
        out.extend([16, self.owner << 2]);
        out
    }

    fn plc5_state(&self) -> Vec<u8> {
        let mut out = vec![self.edits | self.mode, 0xEB, self.code];
        out.resize(16, 0);
        out.extend([u8::from(self.memory_protected), 0, 0, 0, 0, 0, 0]);
        out.extend(self.edited.iter().flat_map(|w| w.to_le_bytes()));
        out.push(2);
        out
    }

    /// Protected typed logical read or write with three address fields.
    fn typed(&mut self, write: bool, data: &[u8]) -> Result<Vec<u8>, Refused> {
        let mut rest = data;
        let mut next = || number(&mut rest).ok_or(REFUSED);
        let (size, file) = (usize::from(next()?), next()?);
        let kind = next()? as u8;
        let (element, sub) = (usize::from(next()?), next()?);
        if self.kind == LegacyKind::MicroLogix
            && (2..=8).contains(&file)
            && matches!(kind, 0x47 | 0x48)
        {
            self.dead = true;
            let s = self.status();
            (s[1], s[6]) = (s[1] | 1 << 13, 0x0008);
        }
        if size == 0 || size > 82 || !size.is_multiple_of(2) {
            return Err((0xF0, 0x07));
        }
        if !self.files.keys().any(|(number, _)| *number == file) {
            return Err((0xF0, 0x06));
        }
        let words = self.files.get_mut(&(file, kind)).ok_or((0xF0, 0x17))?;
        let part = words
            .get_mut(element..element + size / 2)
            .filter(|_| sub == 0)
            .ok_or((0xF0, 0x06))?;
        if write {
            for (word, new) in part.iter_mut().zip(rest.as_chunks().0) {
                *word = u16::from_le_bytes(*new);
            }
            self.written += 1;
            return Ok(vec![]);
        }
        if !rest.is_empty() {
            return Err(REFUSED);
        }
        Ok(part.iter().flat_map(|w| w.to_le_bytes()).collect())
    }

    /// Word range read or write with a logical binary address.
    fn word_range(&mut self, write: bool, data: &[u8]) -> Result<Vec<u8>, Refused> {
        let [o1, o2, t1, t2, levels, rest @ ..] = data else {
            return Err(REFUSED);
        };
        let (offset, total) = (
            usize::from(u16::from_le_bytes([*o1, *o2])),
            usize::from(u16::from_le_bytes([*t1, *t2])),
        );
        // Level 1 is the data table, 2 the file, 3 the element. A level left out is 0.
        let mut rest = rest;
        let mut address = [0u16; 3];
        for (level, value) in address.iter_mut().enumerate() {
            if levels >> level & 1 == 1 {
                *value = number(&mut rest).ok_or(REFUSED)?;
            }
        }
        let [0, file, element] = address else {
            return Err((0xF0, 0x06));
        };
        let words = self.files.iter_mut().find(|((n, _), _)| *n == file);
        let (_, words) = words.ok_or((0xF0, 0x06))?;
        let start = usize::from(element) + offset;
        if write {
            for (word, new) in words.iter_mut().skip(start).zip(rest.as_chunks().0) {
                *word = u16::from_le_bytes(*new);
            }
            self.written += 1;
            return Ok(vec![]);
        }
        let [size] = rest else {
            return Err(REFUSED);
        };
        let count = usize::from(*size) / 2;
        if size % 2 == 1 || offset + count > total {
            return Err((0xF0, 0x07));
        }
        let part = words.get(start..start + count).ok_or((0xF0, 0x06))?;
        Ok(part.iter().flat_map(|w| w.to_le_bytes()).collect())
    }
}
