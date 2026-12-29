//! Frames of classic S7 communication over ISO-on-TCP (RFC 1006).

use otc_core::{DriverError, DriverResult, Endpoint};

use crate::net::{Bytes, TcpLink};

pub const PORT: u16 = 102;

const JOB: u8 = 1;
const ACK_DATA: u8 = 3;
const USERDATA: u8 = 7;

/// Job functions that only read: set up, read variables, start upload, upload, end upload.
const READ_JOBS: [u8; 5] = [0xF0, 0x04, 0x1D, 0x1E, 0x1F];
/// Userdata (group, subfunction) pairs that only read: SZL, block counts, block list, block info.
const READ_USERDATA: [(u8, u8); 4] = [(4, 1), (3, 1), (3, 2), (3, 3)];

pub struct S7Client {
    link: TcpLink,
    pdu_ref: u16,
}

pub struct Reply {
    pub param: Vec<u8>,
    pub data: Vec<u8>,
}

fn frame_len(buf: &[u8]) -> Option<usize> {
    buf.get(2..4)
        .map(|b| u16::from_be_bytes([b[0], b[1]]) as usize)
}

/// Translates the S7 error word. Protection is a status of its own, never a reason to try harder.
fn check(code: u16) -> DriverResult<()> {
    match code {
        0 => Ok(()),
        0xD241 | 0xD240 => Err(DriverError::Protected(format!(
            "CPU protection level refuses access (0x{code:04X})"
        ))),
        0xD602 | 0xD604 | 0xD605 => Err(DriverError::Auth),
        0x8104 | 0xD401 | 0xD402 => Err(DriverError::Unsupported(format!(
            "CPU does not offer this service (0x{code:04X})"
        ))),
        0xD209 | 0xD20E => Err(DriverError::Protocol(format!(
            "block does not exist (0x{code:04X})"
        ))),
        _ => Err(DriverError::Protocol(format!(
            "CPU answered with error 0x{code:04X}"
        ))),
    }
}

impl S7Client {
    pub async fn connect(ep: &Endpoint) -> DriverResult<Self> {
        let rack: u8 = ep.number("rack", 0)?;
        let slot: u8 = ep.number("slot", 2)?;
        if rack > 7 || slot > 31 {
            return Err(DriverError::Precondition(
                "rack must be 0-7 and slot 0-31".into(),
            ));
        }
        let mut link = TcpLink::open(ep, PORT).await?;
        // Connection type 1 = programming device, which is what block upload expects.
        let remote_tsap = [0x01, rack << 5 | slot];
        let mut cr = vec![
            3, 0, 0, 22, 17, 0xE0, 0, 0, 0, 1, 0, 0xC0, 1, 0x0A, 0xC1, 2, 0x01, 0x00, 0xC2, 2,
        ];
        cr.extend(remote_tsap);
        link.send(&cr).await?;
        let cc = link.receive(frame_len).await?;
        if cc.u8_at(5)? != 0xD0 {
            return Err(DriverError::protocol(
                "CPU refused the connection; check rack and slot",
            ));
        }
        let mut client = Self { link, pdu_ref: 0 };
        client.job(&[0xF0, 0, 0, 1, 0, 1, 0x01, 0xE0]).await?;
        Ok(client)
    }

    async fn exchange(
        &mut self,
        kind: u8,
        param: &[u8],
        data: &[u8],
    ) -> DriverResult<(u8, Reply, u16)> {
        self.pdu_ref = self.pdu_ref.wrapping_add(1);
        let mut s7 = vec![0x32, kind, 0, 0];
        s7.extend(self.pdu_ref.to_be_bytes());
        s7.extend((param.len() as u16).to_be_bytes());
        s7.extend((data.len() as u16).to_be_bytes());
        s7.extend(param);
        s7.extend(data);
        let mut frame = vec![3, 0];
        frame.extend((s7.len() as u16 + 7).to_be_bytes());
        frame.extend([2, 0xF0, 0x80]);
        frame.extend(s7);
        self.link.send(&frame).await?;

        let reply = self.link.receive(frame_len).await?;
        let s7 = reply
            .get(7..)
            .ok_or_else(|| DriverError::protocol("empty S7 reply"))?;
        if s7.u8_at(0)? != 0x32 {
            return Err(DriverError::protocol("not an S7 reply"));
        }
        if s7.be16(4)? != self.pdu_ref {
            return Err(DriverError::protocol("reply belongs to another request"));
        }
        let kind = s7.u8_at(1)?;
        // Acknowledgements carry a two-byte error field that jobs and userdata do not have.
        let (header, error) = if kind == ACK_DATA || kind == 2 {
            (12, s7.be16(10)?)
        } else {
            (10, 0)
        };
        let (plen, dlen) = (s7.be16(6)? as usize, s7.be16(8)? as usize);
        let param = s7.slice(header, plen)?.to_vec();
        let data = s7.slice(header + plen, dlen)?.to_vec();
        Ok((kind, Reply { param, data }, error))
    }

