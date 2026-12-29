//! A virtual operator panel with a VNC server. The buttons on its screen really work.

use std::{
    io,
    net::SocketAddr,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    time::{Duration, Instant},
};

use des::{
    Des,
    cipher::{BlockCipherEncrypt, KeyInit},
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    task::{JoinHandle, JoinSet},
    time::{MissedTickBehavior, interval},
};

use crate::picture::Picture;

const W: usize = 800;
const H: usize = 480;

/// How the virtual panel guards its screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Guard {
    None,
    #[default]
    Password,
    /// The Tight type with only the tunnel that Siemens panels announce, then a password.
    SiemensTight,
    /// Only a security type that needs TLS.
    EncryptedOnly,
}

#[derive(Debug, Clone)]
pub struct PanelOptions {
    pub name: String,
    pub password: String,
    pub guard: Guard,
    /// Protocol version the server announces, such as `3.3`.
    pub version: (u8, u8),
    pub max_clients: usize,
}

impl PanelOptions {
    pub fn new(name: &str, password: &str) -> Self {
        Self {
            name: name.into(),
            password: password.into(),
            guard: Guard::Password,
            version: (3, 8),
            max_clients: 3,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Input {
    Touch { x: u16, y: u16, buttons: u8 },
    Key { code: u32, down: bool },
    Paste(usize),
}

/// The machine behind the screen.
#[derive(Debug, Clone)]
pub struct Machine {
    pub running: bool,
    /// Runs only while its button is held. A panel that loses the release keeps it on.
    pub jog: bool,
    pub speed: i32,
    pub count: u32,
    level: f32,
    due: f32,
    seen: Instant,
}

impl Machine {
    fn advance(&mut self) {
        let dt = self.seen.elapsed().as_secs_f32().min(5.0);
        self.seen = Instant::now();
        if self.running {
            let rate = self.speed as f32 / 60.0;
            self.due += rate * dt;
            self.count += self.due as u32;
            self.due = self.due.fract();
            self.level -= dt * rate * 0.6;
            if self.level < 20.0 {
                self.level = 90.0;
            }
        }
    }
}

pub struct Panel {
    pub options: PanelOptions,
    pub machine: Mutex<Machine>,
    /// Everything a client pressed, in order.
    pub inputs: Mutex<Vec<Input>>,
    clients: AtomicUsize,
}

/// A running panel. Dropping it closes the port and all connections.
pub struct VncSim {
    pub device: Arc<Panel>,
    pub addr: SocketAddr,
    /// Absent while the VNC server of the panel is switched off.
    task: Mutex<Option<JoinHandle<()>>>,
}

impl Drop for VncSim {
    fn drop(&mut self) {
        self.switch_off();
    }
}

type Area = (i32, i32, i32, i32);
pub const START: Area = (30, 390, 170, 66);
pub const STOP: Area = (215, 390, 170, 66);
pub const JOG: Area = (400, 390, 170, 66);
pub const RESET: Area = (600, 390, 170, 66);
const SLOWER: Area = (560, 150, 60, 50);
const FASTER: Area = (710, 150, 60, 50);

/// The middle of a button, where a test presses it.
pub fn middle((x, y, w, h): Area) -> (u16, u16) {
    ((x + w / 2) as u16, (y + h / 2) as u16)
}

fn inside((x, y, w, h): Area, px: u16, py: u16) -> bool {
    (x..x + w).contains(&px.into()) && (y..y + h).contains(&py.into())
}

impl Panel {
    fn picture(&self) -> Picture {
        const INK: u32 = 0x1B2A36;
        const BLUE: u32 = 0x33566F;
        const LIQUID: u32 = 0x7FA2BC;
        let m = {
            let mut m = self.machine.lock().unwrap();
            m.advance();
            m.clone()
        };
        let mut p = Picture::new(W, H, 0xDCE1E5);
        p.rect((0, 0, W as i32, 52), BLUE);
        p.text(24, 16, &self.options.name.to_uppercase(), 3, 0xFFFFFF);
        let (state, lamp) = match (m.jog, m.running) {
            (true, _) => ("ELLE", 0xE0A526),
            (_, true) => ("ÇALIŞIYOR", 0x37B24D),
            _ => ("DURDU", 0x9AA5AD),
        };
        let left = W as i32 - 60 - Picture::text_width(state, 2);
        p.text(left, 19, state, 2, 0xFFFFFF);
        p.disc(W as i32 - 32, 26, 11, 0xFFFFFF);
        p.disc(W as i32 - 32, 26, 9, lamp);

        for (x, level, label) in [(60, m.level, "TANK 1"), (310, 110.0 - m.level, "TANK 2")] {
            let h = 200;
            let fill = (h as f32 * level.clamp(0.0, 100.0) / 100.0) as i32;
            p.rect((x, 110, 120, h), 0xF6F8F9);
            p.rect((x, 110 + h - fill, 120, fill), LIQUID);
            p.frame((x, 110, 120, h), 3, 0x4C5B66);
            p.centred((x, 84, 120, 14), label, 2, INK);
            p.centred((x, 326, 120, 14), &format!("%{:.0}", level), 2, INK);
        }
        p.rect((180, 280, 130, 6), 0x4C5B66);
        p.disc(245, 283, 22, 0x4C5B66);
        p.disc(
            245,
            283,
            19,
            if m.running || m.jog {
                0x37B24D
            } else {
                0xFFFFFF
            },
        );
        for i in 0..18 {
            p.rect((239 + i, 274 + i / 2, 1, 18 - i / 2 * 2), 0x4C5B66);
        }

        p.text(560, 110, "HIZ ADET/DK", 2, INK);
        p.rect((620, 150, 90, 50), 0xFFFFFF);
        p.frame((560, 150, 210, 50), 2, 0x4C5B66);
        p.centred((620, 150, 90, 50), &m.speed.to_string(), 4, INK);
        p.centred(SLOWER, "-", 4, INK);
        p.centred(FASTER, "+", 4, INK);
        p.text(560, 230, "SAYAÇ", 2, INK);
        p.rect((560, 262, 210, 50), 0x16232D);
        p.centred((560, 262, 210, 50), &format!("{:06}", m.count), 4, 0x9BE7A8);

        let mut button = |area: Area, label, color, down: bool| {
            let (x, y, w, h) = area;
            p.rect(area, if down { INK } else { color });
            p.frame(area, 2, 0x4C5B66);
            if !down {
                p.rect((x + 2, y + 2, w - 4, 4), 0xFFFFFF);
            }
            p.centred((x, y, w, h), label, 3, 0xFFFFFF);
        };
        button(START, "BAŞLAT", 0x2B8A3E, m.running);
        button(STOP, "DURDUR", 0xC92A2A, false);
        button(JOG, "ELLE", 0xB37400, m.jog);
        button(RESET, "SIFIRLA", 0x5C6B76, false);
        p
    }

    fn touch(&self, x: u16, y: u16, pressed: bool) {
        let mut m = self.machine.lock().unwrap();
        m.advance();
        if !pressed {
            m.jog = false;
        } else if inside(START, x, y) {
            m.running = true;
        } else if inside(STOP, x, y) {
            m.running = false;
        } else if inside(JOG, x, y) {
            m.jog = !m.running;
        } else if inside(RESET, x, y) {
            m.count = 0;
        } else if inside(SLOWER, x, y) {
            m.speed = (m.speed - 10).max(10);
        } else if inside(FASTER, x, y) {
            m.speed = (m.speed + 10).min(240);
        }
    }

    /// Clients connected now.
    pub fn clients(&self) -> usize {
        self.clients.load(Ordering::Relaxed)
    }
}

impl VncSim {
    pub async fn start(addr: impl Into<SocketAddr>, options: PanelOptions) -> io::Result<Self> {
        let listener = TcpListener::bind(addr.into()).await?;
        let addr = listener.local_addr()?;
        let device = Arc::new(Panel {
            options,
            machine: Mutex::new(Machine {
                running: true,
                jog: false,
                speed: 60,
                count: 0,
                level: 72.0,
                due: 0.0,
                seen: Instant::now(),
            }),
            inputs: Mutex::default(),
            clients: AtomicUsize::new(0),
        });
        let task = Mutex::new(Some(listen(device.clone(), listener)));
        Ok(Self { device, addr, task })
    }

    pub fn is_on(&self) -> bool {
        self.task.lock().unwrap().is_some()
    }

    /// Like switching the VNC server off in the settings of a panel: clients are dropped
    /// and the port is closed.
    pub fn switch_off(&self) {
        if let Some(task) = self.task.lock().unwrap().take() {
            task.abort();
        }
    }

    pub fn switch_on(&self) -> io::Result<()> {
        let mut task = self.task.lock().unwrap();
        if task.is_none() {
            let listener = std::net::TcpListener::bind(self.addr)?;
            listener.set_nonblocking(true)?;
            let listener = TcpListener::from_std(listener)?;
            *task = Some(listen(self.device.clone(), listener));
        }
        Ok(())
    }
}

fn listen(panel: Arc<Panel>, listener: TcpListener) -> JoinHandle<()> {
    tokio::spawn(async move {
        let mut connections = JoinSet::new();
        loop {
            tokio::select! {
                accepted = listener.accept() => match accepted {
                    Ok((stream, _)) => {
                        let panel = panel.clone();
                        connections.spawn(async move {
                            panel.clients.fetch_add(1, Ordering::Relaxed);
                            let left = Leaving(&panel.clients);
                            let _ = serve(&panel, stream).await;
                            drop(left);
                        });
                    }
                    _ => tokio::task::yield_now().await,
                },
                Some(_) = connections.join_next() => {}
            }
        }
    })
}

struct Leaving<'a>(&'a AtomicUsize);

impl Drop for Leaving<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::Relaxed);
    }
}

