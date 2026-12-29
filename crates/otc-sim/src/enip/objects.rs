//! CIP objects: the route over the backplane, identity, change values and tags.

use super::{EnipDevice, EnipState, Module, Relay};

/// Logical path of a request.
#[derive(Default, PartialEq, Eq)]
struct Path {
    class: Option<u16>,
    instance: Option<u16>,
    attribute: Option<u8>,
    tag: Option<String>,
}

impl Path {
    fn parse(mut d: &[u8]) -> Option<Self> {
        let mut path = Self::default();
        while !d.is_empty() {
            d = match d {
                [0x20, c, rest @ ..] => {
                    path.class = Some(u16::from(*c));
                    rest
                }
                [0x21, 0, low, high, rest @ ..] => {
                    path.class = Some(u16::from_le_bytes([*low, *high]));
                    rest
                }
                [0x24, i, rest @ ..] => {
                    path.instance = Some(u16::from(*i));
                    rest
                }
                [0x25, 0, low, high, rest @ ..] => {
                    path.instance = Some(u16::from_le_bytes([*low, *high]));
                    rest
                }
                [0x30, a, rest @ ..] => {
                    path.attribute = Some(*a);
                    rest
                }
                [0x91, len, rest @ ..] => {
                    let (name, rest) = rest.split_at_checked(usize::from(*len))?;
                    path.tag = Some(String::from_utf8(name.to_vec()).ok()?);
                    if len % 2 == 1 {
                        rest.strip_prefix(&[0])?
                    } else {
                        rest
                    }
                }
                _ => return None,
            };
        }
        Some(path)
    }

    fn is(&self, class: u16) -> bool {
        self.class == Some(class) && self.instance == Some(1) && self.tag.is_none()
    }
}

/// General status and the words of the additional one.
type Failure = (u8, Vec<u16>);

fn fail(status: u8) -> Failure {
    (status, vec![])
}

/// Splits a request into service, path and data.
fn open(message: &[u8]) -> Result<(u8, Path, &[u8]), Failure> {
    let [service, words, rest @ ..] = message else {
        return Err(fail(0x13));
    };
    let (path, data) = rest
        .split_at_checked(usize::from(*words) * 2)
        .ok_or(fail(0x26))?;
    Ok((*service, Path::parse(path).ok_or(fail(0x04))?, data))
}

fn answer(service: u8, result: Result<Vec<u8>, Failure>) -> Vec<u8> {
    match result {
        Ok(data) => [&[service | 0x80, 0, 0, 0][..], &data].concat(),
        Err((status, more)) => {
            let mut out = vec![service | 0x80, 0, status, more.len() as u8];
            out.extend(more.iter().flat_map(|w| w.to_le_bytes()));
            out
        }
    }
}

impl EnipDevice {
    /// Answers a message at the Ethernet port. `None` when the device stays silent.
    pub(super) fn object(&self, s: &mut EnipState, message: &[u8]) -> Option<Vec<u8>> {
        if message.first() != Some(&0x52) || s.rack.is_empty() {
            return self.module(s, None, message);
        }
        let (inner, slot) = match unwrap_route(message) {
            Ok(found) => found,
            Err(failure) => return Some(answer(0x52, Err(failure))),
        };
        if !s.rack.contains_key(&slot) {
            // Behind the status comes the length of the route that is left.
            let mut out = answer(0x52, Err((0x01, vec![0x0204])));
            out.push(1);
            return Some(out);
        }
        let mut out = self.module(s, Some(slot), inner)?;
        match s.relay {
            Relay::Plain => {}
            Relay::Renamed => out
                .first_mut()
                .into_iter()
                .for_each(|service| *service = 0xD2),
            Relay::Wrapped => out = answer(0x52, Ok(out)),
        }
        Some(out)
    }

    /// Answers for the module in a slot, or for the device itself.
    fn module(&self, s: &mut EnipState, slot: Option<u8>, message: &[u8]) -> Option<Vec<u8>> {
        self.seen.lock().unwrap().push(message.to_vec());
        let service = message.first().copied().unwrap_or(0);
        if let Some(i) = s.refusals.iter().position(|(code, _)| *code == service) {
            return Some(s.refusals.remove(i).1);
        }
        let (service, path, data) = match open(message) {
            Ok(parts) => parts,
            Err(failure) => return Some(answer(service, Err(failure))),
        };
        if path.is(0x67) && service == 0x4B {
            let Some(legacy) = &mut s.legacy else {
                return Some(answer(service, Err(fail(0x05))));
            };
            let result = legacy.execute(data)?;
            return Some(answer(service, result.map_err(fail)));
        }
        let is_logix = slot == Some(s.cpu) && !s.rack.is_empty();
        let result = if path.is(0x01) {
            let module = slot.and_then(|n| s.rack.get_mut(&n)).unwrap_or(&mut s.port);
            identity(module, service, path.attribute, data)
        } else if path.is(0xAC) && is_logix {
            match service {
                0x03 => tag_changes(s, data),
                _ => Err(fail(0x08)),
            }
        } else if let Some(name) = path.tag.filter(|_| is_logix) {
            tag(s, &name, service, data)
        } else {
            Err(fail(0x05))
        };
        Some(answer(service, result))
    }
}

