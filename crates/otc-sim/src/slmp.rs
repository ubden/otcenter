//! A virtual MELSEC CPU that answers SLMP (MC protocol, 3E frame, binary code).
//!
//! Written from the SLMP Reference Manual SH(NA)-080956ENG-L and the FX5 User's
//! Manual (SLMP) JY997D56001. Registers hold what those manuals and the CPU
//! manuals say, so a test can also change a single one.

use std::sync::Mutex;

use otc_core::RunMode;

use crate::Wire;

/// Where the SLMP connection ends, which decides the commands on offer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Series {
    /// Ethernet port of a QnUDE or L CPU: device access only.
    QBuiltIn,
    /// Q CPU behind an Ethernet module such as QJ71E71-100.
    QModule,
    IqR,
    Fx5,
}

/// A slot of the file list. Deleted files keep their number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct File {
    pub drive: u16,
    pub name: String,
    pub attribute: u16,
    /// Year, month, day, hour, minute, second.
    pub changed: [u16; 6],
    pub size: u32,
    pub deleted: bool,
}

impl File {
    pub fn new(drive: u16, name: &str, size: u32) -> Self {
        Self {
            drive,
            name: name.into(),
            attribute: 0x20,
            changed: [2026, 3, 9, 8, 15, 30],
            size,
            deleted: false,
        }
    }

    /// Attribute, seven and two spare bytes, time, date, two spare bytes, size.
    fn details(&self) -> Vec<u8> {
        let [year, month, day, hour, minute, second] = self.changed;
        let time = hour << 11 | minute << 5 | (second / 2);
        let date = (year - 1980) << 9 | month << 5 | day;
        let mut v = self.attribute.to_le_bytes().to_vec();
        v.extend([0; 9]);
        v.extend(time.to_le_bytes());
        v.extend(date.to_le_bytes());
        v.extend([0; 2]);
        v.extend(self.size.to_le_bytes());
        v
    }
}

pub struct MelsecState {
    /// Special relays and special registers, by their decimal number.
    pub sm: Vec<bool>,
    pub sd: Vec<u16>,
    pub m: Vec<bool>,
    /// Inputs and outputs in the order of the terminals; X10 of an FX5 is number 8.
    pub x: Vec<bool>,
    pub y: Vec<bool>,
    pub files: Vec<File>,
    /// The port is locked with a remote password that nobody has entered.
    pub locked: bool,
}

pub struct MelsecCpu {
    pub series: Series,
    pub name: String,
    pub code: u16,
    pub state: Mutex<MelsecState>,
    /// (command, subcommand) pairs received, to prove that monitoring never writes.
    pub seen: Mutex<Vec<(u16, u16)>>,
    /// (device code, first number, points) of every batch read.
    pub reads: Mutex<Vec<(u8, u32, u16)>>,
}

impl MelsecCpu {
    pub fn new(series: Series, name: &str, code: u16) -> Self {
        let points = match series {
            Series::QBuiltIn | Series::QModule => 0x2000,
            Series::IqR => 0x3000,
            Series::Fx5 => 1024,
        };
        let files = match series {
            Series::QBuiltIn | Series::Fx5 => vec![],
            Series::QModule => vec![
                File::new(0, "MAIN.QPG", 8_192),
                File::new(0, "PARAM.QPA", 1_404),
                File::new(0, "COMMENT.QCD", 2_048),
                File::new(4, "PARAM.QPA", 1_404),
            ],
            Series::IqR => vec![
                File::new(4, "MAIN.PRG", 20_480),
                File::new(4, "FbFile1.PFB", 6_144),
                File::new(4, "CPU.PRM", 3_072),
            ],
        };
        let cpu = Self {
            series,
            name: name.into(),
            code,
            state: Mutex::new(MelsecState {
                sm: vec![false; 10_000],
                sd: vec![0; 12_000],
                m: vec![false; 8_192],
                x: vec![false; points],
                y: vec![false; points],
                files,
                locked: false,
            }),
            seen: Mutex::default(),
            reads: Mutex::default(),
        };
        cpu.set_mode(RunMode::Run);
        // "Always ON" in the relay list of every family.
        cpu.state.lock().unwrap().sm[400] = true;
        // Present 4.25 ms, shortest 3.9 ms, longest 12.6 ms.
        let scan: [u16; 8] = if cpu.is_q() {
            [4, 250, 0, 0, 3, 900, 12, 600]
        } else {
            [4, 250, 3, 900, 12, 600, 0, 0]
        };
        cpu.state.lock().unwrap().sd[520..528].copy_from_slice(&scan);
        cpu
    }

    pub fn q_built_in() -> Self {
        Self::new(Series::QBuiltIn, "Q06UDEHCPU", 0x026A)
    }

    pub fn q_module() -> Self {
        Self::new(Series::QModule, "Q02UCPU", 0x0263)
    }

    pub fn r04() -> Self {
        Self::new(Series::IqR, "R04CPU", 0x4800)
    }

