//! A virtual LS ELECTRIC PLC behind its FEnet module: the dedicated protocol of XGK,
//! XGI, XGR and XGB.
//!
//! Written from the FEnet manual V2.21 (chapters 8 and 10.4), the XBL-EMTA manual
//! (chapter 5) and the flag lists of the CPU manuals. It keeps a whole set of variables,
//! more than a monitor may ask for, so that a wrong request is answered and not hidden.

use std::sync::Mutex;

use otc_core::RunMode;

use crate::Wire;

const HEADER: usize = 20;

/// Error codes of section 10.4.
const TOO_MANY_BLOCKS: u16 = 0x0001;
const WRONG_TYPE: u16 = 0x0002;
const NO_SUCH_AREA: u16 = 0x0003;
const OUTSIDE_AREA: u16 = 0x0004;
const TOO_LONG: u16 = 0x0005;
const WRONG_START: u16 = 0x0075;
const WRONG_LENGTH: u16 = 0x0076;
const WRONG_CHECKSUM: u16 = 0x0077;
const WRONG_COMMAND: u16 = 0x0078;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Series {
    Xgk,
    Xgi,
    Xgr,
    /// XBC and XBM.
    Xgb,
    Xec,
}

impl Series {
    fn is_iec(self) -> bool {
        matches!(self, Self::Xgi | Self::Xgr | Self::Xec)
    }

    fn is_compact(self) -> bool {
        matches!(self, Self::Xgb | Self::Xec)
    }
}

pub struct XgtState {
    /// Bits as in `_SYS_STATE`: RUN 1, STOP 2, ERROR 4, DEBUG 8.
    pub mode: u32,
    /// All other bits of `_SYS_STATE`, `_CNF_ER` and `_CNF_WAR`.
    pub system: u32,
    pub errors: u32,
    pub warnings: u32,
    /// Flags from F6 on; the words before them follow from the fields above.
    pub f: Vec<u16>,
    pub m: Vec<u16>,
    pub p: Vec<u16>,
    /// 16 slots of 64 points in every base.
    pub i: Vec<u8>,
    pub q: Vec<u8>,
    /// The flags do not lie where an XGK has them. No manual rules that out for XGI and
    /// XGR.
    pub flags_elsewhere: bool,
    /// Error code in one byte instead of two; the manual shows both.
    pub short_errors: bool,
    /// Every command is refused with this code.
    pub refusal: Option<u16>,
    /// Bytes of the status data; 24 in the manual.
    pub status_size: usize,
}

/// One read as it came in: data type, variable, and bytes for a continuous read.
pub type Read = (u16, String, u16);

pub struct XgtPlc {
    pub series: Series,
    /// Byte 12 of the header, which should tell the family.
    pub cpu_info: u8,
    /// Bits 0 to 5 of the PLC info: a short form of the CPU type.
    pub cpu_kind: u16,
    pub cpu_type: u16,
    pub version: u16,
    pub standby: bool,
    /// Slot in the low and base in the high half byte.
    pub position: u8,
    /// Written behind the data type. "Don't care", yet an example shows 0108 there.
    pub reserved: u16,
    /// The manual calls the last header byte both reserved and a checksum.
    pub checksum: bool,
    pub state: Mutex<XgtState>,
    /// Commands received, to prove that monitoring never writes.
    pub seen: Mutex<Vec<u16>>,
    pub reads: Mutex<Vec<Read>>,
}

fn words(bytes: &[u16]) -> Vec<u8> {
    bytes.iter().flat_map(|w| w.to_le_bytes()).collect()
}

fn halves(double: u32) -> [u16; 2] {
    [double as u16, (double >> 16) as u16]
}

