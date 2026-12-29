//! A virtual board with ESPHome: the native API with and without encryption.
//!
//! Written from `api.proto`, `api_frame_helper_noise.cpp`, `api_frame_helper_plaintext.cpp`
//! and `api_connection.cpp` of ESPHome 2026.12.3. Like the real one it obeys whoever is
//! connected; `obeyed` shows what it was told to do.

use std::{
    sync::{Mutex, MutexGuard, PoisonError},
    time::Instant,
};

use base64::{Engine, prelude::BASE64_STANDARD};
use snow::{Builder, TransportState};

use crate::Wire;

const PATTERN: &str = "Noise_NNpsk0_25519_ChaChaPoly_SHA256";
/// Stands for every size and type that the board would refuse.
const LONGEST: usize = 32 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum What {
    BinarySensor,
    Cover,
    Light,
    Sensor,
    Switch,
    TextSensor,
    Number,
    Lock,
    Button,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    On(bool),
    Number(f32),
    Text(String),
    /// The board says itself that it has no value yet.
    Missing,
    /// The board says nothing at all.
    Never,
}

#[derive(Debug, Clone)]
pub struct Entity {
    pub what: What,
    pub name: String,
    pub value: Value,
    pub class: &'static str,
    pub unit: &'static str,
    pub diagnostic: bool,
    pub total_increasing: bool,
    /// Number of the sub-device; 0 is the board itself.
    pub device: u32,
}

impl Entity {
    pub fn new(what: What, name: &str, value: Value) -> Self {
        Self {
            what,
            name: name.into(),
            value,
            class: "",
            unit: "",
            diagnostic: false,
            total_increasing: false,
            device: 0,
        }
    }

    pub fn of_class(mut self, class: &'static str, unit: &'static str) -> Self {
        (self.class, self.unit) = (class, unit);
        self
    }

    pub fn diagnostic(mut self) -> Self {
        self.diagnostic = true;
        self
    }
}

/// How a board misbehaves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Trouble {
    #[default]
    None,
    /// Proper frames with nonsense inside.
    Garbage,
    /// The seal of every frame is broken.
    BrokenSeal,
    /// Names far more entities than any board has.
    EndlessList,
    /// Asks for the time and sends pings without end.
    Chatter,
    /// Speaks another main version of the API.
    OtherVersion,
    /// Ends the visit before the first answer after the greeting.
    Goodbye,
    /// Ends the visit when asked for the entities, as versions before 2025.8 do with
    /// visitors who send no password message.
    OldVersion,
}

#[derive(Debug, Clone)]
pub struct Board {
    pub name: String,
    pub friendly_name: String,
    pub mac: &'static str,
    pub version: String,
    pub built: String,
    pub model: &'static str,
    /// `api: encryption: key:`
    pub key: Option<[u8; 32]>,
    /// The API password that was removed with ESPHome 2026.1.
    pub old_password: bool,
    /// Versions before 2026 also send the identifier of an entity.
    pub sends_object_id: bool,
    pub entities: Vec<Entity>,
    /// Values change by themselves, for the demo plant.
    pub moving: bool,
    pub trouble: Trouble,
    /// Types of the messages that made the board do something.
    pub obeyed: Vec<u16>,
    started: Instant,
}

pub const TEMPERATURE: &str = "Kazan sıcaklığı";
pub const PUMP: &str = "Pompa";
const DOOR: &str = "Kapı";
const LEVEL: &str = "Seviye arızası";
const UPTIME: &str = "Uptime";
const REASON: &str = "Reset Reason";