    pub fn fx5u() -> Self {
        Self::new(Series::Fx5, "FX5U-32MR/ES", 0x4A21)
    }

    fn is_q(&self) -> bool {
        matches!(self.series, Series::QBuiltIn | Series::QModule)
    }

    /// SM203, SM204, SD203 and on the FX5 also SM8000. The RUN/STOP switch stays at RUN.
    pub fn set_mode(&self, mode: RunMode) {
        let mut s = self.state.lock().unwrap();
        s.sm[203] = mode == RunMode::Stop;
        s.sm[204] = mode == RunMode::Pause;
        s.sd[203] = match mode {
            RunMode::Stop => 2,
            RunMode::Pause => 3,
            _ => 0,
        };
        if self.series == Series::Fx5 {
            // SM8001 is the inverse of SM8000, SM8013 the one-second clock.
            s.sm[8000] = mode == RunMode::Run;
            s.sm[8001] = mode != RunMode::Run;
            s.sm[8013] = true;
        }
    }

    /// Records a self-diagnosis error of 29 December 2026, 07:15:30.
    pub fn raise(&self, code: u16) {
        let mut s = self.state.lock().unwrap();
        (s.sm[0], s.sm[1]) = (true, true);
        s.sd[0] = code;
        if self.is_q() {
            s.sd[1..4].copy_from_slice(&[0x2612, 0x2907, 0x1530]);
        } else {
            s.sd[1..8].copy_from_slice(&[2026, 12, 29, 7, 15, 30, 2]);
            let free = (10..26).find(|&i| s.sd[i] == 0).unwrap_or(25);
            s.sd[free] = code;
        }
    }

    /// Changes one file the way a download from the engineering tool would.
    pub fn edit_file(&self, name: &str, size: u32) {
        let mut s = self.state.lock().unwrap();
        for f in s.files.iter_mut().filter(|f| f.name == name) {
            f.size = size;
            f.changed = [2026, 12, 29, 7, 15, 30];
        }
    }

    /// `Err` carries the end code of the manual.
    fn command(&self, command: u16, subcommand: u16, data: &[u8]) -> Result<Vec<u8>, u16> {
        let state = self.state.lock().unwrap();
        if state.locked {
            return Err(0xC201);
        }
        match (command, subcommand) {
            (0x0101, 0) if self.series != Series::QBuiltIn => {
                if !data.is_empty() {
                    return Err(0xC061);
                }
                let mut v = self.name.as_bytes().to_vec();
                v.resize(16, b' ');
                v.extend(self.code.to_le_bytes());
                Ok(v)
            }
            (0x0401, 0 | 1) => self.batch_read(&state, subcommand == 1, data),
            (0x1810, 0x0000) if self.series == Series::QModule => fixed_list(&state.files, data),
            (0x1810, 0x0040) if self.series == Series::IqR => named_list(&state.files, data),
            _ => Err(0xC059),
        }
    }

    fn batch_read(&self, state: &MelsecState, bits: bool, data: &[u8]) -> Result<Vec<u8>, u16> {
        let &[a, b, c, device, n, m] = data else {
            return Err(0xC061);
        };
        let first = u32::from_le_bytes([a, b, c, 0]);
        let points = u16::from_le_bytes([n, m]);
        self.reads.lock().unwrap().push((device, first, points));
        let (start, points) = (first as usize, points as usize);
        if device == 0xA9 {
            if bits {
                return Err(0xC05C);
            }
            if points == 0 || points > 960 {
                return Err(0xC052);
            }
            let words = state.sd.get(start..start + points).ok_or(0xC056u16)?;
            return Ok(words.iter().flat_map(|w| w.to_le_bytes()).collect());
        }
        let relays = match device {
            0x91 => &state.sm,
            0x90 => &state.m,
            0x9C => &state.x,
            0x9D => &state.y,
            _ => return Err(0xC05B),
        };
        let (limit, width) = match (bits, self.series) {
            (false, _) => (960, 16),
            (true, Series::Fx5) => (3584, 1),
            (true, _) => (7168, 1),
        };
        if points == 0 || points > limit {
            return Err(if bits { 0xC051 } else { 0xC052 });
        }
        let relays = relays.get(start..start + points * width).ok_or(0xC056u16)?;
        Ok(if bits {
            // Two points per byte, the first one in the upper half.
            relays
                .chunks(2)
                .map(|p| u8::from(p[0]) << 4 | u8::from(p.get(1) == Some(&true)))
                .collect()
        } else {
            relays
                .chunks(8)
                .map(|p| (0..8).fold(0, |v, i| v | u8::from(p[i]) << i))
                .collect()
        })
    }
}

