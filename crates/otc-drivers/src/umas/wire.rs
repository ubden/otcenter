//! UMAS inside Modbus TCP: a big-endian envelope of 7 bytes around function 5A.

use std::time::Duration;

use otc_core::{DriverError, DriverResult, Endpoint};
use tokio::time::timeout;

use super::permit;
use crate::net::{Bytes, TcpLink, resolve};

pub const PORT: u16 = 502;

/// Transaction, protocol, length and unit.
const HEADER: usize = 7;
/// Largest length field in the recording. UMAS goes past the 260 bytes of plain Modbus.
const MAX_LENGTH: usize = 1022;

/// Answer of a PLC that another computer has reserved. The only refusal whose meaning
/// is known.
const RESERVED: &[u8] = &[0x81, 0x80, 0x80, 0x51, 0x12, 0x00, 0x04, 0x00, 0x00, 0x00];

pub fn hex(bytes: &[u8]) -> String {
    let list: Vec<_> = bytes.iter().map(|b| format!("{b:02X}")).collect();
    list.join(" ")
}

pub fn frame(transaction: u16, request: &[u8]) -> Vec<u8> {
    let mut f = transaction.to_be_bytes().to_vec();
    f.extend([0, 0]);
    // The allow-list compares this with the real length, so one that wrapped cannot pass.
    f.extend((request.len() as u16).wrapping_add(1).to_be_bytes());
    // An M340 has no unit number, and nothing is known about others than 0 on an M580.
    f.push(0);
    f.extend(request);
    f
}

/// Checks the envelope of an answer and returns the length of what follows.
fn open_header(header: &[u8], transaction: u16) -> DriverResult<usize> {
    if header.be16(2)? != 0 {
        return Err(DriverError::protocol("not a Modbus TCP answer"));
    }
    // An answer does not name its function, so this number is all that ties it to a request.
    if header.be16(0)? != transaction {
        return Err(DriverError::protocol("answer belongs to another request"));
    }
    if header.u8_at(6)? != 0 {
        return Err(DriverError::protocol("answer comes from another unit"));
    }
    // The unit counts as well. A Modbus exception, the shortest answer, has 3 bytes.
    let len = usize::from(header.be16(4)?);
    if !(3..=MAX_LENGTH).contains(&len) {
        return Err(DriverError::protocol(format!("answer of {len} bytes")));
    }
    Ok(len - 1)
}

/// The inner result is what the PLC says to the request: its data or a refusal.
fn open_body(answer: &[u8]) -> DriverResult<DriverResult<Vec<u8>>> {
    match answer {
        [0x5A, 0x00, 0xFE, data @ ..] => Ok(Ok(data.to_vec())),
        [0x5A, 0x00, 0xFD, why @ ..] => Ok(Err(refusal(why))),
        [0xDA, code] => Ok(Err(exception(*code))),
        _ => Err(DriverError::protocol(format!(
            "neither data nor a refusal: {}",
            shown(answer)
        ))),
    }
}

/// Bytes for a message, which stays readable whatever the device sends.
pub fn shown(bytes: &[u8]) -> String {
    match bytes.get(..64) {
        Some(start) if bytes.len() > 64 => format!("{} ... ({} bytes)", hex(start), bytes.len()),
        _ => hex(bytes),
    }
}

/// Nobody has published what the bytes behind FD mean, so they are shown as they are.
/// Whether a password was the reason is not known either.
fn refusal(why: &[u8]) -> DriverError {
    if why == RESERVED {
        return DriverError::Precondition(format!(
            "another computer has reserved the PLC (FD {})",
            hex(why)
        ));
    }
    DriverError::Protocol(format!(
        "the PLC refused the request for a reason that is not documented: FD {}",
        shown(why)
    ))
}

fn exception(code: u8) -> DriverError {
    match code {
        1 => DriverError::Unsupported("the device does not speak UMAS (exception 01)".into()),
        _ => DriverError::Protocol(format!("the PLC answered with Modbus exception {code:02X}")),
    }
}

/// A closed port and a list of permitted computers look the same from here.
fn turned_away(e: DriverError) -> DriverError {
    match e {
        DriverError::Protocol(why) | DriverError::Unreachable(why) => {
            DriverError::Unreachable(format!(
                "{why}; the PLC may refuse unencrypted engineering connections (M580: Engineering Link Mode Enforced), or its access control list may not name this computer"
            ))
        }
        other => other,
    }
}

