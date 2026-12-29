//! Frames of SLMP: MC protocol, 3E frame, binary code. Little endian throughout.

use std::{ops::RangeInclusive, time::Duration};

use otc_core::{DriverError, DriverResult, Endpoint};
use tokio::time::timeout;

use super::files::{self, FileEntry};
use crate::net::{Bytes, TcpLink, text};

const READ_TYPE_NAME: u16 = 0x0101;
/// 1401, one digit away, writes.
const READ_DEVICES: u16 = 0x0401;
const READ_DIRECTORY: u16 = 0x1810;

/// Network 0, station FF, module 03FF, no multidrop: the CPU we are connected to.
const ROUTE: [u8; 5] = [0x00, 0xFF, 0xFF, 0x03, 0x00];
/// The device gives up after 4 s, counted in 250 ms. Zero would mean waiting for ever.
const MONITORING_TIMER: u16 = 0x0010;
/// Subheader, route and length.
const HEADER: usize = 9;

/// 1024 points, the most one request may ask for, can begin in the middle of a word.
const MAX_WORDS: u32 = 65;
/// Behind the last inputs and outputs of the largest family, X2FFF on iQ-R.
pub const IO_END: u32 = 0x3000;
/// Behind SM8511 and SD8511, the last ones the FX5 manual names.
const SYSTEM_END: u32 = 8512;

const FILES_PER_REQUEST: u8 = 36;
/// More files than any CPU holds; ends a list that never finishes.
const MAX_PAGES: u16 = 64;
/// `$MELPRJ$`, the folder with program and parameters of an iQ-R, behind its length.
const PROJECT_FOLDER: &[u8] = b"\x08\0$\0M\0E\0L\0P\0R\0J\0$\0";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Device {
    SpecialRelay = 0x91,
    SpecialRegister = 0xA9,
    Input = 0x9C,
    Output = 0x9D,
}

/// The complete list of requests this driver can send. It covers the shape as well as
/// the command, so a cut or damaged request does not reach a device either.
fn allowed(command: u16, subcommand: u16, data: &[u8]) -> bool {
    let files = 1..=FILES_PER_REQUEST;
    match (command, subcommand, data) {
        (READ_TYPE_NAME, 0, []) => true,
        (READ_DEVICES, 0, &[a, b, c, device, n, m]) => {
            let start = u32::from_le_bytes([a, b, c, 0]);
            let words = u32::from(u16::from_le_bytes([n, m]));
            // Relays, inputs and outputs are read in words of 16 that start on a word.
            let relays = |end| start.is_multiple_of(16) && start + words * 16 <= end;
            (1..=MAX_WORDS).contains(&words)
                && match device {
                    0x91 => relays(SYSTEM_END),
                    0xA9 => start + words <= SYSTEM_END,
                    0x9C | 0x9D => relays(IO_END),
                    _ => false,
                }
        }
        // Q and L: program memory (0) and standard ROM (4).
        (READ_DIRECTORY, 0x0000, &[0x30, 0x30, 0x30, 0x30, 0 | 4, 0, a, b, n, 0, 0, 0]) => {
            [a, b] != [0; 2] && files.contains(&n)
        }
        // iQ-R: the project folder in the data memory (4).
        (READ_DIRECTORY, 0x0040, &[0, 0, 0, 0, 4, 0, a, b, c, d, n, 0, ref path @ ..]) => {
            [a, b, c, d] != [0; 4] && files.contains(&n) && path == PROJECT_FOLDER
        }
        _ => false,
    }
}

fn frame(command: u16, subcommand: u16, data: &[u8]) -> Vec<u8> {
    let mut f = vec![0x50, 0x00];
    f.extend(ROUTE);
    f.extend((data.len() as u16 + 6).to_le_bytes());
    for word in [MONITORING_TIMER, command, subcommand] {
        f.extend(word.to_le_bytes());
    }
    f.extend(data);
    f
}