fn refused(what: &str) -> io::Error {
    io::Error::other(what.to_string())
}

async fn send_text(s: &mut TcpStream, text: &str) -> io::Result<()> {
    s.write_u32(text.len() as u32).await?;
    s.write_all(text.as_bytes()).await
}

async fn check_password(s: &mut TcpStream, password: &str) -> io::Result<bool> {
    let challenge: [u8; 16] = std::array::from_fn(|i| (i as u8).wrapping_mul(37) ^ 0x5A);
    s.write_all(&challenge).await?;
    let mut answer = [0; 16];
    s.read_exact(&mut answer).await?;
    let mut key = [0u8; 8];
    for (k, b) in key.iter_mut().zip(password.bytes()) {
        *k = b.reverse_bits();
    }
    let des = Des::new(&key.into());
    Ok(challenge.chunks(8).zip(answer.chunks(8)).all(|(c, a)| {
        let mut block = <[u8; 8]>::try_from(c).expect("eight bytes").into();
        des.encrypt_block(&mut block);
        block[..] == *a
    }))
}

async fn log_in(panel: &Panel, s: &mut TcpStream) -> io::Result<()> {
    let o = &panel.options;
    let (major, minor) = o.version;
    s.write_all(format!("RFB {major:03}.{minor:03}\n").as_bytes())
        .await?;
    let mut hello = [0; 12];
    s.read_exact(&mut hello).await?;
    let old = (major, minor) < (3, 7);
    let results = (major, minor) >= (3, 8);
    let busy = panel.clients() > o.max_clients;
    let (kind, checked) = match o.guard {
        Guard::None => (1, false),
        Guard::Password => (2, true),
        Guard::SiemensTight => (16, true),
        Guard::EncryptedOnly => (19, false),
    };
    if old {
        if busy {
            s.write_u32(0).await?;
            send_text(s, "too many clients").await?;
            return Err(refused("busy"));
        }
        s.write_u32(kind).await?;
    } else {
        if busy {
            s.write_u8(0).await?;
            send_text(s, "too many clients").await?;
            return Err(refused("busy"));
        }
        s.write_all(&[1, kind as u8]).await?;
        if u32::from(s.read_u8().await?) != kind {
            return Err(refused("another type was chosen"));
        }
    }
    if o.guard == Guard::EncryptedOnly {
        return Err(refused("no encryption"));
    }
    if o.guard == Guard::SiemensTight {
        s.write_u32(1).await?;
        s.write_u32(1).await?;
        s.write_all(b"SICRSCHANNEL").await?;
        if s.read_u32().await? != 0 {
            return Err(refused("tunnel"));
        }
        s.write_u32(1).await?;
        s.write_u32(2).await?;
        s.write_all(b"STDVVNCAUTH_").await?;
        if s.read_u32().await? != 2 {
            return Err(refused("method"));
        }
    }
    if checked && !check_password(s, &o.password).await? {
        s.write_u32(1).await?;
        if results {
            send_text(s, "authentication failed").await?;
        }
        return Err(refused("password"));
    }
    if checked || results {
        s.write_u32(0).await?;
    }
    s.read_u8().await?;
    let mut init = vec![];
    init.extend((W as u16).to_be_bytes());
    init.extend((H as u16).to_be_bytes());
    init.extend(PixelFormat::default().0);
    s.write_all(&init).await?;
    send_text(s, &o.name).await?;
    if o.guard == Guard::SiemensTight {
        // One extra message in each of the three lists.
        s.write_all(&[0, 1, 0, 1, 0, 1, 0, 0]).await?;
        s.write_all(&[7; 48]).await?;
    }
    Ok(())
}

