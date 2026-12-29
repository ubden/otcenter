//! The little of protobuf that the answers need. Unknown fields are skipped, and a field
//! that is missing has the value zero, as the format says.

use otc_core::{DriverError, DriverResult};

#[derive(Debug, Clone, Copy)]
enum Value<'d> {
    Number(u64),
    Fixed(u32),
    Bytes(&'d [u8]),
}

pub struct Message<'d>(Vec<(u32, Value<'d>)>);

fn broken() -> DriverError {
    DriverError::protocol("an answer of the device is not readable")
}

/// Value and length of a number, or `None` when it is cut off or longer than 64 bits.
pub fn varint(data: &[u8]) -> Option<(u64, usize)> {
    let mut value = 0u64;
    for (i, byte) in data.iter().take(10).enumerate() {
        value |= u64::from(byte & 0x7f) << (7 * i);
        if byte & 0x80 == 0 {
            return Some((value, i + 1));
        }
    }
    None
}

pub fn put_varint(out: &mut Vec<u8>, mut value: u64) {
    while value >= 0x80 {
        out.push(value as u8 | 0x80);
        value >>= 7;
    }
    out.push(value as u8);
}

impl<'d> Message<'d> {
    pub fn parse(mut data: &'d [u8]) -> DriverResult<Self> {
        let mut fields = Vec::new();
        while !data.is_empty() {
            let (tag, n) = varint(data).ok_or_else(broken)?;
            data = &data[n..];
            let field = u32::try_from(tag >> 3).ok().filter(|f| *f > 0);
            let field = field.ok_or_else(broken)?;
            let (value, n) = match tag & 7 {
                0 => {
                    let (value, n) = varint(data).ok_or_else(broken)?;
                    (Value::Number(value), n)
                }
                1 if data.len() >= 8 => {
                    data = &data[8..];
                    continue;
                }
                2 => {
                    let (len, n) = varint(data).ok_or_else(broken)?;
                    let len = usize::try_from(len).map_err(|_| broken())?;
                    let end = n.checked_add(len).ok_or_else(broken)?;
                    (Value::Bytes(data.get(n..end).ok_or_else(broken)?), end)
                }
                5 => {
                    let bytes = data.first_chunk().ok_or_else(broken)?;
                    (Value::Fixed(u32::from_le_bytes(*bytes)), 4)
                }
                _ => return Err(broken()),
            };
            data = &data[n..];
            fields.push((field, value));
        }
        Ok(Self(fields))
    }

    fn last(&self, field: u32) -> Option<Value<'d>> {
        let found = self.0.iter().rev().find(|(f, _)| *f == field);
        found.map(|(_, value)| *value)
    }

    pub fn number(&self, field: u32) -> u64 {
        match self.last(field) {
            Some(Value::Number(n)) => n,
            _ => 0,
        }
    }

    pub fn flag(&self, field: u32) -> bool {
        self.number(field) != 0
    }

    pub fn fixed(&self, field: u32) -> u32 {
        match self.last(field) {
            Some(Value::Fixed(n)) => n,
            _ => 0,
        }
    }

    pub fn float(&self, field: u32) -> f64 {
        let short = f32::from_bits(self.fixed(field));
        // The nearest number with the digits of the short one: 21.4 and not 21.39999961.
        short.to_string().parse().unwrap_or(f64::from(short))
    }

    pub fn text(&self, field: u32) -> String {
        match self.last(field) {
            Some(Value::Bytes(b)) => String::from_utf8_lossy(b).into_owned(),
            _ => String::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fields_of_all_kinds_are_read() {
        // 1: "ab", 2: fixed 21.4, 3: 300, 4: eight bytes nobody needs, 3 again: 1.
        let mut data = vec![0x0a, 2, b'a', b'b', 0x15];
        data.extend(21.4f32.to_le_bytes());
        data.extend([0x18, 0xac, 0x02, 0x21, 0, 0, 0, 0, 0, 0, 0, 0, 0x18, 1]);
        let m = Message::parse(&data).unwrap();
        assert_eq!((m.text(1).as_str(), m.float(2)), ("ab", 21.4));
        assert_eq!((m.number(3), m.flag(3), m.flag(9)), (1, true, false));
        // A field of another kind than expected counts as missing.
        assert_eq!((m.number(1), m.text(3).as_str(), m.fixed(3)), (0, "", 0));
    }

    #[test]
    fn cut_off_and_impossible_messages_are_errors() {
        for data in [
            &[0x0a][..],
            &[0x0a, 5, 1],
            &[0x15, 1, 2],
            &[0x21, 1, 2],
            &[0x08],
            &[0x08, 0xff],
            &[0x0b],
            &[0x00, 1],
            &[0xff; 11],
            &[
                0x0a, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 1,
            ],
        ] {
            assert!(Message::parse(data).is_err(), "{data:?}");
        }
        assert!(Message::parse(&[]).is_ok());
    }

    #[test]
    fn numbers_come_back_as_they_were_written() {
        for n in [0, 1, 127, 128, 300, u64::from(u32::MAX), u64::MAX] {
            let mut out = Vec::new();
            put_varint(&mut out, n);
            assert_eq!(varint(&out), Some((n, out.len())));
        }
    }
}
