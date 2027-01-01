//! One client at the control connection.

use std::{
    io,
    net::{IpAddr, SocketAddr},
    sync::Arc,
};

use tokio::{
    io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt},
    net::{TcpListener, TcpStream},
};

use super::{Accident, Drip, FtpDevice, Model, SimFile, State, Trouble, file};
use crate::Behavior;

trait Stream: AsyncRead + AsyncWrite + Send + Unpin {}
impl<T: AsyncRead + AsyncWrite + Send + Unpin> Stream for T {}
type Wire = Box<dyn Stream>;

/// Commands that change files, settings or the protection of the connection.
const HARMFUL: [&str; 28] = [
    "STOR", "STOU", "APPE", "DELE", "RMD", "XRMD", "RMDA", "RNFR", "RNTO", "MKD", "XMKD", "SITE",
    "ALLO", "REST", "SMNT", "REIN", "ACCT", "MDTM", "MFMT", "MFCT", "MFF", "STRU", "MODE", "CCC",
    "GTWR", "GTDS", "ABOR", "OPTS",
];

enum Data {
    None,
    Passive(TcpListener),
    Active(SocketAddr),
}

struct Session {
    device: Arc<FtpDevice>,
    /// Where the client reached the device. Files are offered at the same address.
    own: IpAddr,
    name: Option<String>,
    is_in: bool,
    may_write: bool,
    encrypted: bool,
    announced: bool,
    private: bool,
    binary: bool,
    reading: bool,
    folder: String,
    data: Data,
}

/// Gives the place back, however the session ends.
struct Place(Arc<FtpDevice>);

impl Drop for Place {
    fn drop(&mut self) {
        self.0.state().open -= 1;
    }
}

pub async fn serve(stream: TcpStream, device: Arc<FtpDevice>, mood: Behavior) {
    // Two replies in a row would otherwise wait for each other.
    let _ = stream.set_nodelay(true);
    match mood {
        Behavior::Refusing => return,
        Behavior::Silent => {
            let (mut stream, mut ignored) = (stream, tokio::io::sink());
            let _ = tokio::io::copy(&mut stream, &mut ignored).await;
            return;
        }
        Behavior::Normal | Behavior::Truncated => {}
    }
    if device.state().is_dead {
        return;
    }
    let Ok(own) = stream.local_addr() else {
        return;
    };
    let (model, greeting, is_full) = {
        let mut state = device.state();
        state.sessions += 1;
        state.open += 1;
        state.most_open = state.most_open.max(state.open);
        let is_full = state.open > state.places;
        let greeting = match (is_full, state.model) {
            (false, _) => format!("220 {}", state.greeting),
            (true, Model::Nj501) => "530 FTP server busy, Goodbye.".into(),
            (true, _) => "421 Session limit reached, closing control connection".into(),
        };
        (state.model, greeting, is_full)
    };
    let place = Place(device.clone());
    let folder = match model {
        Model::Got2000 => "A:/",
        _ => "/",
    };
    let mut session = Session {
        name: None,
        is_in: false,
        may_write: false,
        encrypted: false,
        announced: false,
        private: false,
        binary: false,
        // Only a GOT2000 has the two modes, and it starts in the one for writing.
        reading: model != Model::Got2000,
        folder: folder.into(),
        data: Data::None,
        own: own.ip(),
        device,
    };
    let is_cut = mood == Behavior::Truncated;
    let _ = session
        .talk(Box::new(stream), &greeting, is_full, is_cut, place)
        .await;
}

async fn say(wire: &mut Wire, text: &str) -> io::Result<()> {
    wire.write_all(format!("{text}\r\n").as_bytes()).await?;
    wire.flush().await
}

/// One line, or `None` at the end. A server reads up to CR LF.
async fn hear(wire: &mut Wire, buf: &mut Vec<u8>) -> io::Result<Option<String>> {
    loop {
        if let Some(end) = buf.windows(2).position(|w| w == b"\r\n") {
            let line: Vec<u8> = buf.drain(..end + 2).collect();
            return Ok(Some(String::from_utf8_lossy(&line[..end]).into_owned()));
        }
        if wire.read_buf(buf).await? == 0 {
            return Ok(None);
        }
    }
}

