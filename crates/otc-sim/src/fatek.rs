//! A virtual FATEK controller that answers the FATEK communication protocol.
//!
//! Written from Appendix 1 of the FBs manual (ASCII frames) and from the M PLC Binary
//! Communication Protocol v0.2, registers from the FBs instruction manual, chapter 2, and
//! the M series register list. Commands that change something are recorded and refused.

use std::sync::Mutex;

use crate::Wire;

/// Error codes of both manuals.
const ILLEGAL_VALUE: u8 = 0x2;
const ILLEGAL_FORMAT: u8 = 0x4;
const ILLEGAL_ADDRESS: u8 = 0xA;

pub struct FatekState {
    /// First status byte of commands 40 and 53.
    pub status: u8,
    /// All 64 bytes of command 53. The first one is taken from `status`.
    pub detail: [u8; 64],
    pub x: Vec<bool>,
    pub y: Vec<bool>,
    pub m: Vec<bool>,
    pub r: Vec<u16>,
    /// The next answers to a command: command and error code.
    pub refusals: Vec<(u8, u8)>,
    /// Another station answers, as with two PLCs behind one Ethernet module.
    pub answers_as: Option<u8>,
}

pub struct FatekPlc {
    /// The M series speaks the binary protocol, all others the ASCII one.
    binary: bool,
    pub station: u8,
    pub state: Mutex<FatekState>,
    /// Command and data of every request, to prove that monitoring never writes.
    pub seen: Mutex<Vec<(u8, Vec<u8>)>>,
}

impl FatekPlc {
    fn new(binary: bool, inputs: usize, registers: usize, detail: [u8; 64]) -> Self {
        Self {
            binary,
            station: 1,
            state: Mutex::new(FatekState {
                status: 0,
                detail,
                x: vec![false; inputs],
                y: vec![false; inputs],
                m: vec![false; 2002],
                r: vec![0; registers],
                refusals: vec![],
                answers_as: None,
            }),
            seen: Mutex::default(),
        }
    }

    /// The example of command 53: FBs-20MC, system V4.0x, 32K words, running.
    pub fn fbs_20mc() -> Self {
        let mut detail = [0; 64];
        detail[..28].copy_from_slice(&[
            0x01, 0x01, 0x02, 0x40, 0x80, 0x00, 0x01, 0x00, 0x01, 0x00, 0x00, 0x64, 0x00, 0x64,
            0x07, 0xD2, 0x03, 0xE8, 0x00, 0x00, 0x1F, 0x88, 0x10, 0x00, 0x01, 0x00, 0x01, 0x00,
        ]);
        let plc = Self::new(false, 256, 8072, detail);
        for (number, value) in [
            // Scan time now, longest and shortest.
            (4136, 50),
            (4137, 65),
            (4138, 45),
            // MC main unit with calendar.
            (4139, 0xC000),
            (4157, 0x0043),
            (4167, 0x0102),
        ] {
            plc.set_register(number, value);
        }
        plc.set_running(true);
        plc
    }

    /// An older FBE with 28 points and system V3.0. It has no special registers here
    /// because no document we have read lists them.
    pub fn fbe_28() -> Self {
        let mut detail = [0; 64];
        detail[..6].copy_from_slice(&[0x01, 0x00, 0x02, 0x30, 0x20, 0x00]);
        let plc = Self::new(false, 256, 3840, detail);
        plc.set_running(true);
        plc
    }

    /// The largest M series CPU: 1024 inputs and as many outputs.
    pub fn m_series() -> Self {
        let plc = Self::new(true, 1024, 65536, [0; 64]);
        for (number, value) in [
            // Clock ready, station 1, system version, model code.
            (35361, 0x4000),
            (35363, 1),
            (35364, 1),
            (35365, 0x0203),
            (35366, 0x0105),
            // Scan time now, longest and shortest.
            (35370, 3),
            (35371, 9),
            (35372, 2),
        ] {
            plc.set_register(number, value);
        }
        plc.set_running(true);
        plc
    }

    pub fn set_register(&self, number: usize, value: u16) {
        self.state.lock().unwrap().r[number] = value;
    }

    /// Turns the switch to RUN or STOP, which shows in several places at once.
    pub fn set_running(&self, on: bool) {
        let mut s = self.state.lock().unwrap();
        s.status = s.status & !1 | u8::from(on);
        s.m[1926] = on;
        for number in [4139, 35361] {
            if let Some(word) = s.r.get_mut(number) {
                *word = *word & !1 | u16::from(on);
            }
        }
    }

    /// Protects the program of an M series CPU: bits 18 to 21 of CPU_STATUS.
    pub fn set_password(&self, bit: u32) {
        self.state.lock().unwrap().r[35362] |= 1 << (bit - 16);
    }

