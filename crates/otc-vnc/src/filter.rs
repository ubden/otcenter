//! Reads what the browser sends and decides what the panel gets to see.

use std::collections::BTreeSet;

/// Pasted text is never passed on; a larger one than this ends the session.
const TEXT_LIMIT: usize = 1024 * 1024;

/// Encodings that only change how the panel draws. All others are removed from the
/// browser's wish list, because some of them add messages with another layout, let the
/// browser resize the screen or share the clipboard.
fn harmless(encoding: i32) -> bool {
    matches!(
        encoding,
        0 | 1 | 2 | 5 | 6 | 7 | 16 | 21 | -260
            | -32..=-23      // quality
            | -256..=-247    // compression
            | -223           // the panel changes its size
            | -224           // last rectangle
            | -239 // pointer shape
    )
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Passed {
    /// To be sent to the panel.
    pub bytes: Vec<u8>,
    /// A key or a touch was among it.
    pub input: bool,
}

/// Splits the stream of the browser into messages and passes on the permitted ones.
pub struct Filter {
    control: bool,
    pending: Vec<u8>,
    /// Pointer position while a button is down.
    pressed: Option<[u8; 4]>,
    keys: BTreeSet<[u8; 4]>,
}

impl Filter {
    pub fn new(control: bool) -> Self {
        Self {
            control,
            pending: Vec::new(),
            pressed: None,
            keys: BTreeSet::new(),
        }
    }

    /// `Err` names a message that must end the session, because what follows it cannot be read.
    pub fn push(&mut self, data: &[u8]) -> Result<Passed, &'static str> {
        self.pending.extend_from_slice(data);
        let mut out = Passed::default();
        let mut at = 0;
        while let Some(len) = message_len(&self.pending[at..])? {
            if self.pending.len() - at < len {
                break;
            }
            let message = &self.pending[at..at + len];
            at += len;
            match message[0] {
                0 | 3 => out.bytes.extend_from_slice(message),
                2 => {
                    let kept: Vec<&[u8; 4]> = message[4..]
                        .as_chunks()
                        .0
                        .iter()
                        .filter(|e| harmless(i32::from_be_bytes(**e)))
                        .collect();
                    out.bytes.extend([2, 0]);
                    out.bytes.extend((kept.len() as u16).to_be_bytes());
                    kept.iter().for_each(|e| out.bytes.extend_from_slice(*e));
                }
                4 if self.control => {
                    let key = [message[4], message[5], message[6], message[7]];
                    if message[1] != 0 {
                        self.keys.insert(key);
                    } else {
                        self.keys.remove(&key);
                    }
                    out.bytes.extend_from_slice(message);
                    out.input = true;
                }
                5 if self.control => {
                    let place = [message[2], message[3], message[4], message[5]];
                    self.pressed = (message[1] != 0).then_some(place);
                    out.bytes.extend_from_slice(message);
                    out.input = true;
                }
                // Touches of a viewer, and pasted text from anybody.
                _ => {}
            }
        }
        self.pending.drain(..at);
        Ok(out)
    }

    /// Lets go of everything still held down. A lost connection must not leave a jog button pressed.
    pub fn release(&mut self) -> Vec<u8> {
        let mut out = vec![];
        if let Some(place) = self.pressed.take() {
            out.extend([5, 0]);
            out.extend(place);
        }
        for key in std::mem::take(&mut self.keys) {
            out.extend([4, 0, 0, 0]);
            out.extend(key);
        }
        out
    }
}

/// Length of the message at the start of `b`, or `None` until enough of it has arrived.
fn message_len(b: &[u8]) -> Result<Option<usize>, &'static str> {
    let Some(kind) = b.first() else {
        return Ok(None);
    };
    Ok(match kind {
        0 => Some(20),
        2 => b
            .get(2..4)
            .map(|n| 4 + 4 * usize::from(u16::from_be_bytes([n[0], n[1]]))),
        3 => Some(10),
        4 => Some(8),
        5 => Some(6),
        6 => match b.get(4..8) {
            None => None,
            Some(n) => {
                let len = u32::from_be_bytes([n[0], n[1], n[2], n[3]]) as usize;
                if len > TEXT_LIMIT {
                    return Err("text is too long");
                }
                Some(8 + len)
            }
        },
        _ => return Err("unknown message"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOUCH: [u8; 6] = [5, 1, 0, 10, 0, 20];
    const KEY: [u8; 8] = [4, 1, 0, 0, 0, 0, 0xFF, 0x0D];
    const UPDATE: [u8; 10] = [3, 1, 0, 0, 0, 0, 3, 32, 1, 224];

    #[test]
    fn a_viewer_cannot_send_input() {
        let mut f = Filter::new(false);
        let paste = [&[6, 0, 0, 0, 0, 0, 0, 2][..], b"hi"].concat();
        let sent = [&TOUCH[..], &KEY, &UPDATE, &paste, &UPDATE].concat();
        assert_eq!(
            f.push(&sent),
            Ok(Passed {
                bytes: [UPDATE, UPDATE].concat(),
                input: false
            })
        );
        assert!(f.release().is_empty());
    }

    #[test]
    fn messages_may_arrive_in_any_pieces() {
        let sent = [&KEY[..], &UPDATE, &TOUCH].concat();
        let mut f = Filter::new(true);
        let mut got = vec![];
        for b in &sent {
            got.extend(f.push(std::slice::from_ref(b)).unwrap().bytes);
        }
        assert_eq!(got, sent);
    }

    #[test]
    fn a_controller_can_press_but_not_paste() {
        let mut f = Filter::new(true);
        let paste = [&[6, 0, 0, 0, 0, 0, 0, 2][..], b"hi"].concat();
        let got = f.push(&[&paste[..], &TOUCH].concat()).unwrap();
        assert_eq!((got.bytes, got.input), (TOUCH.to_vec(), true));
    }

    #[test]
    fn held_buttons_and_keys_are_released() {
        let mut f = Filter::new(true);
        f.push(&[&TOUCH[..], &KEY].concat()).unwrap();
        assert_eq!(
            f.release(),
            [5, 0, 0, 10, 0, 20, 4, 0, 0, 0, 0, 0, 0xFF, 0x0D]
        );
        assert!(f.release().is_empty());
        // Nothing is left to release after a normal click.
        f.push(&TOUCH).unwrap();
        f.push(&[5, 0, 0, 10, 0, 20]).unwrap();
        assert!(f.release().is_empty());
    }

    #[test]
    fn extensions_are_taken_out_of_the_wish_list() {
        let wish = |list: &[i32]| {
            let mut m = vec![2, 0];
            m.extend((list.len() as u16).to_be_bytes());
            list.iter().for_each(|e| m.extend(e.to_be_bytes()));
            m
        };
        // Resizing, key codes, clipboard, continuous updates and extra mouse buttons.
        let offered = [
            7,
            1,
            -308,
            -258,
            0xC0A1_E5CEu32 as i32,
            -312,
            -313,
            -316,
            -223,
            0,
        ];
        assert_eq!(
            Filter::new(true).push(&wish(&offered)).unwrap().bytes,
            wish(&[7, 1, -223, 0])
        );
    }

    #[test]
    fn unknown_messages_end_the_session() {
        for (first, control) in [
            (150, true),
            (248, true),
            (250, true),
            (251, false),
            (255, true),
        ] {
            assert!(Filter::new(control).push(&[first, 0, 0, 0]).is_err());
        }
        assert!(
            Filter::new(true)
                .push(&[6, 0, 0, 0, 0xFF, 0, 0, 0])
                .is_err()
        );
    }
}
