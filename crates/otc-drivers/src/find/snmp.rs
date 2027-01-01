//! What a device says about itself over SNMP version 1 (RFC 1157): two texts that everybody
//! may read. Many Siemens panels and older CPUs write their order number and firmware there.
//!
//! The name `public` is the one that devices are delivered with. Another one is never tried,
//! because that would be guessing a password.

use otc_core::{DriverError, DriverResult, Endpoint, Identity};

use crate::net::{Bytes, UdpLink};

pub const PORT: u16 = 161;

const INTEGER: u8 = 0x02;
const TEXT: u8 = 0x04;
const NAME: u8 = 0x06;
const SEQUENCE: u8 = 0x30;
const GET: u8 = 0xA0;
const ANSWER: u8 = 0xA2;

/// 1.3.6.1.2.1.1.1.0 and 1.3.6.1.2.1.1.5.0.
const DESCRIPTION: [u8; 8] = [0x2B, 6, 1, 2, 1, 1, 1, 0];
const SYSTEM_NAME: [u8; 8] = [0x2B, 6, 1, 2, 1, 1, 5, 0];

/// The only request there is.
const QUESTION: [u8; 54] = [
    SEQUENCE, 52, INTEGER, 1, 0, TEXT, 6, b'p', b'u', b'b', b'l', b'i', b'c', GET, 39, INTEGER, 1,
    1, INTEGER, 1, 0, INTEGER, 1, 0, SEQUENCE, 28, SEQUENCE, 12, NAME, 8, 0x2B, 6, 1, 2, 1, 1, 1,
    0, 5, 0, SEQUENCE, 12, NAME, 8, 0x2B, 6, 1, 2, 1, 1, 5, 0, 5, 0,
];

/// Asks once. Most devices that have this switched off just stay silent.
pub async fn describe(ep: &Endpoint) -> DriverResult<Identity> {
    let link = UdpLink::open(ep, PORT).await?;
    let answer = link.exchange(&QUESTION, |d| d.first() == Some(&SEQUENCE));
    let (description, name) = parse(&answer.await?)?;
    Ok(identity(&description, &name))
}

/// Takes one element off the front: its kind and its content.
fn element<'d>(data: &mut &'d [u8]) -> DriverResult<(u8, &'d [u8])> {
    let kind = data.u8_at(0)?;
    let (len, from) = match data.u8_at(1)? {
        short @ 0..=0x7F => (usize::from(short), 2),
        0x81 => (usize::from(data.u8_at(2)?), 3),
        0x82 => (usize::from(data.be16(2)?), 4),
        _ => return Err(DriverError::protocol("SNMP: length of another kind")),
    };
    let content = data.slice(from, len)?;
    *data = &data[from + len..];
    Ok((kind, content))
}

fn expect<'d>(data: &mut &'d [u8], kind: u8) -> DriverResult<&'d [u8]> {
    match element(data)? {
        (k, content) if k == kind => Ok(content),
        _ => Err(DriverError::protocol("SNMP: something else than expected")),
    }
}

fn parse(datagram: &[u8]) -> DriverResult<(String, String)> {
    let mut whole = expect(&mut &*datagram, SEQUENCE)?;
    expect(&mut whole, INTEGER)?;
    expect(&mut whole, TEXT)?;
    let mut answer = expect(&mut whole, ANSWER)?;
    if expect(&mut answer, INTEGER)? != [1] {
        return Err(DriverError::protocol("SNMP: answer to another question"));
    }
    if expect(&mut answer, INTEGER)? != [0] {
        return Err(DriverError::Unsupported("SNMP: no description".into()));
    }
    expect(&mut answer, INTEGER)?;
    let mut list = expect(&mut answer, SEQUENCE)?;
    let (mut description, mut name) = (String::new(), String::new());
    while !list.is_empty() {
        let mut one = expect(&mut list, SEQUENCE)?;
        let what = expect(&mut one, NAME)?;
        let (TEXT, value) = element(&mut one)? else {
            continue;
        };
        let value = String::from_utf8_lossy(value);
        let value: String = value
            .chars()
            .map(|c| if c.is_control() { ' ' } else { c })
            .take(300)
            .collect();
        match what {
            w if w == DESCRIPTION => description = value.trim().into(),
            w if w == SYSTEM_NAME => name = value.trim().into(),
            _ => {}
        }
    }
    if description.is_empty() && name.is_empty() {
        return Err(DriverError::Unsupported("SNMP: no description".into()));
    }
    Ok((description, name))
}

/// `6ES7 214-1AG40-0XB0` and its like.
fn is_order_code(text: &str) -> bool {
    let shape = text.bytes().map(|b| match b {
        b'0'..=b'9' => b'9',
        b'A'..=b'Z' => b'A',
        other => other,
    });
    let shape: Vec<u8> = shape.collect();
    let is_there = |at: usize, of: &[u8]| shape.get(at).is_some_and(|b| of.contains(b));
    text.len() >= 19
        && text.starts_with('6')
        && is_there(1, b"A")
        && is_there(4, b" ")
        && is_there(8, b"-")
        && is_there(14, b"-")
        && (15..19).all(|at| is_there(at, b"A9"))
}