impl Board {
    /// A boiler room with an ESP32.
    pub fn boiler_room(key: Option<[u8; 32]>) -> Self {
        use What::*;
        let mut uptime =
            Entity::new(Sensor, UPTIME, Value::Number(90_000.0)).of_class("duration", "s");
        uptime.total_increasing = true;
        Self {
            name: "kazan-dairesi".into(),
            friendly_name: "Kazan dairesi".into(),
            mac: "24:6F:28:AA:10:20",
            version: "2026.12.3".into(),
            built: "2026-12-18 09:41:07 +0300".into(),
            model: "esp32dev",
            key,
            old_password: false,
            sends_object_id: false,
            entities: vec![
                Entity::new(Sensor, TEMPERATURE, Value::Number(61.4)).of_class("temperature", "°C"),
                Entity::new(BinarySensor, DOOR, Value::On(false)).of_class("door", ""),
                Entity::new(BinarySensor, LEVEL, Value::On(false)).of_class("problem", ""),
                Entity::new(Switch, PUMP, Value::On(true)),
                Entity::new(Light, "Uyarı lambası", Value::On(false)),
                Entity::new(Cover, "Damper", Value::Number(0.35)),
                Entity::new(Number, "Hedef sıcaklık", Value::Number(60.0)).of_class("", "°C"),
                Entity::new(Button, "Restart", Value::Never),
                Entity::new(Sensor, "Wi-Fi Signal", Value::Number(-61.0))
                    .of_class("signal_strength", "dBm")
                    .diagnostic(),
                uptime.diagnostic(),
                Entity::new(TextSensor, REASON, Value::Text("power-on event".into())).diagnostic(),
            ],
            moving: false,
            trouble: Trouble::None,
            obeyed: Vec::new(),
            started: Instant::now(),
        }
    }

    /// The key as it stands in the configuration.
    pub fn key_text(&self) -> String {
        self.key
            .map_or_else(String::new, |k| BASE64_STANDARD.encode(k))
    }

    pub fn set(&mut self, name: &str, value: Value) {
        if let Some(e) = self.entities.iter_mut().find(|e| e.name == name) {
            e.value = value;
        }
    }

    /// The wire of the temperature sensor breaks and the float switch reports a fault.
    pub fn fail(&mut self) {
        self.set(TEMPERATURE, Value::Number(f32::NAN));
        self.set(LEVEL, Value::On(true));
    }

    /// The supply dips and the board starts again.
    pub fn brown_out(&mut self) {
        self.set(UPTIME, Value::Number(40.0));
        self.set(REASON, Value::Text("brownout".into()));
    }

    pub fn recover(&mut self) {
        let whole = Self::boiler_room(None);
        for e in whole.entities {
            self.set(&e.name, e.value);
        }
        self.trouble = Trouble::None;
    }

    /// Somebody installs a changed program.
    pub fn install(&mut self, built: &str) {
        self.built = built.into();
    }

    fn value(&self, entity: &Entity) -> Value {
        let s = self.started.elapsed().as_secs();
        match (&entity.value, entity.name.as_str()) {
            (Value::Number(v), TEMPERATURE) if self.moving && v.is_finite() => {
                // Up and down by two degrees within 40 seconds.
                let step = (s % 40).min(40 - s % 40) as f32;
                Value::Number(((v + step / 10.0) * 10.0).round() / 10.0)
            }
            (Value::On(_), PUMP) if self.moving => Value::On((s / 6).is_multiple_of(2)),
            (Value::Number(v), UPTIME) => Value::Number(v + s as f32),
            (value, _) => value.clone(),
        }
    }

    /// Messages that answer `kind`.
    fn answer(&mut self, kind: u16) -> Vec<(u16, Vec<u8>)> {
        match kind {
            1 => vec![(2, self.hello())],
            5 => vec![(6, vec![])],
            7 => vec![(8, vec![])],
            9 => vec![(10, self.about())],
            11 => {
                let mut out: Vec<_> = (0..).zip(&self.entities).map(|e| self.listed(e)).collect();
                if self.trouble == Trouble::EndlessList {
                    let again = out[0].clone();
                    out.extend(std::iter::repeat_n(again, 5000));
                }
                out.push((19, vec![]));
                out
            }
            20 => (0..)
                .zip(&self.entities)
                .filter_map(|e| self.state(e))
                .collect(),
            // Answers to questions of the board.
            2 | 6 | 8 | 10 | 37 => vec![],
            _ => {
                self.obeyed.push(kind);
                vec![]
            }
        }
    }