struct PixelFormat([u8; 16]);

impl Default for PixelFormat {
    /// 32 bits, 24 of them used, red in the third byte.
    fn default() -> Self {
        Self([32, 24, 0, 1, 0, 255, 0, 255, 0, 255, 16, 8, 0, 0, 0, 0])
    }
}

impl PixelFormat {
    fn put(&self, out: &mut Vec<u8>, rgb: u32) {
        let f = &self.0;
        let part = |shift: u32, max: usize, to: usize| {
            let max = u32::from(u16::from_be_bytes([f[max], f[max + 1]]));
            ((rgb >> shift & 255) * max / 255) << f[to]
        };
        let v = part(16, 4, 10) | part(8, 6, 11) | part(0, 8, 12);
        let bytes = usize::from(f[0] / 8);
        if f[2] != 0 {
            out.extend(&v.to_be_bytes()[4 - bytes..]);
        } else {
            out.extend(&v.to_le_bytes()[..bytes]);
        }
    }
}

/// The parts that differ, as whole-width strips of 16 lines cut to the changed columns.
fn changes(old: Option<&Picture>, new: &Picture) -> Vec<(usize, usize, usize, usize)> {
    let Some(old) = old else {
        return vec![(0, 0, new.w, new.h)];
    };
    let mut out = vec![];
    for y in (0..new.h).step_by(16) {
        let h = 16.min(new.h - y);
        let differs = |x: usize| (y..y + h).any(|j| old.px[j * new.w + x] != new.px[j * new.w + x]);
        if let Some(first) = (0..new.w).find(|&x| differs(x)) {
            let last = (first..new.w).rev().find(|&x| differs(x)).unwrap_or(first);
            out.push((first, y, last - first + 1, h));
        }
    }
    out
}