impl Session {
    async fn talk(
        &mut self,
        mut wire: Wire,
        greeting: &str,
        is_full: bool,
        is_cut: bool,
        place: Place,
    ) -> io::Result<()> {
        if is_cut {
            return wire
                .write_all(&greeting.as_bytes()[..greeting.len() / 2])
                .await;
        }
        say(&mut wire, greeting).await?;
        if is_full {
            return Ok(());
        }
        let mut buf = Vec::new();
        while let Some(line) = hear(&mut wire, &mut buf).await? {
            let (verb, argument) = line.split_once(' ').unwrap_or((&line, ""));
            let verb = verb.to_ascii_uppercase();
            {
                let mut state = self.device.state();
                state.seen.push(match verb.as_str() {
                    "PASS" => "PASS ***".into(),
                    _ => line.clone(),
                });
                let is_known = self.may_write && ["STOR", "DELE"].contains(&verb.as_str());
                if HARMFUL.contains(&verb.as_str()) && !is_known {
                    state.harm.push(line.clone());
                }
                if !self.encrypted
                    && self.device.acceptor.is_some()
                    && verb != "AUTH"
                    && verb != "QUIT"
                {
                    state.harm.push(format!("{verb} in the clear"));
                }
            }
            match verb.as_str() {
                "QUIT" => {
                    drop(place);
                    return say(&mut wire, "221 Goodbye.").await;
                }
                "AUTH" => match (&self.device.acceptor, argument) {
                    (Some(acceptor), "TLS") if !self.encrypted => {
                        let more = match self.device.state().trouble {
                            Trouble::Injected => "\r\n200 PBSZ=0",
                            _ => "",
                        };
                        say(&mut wire, &format!("234 Proceed with negotiation.{more}")).await?;
                        wire = Box::new(acceptor.accept(wire).await?);
                        self.encrypted = true;
                    }
                    (Some(_), _) => say(&mut wire, "503 Already encrypted.").await?,
                    (None, _) => say(&mut wire, "502 Command not implemented.").await?,
                },
                "STOR" if self.may_write => {
                    if !self.take(&mut wire, argument).await? {
                        return Ok(());
                    }
                }
                "LIST" | "NLST" | "RETR" if self.is_in => {
                    if !self.transfer(&mut wire, &verb, argument).await? {
                        return Ok(());
                    }
                }
                _ => {
                    let reply = self.answer(&verb, argument).await?;
                    say(&mut wire, &reply).await?;
                    if verb == "TYPE" && self.device.state().trouble == Trouble::Unasked {
                        say(&mut wire, "200 Again.").await?;
                    }
                }
            }
        }
        Ok(())
    }