    fn hello(&self) -> Vec<u8> {
        let major = if self.trouble == Trouble::OtherVersion {
            2
        } else {
            1
        };
        Writer::default()
            .number(1, major)
            .number(2, 20)
            .text(3, &self.version)
            .text(4, &self.name)
            .done()
    }

    fn about(&self) -> Vec<u8> {
        Writer::default()
            .number(1, u32::from(self.old_password))
            .text(2, &self.name)
            .text(3, self.mac)
            .text(4, &self.version)
            .text(5, &self.built)
            .text(6, self.model)
            .text(8, "fabrika.kazan")
            .text(9, "1.2")
            .number(10, 80)
            .text(12, "Espressif")
            .text(13, &self.friendly_name)
            .number(19, u32::from(self.key.is_some()))
            .done()
    }

    fn listed(&self, (i, e): (u32, &Entity)) -> (u16, Vec<u8>) {
        let id = match self.sends_object_id {
            true => e
                .name
                .to_ascii_lowercase()
                .replace(|c: char| !c.is_ascii_alphanumeric(), "_"),
            false => String::new(),
        };
        let w = Writer::default()
            .text(1, &id)
            .fixed(2, key(i))
            .text(3, &e.name);
        let category = if e.diagnostic { 2 } else { 0 };
        let class = e.class;
        match e.what {
            What::BinarySensor => {
                let w = w.text(5, class).number(9, category).number(10, e.device);
                (12, w.done())
            }
            What::Cover => {
                let w = w.number(6, 1).text(8, class).number(11, category);
                (13, w.number(13, e.device).done())
            }
            What::Light => (15, w.number(15, category).number(16, e.device).done()),
            What::Sensor => {
                let state_class = if e.total_increasing { 2 } else { 1 };
                let w = w.text(6, e.unit).number(7, 1).text(9, class);
                let w = w.number(10, state_class).number(13, category);
                (16, w.number(14, e.device).done())
            }
            What::Switch => {
                let w = w.number(8, category).text(9, class);
                (17, w.number(10, e.device).done())
            }
            What::TextSensor => {
                let w = w.number(7, category).text(8, class);
                (18, w.number(9, e.device).done())
            }
            What::Number => {
                let w = w.float(6, 0.0).float(7, 90.0).float(8, 0.5);
                let w = w.number(10, category).text(11, e.unit).text(13, class);
                (49, w.number(14, e.device).done())
            }
            What::Lock => (58, w.number(7, category).number(12, e.device).done()),
            What::Button => (61, w.number(7, category).text(8, class).done()),
        }
    }

    fn state(&self, (i, e): (u32, &Entity)) -> Option<(u16, Vec<u8>)> {
        let w = Writer::default().fixed(1, key(i));
        let value = self.value(e);
        if value == Value::Never {
            return None;
        }
        let (kind, missing, device) = match e.what {
            What::BinarySensor => (21, 3, 4),
            What::Cover => (22, 0, 6),
            What::Light => (24, 0, 14),
            What::Sensor => (25, 3, 4),
            What::Switch => (26, 4, 3),
            What::TextSensor => (27, 3, 4),
            What::Number => (50, 3, 4),
            What::Lock => (59, 0, 3),
            What::Button => return None,
        };
        let w = match value {
            Value::Missing if missing > 0 => w.number(missing, 1),
            Value::Missing | Value::Never => w,
            Value::On(on) => w.number(2, u32::from(on)),
            Value::Number(v) if e.what == What::Cover => w.float(3, v),
            Value::Number(v) => w.float(2, v),
            Value::Text(text) => w.text(2, &text),
        };
        Some((kind, w.number(device, e.device).done()))
    }
}

/// Any number will do, as long as it is different for each.
fn key(i: u32) -> u32 {
    0x9e37_79b9u32.wrapping_mul(i + 1)
}

