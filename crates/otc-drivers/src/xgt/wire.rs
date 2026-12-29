//! Frames of the dedicated protocol: a header of 20 bytes and little-endian fields.

use std::time::Duration;

use otc_core::{DriverError, DriverResult, Endpoint};
use tokio::time::timeout;

use super::{
    family::Family,
    permit::{self, COMPANY, HEADER, READ_BLOCK, STATUS_REQUEST, checksum},
    status::{CpuInfo, Status},
};
use crate::net::{Bytes, TcpLink};

pub const PORT: u16 = 2004;

/// Frame source: the PLC. Requests carry 33.
const FROM_PLC: u8 = 0x11;
/// More than the 1400 data bytes that the manual allows for one answer.
const MAX_BODY: usize = 1500;
/// Command, data type, reserved word and error state open every answer.
const MIN_BODY: usize = 8;
/// Fields in front of the data of a successful answer.
const PREFIX: usize = 12;

fn frame(invoke: u16, body: &[u8]) -> Vec<u8> {
    let mut f = COMPANY.to_vec();
    f.extend([0, 0, 0, 0, 0xA0, 0x33]);
    f.extend(invoke.to_le_bytes());
    // The allow-list compares this with the real length, so an overflow cannot pass.
    f.extend((body.len() as u16).to_le_bytes());
    f.push(0);
    f.push(checksum(&f));
    f.extend(body);
    f
}

/// Checks the header of an answer and returns the length of what follows.
fn open_header(header: &[u8], invoke: u16) -> DriverResult<(CpuInfo, usize)> {
    if !header.starts_with(COMPANY) || header.u8_at(13)? != FROM_PLC {
        return Err(DriverError::protocol("not an answer of an XGT module"));
    }
    // Some modules leave the checksum at zero.
    let sum = header.u8_at(HEADER - 1)?;
    if sum != 0 && sum != checksum(header) {
        return Err(DriverError::protocol("header with a wrong checksum"));
    }
    if header.le16(14)? != invoke {
        return Err(DriverError::protocol("answer belongs to another request"));
    }
    let len = usize::from(header.le16(16)?);
    if !(MIN_BODY..=MAX_BODY).contains(&len) {
        return Err(DriverError::protocol(format!("answer of {len} bytes")));
    }
    let cpu = CpuInfo {
        code: header.u8_at(12)?,
        word: header.le16(10)?,
    };
    Ok((cpu, len))
}

/// Checks that `answer` fits `request`. `Err` inside is the error code of the PLC.
fn open_body(request: &[u8], answer: &[u8]) -> DriverResult<Result<Vec<u8>, u16>> {
    let reads = request.starts_with(&READ_BLOCK);
    let same_type = !reads || answer.slice(2, 2)? == request.slice(2, 2)?;
    if answer.le16(0)? != request.le16(0)? + 1 || !same_type {
        return Err(DriverError::protocol("answer to another command"));
    }
    if answer.le16(6)? != 0 {
        // The manual shows the code with one byte in one place and with two in another.
        return match &answer[MIN_BODY..] {
            [code] => Ok(Err(u16::from(*code))),
            [low, high] => Ok(Err(u16::from_le_bytes([*low, *high]))),
            _ => Err(DriverError::protocol("refusal without an error code")),
        };
    }
    let size = usize::from(answer.le16(10)?);
    let whole = answer.len() == PREFIX + size;
    let asked =
        !reads || answer.le16(8)? == 1 && size == usize::from(request.le16(request.len() - 2)?);
    if !whole || !asked {
        return Err(DriverError::protocol(format!(
            "{size} data bytes announced, which does not fit the request"
        )));
    }
    Ok(Ok(answer[PREFIX..].to_vec()))
}

/// The sources disagree on some codes, so the code itself is always shown.
fn refusal(code: u16) -> DriverError {
    match code {
        0x0003 => DriverError::Unsupported("memory area not in this PLC (error 0003)".into()),
        0x0004 => DriverError::Unsupported("address not in this PLC (error 0004)".into()),
        0x0078 => DriverError::Unsupported("command unknown to this PLC (error 0078)".into()),
        _ => DriverError::Io(format!("the PLC refused the request with error {code:04X}")),
    }
}

/// A module that does not accept this computer says nothing and hangs up.
fn hung_up(e: DriverError) -> DriverError {
    match e {
        DriverError::Protocol(why) | DriverError::Unreachable(why) => DriverError::Io(format!(
            "no answer before the connection ended ({why}); if the host table of the FEnet module is enabled, it must list this computer"
        )),
        other => other,
    }
}

/// A complete answer. The state of the CPU comes along even when it refuses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    pub cpu: CpuInfo,
    pub data: DriverResult<Vec<u8>>,
}