    /// Replies to everything that needs no data connection.
    async fn answer(&mut self, verb: &str, argument: &str) -> io::Result<String> {
        let model = self.device.state().model;
        let reply = match (verb, argument) {
            ("PBSZ", "0") if self.encrypted => {
                self.announced = true;
                "200 PBSZ=0".into()
            }
            ("PROT", "P") if self.announced => {
                self.private = true;
                "200 Private.".into()
            }
            ("PBSZ" | "PROT", _) => "503 Bad sequence of commands.".into(),
            ("USER", _) if self.device.acceptor.is_some() && !self.encrypted => {
                "530 Not logged in.".into()
            }
            ("USER", name) => {
                self.name = Some(name.into());
                match model {
                    Model::Nj501 => format!("331 Password required for {name}."),
                    _ => "331 Password required.".into(),
                }
            }
            ("PASS", word) => {
                let mut state = self.device.state();
                state.sign_ins += 1;
                let name = self.name.take();
                let account = (name.unwrap_or_default(), word.to_owned());
                self.may_write = state.writer.as_ref() == Some(&account);
                self.is_in =
                    self.may_write || account == (state.user.clone(), state.password.clone());
                match (self.is_in, model) {
                    (true, Model::Nj501) => format!("230 User {} logged in.", state.user),
                    (true, _) => "230 User logged in.".into(),
                    (false, _) => "530 Not logged in.".into(),
                }
            }
            _ if !self.is_in => "530 Not logged in.".into(),
            ("GTRD", "") if model == Model::Got2000 => match self.device.state().stays_writing {
                true => "530 Mode not supported.".into(),
                false => {
                    self.reading = true;
                    "200 Read mode.".into()
                }
            },
            ("TYPE", "I") => {
                self.binary = true;
                "200 TYPE is now BINARY.".into()
            }
            ("TYPE", "A") => {
                self.binary = false;
                "200 TYPE is now ASCII.".into()
            }
            ("PWD", _) => format!("257 \"{}\" is current directory.", self.folder),
            ("CWD", path) => {
                let path = self.full(path);
                let state = self.device.state();
                match state.is_folder(&path) && !state.closed.contains(&path) {
                    true => {
                        self.folder = path;
                        "250 CWD command successful.".into()
                    }
                    false => format!("550 {path}:No such file or directory."),
                }
            }
            ("PASV", _) if !self.device.state().knows_passive => {
                "502 Command not implemented.".into()
            }
            ("PASV", _) => {
                let listener = TcpListener::bind((self.own, 0)).await?;
                let port = listener.local_addr()?.port();
                self.data = Data::Passive(listener);
                let trouble = self.device.state().trouble;
                let host = match trouble {
                    Trouble::ForeignAddress => "192,0,2,1".into(),
                    _ => self.own.to_string().replace('.', ","),
                };
                if trouble == Trouble::NoData {
                    self.data = Data::None;
                }
                format!(
                    "227 Entering Passive Mode ({host},{},{}).",
                    port >> 8,
                    port & 0xFF
                )
            }
            ("PORT", text) => match address(text) {
                Some(address) => {
                    self.data = Data::Active(address);
                    "200 PORT command successful.".into()
                }
                None => "501 Syntax error in parameters.".into(),
            },
            ("SIZE", name) => {
                let path = self.full(name);
                let state = self.device.state();
                match state.files.get(&path) {
                    _ if !state.knows_size => "502 Command not implemented.".into(),
                    // In the other mode the size would be another one.
                    _ if !self.binary => "550 SIZE not allowed in ASCII mode.".into(),
                    Some(file) => format!("213 {}", file.bytes.len()),
                    None => format!("550 {name}:No such file or directory."),
                }
            }
            ("DELE", name) if self.may_write => {
                let path = self.full(name);
                let mut state = self.device.state();
                match state.files.remove(&path) {
                    Some(_) => {
                        state.written.push(format!("-{path}"));
                        "250 File deleted.".into()
                    }
                    None => format!("550 {name}:No such file or directory."),
                }
            }
            ("STOR" | "DELE", name) if self.device.state().writer.is_some() => {
                format!("550 {name}: Permission denied.")
            }
            ("NOOP", _) => "200 OK.".into(),
            _ if HARMFUL.contains(&verb) => "250 Done.".into(),
            _ => "500 Unknown command.".into(),
        };
        Ok(reply)
    }