impl XgtPlc {
    fn new(series: Series, cpu_info: u8, cpu_kind: u16, cpu_type: u16) -> Self {
        let (p, bases) = match series {
            Series::Xgk => (2048, 0),
            Series::Xgb => (1024, 0),
            Series::Xgi | Series::Xgr => (0, 128),
            Series::Xec => (0, 16),
        };
        let mut f = vec![0; if series.is_compact() { 1024 } else { 2048 }];
        f[44] = cpu_type;
        // CPU version, system version and its date, in a format no manual explains.
        f[45..50].copy_from_slice(&[0x0003, 0x0190, 0x0000, 0x0615, 0x2023]);
        // Longest, shortest and present scan in 0.1 ms.
        f[50..53].copy_from_slice(&[126, 39, 42]);
        // Power failures, errors, mode changes, history entries.
        f[140..148].copy_from_slice(&[7, 0, 3, 0, 12, 0, 40, 0]);
        // What a reader finds who takes data for flags.
        f[100..104].copy_from_slice(&[0x1234, 0x5678, 0x9ABC, 0xDEF0]);
        Self {
            series,
            cpu_info,
            cpu_kind,
            cpu_type,
            version: 0x0350,
            standby: false,
            position: 0,
            reserved: 0,
            checksum: true,
            state: Mutex::new(XgtState {
                mode: 1,
                system: 0,
                errors: 0,
                warnings: 0,
                f,
                m: vec![0; 1024],
                p: vec![0; p],
                i: vec![0; bases * 128],
                q: vec![0; bases * 128],
                flags_elsewhere: false,
                short_errors: false,
                refusal: None,
                status_size: 24,
            }),
            seen: Mutex::default(),
            reads: Mutex::default(),
        }
    }

    pub fn xgk_cpuh() -> Self {
        Self::new(Series::Xgk, 0xA0, 1, 0xA001)
    }

    /// The CPU type is made up: no manual lists the codes of the XGI.
    pub fn xgi_cpuu() -> Self {
        Self::new(Series::Xgi, 0xA4, 5, 0x2005)
    }

    pub fn xgr_cpuh() -> Self {
        Self::new(Series::Xgr, 0xA8, 1, 0x3001)
    }

    pub fn xbc() -> Self {
        Self::new(Series::Xgb, 0xB0, 0, 0xB001)
    }

    pub fn xec() -> Self {
        Self::new(Series::Xec, 0xB4, 0, 0xB101)
    }

    /// A change of mode is counted and leaves an entry in the history.
    pub fn set_mode(&self, mode: RunMode) {
        let mut s = self.state.lock().unwrap();
        s.mode = match mode {
            RunMode::Run => 1,
            RunMode::Stop => 2,
            RunMode::Program => 8,
            _ => 0,
        };
        s.f[144] += 1;
        s.f[146] += 1;
    }

    /// An online edit with XG5000. All it leaves behind is an entry in the history.
    pub fn edit_program(&self) {
        self.state.lock().unwrap().f[146] += 1;
    }

    /// Switches a point by the name printed next to the terminal block, such as `P0012F`
    /// or `%QX0.1.15`.
    pub fn set_point(&self, name: &str, on: bool) {
        let mut s = self.state.lock().unwrap();
        if let Some(place) = name.strip_prefix('P') {
            let (word, bit) = place.split_at(place.len() - 1);
            let word: usize = word.parse().unwrap();
            let mask = 1 << u16::from_str_radix(bit, 16).unwrap();
            s.p[word] = if on {
                s.p[word] | mask
            } else {
                s.p[word] & !mask
            };
            return;
        }
        let numbers: Vec<usize> = name[3..].split('.').map(|n| n.parse().unwrap()).collect();
        let [base, slot, point] = numbers[..] else {
            panic!("{name} is not base.slot.point");
        };
        let area = if name.starts_with("%Q") {
            &mut s.q
        } else {
            &mut s.i
        };
        let byte = &mut area[base * 128 + slot * 8 + point / 8];
        let mask = 1 << (point % 8);
        *byte = if on { *byte | mask } else { *byte & !mask };
    }