fn identity(description: &str, name: &str) -> Identity {
    let some = |text: &str| (!text.is_empty()).then(|| text.to_owned());
    let mut id = Identity {
        name: some(name),
        ..Identity::default()
    };
    if let Some(text) = some(description) {
        id.extra.insert("description".into(), text);
    }
    let parts: Vec<&str> = description.split(',').map(str::trim).collect();
    if parts[0] == "Siemens" {
        id.vendor = Some("Siemens".into());
        id.order_code = parts.iter().find(|p| is_order_code(p)).map(|p| (*p).into());
        let after = |key: &str| parts.iter().find_map(|p| p.strip_prefix(key));
        id.hardware = after("HW:").and_then(|v| some(v.trim()));
        id.firmware = after("FW:").and_then(|v| some(v.trim()));
        // `Siemens, SIMATIC HMI, KTP700 Basic, …`
        id.model = parts
            .get(2)
            .filter(|p| !is_order_code(p))
            .and_then(|p| some(p));
    } else if description.starts_with("Allen-Bradley") || description.starts_with("Rockwell") {
        id.vendor = Some("Rockwell Automation".into());
        let mut words = description.split(' ');
        id.order_code = words
            .find(|w| w.starts_with(|c: char| c.is_ascii_digit()) && w.contains('-'))
            .map(Into::into);
    } else if description.starts_with("SCHNEIDER") {
        id.vendor = Some("Schneider Electric".into());
        // The controllers for machines use their order number as the name.
        if name.starts_with("TM") {
            id.order_code = id.name.take();
        }
    } else if description.starts_with("OMRON") {
        id.vendor = Some("Omron".into());
    }
    id
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wrap(kind: u8, parts: &[&[u8]]) -> Vec<u8> {
        let content = parts.concat();
        match content.len() {
            n @ 0..=0x7F => [&[kind, n as u8], &content[..]].concat(),
            n @ 0x80..=0xFF => [&[kind, 0x81, n as u8], &content[..]].concat(),
            n => [&[kind, 0x82, (n >> 8) as u8, n as u8], &content[..]].concat(),
        }
    }

    fn answer(status: u8, description: &str, name: &str) -> Vec<u8> {
        let number = |n: u8| wrap(INTEGER, &[&[n]]);
        let one = |what: &[u8], value: &str| {
            wrap(
                SEQUENCE,
                &[&wrap(NAME, &[what]), &wrap(TEXT, &[value.as_bytes()])],
            )
        };
        let list = wrap(
            SEQUENCE,
            &[&one(&DESCRIPTION, description), &one(&SYSTEM_NAME, name)],
        );
        let pdu = wrap(ANSWER, &[&number(1), &number(status), &number(0), &list]);
        wrap(SEQUENCE, &[&number(0), &wrap(TEXT, &[b"public"]), &pdu])
    }

    /// The lengths in the question fit, and it asks for exactly two texts.
    #[test]
    fn the_question_is_a_read_of_two_texts() {
        let ask = |what: &[u8]| wrap(SEQUENCE, &[&wrap(NAME, &[what]), &[5, 0]]);
        let list = wrap(SEQUENCE, &[&ask(&DESCRIPTION), &ask(&SYSTEM_NAME)]);
        let number = |n: u8| wrap(INTEGER, &[&[n]]);
        let pdu = wrap(GET, &[&number(1), &number(0), &number(0), &list]);
        let whole = wrap(SEQUENCE, &[&number(0), &wrap(TEXT, &[b"public"]), &pdu]);
        assert_eq!(QUESTION[..], whole);
    }

    #[test]
    fn a_panel_tells_its_order_number() {
        let text =
            "Siemens, SIMATIC HMI, KTP700 Basic, 6AV2 123-2GB03-0AX0, HW: 1, FW: V16.00.00, 0";
        let (description, name) = parse(&answer(0, text, "hmi_1")).unwrap();
        let id = identity(&description, &name);
        assert_eq!(id.vendor.as_deref(), Some("Siemens"));
        assert_eq!(id.model.as_deref(), Some("KTP700 Basic"));
        assert_eq!(id.order_code.as_deref(), Some("6AV2 123-2GB03-0AX0"));
        assert_eq!(id.firmware.as_deref(), Some("V16.00.00"));
        assert_eq!(id.name.as_deref(), Some("hmi_1"));
    }

    #[test]
    fn other_makers_are_told_apart() {
        let code = |d: &str, n: &str| {
            let id = identity(d, n);
            (id.vendor, id.order_code)
        };
        let is = |v: &str, c: &str| (Some(v.to_owned()), Some(c.to_owned()));
        let found = code("Allen-Bradley 1766-L32BXB B/21.00 MicroLogix1400", "");
        assert_eq!(found, is("Rockwell Automation", "1766-L32BXB"));
        let found = code("SCHNEIDER M241 Fast Ethernet TCP/IP", "TM241CE24T");
        assert_eq!(found, is("Schneider Electric", "TM241CE24T"));
        assert_eq!(code("Linux printer 5.10", "ofis"), (None, None));
        assert_eq!(
            code("Siemens, SIMATIC, S7-300", ""),
            (Some("Siemens".into()), None)
        );
    }

    #[tokio::test]
    async fn a_device_is_asked_exactly_this() {
        let device = tokio::net::UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let ep = Endpoint::new("127.0.0.1").with_port(device.local_addr().unwrap().port());
        let served = async {
            let mut heard = [0; 200];
            let (n, from) = device.recv_from(&mut heard).await.unwrap();
            let said = answer(0, "Siemens, SIMATIC, S7-300", "Hat 3");
            device.send_to(&said, from).await.unwrap();
            heard[..n].to_vec()
        };
        let (id, heard) = tokio::join!(describe(&ep), served);
        assert_eq!(id.unwrap().name.as_deref(), Some("Hat 3"));
        assert_eq!(heard, QUESTION);
    }

    #[test]
    fn a_broken_answer_is_no_answer() {
        assert!(parse(&answer(2, "x", "y")).is_err());
        assert!(parse(&answer(0, "", "")).is_err());
        assert!(parse(&QUESTION).is_err());
        let whole = answer(0, &"x".repeat(200), "y");
        assert!(parse(&whole).is_ok());
        for cut in 0..whole.len() {
            assert!(parse(&whole[..cut]).is_err());
        }
    }
}