    async fn job(&mut self, param: &[u8]) -> DriverResult<Reply> {
        let function = param.u8_at(0)?;
        if !READ_JOBS.contains(&function) {
            return Err(DriverError::Blocked(format!("S7 job 0x{function:02X}")));
        }
        let (_, reply, error) = self.exchange(JOB, param, &[]).await?;
        check(error)?;
        Ok(reply)
    }

    /// Runs a userdata request and joins all fragments of the answer.
    async fn userdata(&mut self, group: u8, sub: u8, data: &[u8]) -> DriverResult<Vec<u8>> {
        if !READ_USERDATA.contains(&(group, sub)) {
            return Err(DriverError::Blocked(format!("S7 userdata {group}/{sub}")));
        }
        let mut param = vec![0, 1, 0x12, 4, 0x11, 0x40 | group, sub, 0];
        let mut body = data.to_vec();
        let mut all = Vec::new();
        loop {
            let (_, reply, _) = self.exchange(USERDATA, &param, &body).await?;
            check(reply.param.be16(10)?)?;
            let len = reply.data.be16(2)? as usize;
            all.extend(reply.data.slice(4, len)?);
            if reply.param.u8_at(9)? == 0 {
                return Ok(all);
            }
            if all.len() > 1 << 20 {
                return Err(DriverError::protocol("endless list from the CPU"));
            }
            param = vec![
                0,
                1,
                0x12,
                8,
                0x12,
                0x40 | group,
                sub,
                reply.param.u8_at(7)?,
                0,
                0,
                0,
                0,
            ];
            body = vec![0x0A, 0, 0, 0];
        }
    }

    /// Reads bytes of the process image. The smallest PDU of these CPUs carries 200 at once.
    pub async fn read_image(
        &mut self,
        area: Area,
        start: u16,
        count: u16,
    ) -> DriverResult<Vec<u8>> {
        let mut all = Vec::with_capacity(count as usize);
        while all.len() < count as usize {
            let first = u32::from(start) + all.len() as u32;
            let len = (count - all.len() as u16).min(200);
            let mut item = vec![0x04, 1, 0x12, 0x0A, 0x10, 0x02];
            item.extend(len.to_be_bytes());
            item.extend([0, 0, area as u8]);
            item.extend(&(first * 8).to_be_bytes()[1..]);
            let data = match self.job(&item).await {
                Ok(reply) => reply.data,
                Err(DriverError::Unsupported(_)) => {
                    return Err(DriverError::Precondition(
                        "the CPU does not allow reading by PUT/GET; it is switched on in its protection settings".into(),
                    ));
                }
                Err(e) => return Err(e),
            };
            match data.u8_at(0)? {
                0xFF => all.extend(data.slice(4, len as usize)?),
                0x03 => {
                    return Err(DriverError::Protected(
                        "CPU refuses access to this area".into(),
                    ));
                }
                0x05 | 0x0A => {
                    return Err(DriverError::Unsupported(format!(
                        "{area:?} byte {first} does not exist"
                    )));
                }
                code => {
                    return Err(DriverError::protocol(format!(
                        "read refused with 0x{code:02X}"
                    )));
                }
            }
        }
        Ok(all)
    }

    /// Reads a system status list and returns its records.
    pub async fn szl(&mut self, id: u16, index: u16) -> DriverResult<Vec<Vec<u8>>> {
        let mut data = vec![0xFF, 9, 0, 4];
        data.extend(id.to_be_bytes());
        data.extend(index.to_be_bytes());
        let list = self.userdata(4, 1, &data).await?;
        let (size, count) = (list.be16(4)? as usize, list.be16(6)? as usize);
        (0..count)
            .map(|i| list.slice(8 + i * size, size).map(<[u8]>::to_vec))
            .collect()
    }