/// Translates an end code. Protection is a result of its own, never a reason to try harder.
fn check(code: u16) -> DriverResult<()> {
    Err(match code {
        0 => return Ok(()),
        0xC200..=0xC205 | 0xC208 | 0xC810..=0xC816 | 0x4171 => DriverError::Protected(format!(
            "the port is locked with a remote password (0x{code:04X})"
        )),
        0x4004 | 0x4026 | 0x4127 | 0x4400..=0x44FF => {
            DriverError::Protected(format!("the CPU protects this content (0x{code:04X})"))
        }
        0xC050 => DriverError::Precondition(
            "the connection is set to ASCII; set it to Binary Code in the project of the PLC"
                .into(),
        ),
        0xC056 | 0x4031 => DriverError::Unsupported(format!(
            "the CPU has no device with this number (0x{code:04X})"
        )),
        0xC059 | 0xC05A | 0xC05B | 0xC05F => DriverError::Unsupported(format!(
            "the port does not offer this request (0x{code:04X})"
        )),
        0xC05E => DriverError::Timeout,
        _ => DriverError::Protocol(format!("CPU answered with error 0x{code:04X}")),
    })
}

/// A complete answer: end code, and the data when that is zero.
pub struct Reply {
    pub code: u16,
    pub data: Vec<u8>,
}

impl Reply {
    fn into_data(self) -> DriverResult<Vec<u8>> {
        check(self.code).map(|()| self.data)
    }
}

pub struct SlmpClient {
    /// Empty after a failed exchange. Answers carry no request number, so one that
    /// arrives late could be taken for the answer to the next request.
    link: Option<TcpLink>,
    timeout: Duration,
}

impl SlmpClient {
    pub async fn connect(ep: &Endpoint) -> DriverResult<Self> {
        let port = match ep.port {
            Some(port) => port,
            None => ep.number("port", 0)?,
        };
        if port == 0 {
            return Err(DriverError::Precondition(
                "the port is missing; SLMP has no standard one, it is set in the project of the PLC"
                    .into(),
            ));
        }
        Ok(Self {
            link: Some(TcpLink::open(ep, port).await?),
            timeout: ep.timeout,
        })
    }

    /// The only way to the wire. `sizes` is what a successful answer may carry.
    pub async fn request(
        &mut self,
        command: u16,
        subcommand: u16,
        data: &[u8],
        sizes: RangeInclusive<usize>,
    ) -> DriverResult<Reply> {
        if !allowed(command, subcommand, data) {
            return Err(DriverError::Blocked(format!(
                "SLMP {command:04X}/{subcommand:04X}"
            )));
        }
        let mut link = self
            .link
            .take()
            .ok_or_else(|| DriverError::protocol("connection was closed after a failure"))?;
        let exchange = async {
            link.send(&frame(command, subcommand, data)).await?;
            let header = link.receive(|_| Some(HEADER)).await?;
            let len = body_len(&header)?;
            if len != 11 && !(len >= 2 && sizes.contains(&(len - 2))) {
                return Err(DriverError::protocol(format!(
                    "answer has {len} bytes, which does not fit the request"
                )));
            }
            // Bytes behind the answer belong to no request of ours; length 0 is refused.
            let whole = move |buf: &[u8]| {
                (buf.len() >= len).then_some(if buf.len() == len { len } else { 0 })
            };
            let body = link.receive(whole).await?;
            let code = body.le16(0)?;
            // An error names the request it belongs to behind the answering station.
            let fits = if code == 0 {
                sizes.contains(&(len - 2))
            } else {
                len == 11 && (body.le16(7)?, body.le16(9)?) == (command, subcommand)
            };
            if !fits {
                return Err(DriverError::protocol(format!(
                    "answer with end code 0x{code:04X} does not belong to the request"
                )));
            }
            let data = body.get(2..).unwrap_or_default().to_vec();
            Ok(Reply { code, data })
        };
        let reply = timeout(self.timeout, exchange)
            .await
            .map_err(|_| DriverError::Timeout)??;
        self.link = Some(link);
        Ok(reply)
    }

    /// Name and code of the CPU, or `None` where the port does not offer the command.
    pub async fn type_name(&mut self) -> DriverResult<Option<(String, u16)>> {
        let reply = self.request(READ_TYPE_NAME, 0, &[], 18..=18).await?;
        if reply.code == 0xC059 {
            return Ok(None);
        }
        let data = reply.into_data()?;
        let name = text(data.slice(0, 16)?).unwrap_or_default();
        Ok(Some((name, data.le16(16)?)))
    }