pub struct UmasClient {
    /// Empty after a failed exchange, so that nothing late can be taken for an answer.
    link: Option<TcpLink>,
    transaction: u16,
    timeout: Duration,
}

impl UmasClient {
    pub async fn connect(ep: &Endpoint) -> DriverResult<Self> {
        // A name without an address says nothing about the PLC.
        resolve(ep, PORT).await?;
        let link = TcpLink::open(ep, PORT).await.map_err(|e| match e {
            DriverError::Timeout => {
                turned_away(DriverError::Unreachable("no connection in time".into()))
            }
            other => turned_away(other),
        })?;
        Ok(Self {
            link: Some(link),
            transaction: 0,
            timeout: ep.timeout,
        })
    }

    /// The only way to the wire. `request` begins with the Modbus function. The inner
    /// result is a refusal by the PLC, after which the connection can still be used.
    pub async fn request(&mut self, request: &[u8]) -> DriverResult<DriverResult<Vec<u8>>> {
        let transaction = self.transaction.wrapping_add(1);
        let frame = frame(transaction, request);
        permit::frame(&frame)?;
        self.transaction = transaction;
        let mut link = self
            .link
            .take()
            .ok_or_else(|| DriverError::protocol("connection was closed after a failure"))?;
        // A PLC that has answered before did let this computer in.
        let hung_up = |e| {
            if transaction == 1 { turned_away(e) } else { e }
        };
        let exchange = async {
            link.send(&frame).await.map_err(hung_up)?;
            // Only an end before the first byte is a hang-up; later it is a cut answer.
            let mut header = link.receive(|_| Some(1)).await.map_err(hung_up)?;
            header.extend(link.receive(|_| Some(HEADER - 1)).await?);
            let len = open_header(&header, transaction)?;
            // Bytes behind the answer belong to no request of ours; length 0 is refused.
            let whole = move |buf: &[u8]| {
                (buf.len() >= len).then_some(if buf.len() == len { len } else { 0 })
            };
            open_body(&link.receive(whole).await?)
        };
        let answer = timeout(self.timeout, exchange)
            .await
            .map_err(|_| DriverError::Timeout)??;
        self.link = Some(link);
        Ok(answer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_changed_header_is_noticed() {
        let good = [0xCC, 0xB2, 0, 0, 0, 0x39, 0];
        assert_eq!(open_header(&good, 0xCCB2), Ok(0x38));
        for at in 0..HEADER {
            for value in (0..=255).filter(|v| *v != good[at]) {
                let mut h = good;
                h[at] = value;
                // The length may differ within its limits; the body is measured against it.
                let len = usize::from(u16::from_be_bytes([h[4], h[5]]));
                let fits = matches!(at, 4 | 5) && (3..=MAX_LENGTH).contains(&len);
                assert_eq!(open_header(&h, 0xCCB2).is_ok(), fits, "{h:02X?}");
            }
        }
    }

    #[test]
    fn only_three_kinds_of_answers_exist() {
        assert_eq!(open_body(&[0x5A, 0, 0xFE, 7]), Ok(Ok(vec![7])));
        assert_eq!(open_body(&[0x5A, 0, 0xFE]), Ok(Ok(vec![])));
        for function in 0..=255u8 {
            for session in 0..=255u8 {
                let known = function == 0x5A && session == 0;
                assert_eq!(open_body(&[function, session, 0xFE]).is_ok(), known);
                assert_eq!(open_body(&[function, session, 0xFD]).is_ok(), known);
                assert!(open_body(&[function, session, 0x00]).is_err());
                let exception = open_body(&[function, session]).is_ok();
                assert_eq!(exception, function == 0xDA);
            }
        }
        for cut in [&[][..], &[0x5A], &[0x5A, 0], &[0xDA]] {
            assert!(open_body(cut).is_err(), "{cut:02X?}");
        }
    }

    #[test]
    fn a_long_refusal_stays_readable() {
        let e = refusal(&[0xA1; 900]).to_string();
        assert!(e.len() < 400 && e.contains("A1 A1") && e.contains("900 bytes"));
    }
}
