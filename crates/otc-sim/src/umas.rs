//! A virtual Modicon CPU that answers UMAS (Modbus function 5A).
//!
//! The M340 follows the tables and the recording in `docs/protokol/umas.md`; its default
//! state gives back the recorded answers byte for byte. No recording of an M580 exists:
//! its answers are made up and prove nothing. It does fail the way the advisories of
//! Cisco Talos describe, so a test can show that nothing of the kind arrives.

use std::sync::Mutex;

use crate::Wire;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModiconFamily {
    M340,
    M580,
}

pub struct ModiconState {
    pub running: bool,
    pub blocks: [u32; 6],
    pub project: String,
    /// In reading order: major, minor, build.
    pub version: [u8; 3],
    /// Weekday, second, minute, hour, day, month, year with the low byte first.
    pub stamps: [[u8; 8]; 2],
    pub card: Option<String>,
    /// Name of the computer that holds the reservation.
    pub reserved_by: Option<String>,
    /// The CPU has failed and stays silent until its power is cut.
    pub dead: bool,
    /// Answers for the next requests with this UMAS function, from the Modbus function
    /// on. Each is used once.
    pub instead: Vec<(u8, Vec<u8>)>,
}

pub struct ModiconCpu {
    pub family: ModiconFamily,
    pub name: String,
    /// 0x0260 is version 2.60.
    pub firmware: u16,
    pub state: Mutex<ModiconState>,
    /// Every request from the Modbus function on.
    pub seen: Mutex<Vec<Vec<u8>>>,
    /// Requests that no monitoring program may send. Has to stay empty.
    pub violations: Mutex<Vec<String>>,
}

const SUCCESS: u8 = 0xFE;
const FAILURE: u8 = 0xFD;
/// "Reserved by another computer".
const RESERVED: [u8; 10] = [0x81, 0x80, 0x80, 0x51, 0x12, 0x00, 0x04, 0x00, 0x00, 0x00];
/// Functions that made an M580 fail according to TALOS-2018-0735 to 2019-0807.
const FATAL: [u8; 13] = [
    0x11, 0x20, 0x21, 0x23, 0x24, 0x25, 0x28, 0x29, 0x33, 0x34, 0x60, 0x65, 0x6D,
];

fn text(name: &str) -> Vec<u8> {
    [&[name.len() as u8], name.as_bytes()].concat()
}

impl ModiconCpu {
    fn new(family: ModiconFamily, name: &str, firmware: u16) -> Self {
        let saved = [3, 53, 48, 13, 10, 5, 0xE1, 0x07];
        Self {
            family,
            name: name.into(),
            firmware,
            state: Mutex::new(ModiconState {
                running: false,
                blocks: [0xEFBE_ADDE, 0xBEBA_FECA, 0, 0xBEBA_FECA, 0xBEBA_FECA, 3],
                project: "Project".into(),
                version: [0, 0, 1],
                stamps: [saved; 2],
                card: Some("BMXRMS008MP".into()),
                reserved_by: None,
                dead: false,
                instead: vec![],
            }),
            seen: Mutex::default(),
            violations: Mutex::default(),
        }
    }

    /// The controller of the recording.
    pub fn m340() -> Self {
        Self::new(ModiconFamily::M340, "BMX P34 20302", 0x0260)
    }

    pub fn m580() -> Self {
        Self::new(ModiconFamily::M580, "BME P58 2040", 0x0320)
    }

    pub fn edit_block(&self, number: usize, value: u32) {
        self.state.lock().unwrap().blocks[number] = value;
    }

    /// What Control Expert leaves behind when a changed project is loaded: a higher
    /// build number and a later time in the second stamp.
    pub fn save_project(&self) {
        let mut s = self.state.lock().unwrap();
        s.version[2] += 1;
        s.stamps[1][2] += 1;
    }

    /// Lets the next request with this UMAS function get `answer`.
    pub fn answer_once(&self, function: u8, answer: &[u8]) {
        let mut s = self.state.lock().unwrap();
        s.instead.push((function, answer.to_vec()));
    }

    fn init_comms(s: &ModiconState) -> Vec<u8> {
        let mut v = vec![0xFD, 0x03, 0x00, 0x06, 0, 0, 0x32, 0, 0, 0, 0, 0];
        v.extend(text(s.reserved_by.as_deref().unwrap_or_default()));
        v
    }

    fn ident(&self, s: &ModiconState) -> Vec<u8> {
        let mut v = vec![0x06, 0x30, 0x01, 0x07, 0, 0, 0, 0];
        v.extend(self.firmware.to_le_bytes());
        v.extend([0, 0, 0x04, 0, 0x06, 0x01, 0x07, 0x01, 0, 0, 0, 0]);
        v.extend(text(&self.name));
        // Memory banks: type, folio, state, size.
        let mut banks = vec![[0x01, 0x01, 0, 0, 0, 0, 0x40, 0]];
        if s.card.is_some() {
            banks.push([0x04, 0x01, 0, 0, 0, 0, 0x7C, 0x02]);
        }
        v.push(banks.len() as u8);
        v.extend(banks.concat());
        v
    }

