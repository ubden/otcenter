//! MQTT 3.1.1 packets as bytes, from the OASIS text. Used by the broker and by the
//! virtual devices, and by nothing outside this crate.

/// Large enough for every test of an oversized message.
const MAX_PACKET: usize = 4 << 20;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Will {
    pub topic: String,
    pub payload: Vec<u8>,
    pub qos: u8,
    pub retain: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Connect {
    pub client: String,
    pub keep_alive: u16,
    pub clean: bool,
    pub will: Option<Will>,
    pub user: Option<String>,
    pub password: Option<Vec<u8>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Publish {
    pub topic: String,
    pub payload: Vec<u8>,
    pub qos: u8,
    pub retain: bool,
    /// Only on the wire when `qos` is not 0.
    pub id: u16,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Packet {
    Connect(Connect),
    ConnAck(u8),
    Publish(Publish),
    PubAck(u16),
    Subscribe(u16, Vec<(String, u8)>),
    SubAck(u16, Vec<u8>),
    Unsubscribe(u16, Vec<String>),
    UnsubAck(u16),
    PingReq,
    PingResp,
    Disconnect,
}

/// The bytes are not MQTT 3.1.1.
#[derive(Debug, PartialEq, Eq)]
pub struct Malformed;

/// Takes the first complete packet from the front of `buf`.
pub fn decode(buf: &mut Vec<u8>) -> Result<Option<Packet>, Malformed> {
    let Some((&first, rest)) = buf.split_first() else {
        return Ok(None);
    };
    let (mut len, mut used) = (0usize, 0usize);
    loop {
        let Some(&b) = rest.get(used) else {
            return if used < 4 { Ok(None) } else { Err(Malformed) };
        };
        len |= usize::from(b & 0x7F) << (7 * used);
        used += 1;
        if b & 0x80 == 0 {
            break;
        }
        if used == 4 {
            return Err(Malformed);
        }
    }
    if len > MAX_PACKET {
        return Err(Malformed);
    }
    if rest.len() < used + len {
        return Ok(None);
    }
    let whole: Vec<u8> = buf.drain(..1 + used + len).collect();
    let mut body = Reader(&whole[1 + used..]);
    let packet = match (first >> 4, first & 0x0F) {
        (1, 0) => Packet::Connect(connect(&mut body)?),
        (2, 0) => {
            body.u8()?;
            Packet::ConnAck(body.u8()?)
        }
        (3, flags) => {
            let qos = flags >> 1 & 3;
            if qos > 1 {
                return Err(Malformed);
            }
            let topic = body.text()?;
            let id = if qos == 0 { 0 } else { body.u16()? };
            Packet::Publish(Publish {
                topic,
                qos,
                retain: flags & 1 == 1,
                id,
                payload: std::mem::take(&mut body.0).to_vec(),
            })
        }
        (4, 0) => Packet::PubAck(body.u16()?),
        (8, 2) => {
            let id = body.u16()?;
            let mut filters = Vec::new();
            while !body.0.is_empty() {
                filters.push((body.text()?, body.u8()?));
            }
            Packet::Subscribe(id, filters)
        }
        (9, 0) => {
            let id = body.u16()?;
            Packet::SubAck(id, std::mem::take(&mut body.0).to_vec())
        }
        (10, 2) => {
            let id = body.u16()?;
            let mut filters = Vec::new();
            while !body.0.is_empty() {
                filters.push(body.text()?);
            }
            Packet::Unsubscribe(id, filters)
        }
        (11, 0) => Packet::UnsubAck(body.u16()?),
        (12, 0) => Packet::PingReq,
        (13, 0) => Packet::PingResp,
        (14, 0) => Packet::Disconnect,
        _ => return Err(Malformed),
    };
    if body.0.is_empty() {
        Ok(Some(packet))
    } else {
        Err(Malformed)
    }
}

fn connect(body: &mut Reader) -> Result<Connect, Malformed> {
    if body.text()? != "MQTT" || body.u8()? != 4 {
        return Err(Malformed);
    }
    let flags = body.u8()?;
    let keep_alive = body.u16()?;
    let client = body.text()?;
    let will = if flags & 0x04 != 0 {
        Some(Will {
            topic: body.text()?,
            payload: body.bytes()?.to_vec(),
            qos: flags >> 3 & 3,
            retain: flags & 0x20 != 0,
        })
    } else {
        None
    };
    Ok(Connect {
        client,
        keep_alive,
        clean: flags & 0x02 != 0,
        will,
        user: (flags & 0x80 != 0).then(|| body.text()).transpose()?,
        password: (flags & 0x40 != 0)
            .then(|| body.bytes().map(<[u8]>::to_vec))
            .transpose()?,
    })
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], Malformed> {
        let (head, tail) = self.0.split_at_checked(n).ok_or(Malformed)?;
        self.0 = tail;
        Ok(head)
    }
    fn u8(&mut self) -> Result<u8, Malformed> {
        Ok(self.take(1)?[0])
    }
    fn u16(&mut self) -> Result<u16, Malformed> {
        self.take(2).map(|b| u16::from_be_bytes([b[0], b[1]]))
    }
    fn bytes(&mut self) -> Result<&'a [u8], Malformed> {
        let n = self.u16()?;
        self.take(n.into())
    }
    fn text(&mut self) -> Result<String, Malformed> {
        String::from_utf8(self.bytes()?.to_vec()).map_err(|_| Malformed)
    }
}

pub fn encode(packet: &Packet) -> Vec<u8> {
    let mut body = Vec::new();
    let first = match packet {
        Packet::Connect(c) => {
            put(&mut body, b"MQTT");
            let mut flags = u8::from(c.clean) << 1;
            if let Some(w) = &c.will {
                flags |= 0x04 | w.qos << 3 | u8::from(w.retain) << 5;
            }
            flags |= u8::from(c.user.is_some()) << 7 | u8::from(c.password.is_some()) << 6;
            body.extend([4, flags]);
            body.extend(c.keep_alive.to_be_bytes());
            put(&mut body, c.client.as_bytes());
            if let Some(w) = &c.will {
                put(&mut body, w.topic.as_bytes());
                put(&mut body, &w.payload);
            }
            if let Some(u) = &c.user {
                put(&mut body, u.as_bytes());
            }
            if let Some(p) = &c.password {
                put(&mut body, p);
            }
            0x10
        }
        Packet::ConnAck(code) => {
            body.extend([0, *code]);
            0x20
        }
        Packet::Publish(p) => {
            put(&mut body, p.topic.as_bytes());
            if p.qos > 0 {
                body.extend(p.id.to_be_bytes());
            }
            body.extend(&p.payload);
            0x30 | p.qos << 1 | u8::from(p.retain)
        }
        Packet::PubAck(id) => {
            body.extend(id.to_be_bytes());
            0x40
        }
        Packet::Subscribe(id, filters) => {
            body.extend(id.to_be_bytes());
            for (filter, qos) in filters {
                put(&mut body, filter.as_bytes());
                body.push(*qos);
            }
            0x82
        }
        Packet::SubAck(id, codes) => {
            body.extend(id.to_be_bytes());
            body.extend(codes);
            0x90
        }
        Packet::Unsubscribe(id, filters) => {
            body.extend(id.to_be_bytes());
            for filter in filters {
                put(&mut body, filter.as_bytes());
            }
            0xA2
        }
        Packet::UnsubAck(id) => {
            body.extend(id.to_be_bytes());
            0xB0
        }
        Packet::PingReq => 0xC0,
        Packet::PingResp => 0xD0,
        Packet::Disconnect => 0xE0,
    };
    let mut out = vec![first];
    let mut len = body.len();
    loop {
        let part = (len & 0x7F) as u8;
        len >>= 7;
        out.push(if len > 0 { part | 0x80 } else { part });
        if len == 0 {
            break;
        }
    }
    out.extend(body);
    out
}

fn put(out: &mut Vec<u8>, field: &[u8]) {
    out.extend((field.len() as u16).to_be_bytes());
    out.extend(field);
}

/// `+` stands for one level, `#` for all that follow and for the level above it.
/// Neither matches a first level that starts with `$`.
pub fn matches(filter: &str, topic: &str) -> bool {
    if topic.starts_with('$') && filter.starts_with(['+', '#']) {
        return false;
    }
    let (mut wanted, mut given) = (filter.split('/'), topic.split('/'));
    loop {
        match (wanted.next(), given.next()) {
            (Some("#"), _) | (None, None) => return true,
            (Some("+"), Some(_)) => {}
            (Some(a), Some(b)) if a == b => {}
            _ => return false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bytes_are_those_of_the_specification() {
        // The remaining length grows to a second byte at 128.
        let long = encode(&Packet::Publish(Publish {
            topic: "a/b".into(),
            payload: vec![7; 200],
            qos: 0,
            retain: true,
            id: 0,
        }));
        assert_eq!(&long[..8], [0x31, 0xCD, 0x01, 0, 3, b'a', b'/', b'b']);
        let connect = encode(&Packet::Connect(Connect {
            client: "x".into(),
            keep_alive: 10,
            clean: true,
            ..Connect::default()
        }));
        assert_eq!(
            connect,
            [
                0x10, 13, 0, 4, b'M', b'Q', b'T', b'T', 4, 2, 0, 10, 0, 1, b'x'
            ]
        );
    }

    #[test]
    fn what_is_written_can_be_read_again() {
        let will = Will {
            topic: "w".into(),
            payload: b"gone".to_vec(),
            qos: 1,
            retain: true,
        };
        let packets = [
            Packet::Connect(Connect {
                client: "c".into(),
                keep_alive: 30,
                clean: true,
                will: Some(will),
                user: Some("u".into()),
                password: Some(b"p".to_vec()),
            }),
            Packet::ConnAck(5),
            Packet::Publish(Publish {
                topic: "t".into(),
                payload: vec![1; 70_000],
                qos: 1,
                retain: false,
                id: 9,
            }),
            Packet::PubAck(9),
            Packet::Subscribe(1, vec![("a/+".into(), 1), ("b".into(), 0)]),
            Packet::SubAck(1, vec![1, 0x80]),
            Packet::Unsubscribe(2, vec!["a/+".into()]),
            Packet::UnsubAck(2),
            Packet::PingReq,
            Packet::PingResp,
            Packet::Disconnect,
        ];
        let mut stream: Vec<u8> = packets.iter().flat_map(encode).collect();
        for p in &packets {
            assert_eq!(decode(&mut stream).as_ref(), Ok(&Some(p.clone())));
        }
        assert_eq!(decode(&mut stream), Ok(None));
        assert_eq!(decode(&mut vec![0x30, 0x05, 0]), Ok(None));
        // QoS 3 does not exist, and a length has at most four bytes.
        assert_eq!(decode(&mut vec![0x36, 3, 0, 1, b't']), Err(Malformed));
        assert_eq!(
            decode(&mut vec![0x30, 0xFF, 0xFF, 0xFF, 0xFF]),
            Err(Malformed)
        );
    }

    #[test]
    fn wildcards() {
        for (filter, topic, fits) in [
            ("a/+/c", "a/b/c", true),
            ("a/+/c", "a/b/d", false),
            ("a/#", "a", true),
            ("a/#", "a/b/c", true),
            ("+/online", "shelly/online", true),
            ("+/online", "a/b/online", false),
            ("#", "$SYS/uptime", false),
            ("a/b", "a/b/c", false),
        ] {
            assert_eq!(matches(filter, topic), fits, "{filter} {topic}");
        }
    }
}