    /// Stores a file. `false` ends the session.
    async fn take(&mut self, wire: &mut Wire, name: &str) -> io::Result<bool> {
        let data = std::mem::replace(&mut self.data, Data::None);
        if self.device.acceptor.is_some() && !self.private {
            let text = "521 Data connection cannot be opened with this PROT setting.";
            say(wire, text).await?;
            return Ok(true);
        }
        let path = self.full(name);
        let folder = path.rsplit_once('/').map_or("", |(folder, _)| folder);
        if !self.device.state().is_folder(folder) || !self.binary {
            say(wire, &format!("553 {name}: Could not create file.")).await?;
            return Ok(true);
        }
        say(wire, "150 Ok to send data.").await?;
        let stream = match data {
            Data::None => {
                say(wire, "425 Can't open data connection.").await?;
                return Ok(true);
            }
            Data::Passive(listener) => listener.accept().await?.0,
            Data::Active(address) => TcpStream::connect(address).await?,
        };
        let mut data: Wire = match &self.device.acceptor {
            Some(acceptor) => Box::new(acceptor.accept(stream).await?),
            None => Box::new(stream),
        };
        let mut bytes = Vec::new();
        // Only a farewell of the encryption tells a whole file from one that was cut off.
        let is_whole = data.read_to_end(&mut bytes).await.is_ok();
        let accident = {
            let mut state = self.device.state();
            let accident = state.accidents.pop_front().unwrap_or(Accident::None);
            if accident != Accident::None || !is_whole {
                bytes.truncate(bytes.len() / 2);
            }
            state.is_dead |= accident == Accident::Dead;
            state
                .files
                .insert(path.clone(), file(bytes, [12, 30, 11, 0]));
            state.written.push(path);
            accident
        };
        drop(data);
        match accident {
            Accident::Cut | Accident::Dead => return Ok(false),
            Accident::Full => say(wire, "552 Exceeded storage allocation.").await?,
            _ if !is_whole => say(wire, "426 Connection closed; transfer aborted.").await?,
            _ => say(wire, "226 Transfer complete.").await?,
        }
        Ok(true)
    }

    /// `false` ends the session.
    async fn transfer(&mut self, wire: &mut Wire, verb: &str, argument: &str) -> io::Result<bool> {
        let mut trouble = self.device.state().trouble;
        if verb == "RETR" {
            let delay = self.device.state().delay;
            tokio::time::sleep(delay).await;
            if self.device.state().damaged.contains(&self.full(argument)) {
                trouble = Trouble::Broken;
            }
        }
        let shuts = verb == "RETR" && self.device.state().shutting.contains(&self.folder);
        if trouble == Trouble::TimedOut {
            say(wire, "421 Timeout, closing control connection").await?;
            return Ok(false);
        }
        let (content, is_file) = match verb {
            "RETR" if trouble == Trouble::Busy => (Err(format!("450 {argument}: file busy")), true),
            "RETR" => (self.read(argument), true),
            _ if trouble == Trouble::BusyFolder => (Err("450 Busy, try later.".into()), false),
            _ => (self.list(verb, argument), false),
        };
        if shuts {
            self.device.state().closed.insert(self.folder.clone());
        }
        let data = std::mem::replace(&mut self.data, Data::None);
        let mut bytes = match content {
            Ok(bytes) => bytes,
            Err(reply) => {
                say(wire, &reply).await?;
                return Ok(true);
            }
        };
        if self.device.acceptor.is_some() && !self.private {
            say(
                wire,
                "521 Data connection cannot be opened with this PROT setting.",
            )
            .await?;
            return Ok(true);
        }
        say(wire, "150 Opening data connection.").await?;
        let stream = match data {
            Data::None => {
                say(wire, "425 Can't open data connection.").await?;
                return Ok(true);
            }
            Data::Passive(listener) => listener.accept().await?.0,
            Data::Active(address) => TcpStream::connect(address).await?,
        };
        let mut out: Wire = match &self.device.acceptor {
            Some(acceptor) => Box::new(acceptor.accept(stream).await?),
            None => Box::new(stream),
        };
        if is_file && matches!(trouble, Trouble::Broken | Trouble::Cut | Trouble::Short) {
            bytes.truncate(bytes.len() / 2);
        }
        let drip = {
            let state = self.device.state();
            let place = match is_file {
                true => self.full(argument),
                false => self.folder.clone(),
            };
            state.dripping.get(&place).copied()
        };
        let sent = match drip {
            None => out.write_all(&bytes).await,
            Some(drip) => drop_by_drop(&mut out, &bytes, drip).await,
        };
        if drip.is_some() && sent.is_err() {
            if self.device.state().takes_offence {
                return Ok(false);
            }
            say(wire, "426 Connection closed; transfer aborted.").await?;
            return Ok(true);
        }
        sent?;
        out.shutdown().await?;
        drop(out);
        match trouble {
            Trouble::Cut if is_file => return Ok(false),
            Trouble::Broken if is_file => {
                say(wire, "426 Connection closed; transfer aborted.").await?
            }
            _ => say(wire, "226 Transfer complete.").await?,
        }
        Ok(true)
    }