    fn project_info(s: &ModiconState) -> Vec<u8> {
        let mut v = [0x05, 0x08, 0, 0, 0x2E, 0, 0x02, 0, 0].repeat(2);
        v.extend(s.stamps.concat());
        v.extend(s.version.iter().rev());
        v.push(0);
        v.extend(text(&format!("{}\0", s.project)));
        v
    }

    fn status(s: &ModiconState) -> Vec<u8> {
        let flags = if s.reserved_by.is_some() { 0x8E } else { 0x86 };
        let mut v = vec![0x02, flags, 0x80, s.blocks.len() as u8];
        v.extend(s.blocks.iter().flat_map(|b| b.to_le_bytes()));
        let mut rest = [0; 38];
        rest[15] = 0x80;
        rest[28..].copy_from_slice(&[0x01, 0x08, 0x04, 0, 0, 0x01, 0, 0, 0xFA, 0]);
        // The sixth byte from the end, the only part that depends on the mode.
        rest[32] = if s.running { 0b10 } else { 0b01 };
        v.extend(rest);
        v
    }

    fn card_info(s: &ModiconState) -> Vec<u8> {
        let mut v = vec![0x01, 0, 0x01, 0x01, 0xA1, 0];
        v.extend(text(s.card.as_deref().unwrap_or_default()));
        v.push(0);
        v
    }

    /// `Err` holds the details of a refusal.
    fn execute(
        &self,
        s: &mut ModiconState,
        session: u8,
        request: &[u8],
    ) -> Result<Vec<u8>, Vec<u8>> {
        match request {
            [0x01, 0x00] => Ok(Self::init_comms(s)),
            [0x02] => Ok(self.ident(s)),
            [0x03, 0x00] => Ok(Self::project_info(s)),
            [0x04] => Ok(Self::status(s)),
            // Control Expert sends 00 here, a well-known scanner 06.
            [0x06, 0x00 | 0x06] => Ok(Self::card_info(s)),
            [0x10 | 0x40 | 0x41, ..] if s.reserved_by.is_some() => Err(RESERVED.to_vec()),
            [0x10, ..] => {
                s.reserved_by = Some("unknown".into());
                Ok(vec![0x50])
            }
            // Without an application password no reservation is needed for these two.
            [command @ (0x40 | 0x41), ..] if session == 0 => {
                s.running = *command == 0x40;
                Ok(vec![])
            }
            _ => Err(vec![]),
        }
    }

    fn modbus(&self, unit: u8, pdu: &[u8]) -> Option<Vec<u8>> {
        self.seen.lock().unwrap().push(pdu.to_vec());
        // Section 5 of the note, without 01, which the first version has to leave out.
        let harmless = matches!(
            pdu,
            [0x5A, 0x00, 0x02 | 0x04] | [0x5A, 0x00, 0x03 | 0x06, 0x00]
        );
        if !harmless || unit != 0 {
            let mut list = self.violations.lock().unwrap();
            list.push(format!("unit {unit}: {pdu:02X?}"));
        }
        let mut s = self.state.lock().unwrap();
        let [0x5A, session, request @ ..] = pdu else {
            return Some(vec![pdu.first()? | 0x80, 0x01]);
        };
        let function = *request.first()?;
        if self.family == ModiconFamily::M580 && FATAL.contains(&function) {
            s.dead = true;
        }
        if s.dead {
            return None;
        }
        if let Some(i) = s.instead.iter().position(|(f, _)| *f == function) {
            return Some(s.instead.remove(i).1);
        }
        let (result, body) = match self.execute(&mut s, *session, request) {
            Ok(body) => (SUCCESS, body),
            Err(details) => (FAILURE, details),
        };
        Some([&[0x5A, *session, result], &body[..]].concat())
    }
}

impl Wire for ModiconCpu {
    type Session = ();

    fn frame_len(buf: &[u8]) -> Option<usize> {
        let length = buf.get(4..6)?;
        Some(6 + usize::from(u16::from_be_bytes([length[0], length[1]])))
    }

    fn reply(&self, _: &mut (), frame: &[u8]) -> Vec<Vec<u8>> {
        let [t1, t2, 0, 0, _, _, unit, pdu @ ..] = frame else {
            let mut list = self.violations.lock().unwrap();
            list.push(format!("no Modbus TCP frame: {frame:02X?}"));
            return vec![];
        };
        let Some(answer) = self.modbus(*unit, pdu) else {
            return vec![];
        };
        let mut out = vec![*t1, *t2, 0, 0];
        out.extend((answer.len() as u16 + 1).to_be_bytes());
        out.push(*unit);
        out.extend(answer);
        vec![out]
    }
}