    /// The memory behind an area letter.
    fn area(&self, s: &XgtState, letter: u8) -> Result<Vec<u8>, u16> {
        let iec = self.series.is_iec();
        Ok(match letter {
            b'F' => {
                let mut f = s.f.clone();
                f[0..2].copy_from_slice(&halves(s.mode | s.system));
                f[2..4].copy_from_slice(&halves(s.errors));
                f[4..6].copy_from_slice(&halves(s.warnings));
                if s.flags_elsewhere {
                    f.rotate_left(100);
                }
                words(&f)
            }
            b'M' => words(&s.m),
            b'P' if !iec => words(&s.p),
            b'I' if iec => s.i.clone(),
            b'Q' if iec => s.q.clone(),
            _ => return Err(NO_SUCH_AREA),
        })
    }

    /// Bytes of one variable such as `%MW0` or `%IB0.1.0`; `count` counts units of its
    /// type. A bit comes back as a byte of its own.
    fn variable(&self, s: &XgtState, name: &[u8], count: usize) -> Result<Vec<u8>, u16> {
        let [b'%', letter, kind, place @ ..] = name else {
            return Err(WRONG_TYPE);
        };
        let bits = match kind {
            b'X' => 1,
            b'B' => 8,
            b'W' => 16,
            b'D' => 32,
            b'L' => 64,
            _ => return Err(WRONG_TYPE),
        };
        let memory = self.area(s, *letter)?;
        let numbers = place
            .split(|b| *b == b'.')
            .map(|n| str::from_utf8(n).ok()?.parse().ok())
            .collect::<Option<Vec<usize>>>()
            .ok_or(OUTSIDE_AREA)?;
        let first = match (letter, &numbers[..]) {
            // Base, slot, and the unit within the 64 points of the slot.
            (b'I' | b'Q', &[base, slot, unit]) if slot < 16 && unit < 64 / bits => {
                (base * 16 + slot) * 64 / bits + unit
            }
            (b'I' | b'Q', _) => return Err(OUTSIDE_AREA),
            (_, &[unit]) => unit,
            _ => return Err(OUTSIDE_AREA),
        };
        if bits == 1 {
            let byte = memory.get(first / 8).ok_or(OUTSIDE_AREA)?;
            return Ok(vec![byte >> (first % 8) & 1]);
        }
        let size = bits / 8;
        let found = memory.get(first * size..(first + count) * size);
        found.map(<[u8]>::to_vec).ok_or(OUTSIDE_AREA)
    }

    /// Everything behind the header of a read request.
    fn read(&self, s: &XgtState, body: &[u8]) -> Result<Vec<u8>, u16> {
        let word = |at: usize| -> Result<usize, u16> {
            let bytes = body.get(at..at + 2).ok_or(WRONG_LENGTH)?;
            Ok(usize::from(u16::from_le_bytes([bytes[0], bytes[1]])))
        };
        let (kind, blocks) = (word(2)?, word(6)?);
        let continuous = kind == 0x14;
        if blocks == 0 || blocks > if continuous { 1 } else { 16 } {
            return Err(TOO_MANY_BLOCKS);
        }
        let mut out = (blocks as u16).to_le_bytes().to_vec();
        let mut at = 8;
        for _ in 0..blocks {
            let len = word(at)?;
            let name = body.get(at + 2..at + 2 + len).ok_or(WRONG_LENGTH)?;
            at += 2 + len;
            let count = if continuous { word(at)? } else { 1 };
            let log = String::from_utf8_lossy(name).into_owned();
            let entry = (kind as u16, log, if continuous { count as u16 } else { 0 });
            self.reads.lock().unwrap().push(entry);
            let letter = match kind {
                0x00 => b'X',
                0x01 | 0x14 => b'B',
                0x02 => b'W',
                0x03 => b'D',
                0x04 => b'L',
                _ => return Err(WRONG_TYPE),
            };
            if len > 16 || name.get(2) != Some(&letter) {
                return Err(WRONG_TYPE);
            }
            // Frames of an XGB module end at 512 bytes.
            let most = if self.series.is_compact() { 480 } else { 1400 };
            if count == 0 || count > most {
                return Err(TOO_LONG);
            }
            let data = self.variable(s, name, count)?;
            out.extend((data.len() as u16).to_le_bytes());
            out.extend(data);
        }
        if continuous {
            at += 2;
        }
        if at != body.len() {
            return Err(WRONG_LENGTH);
        }
        Ok(out)
    }