/// Fields in the order they are written. Zero and empty are left out, as the board does.
#[derive(Default)]
struct Writer(Vec<u8>);

impl Writer {
    fn varint(&mut self, mut n: u32) {
        loop {
            let low = (n & 0x7f) as u8;
            n >>= 7;
            if n == 0 {
                self.0.push(low);
                return;
            }
            self.0.push(low | 0x80);
        }
    }

    fn number(mut self, field: u32, n: u32) -> Self {
        if n != 0 && field != 0 {
            self.varint(field << 3);
            self.varint(n);
        }
        self
    }

    fn fixed(mut self, field: u32, n: u32) -> Self {
        self.varint(field << 3 | 5);
        self.0.extend(n.to_le_bytes());
        self
    }

    fn float(self, field: u32, v: f32) -> Self {
        match v == 0.0 {
            true => self,
            false => self.fixed(field, v.to_bits()),
        }
    }

    fn text(mut self, field: u32, text: &str) -> Self {
        if !text.is_empty() {
            self.varint(field << 3 | 2);
            self.varint(text.len() as u32);
            self.0.extend(text.bytes());
        }
        self
    }

    fn done(self) -> Vec<u8> {
        self.0
    }
}

pub struct Esphome {
    board: Mutex<Board>,
    seen: Mutex<Vec<(u16, Vec<u8>)>>,
}

impl Esphome {
    pub fn new(board: Board) -> Self {
        Self {
            board: Mutex::new(board),
            seen: Mutex::default(),
        }
    }

    /// Reads or changes the board while it is running.
    pub fn with<R>(&self, f: impl FnOnce(&mut Board) -> R) -> R {
        f(&mut lock(&self.board))
    }

    /// Type and content of every message so far, without the encryption around it.
    pub fn seen(&self) -> Vec<(u16, Vec<u8>)> {
        lock(&self.seen).clone()
    }

    fn talk(&self, kind: u16, data: &[u8]) -> Vec<(u16, Vec<u8>)> {
        lock(&self.seen).push((kind, data.to_vec()));
        let mut board = lock(&self.board);
        let mut out = board.answer(kind);
        match board.trouble {
            Trouble::Garbage if kind != 1 => {
                for (_, data) in &mut out {
                    *data = vec![0xff; 7];
                }
            }
            Trouble::Goodbye if !matches!(kind, 1 | 6) => out = vec![(5, vec![])],
            Trouble::OldVersion if kind == 11 => out = vec![(5, vec![])],
            Trouble::Chatter if !matches!(kind, 1 | 8) => {
                out = std::iter::repeat_n([(36, vec![]), (7, vec![])], 200)
                    .flatten()
                    .collect();
            }
            _ => {}
        }
        out
    }
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

#[derive(Default)]
pub struct Visit(Stage);

#[derive(Default)]
enum Stage {
    #[default]
    New,
    /// The first frame has arrived, whose content becomes part of the prologue.
    Greeted(Vec<u8>),
    Sealed(Box<TransportState>),
    Open,
    /// The board does not listen to this visitor any more.
    Over,
}

fn noise_frame(body: &[u8]) -> Vec<u8> {
    let len = body.len();
    [&[1, (len >> 8) as u8, len as u8], body].concat()
}

fn open_frame(kind: u16, data: &[u8]) -> Vec<u8> {
    let mut head = Writer(vec![0]);
    head.varint(data.len() as u32);
    head.varint(u32::from(kind));
    head.0.extend(data);
    head.0
}

/// Position after a number of the open format and its value.
fn number(buf: &[u8], mut at: usize) -> Option<(usize, usize)> {
    let mut n = 0;
    for shift in [0, 7, 14] {
        let byte = *buf.get(at)?;
        at += 1;
        n |= usize::from(byte & 0x7f) << shift;
        if byte < 0x80 {
            return Some((n, at));
        }
    }
    Some((LONGEST, at))
}

impl Wire for Esphome {
    type Session = Visit;

