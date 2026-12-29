//! A Modbus TCP server written from the Modbus specification V1.1b3, independent
//! of the library the driver uses.

use std::{collections::BTreeMap, sync::Mutex};

use crate::Wire;

#[derive(Default)]
pub struct ModbusDevice {
    pub holding: Mutex<BTreeMap<u16, u16>>,
    pub coils: Mutex<BTreeMap<u16, bool>>,
    /// Identification objects for function 43/14; `None` rejects the function as many PLCs do.
    pub identification: Option<Vec<(u8, String)>>,
    /// Function codes received, to prove that monitoring never writes.
    pub seen: Mutex<Vec<u8>>,
}

impl ModbusDevice {
    pub fn with_identification(objects: &[(u8, &str)]) -> Self {
        Self {
            identification: Some(objects.iter().map(|(id, v)| (*id, v.to_string())).collect()),
            ..Self::default()
        }
    }

    pub fn set(&self, addr: u16, value: u16) {
        self.holding.lock().unwrap().insert(addr, value);
    }

    pub fn set_coil(&self, addr: u16, value: bool) {
        self.coils.lock().unwrap().insert(addr, value);
    }

    /// Stores text two characters per register, high byte first unless `swapped`.
    pub fn set_text(&self, addr: u16, text: &str, registers: u16, swapped: bool) {
        let mut bytes = text.as_bytes().to_vec();
        bytes.resize(registers as usize * 2, 0);
        for (i, pair) in bytes.chunks(2).enumerate() {
            let word = if swapped {
                u16::from_le_bytes([pair[0], pair[1]])
            } else {
                u16::from_be_bytes([pair[0], pair[1]])
            };
            self.set(addr + i as u16, word);
        }
    }

    fn pdu(&self, pdu: &[u8]) -> Vec<u8> {
        let Some(&fc) = pdu.first() else {
            return vec![];
        };
        self.seen.lock().unwrap().push(fc);
        let exception = |code: u8| vec![fc | 0x80, code];
        let word = |i: usize| pdu.get(i..i + 2).map(|b| u16::from_be_bytes([b[0], b[1]]));
        match fc {
            1 | 2 => {
                let (Some(start), Some(count)) = (word(1), word(3)) else {
                    return exception(3);
                };
                if count == 0 || count > 2000 {
                    return exception(3);
                }
                let coils = self.coils.lock().unwrap();
                let mut out = vec![0u8; (count as usize).div_ceil(8)];
                for i in 0..count {
                    match coils.get(&start.wrapping_add(i)) {
                        Some(true) => out[i as usize / 8] |= 1 << (i % 8),
                        Some(false) => {}
                        None => return exception(2),
                    }
                }
                [vec![fc, out.len() as u8], out].concat()
            }
            3 | 4 => {
                let (Some(start), Some(count)) = (word(1), word(3)) else {
                    return exception(3);
                };
                if count == 0 || count > 125 {
                    return exception(3);
                }
                let regs = self.holding.lock().unwrap();
                let mut out = vec![fc, (count * 2) as u8];
                for i in 0..count {
                    let Some(v) = regs.get(&start.wrapping_add(i)) else {
                        return exception(2);
                    };
                    out.extend(v.to_be_bytes());
                }
                out
            }
            0x2B => {
                let (Some(&0x0E), Some(&code), Some(objects)) =
                    (pdu.get(1), pdu.get(2), &self.identification)
                else {
                    return exception(1);
                };
                let last = if code == 1 { 2 } else { 0x7F };
                let list: Vec<_> = objects.iter().filter(|(id, _)| *id <= last).collect();
                let mut out = vec![0x2B, 0x0E, code, 0x02, 0x00, 0x00, list.len() as u8];
                for (id, v) in list {
                    out.extend([*id, v.len() as u8]);
                    out.extend(v.as_bytes());
                }
                out
            }
            _ => exception(1),
        }
    }
}

impl Wire for ModbusDevice {
    type Session = ();

    fn frame_len(buf: &[u8]) -> Option<usize> {
        buf.get(4..6)
            .map(|b| 6 + u16::from_be_bytes([b[0], b[1]]) as usize)
    }

    fn reply(&self, _: &mut (), frame: &[u8]) -> Vec<Vec<u8>> {
        if frame.len() < 8 {
            return vec![];
        }
        let pdu = self.pdu(&frame[7..]);
        let mut out = frame[..4].to_vec();
        out.extend((pdu.len() as u16 + 1).to_be_bytes());
        out.push(frame[6]);
        out.extend(pdu);
        vec![out]
    }
}