    fn status(&self, s: &XgtState) -> Vec<u8> {
        let mut data = vec![0, 0, self.position, 0];
        data.extend(self.cpu_type.to_le_bytes());
        data.extend([0, 0]); // no XG5000 connected
        for double in [s.mode | s.system, s.errors, s.warnings] {
            data.extend(double.to_le_bytes());
        }
        data.extend(self.version.to_le_bytes());
        data.resize(s.status_size, 0);
        let mut out = vec![0, 0];
        out.extend((data.len() as u16).to_le_bytes());
        out.extend(data);
        out
    }

    /// The part of the answer behind the error state, or an error code.
    fn command(&self, s: &XgtState, frame: &[u8]) -> Result<Vec<u8>, u16> {
        let (header, body) = frame.split_at(HEADER);
        if !header.starts_with(b"LSIS-XGT") || header[13] != 0x33 {
            return Err(WRONG_START);
        }
        let sum = header[..19].iter().fold(0u8, |s, b| s.wrapping_add(*b));
        if header[19] != sum {
            return Err(WRONG_CHECKSUM);
        }
        if let Some(code) = s.refusal {
            return Err(code);
        }
        match body {
            [0x54, 0, ..] => self.read(s, body),
            // Documented for the big CPUs only; that an XGB refuses it is an assumption.
            [0xB0, 0, rest @ ..] if !self.series.is_compact() => match rest.len() {
                4 => Ok(self.status(s)),
                _ => Err(WRONG_LENGTH),
            },
            // Writing (0058) ends here too. It stays visible in `seen`.
            _ => Err(WRONG_COMMAND),
        }
    }
}

impl Wire for XgtPlc {
    type Session = ();

    fn frame_len(buf: &[u8]) -> Option<usize> {
        let length = buf.get(16..18)?;
        Some(HEADER + usize::from(u16::from_le_bytes([length[0], length[1]])))
    }

    fn reply(&self, _: &mut (), frame: &[u8]) -> Vec<Vec<u8>> {
        // Without a command there is nothing an answer could refer to.
        let Some(&[command, high, kind, kind_high]) = frame.get(HEADER..HEADER + 4) else {
            return vec![];
        };
        self.seen
            .lock()
            .unwrap()
            .push(u16::from_le_bytes([command, high]));
        let s = self.state.lock().unwrap();
        let mut body = vec![command.wrapping_add(1), high, kind, kind_high];
        body.extend(self.reserved.to_le_bytes());
        match self.command(&s, frame) {
            Ok(rest) => {
                body.extend([0, 0]);
                body.extend(rest);
            }
            Err(code) => {
                body.extend([0xFF, 0xFF]);
                let code = code.to_le_bytes();
                body.extend(&code[..if s.short_errors { 1 } else { 2 }]);
            }
        }

        let failed = s.errors != 0 || s.mode & 4 != 0;
        let info = self.cpu_kind
            | u16::from(self.standby) << 6
            | u16::from(failed) << 7
            | (s.mode as u16) << 8;
        let mut out = b"LSIS-XGT\0\0".to_vec();
        out.extend(info.to_le_bytes());
        out.extend([self.cpu_info, 0x11, frame[14], frame[15]]);
        out.extend((body.len() as u16).to_le_bytes());
        out.push(self.position);
        let sum = out.iter().fold(0u8, |s, b| s.wrapping_add(*b));
        out.push(if self.checksum { sum } else { 0 });
        out.extend(body);
        vec![out]
    }
}