    /// Runs a request; `Err` carries the error code of the answer.
    fn execute(&self, command: u8, data: &[u8]) -> Result<Vec<Value>, u8> {
        let mut s = self.state.lock().unwrap();
        if let Some(i) = s.refusals.iter().position(|(c, _)| *c == command) {
            return Err(s.refusals.remove(i).1);
        }
        match (command, data) {
            (0x40, []) => Ok(vec![Value::Byte(s.status), Value::Byte(0), Value::Byte(0)]),
            // The binary manual names command 53 without describing its answer.
            (0x53, []) if !self.binary => Ok([s.status]
                .into_iter()
                .chain(s.detail[1..].iter().copied())
                .map(Value::Byte)
                .collect()),
            (0x44 | 0x46, _) => {
                let (count, rest) = self.number(data)?;
                let (first, rest) = self.component(rest)?;
                if !rest.is_empty() || first.is_point() != (command == 0x44) {
                    return Err(ILLEGAL_FORMAT);
                }
                let count = match (command, count) {
                    (0x44, 0) => 256,
                    (0x44, n) | (0x46, n @ 1..=64) => n,
                    _ => return Err(ILLEGAL_VALUE),
                };
                (0..count).map(|i| s.value(first.after(i))).collect()
            }
            (0x48, _) => {
                let (count, mut rest) = self.number(data)?;
                if !(1..=64).contains(&count) {
                    return Err(ILLEGAL_VALUE);
                }
                let mut values = Vec::new();
                for _ in 0..count {
                    let (component, tail) = self.component(rest)?;
                    values.push(s.value(component)?);
                    rest = tail;
                }
                if rest.is_empty() {
                    Ok(values)
                } else {
                    Err(ILLEGAL_FORMAT)
                }
            }
            _ => Err(ILLEGAL_FORMAT),
        }
    }

    /// The count at the start of the data: two digits or one byte.
    fn number<'a>(&self, data: &'a [u8]) -> Result<(usize, &'a [u8]), u8> {
        let width = if self.binary { 1 } else { 2 };
        let (count, rest) = data.split_at_checked(width).ok_or(ILLEGAL_FORMAT)?;
        let count = if self.binary {
            usize::from(count[0])
        } else {
            digits(count, 16).ok_or(ILLEGAL_FORMAT)?
        };
        Ok((count, rest))
    }

    /// One component name: letter and number in four or five decimal digits or two bytes.
    fn component<'a>(&self, data: &'a [u8]) -> Result<(Component, &'a [u8]), u8> {
        let (&letter, rest) = data.split_first().ok_or(ILLEGAL_FORMAT)?;
        let width = match (letter, self.binary) {
            (b'X' | b'Y' | b'M' | b'R', true) => 2,
            (b'X' | b'Y' | b'M', false) => 4,
            (b'R', false) => 5,
            _ => return Err(ILLEGAL_FORMAT),
        };
        let (number, rest) = rest.split_at_checked(width).ok_or(ILLEGAL_FORMAT)?;
        let number = if self.binary {
            usize::from(number[0]) * 256 + usize::from(number[1])
        } else {
            digits(number, 10).ok_or(ILLEGAL_FORMAT)?
        };
        Ok((Component { letter, number }, rest))
    }

    fn ascii(&self, frame: &[u8]) -> Option<Vec<u8>> {
        let text = std::str::from_utf8(frame).ok()?;
        let inner = text.strip_prefix('\x02')?.strip_suffix('\x03')?;
        let (body, sum) = inner.split_at_checked(inner.len().checked_sub(2)?)?;
        if sum != checksum(body) {
            return None;
        }
        let (station, rest) = body.split_at_checked(2)?;
        let (command, data) = rest.split_at_checked(2)?;
        let (station, command) = (
            digits(station.as_bytes(), 16)? as u8,
            digits(command.as_bytes(), 16)? as u8,
        );
        self.record(command, data.as_bytes());
        // Loop back is answered with the request itself, without an error code.
        if command == 0x4E && station == self.station {
            return Some(frame.to_vec());
        }
        let answer = match self.answering(station, command, data.as_bytes())? {
            (own, Ok(values)) => {
                let values: String = values.iter().map(Value::text).collect();
                format!("{own:02X}{command:02X}0{values}")
            }
            (own, Err(code)) => format!("{own:02X}{command:02X}{code:X}"),
        };
        Some(format!("\x02{answer}{}\x03", checksum(&answer)).into_bytes())
    }

    fn binary(&self, frame: &[u8]) -> Option<Vec<u8>> {
        let (head, rest) = frame.split_at_checked(4)?;
        let (payload, end) = rest.split_at_checked(rest.len().checked_sub(4)?)?;
        let length = u16::from_be_bytes([head[2], head[3]]);
        if head[..2] != [0x51, 0x10]
            || usize::from(length) != payload.len()
            || end != trailer(&frame[2..4 + payload.len()])
        {
            return None;
        }
        let (&[station, command], data) = payload.split_first_chunk::<2>()?;
        self.record(command, data);
        if command == 0x4E && station == self.station {
            return Some([&[0x52], &frame[1..]].concat());
        }
        let answer = match self.answering(station, command, data)? {
            (own, Ok(values)) => {
                let values = values.iter().flat_map(Value::bytes);
                [own, command, 0].into_iter().chain(values).collect()
            }
            (own, Err(code)) => vec![own, command, code],
        };
        let mut body = (answer.len() as u16).to_be_bytes().to_vec();
        body.extend(answer);
        Some([&[0x52, 0x10][..], &body, &trailer(&body)].concat())
    }

    fn record(&self, command: u8, data: &[u8]) {
        self.seen.lock().unwrap().push((command, data.to_vec()));
    }

    /// Nobody answers a broadcast or a request to another station.
    fn answering(
        &self,
        station: u8,
        command: u8,
        data: &[u8],
    ) -> Option<(u8, Result<Vec<Value>, u8>)> {
        if station != self.station {
            return None;
        }
        let result = self.execute(command, data);
        let other = self.state.lock().unwrap().answers_as;
        Some((other.unwrap_or(station), result))
    }
}