    /// Reads registers, or relays in words of 16 with the first one in the lowest bit.
    pub async fn read(&mut self, device: Device, start: u32, words: u16) -> DriverResult<Vec<u16>> {
        let [a, b, c, _] = start.to_le_bytes();
        let [n, m] = words.to_le_bytes();
        let size = usize::from(words) * 2;
        let data = self
            .request(READ_DEVICES, 0, &[a, b, c, device as u8, n, m], size..=size)
            .await?
            .into_data()?;
        (0..usize::from(words)).map(|i| data.le16(i * 2)).collect()
    }

    /// Files of one drive of a Q or L CPU behind an Ethernet module.
    pub async fn drive_files(&mut self, drive: u8) -> DriverResult<Vec<FileEntry>> {
        let mut all = Vec::new();
        for page in 0..MAX_PAGES {
            let [a, b] = (page * u16::from(FILES_PER_REQUEST) + 1).to_le_bytes();
            let ask = [
                0x30,
                0x30,
                0x30,
                0x30,
                drive,
                0,
                a,
                b,
                FILES_PER_REQUEST,
                0,
                0,
                0,
            ];
            let found = files::fixed_names(
                &self
                    .request(READ_DIRECTORY, 0x0000, &ask, 2..=files::FIXED_MAX)
                    .await?
                    .into_data()?,
            )?;
            if found.is_empty() {
                return Ok(all);
            }
            all.extend(found);
        }
        Err(DriverError::protocol("endless file list from the CPU"))
    }

    /// Files in the project folder of an iQ-R CPU.
    pub async fn project_files(&mut self) -> DriverResult<Vec<FileEntry>> {
        let mut all = Vec::new();
        let mut head = 1u32;
        for _ in 0..MAX_PAGES {
            let mut ask = vec![0, 0, 0, 0, 4, 0];
            ask.extend(head.to_le_bytes());
            ask.extend([FILES_PER_REQUEST, 0]);
            ask.extend(PROJECT_FOLDER);
            let data = self
                .request(READ_DIRECTORY, 0x0040, &ask, 2..=files::NAMED_MAX)
                .await?
                .into_data()?;
            // Long names leave room for fewer files than requested, so a short page is
            // not the end; the CPU says so itself.
            let Some((last, found)) = files::long_names(&data, head)? else {
                return Ok(all);
            };
            all.extend(found);
            head = last.saturating_add(1);
        }
        Err(DriverError::protocol("endless file list from the CPU"))
    }
}

/// Checks subheader and route of an answer and returns the length of what follows.
fn body_len(header: &[u8]) -> DriverResult<usize> {
    if header.starts_with(b"D0") {
        return Err(DriverError::Precondition(
            "the device answers in ASCII; set the connection to Binary Code in the project of the PLC"
                .into(),
        ));
    }
    if header.slice(0, 2)? != [0xD0, 0x00] {
        return Err(DriverError::protocol("not an SLMP answer"));
    }
    if header.slice(2, 5)? != ROUTE {
        return Err(DriverError::protocol("answer comes from another station"));
    }
    Ok(header.le16(7)?.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn end_codes_keep_protection_apart_from_faults() {
        for code in [
            0xC200, 0xC201, 0xC204, 0xC810, 0xC816, 0x4171, 0x4401, 0x4004,
        ] {
            assert!(
                matches!(check(code), Err(DriverError::Protected(_))),
                "{code:04X}"
            );
        }
        // C207 is a file name that is too long, 4A00 a routing fault: no passwords.
        for code in [0x0055, 0xC051, 0xC061, 0xC207, 0x4A00, 0x4B00] {
            assert!(
                matches!(check(code), Err(DriverError::Protocol(_))),
                "{code:04X}"
            );
        }
        assert!(matches!(check(0xC059), Err(DriverError::Unsupported(_))));
        assert_eq!(check(0xC05E), Err(DriverError::Timeout));
        assert_eq!(check(0), Ok(()));
    }
}