    fn frame_len(buf: &[u8]) -> Option<usize> {
        match buf.first()? {
            1 => Some(3 + (usize::from(*buf.get(1)?) << 8) + usize::from(*buf.get(2)?)),
            0 => {
                let (size, at) = number(buf, 1)?;
                let (_, at) = number(buf, at)?;
                Some(at + size)
            }
            // Something else altogether: the board answers and lets go.
            _ => Some(buf.len()),
        }
    }

    fn reply(&self, Visit(stage): &mut Visit, frame: &[u8]) -> Vec<Vec<u8>> {
        let key = lock(&self.board).key;
        let over = |stage: &mut Stage, words: &str| {
            *stage = Stage::Over;
            let words = words.as_bytes();
            vec![match key {
                Some(_) => noise_frame(&[&[1], words].concat()),
                None => [&[0], words].concat(),
            }]
        };
        match (std::mem::replace(stage, Stage::Over), frame, key) {
            (Stage::New, [1, _, _, content @ ..], Some(_)) => {
                *stage = Stage::Greeted(content.to_vec());
                let board = lock(&self.board);
                let mac = board.mac.replace(':', "").to_lowercase();
                let hello = [b"\x01", board.name.as_bytes(), b"\0", mac.as_bytes(), b"\0"];
                vec![noise_frame(&hello.concat())]
            }
            (Stage::Greeted(first), [1, _, _, 0, message @ ..], Some(key)) => {
                let size = [(first.len() >> 8) as u8, first.len() as u8];
                let prologue = [b"NoiseAPIInit", &size[..], &first].concat();
                let state = PATTERN.parse().and_then(|p| {
                    Builder::new(p)
                        .prologue(&prologue)?
                        .psk(0, &key)?
                        .build_responder()
                });
                let Ok(mut state) = state else {
                    return over(stage, "Handshake error");
                };
                let mut buf = [0u8; 256];
                if state.read_message(message, &mut buf).is_err() {
                    return over(stage, "Handshake MAC failure");
                }
                let Ok(n) = state.write_message(&[], &mut buf) else {
                    return over(stage, "Handshake error");
                };
                let Ok(sealed) = state.into_transport_mode() else {
                    return over(stage, "Handshake error");
                };
                *stage = Stage::Sealed(Box::new(sealed));
                vec![noise_frame(&[&[0], &buf[..n]].concat())]
            }
            (Stage::Greeted(_), ..) => over(stage, "Bad handshake error byte"),
            (Stage::Sealed(mut state), [1, _, _, sealed @ ..], _) => {
                let mut plain = vec![0; sealed.len()];
                let Ok(n) = state.read_message(sealed, &mut plain) else {
                    return vec![];
                };
                let [a, b, _, _, data @ ..] = &plain[..n] else {
                    return vec![];
                };
                let answers = self.talk(u16::from_be_bytes([*a, *b]), data);
                let breaks = lock(&self.board).trouble == Trouble::BrokenSeal;
                let mut out = Vec::new();
                for (kind, data) in answers {
                    let len = data.len() as u16;
                    let plain = [&kind.to_be_bytes()[..], &len.to_be_bytes(), &data].concat();
                    let mut buf = vec![0; plain.len() + 16];
                    let Ok(n) = state.write_message(&plain, &mut buf) else {
                        return out;
                    };
                    buf[n - 1] ^= u8::from(breaks);
                    out.push(noise_frame(&buf[..n]));
                }
                *stage = Stage::Sealed(state);
                out
            }
            (Stage::New | Stage::Open, [0, ..], None) => {
                *stage = Stage::Open;
                let Some((_, at)) = number(frame, 1) else {
                    return vec![];
                };
                let Some((kind, at)) = number(frame, at) else {
                    return vec![];
                };
                let answers = self.talk(kind as u16, &frame[at..]);
                answers.iter().map(|(k, d)| open_frame(*k, d)).collect()
            }
            (Stage::Over, ..) => vec![],
            _ => over(stage, "Bad indicator byte"),
        }
    }
}