/// 1810/0000: records of 32 bytes with an 8.3 name, found by file number.
fn fixed_list(files: &[File], data: &[u8]) -> Result<Vec<u8>, u16> {
    let &[0x30, 0x30, 0x30, 0x30, d, e, h, i, n, m, 0, 0] = data else {
        return Err(0xC061);
    };
    let drive = u16::from_le_bytes([d, e]);
    let head = u16::from_le_bytes([h, i]) as usize;
    let wanted = u16::from_le_bytes([n, m]) as usize;
    if drive > 4 {
        return Err(0x4021);
    }
    if head == 0 || !(1..=36).contains(&wanted) {
        return Err(0xC061);
    }
    let records: Vec<_> = files
        .iter()
        .filter(|f| f.drive == drive)
        .skip(head - 1)
        .take(wanted)
        .filter(|f| !f.deleted)
        .map(|f| {
            let (name, extension) = f.name.split_once('.').unwrap_or((&f.name, ""));
            [format!("{name:<8}{extension:<3}").into_bytes(), f.details()].concat()
        })
        .collect();
    Ok([
        (records.len() as u16).to_le_bytes().to_vec(),
        records.concat(),
    ]
    .concat())
}

/// One answer holds fewer names than requested when they are long; here never more than this.
const NAMES_PER_ANSWER: usize = 10;

/// 1810/0040: names in UTF-16 with their length, continued after the last file number.
fn named_list(files: &[File], data: &[u8]) -> Result<Vec<u8>, u16> {
    let &[0, 0, 0, 0, d, e, a, b, c, f, n, m, l, k, ref path @ ..] = data else {
        return Err(0xC061);
    };
    let drive = u16::from_le_bytes([d, e]);
    let head = u32::from_le_bytes([a, b, c, f]) as usize;
    let wanted = u16::from_le_bytes([n, m]) as usize;
    if path.len() != u16::from_le_bytes([l, k]) as usize * 2
        || head == 0
        || !(1..=36).contains(&wanted)
    {
        return Err(0xC061);
    }
    let units: Vec<u16> = path
        .chunks(2)
        .map(|p| u16::from_le_bytes([p[0], p[1]]))
        .collect();
    match (drive, String::from_utf16_lossy(&units).as_str()) {
        (4, "$MELPRJ$") => {}
        (2..=4, _) => return Err(0x4022),
        _ => return Err(0x4021),
    }
    // A folder below the root lists itself and its parent first.
    let folder = |name: &str| File {
        attribute: 0x30,
        ..File::new(drive, name, 0)
    };
    let mut slots = vec![folder("."), folder("..")];
    slots.extend(files.iter().filter(|f| f.drive == drive).cloned());
    if head > slots.len() {
        return Ok(vec![0xFF, 0xFF]);
    }
    let page: Vec<_> = slots
        .iter()
        .skip(head - 1)
        .take(wanted.min(NAMES_PER_ANSWER))
        .collect();
    let last = (head - 1 + page.len()) as u32;
    let records: Vec<_> = page
        .iter()
        .filter(|f| !f.deleted)
        .map(|f| {
            let name: Vec<u16> = f.name.encode_utf16().collect();
            let mut v = (name.len() as u16).to_le_bytes().to_vec();
            v.extend(name.iter().flat_map(|u| u.to_le_bytes()));
            v.extend(f.details());
            v
        })
        .collect();
    let mut v = (records.len() as u16).to_le_bytes().to_vec();
    v.extend(last.to_le_bytes());
    v.extend(records.concat());
    Ok(v)
}

impl Wire for MelsecCpu {
    type Session = ();

    fn frame_len(buf: &[u8]) -> Option<usize> {
        let header = buf.get(..9)?;
        Some(if header[..2] == [0x50, 0x00] {
            9 + u16::from_le_bytes([header[7], header[8]]) as usize
        } else {
            buf.len()
        })
    }

    fn reply(&self, _: &mut (), frame: &[u8]) -> Vec<Vec<u8>> {
        let word = |i: usize| {
            frame
                .get(i..i + 2)
                .map_or(0, |b| u16::from_le_bytes([b[0], b[1]]))
        };
        let (command, subcommand) = (word(11), word(13));
        self.seen.lock().unwrap().push((command, subcommand));
        let result = if frame[..2] != [0x50, 0x00] {
            Err(0x0050)
        } else if frame[2..7] != [0x00, 0xFF, 0xFF, 0x03, 0x00] {
            Err(0xC05F)
        } else {
            match frame.get(15..) {
                Some(data) => self.command(command, subcommand, data),
                None => Err(0xC061),
            }
        };
        let own = [0x00, 0xFF, 0xFF, 0x03, 0x00];
        let body = match result {
            Ok(data) => [&[0, 0][..], &data].concat(),
            Err(code) => [
                &code.to_le_bytes()[..],
                &own,
                &command.to_le_bytes(),
                &subcommand.to_le_bytes(),
            ]
            .concat(),
        };
        let mut out = [&[0xD0, 0x00][..], &own].concat();
        out.extend((body.len() as u16).to_le_bytes());
        out.extend(body);
        vec![out]
    }
}