pub struct XgtClient {
    /// Empty after a failed exchange, so that nothing late can be taken for an answer.
    link: Option<TcpLink>,
    family: Family,
    invoke: u16,
    timeout: Duration,
}

impl XgtClient {
    pub async fn connect(ep: &Endpoint) -> DriverResult<Self> {
        let family = Family::of(ep)?;
        Ok(Self {
            link: Some(TcpLink::open(ep, PORT).await?),
            family,
            invoke: 0,
            timeout: ep.timeout,
        })
    }

    pub(super) fn family(&self) -> Family {
        self.family
    }

    /// The only way to the wire.
    pub async fn request(&mut self, body: &[u8]) -> DriverResult<Answer> {
        let invoke = self.invoke.wrapping_add(1);
        let frame = frame(invoke, body);
        permit::frame(self.family, &frame)?;
        self.invoke = invoke;
        let mut link = self
            .link
            .take()
            .ok_or_else(|| DriverError::protocol("connection was closed after a failure"))?;
        let exchange = async {
            link.send(&frame).await.map_err(hung_up)?;
            // Only an end before the first byte is a hang-up; later it is a cut answer.
            let mut header = link.receive(|_| Some(1)).await.map_err(hung_up)?;
            header.extend(link.receive(|_| Some(HEADER - 1)).await?);
            let (cpu, len) = open_header(&header, invoke)?;
            // Bytes behind the answer belong to no request of ours; length 0 is refused.
            let whole = move |buf: &[u8]| {
                (buf.len() >= len).then_some(if buf.len() == len { len } else { 0 })
            };
            let answer = link.receive(whole).await?;
            let data = open_body(body, &answer)?.map_err(refusal);
            Ok::<_, DriverError>(Answer { cpu, data })
        };
        let answer = timeout(self.timeout, exchange)
            .await
            .map_err(|_| DriverError::Timeout)??;
        self.link = Some(link);
        Ok(answer)
    }

    /// One block of bytes, named the way the manual writes variables.
    pub async fn read(&mut self, name: &str, bytes: u16) -> DriverResult<Answer> {
        let mut body = READ_BLOCK.to_vec();
        body.extend((name.len() as u16).to_le_bytes());
        body.extend(name.as_bytes());
        body.extend(bytes.to_le_bytes());
        self.request(&body).await
    }

    /// Words of the F area. Byte addresses are twice the word address.
    pub async fn flags(&mut self, first: u16, words: u16) -> DriverResult<Answer> {
        self.read(&format!("%FB{}", u32::from(first) * 2), words * 2)
            .await
    }

    pub async fn status(&mut self) -> DriverResult<(CpuInfo, DriverResult<Status>)> {
        let Answer { cpu, data } = self.request(&STATUS_REQUEST).await?;
        Ok((cpu, data.and_then(|d| Status::parse(&d))))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FLAGS: &[u8] = b"\x54\0\x14\0\0\0\x01\0\x04\0%FB0\x0C\0";
    const FLAGS_RUN: &[u8] = b"\x55\0\x14\0\0\0\0\0\x01\0\x0C\0\x01\0\0\0\0\0\0\0\0\0\0\0";

    /// Everything but the reserved word and the data itself has one right value.
    #[test]
    fn a_changed_or_cut_answer_is_noticed() {
        assert_eq!(
            open_body(FLAGS, FLAGS_RUN),
            Ok(Ok(FLAGS_RUN[12..].to_vec()))
        );
        for at in 0..PREFIX {
            for value in (0..=255).filter(|v| *v != FLAGS_RUN[at]) {
                let mut answer = FLAGS_RUN.to_vec();
                answer[at] = value;
                let accepted = matches!(open_body(FLAGS, &answer), Ok(Ok(_)));
                assert_eq!(accepted, matches!(at, 4 | 5), "byte {at} = {value:02X}");
            }
        }
        for len in 0..FLAGS_RUN.len() {
            assert!(open_body(FLAGS, &FLAGS_RUN[..len]).is_err(), "{len} bytes");
        }
    }

    #[test]
    fn refusals_keep_their_code() {
        for (code, kind) in [
            (0x0003, otc_core::ErrorKind::Unsupported),
            (0x0004, otc_core::ErrorKind::Unsupported),
            (0x0078, otc_core::ErrorKind::Unsupported),
            (0x0001, otc_core::ErrorKind::Io),
            (0x0077, otc_core::ErrorKind::Io),
            // Printed in an example, but in no table.
            (0x0021, otc_core::ErrorKind::Io),
        ] {
            let e = refusal(code);
            assert_eq!(e.kind(), kind, "{code:04X}");
            assert!(e.to_string().contains(&format!("{code:04X}")), "{e}");
        }
    }
}