    /// Number of blocks per type letter.
    pub async fn block_counts(&mut self) -> DriverResult<Vec<(u8, u16)>> {
        let list = self.userdata(3, 1, &[0x0A, 0, 0, 0]).await?;
        list.as_chunks::<4>()
            .0
            .iter()
            .map(|c| Ok((c[1], c.be16(2)?)))
            .collect()
    }

    pub async fn block_numbers(&mut self, kind: u8) -> DriverResult<Vec<u16>> {
        let list = self.userdata(3, 2, &[0xFF, 9, 0, 2, 0x30, kind]).await?;
        list.as_chunks::<4>().0.iter().map(|c| c.be16(0)).collect()
    }

    pub async fn block_info(&mut self, kind: u8, number: u16) -> DriverResult<BlockInfo> {
        let mut data = vec![0xFF, 9, 0, 8, 0x30, kind];
        data.extend(format!("{number:05}").bytes());
        data.push(b'A');
        BlockInfo::parse(&self.userdata(3, 3, &data).await?)
    }

    /// Uploads one block from load memory, header and footer included.
    pub async fn upload(&mut self, kind: u8, number: u16) -> DriverResult<Vec<u8>> {
        let mut start = vec![0x1D, 0, 0, 0, 0, 0, 0, 0, 9, b'_', b'0', kind];
        start.extend(format!("{number:05}").bytes());
        start.push(b'A');
        let begun = self.job(&start).await?;
        let id = begun.param.slice(4, 4)?.to_vec();
        let expected: Option<usize> = begun
            .param
            .get(9..16)
            .and_then(|d| std::str::from_utf8(d).ok())
            .and_then(|t| t.parse().ok());
        let with_id = |f: u8| [&[f, 0, 0, 0][..], &id].concat();

        let mut block = Vec::new();
        loop {
            let part = self.job(&with_id(0x1E)).await?;
            let len = part.data.be16(0)? as usize;
            block.extend(part.data.slice(4, len)?);
            if part.param.u8_at(1)? & 1 == 0 {
                break;
            }
            if len == 0 || block.len() > 1 << 20 {
                return Err(DriverError::protocol("endless block upload"));
            }
        }
        self.job(&with_id(0x1F)).await?;
        match expected {
            Some(n) if n != block.len() => Err(DriverError::protocol(format!(
                "block has {} bytes, CPU announced {n}",
                block.len()
            ))),
            _ => Ok(block),
        }
    }
}

/// Parts of the process image.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Area {
    Inputs = 0x81,
    Outputs = 0x82,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct BlockInfo {
    pub language: u8,
    pub load_size: u32,
    pub code_size: u16,
    /// Know-how protection; the block can be stored but not opened without its password.
    pub know_how_protected: bool,
    /// Milliseconds since midnight and days since 1 January 1984.
    pub code_changed: (u32, u16),
    pub interface_changed: (u32, u16),
    pub author: String,
    pub family: String,
    pub name: String,
    pub version: String,
    pub checksum: u16,
}

impl BlockInfo {
    fn parse(d: &[u8]) -> DriverResult<Self> {
        let text = |i: usize| {
            d.slice(i, 8)
                .map(|b| crate::net::text(b).unwrap_or_default())
        };
        if d.slice(6, 2)? != [0x70, 0x70] {
            return Err(DriverError::protocol(
                "block information has an unknown layout",
            ));
        }
        let version = d.u8_at(66)?;
        Ok(Self {
            language: d.u8_at(10)?,
            load_size: d.be32(14)?,
            know_how_protected: d.be32(18)? != 0,
            code_changed: (d.be32(22)?, d.be16(26)?),
            interface_changed: (d.be32(28)?, d.be16(32)?),
            code_size: d.be16(40)?,
            author: text(42)?,
            family: text(50)?,
            name: text(58)?,
            version: format!("{}.{}", version >> 4, version & 0x0F),
            checksum: d.be16(68)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_codes_keep_protection_apart_from_faults() {
        assert!(matches!(check(0xD241), Err(DriverError::Protected(_))));
        assert!(matches!(check(0x8104), Err(DriverError::Unsupported(_))));
        assert!(matches!(check(0x8500), Err(DriverError::Protocol(_))));
        assert_eq!(check(0), Ok(()));
    }
}