    fn list(&self, verb: &str, argument: &str) -> Result<Vec<u8>, String> {
        let mut state = self.device.state();
        if argument.starts_with('-') && state.model == Model::Got2000 {
            return Err(format!("501 {verb}: Options not supported"));
        }
        let folder = match argument {
            "" => self.folder.clone(),
            path => self.full(path),
        };
        if state.closed.contains(&folder) || !state.is_folder(&folder) {
            return Err(format!("550 {folder}:No such file or directory."));
        }
        let text = match verb {
            "LIST" => state.list(&folder),
            _ => {
                let names = state.children(&folder).into_keys();
                names.map(|name| format!("{name}\r\n")).collect()
            }
        };
        state.move_on(&folder);
        Ok(text.into_bytes())
    }

    fn read(&self, name: &str) -> Result<Vec<u8>, String> {
        let path = self.full(name);
        let state: &State = &self.device.state();
        let missing = || match state.model {
            // The error table of its manual gives 530 for this, long after the sign-in.
            Model::Got2000 => format!("530 {name}:No such file or directory."),
            _ => format!("550 {name}: No such file or permission denied."),
        };
        if !self.reading {
            return Err("530 Not possible in this mode.".into());
        }
        let file = state
            .files
            .get(&path)
            .filter(|_| !state.closed.contains(&path));
        let SimFile { bytes, .. } = file.ok_or_else(missing)?;
        Ok(match self.binary {
            true => bytes.clone(),
            // Text mode puts a CR in front of every LF, which ruins a binary file.
            false => bytes
                .iter()
                .flat_map(|b| {
                    if *b == b'\n' {
                        vec![b'\r', b'\n']
                    } else {
                        vec![*b]
                    }
                })
                .collect(),
        })
    }

    /// Resolves `..` like a real server, so that a driver cannot rely on being kept inside.
    fn full(&self, path: &str) -> String {
        let is_absolute = path.starts_with('/') || path.get(1..2) == Some(":");
        let joined = match is_absolute {
            true => path.to_owned(),
            false => format!("{}/{path}", self.folder),
        };
        let mut parts: Vec<&str> = Vec::new();
        for part in joined.split('/').filter(|p| !p.is_empty() && *p != ".") {
            match part {
                ".." => {
                    parts.pop();
                }
                part => parts.push(part),
            }
        }
        match parts.as_slice() {
            [drive] if drive.ends_with(':') => format!("{drive}/"),
            [drive, ..] if drive.ends_with(':') => parts.join("/"),
            _ => format!("/{}", parts.join("/")),
        }
    }
}

async fn drop_by_drop(out: &mut Wire, bytes: &[u8], drip: Drip) -> io::Result<()> {
    let (first, rest) = bytes.split_at(drip.at_once.min(bytes.len()));
    out.write_all(first).await?;
    for part in rest.chunks(drip.part.max(1)) {
        out.write_all(part).await?;
        out.flush().await?;
        tokio::time::sleep(drip.pause).await;
    }
    Ok(())
}

fn address(text: &str) -> Option<SocketAddr> {
    let n: Vec<u8> = text
        .split(',')
        .map(|n| n.parse().ok())
        .collect::<Option<_>>()?;
    match n[..] {
        [a, b, c, d, high, low] => Some(([a, b, c, d], u16::from_be_bytes([high, low])).into()),
        _ => None,
    }
}