struct Component {
    letter: u8,
    number: usize,
}

impl Component {
    fn is_point(&self) -> bool {
        self.letter != b'R'
    }

    fn after(&self, i: usize) -> Self {
        Self {
            letter: self.letter,
            number: self.number + i,
        }
    }
}

impl FatekState {
    fn value(&self, c: Component) -> Result<Value, u8> {
        let point = |points: &[bool]| points.get(c.number).map(|on| Value::Point(*on));
        match c.letter {
            b'X' => point(&self.x),
            b'Y' => point(&self.y),
            b'M' => point(&self.m),
            _ => self.r.get(c.number).map(|word| Value::Word(*word)),
        }
        .ok_or(ILLEGAL_ADDRESS)
    }
}

/// Part of an answer. ASCII has one, two or four characters for it, binary one or two bytes.
enum Value {
    Point(bool),
    Byte(u8),
    Word(u16),
}

impl Value {
    fn text(&self) -> String {
        match self {
            Self::Point(on) => u8::from(*on).to_string(),
            Self::Byte(b) => format!("{b:02X}"),
            Self::Word(w) => format!("{w:04X}"),
        }
    }

    fn bytes(&self) -> Vec<u8> {
        match self {
            Self::Point(on) => vec![u8::from(*on)],
            Self::Byte(b) => vec![*b],
            Self::Word(w) => w.to_be_bytes().to_vec(),
        }
    }
}

/// Digits only, capital letters, no sign.
fn digits(text: &[u8], radix: u32) -> Option<usize> {
    text.iter().try_fold(0, |n, c| {
        let digit = char::from(*c)
            .to_digit(radix)
            .filter(|_| !c.is_ascii_lowercase())?;
        Some(n * radix as usize + digit as usize)
    })
}

/// Sum of all characters from STX on, without the carry.
fn checksum(body: &str) -> String {
    let sum: u32 = 2 + body.bytes().map(u32::from).sum::<u32>();
    format!("{:02X}", sum % 256)
}

/// CRC-16/Modbus of length and payload, low byte first, and the end of the frame.
fn trailer(body: &[u8]) -> [u8; 4] {
    let mut crc = 0xFFFFu16;
    for byte in body {
        crc ^= u16::from(*byte);
        for _ in 0..8 {
            let carry = crc % 2 == 1;
            crc /= 2;
            if carry {
                crc ^= 0xA001;
            }
        }
    }
    [(crc % 256) as u8, (crc / 256) as u8, 0x55, 0xAA]
}

impl Wire for FatekPlc {
    type Session = ();

    fn frame_len(buf: &[u8]) -> Option<usize> {
        match buf.first()? {
            0x02 => buf.iter().position(|b| *b == 0x03).map(|i| i + 1),
            0x51 => buf
                .get(2..4)
                .map(|n| 8 + usize::from(u16::from_be_bytes([n[0], n[1]]))),
            // Noise between two frames.
            _ => Some(1),
        }
    }

    /// Damaged frames and frames of the other protocol get no answer.
    fn reply(&self, _: &mut (), frame: &[u8]) -> Vec<Vec<u8>> {
        let answer = if self.binary {
            self.binary(frame)
        } else {
            self.ascii(frame)
        };
        answer.into_iter().collect()
    }
}