async fn serve(panel: &Panel, mut s: TcpStream) -> io::Result<()> {
    s.set_nodelay(true)?;
    log_in(panel, &mut s).await?;
    let mut format = PixelFormat::default();
    let mut shown: Option<Picture> = None;
    let mut wanted = false;
    let mut buttons = 0;
    let mut buf = Vec::new();
    let mut chunk = [0; 4096];
    let mut tick = interval(Duration::from_millis(100));
    tick.set_missed_tick_behavior(MissedTickBehavior::Delay);
    loop {
        tokio::select! {
            n = s.read(&mut chunk) => match n? {
                0 => return Ok(()),
                n => buf.extend_from_slice(&chunk[..n]),
            },
            _ = tick.tick() => {}
        }
        loop {
            let len = match buf.first() {
                None => break,
                Some(0) => 20,
                Some(2) if buf.len() >= 4 => {
                    4 + 4 * usize::from(u16::from_be_bytes([buf[2], buf[3]]))
                }
                Some(3) => 10,
                Some(4) => 8,
                Some(5) => 6,
                Some(6) if buf.len() >= 8 => {
                    8 + u32::from_be_bytes([buf[4], buf[5], buf[6], buf[7]]) as usize
                }
                Some(2 | 6) => break,
                Some(_) => return Err(refused("unknown message")),
            };
            if buf.len() < len {
                break;
            }
            let m: Vec<u8> = buf.drain(..len).collect();
            let word = |i: usize| u16::from_be_bytes([m[i], m[i + 1]]);
            match m[0] {
                0 => format = PixelFormat(m[4..20].try_into().expect("sixteen bytes")),
                3 => {
                    wanted = true;
                    if m[1] == 0 {
                        shown = None;
                    }
                }
                4 => panel.inputs.lock().unwrap().push(Input::Key {
                    code: u32::from_be_bytes([m[4], m[5], m[6], m[7]]),
                    down: m[1] != 0,
                }),
                5 => {
                    let (x, y) = (word(2), word(4));
                    if m[1] & 1 != buttons & 1 {
                        panel.touch(x, y, m[1] & 1 == 1);
                    }
                    if m[1] != buttons {
                        let buttons = m[1];
                        let mut inputs = panel.inputs.lock().unwrap();
                        inputs.push(Input::Touch { x, y, buttons });
                    }
                    buttons = m[1];
                }
                6 => panel.inputs.lock().unwrap().push(Input::Paste(len - 8)),
                _ => {}
            }
        }
        if wanted {
            let new = panel.picture();
            let parts = changes(shown.as_ref(), &new);
            if parts.is_empty() {
                continue;
            }
            let mut out = vec![0, 0];
            out.extend((parts.len() as u16).to_be_bytes());
            for (x, y, w, h) in parts {
                for v in [x, y, w, h] {
                    out.extend((v as u16).to_be_bytes());
                }
                out.extend(0i32.to_be_bytes());
                for j in y..y + h {
                    for i in x..x + w {
                        format.put(&mut out, new.px[j * new.w + i]);
                    }
                }
            }
            s.write_all(&out).await?;
            shown = Some(new);
            wanted = false;
        }
    }
}