/// Unconnected Send to the Connection Manager, one step over the backplane.
fn unwrap_route(message: &[u8]) -> Result<(&[u8], u8), Failure> {
    let (_, path, data) = open(message)?;
    if !path.is(0x06) {
        return Err(fail(0x05));
    }
    let [tick, ticks, low, high, rest @ ..] = data else {
        return Err(fail(0x13));
    };
    if *tick > 0x0F || *ticks == 0 {
        return Err(fail(0x20));
    }
    let len = usize::from(u16::from_le_bytes([*low, *high]));
    let (inner, rest) = rest.split_at_checked(len).ok_or(fail(0x13))?;
    let rest = if len % 2 == 1 {
        rest.strip_prefix(&[0]).ok_or(fail(0x13))?
    } else {
        rest
    };
    match rest {
        [1, 0, 1, slot] => Ok((inner, *slot)),
        [_, 0, ..] => Err((0x01, vec![0x0311])),
        _ => Err(fail(0x15)),
    }
}

fn identity(
    module: &mut Module,
    service: u8,
    attribute: Option<u8>,
    data: &[u8],
) -> Result<Vec<u8>, Failure> {
    match (service, attribute, data) {
        (0x01, None, []) => Ok(module.attributes()),
        (0x0E, Some(5), []) => Ok(module.status.to_le_bytes().to_vec()),
        (0x0E, Some(8), []) => Ok(vec![module.state]),
        (0x0E, Some(_), []) => Err(fail(0x14)),
        // Reset, start and stop.
        (0x05..=0x07, None, _) => {
            module.state = if service == 0x06 { 3 } else { 2 };
            Ok(vec![])
        }
        (0x01 | 0x0E, _, [_, ..]) => Err(fail(0x15)),
        _ => Err(fail(0x08)),
    }
}

/// Get_Attribute_List of class AC. The manual shows one record for every attribute.
fn tag_changes(s: &EnipState, data: &[u8]) -> Result<Vec<u8>, Failure> {
    if s.locked {
        return Err(fail(0x10));
    }
    if s.downloading {
        return Err(fail(0x05));
    }
    let numbers: Vec<u16> = data
        .chunks(2)
        .map(|w| u16::from_le_bytes([w[0], w.get(1).copied().unwrap_or(0)]))
        .collect();
    let Some((count, numbers)) = numbers.split_first() else {
        return Err(fail(0x13));
    };
    if usize::from(*count) * 2 + 2 != data.len() {
        return Err(fail(if usize::from(*count) > numbers.len() {
            0x13
        } else {
            0x15
        }));
    }
    let mut out = count.to_le_bytes().to_vec();
    for number in numbers {
        out.extend(number.to_le_bytes());
        let known = [1, 2, 3, 4, 10].iter().position(|n| n == number);
        let Some(at) = known else {
            out.extend([0x14, 0]);
            continue;
        };
        out.extend([0, 0]);
        let value = s.changes[at].to_le_bytes();
        out.extend(if at < 2 { &value[..2] } else { &value });
    }
    Ok(out)
}

/// Read Tag and Write Tag.
fn tag(s: &mut EnipState, name: &str, service: u8, data: &[u8]) -> Result<Vec<u8>, Failure> {
    let (kind, value) = s.tags.get_mut(name).ok_or(fail(0x05))?;
    let size = if *kind == 0xC3 { 2 } else { 4 };
    match (service, data) {
        (0x4C, [low, high]) => {
            let len = usize::from(u16::from_le_bytes([*low, *high])) * size;
            let part = value.get(..len).ok_or((0xFF, vec![0x2105]))?;
            Ok([&kind.to_le_bytes(), part].concat())
        }
        (0x4C, _) => Err(fail(if data.len() < 2 { 0x13 } else { 0x15 })),
        (0x4D, [_, _, _, _, new @ ..]) => {
            value[..new.len()].copy_from_slice(new);
            Ok(vec![])
        }
        _ => Err(fail(0x08)),
    }
}
