//! Keeps what a panel showed during a session, exactly as it was sent, and plays it back.
//!
//! Layout: the format line, the length of a JSON head, the head, then for every piece the
//! milliseconds since the start, its length and its bytes. Keys and touches are not stored.

use std::{io, path::Path, time::Duration};

use serde::{Deserialize, Serialize};
use tokio::{
    fs::File,
    io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, BufReader, BufWriter, split},
    time::{Instant, sleep},
};

use crate::{End, ScreenInfo, greet};

pub const RECORDING_FORMAT: &[u8; 8] = b"OTCVNC1\n";
/// A forgotten session must not fill the disk.
const SIZE_LIMIT: u64 = 1024 * 1024 * 1024;
/// Nobody wants to watch a screen on which nothing happens.
const LONGEST_PAUSE: Duration = Duration::from_secs(2);

#[derive(Serialize, Deserialize)]
struct Head {
    width: u16,
    height: u16,
    pixel_format: [u8; 16],
    name: String,
}

pub struct Recorder {
    file: BufWriter<File>,
    started: Instant,
    size: u64,
    complete: bool,
}

impl Recorder {
    pub async fn create(path: &Path, info: &ScreenInfo) -> io::Result<Self> {
        let head = serde_json::to_vec(&Head {
            width: info.width,
            height: info.height,
            pixel_format: info.pixel_format,
            name: info.name.clone(),
        })?;
        let mut file = BufWriter::new(File::create_new(path).await?);
        file.write_all(RECORDING_FORMAT).await?;
        file.write_u32(head.len() as u32).await?;
        file.write_all(&head).await?;
        Ok(Self {
            file,
            started: Instant::now(),
            size: 12 + head.len() as u64,
            complete: true,
        })
    }

    /// Never fails: a full disk ends the recording, not the work on the panel.
    pub async fn write(&mut self, data: &[u8]) {
        if !self.complete {
            return;
        }
        let at = u32::try_from(self.started.elapsed().as_millis()).unwrap_or(u32::MAX);
        let stored = async {
            self.file.write_u32(at).await?;
            self.file.write_u32(data.len() as u32).await?;
            self.file.write_all(data).await
        }
        .await;
        self.size += 8 + data.len() as u64;
        self.complete = stored.is_ok() && self.size < SIZE_LIMIT;
    }

    /// Size of the file, and whether it covers the whole session.
    pub async fn finish(mut self) -> (u64, bool) {
        let flushed = self.file.flush().await.is_ok();
        (self.size, self.complete && flushed)
    }
}

/// Plays a recording to a browser, which draws it like a live panel.
pub async fn replay<B: AsyncRead + AsyncWrite + Unpin>(
    mut browser: B,
    path: &Path,
    speed: f32,
) -> io::Result<End> {
    let damaged = || io::Error::new(io::ErrorKind::InvalidData, "not a recording");
    let mut file = BufReader::new(File::open(path).await?);
    let mut format = [0; 8];
    file.read_exact(&mut format).await?;
    let head_len = file.read_u32().await?;
    if &format != RECORDING_FORMAT || head_len > 64 * 1024 {
        return Err(damaged());
    }
    let mut head = vec![0; head_len as usize];
    file.read_exact(&mut head).await?;
    let head: Head = serde_json::from_slice(&head).map_err(|_| damaged())?;
    let info = ScreenInfo {
        width: head.width,
        height: head.height,
        pixel_format: head.pixel_format,
        name: head.name,
        open: false,
    };
    greet(&mut browser, &info).await?;

    let (mut from_browser, mut to_browser) = split(browser);
    let ignore = async {
        let mut buf = [0; 1024];
        while from_browser.read(&mut buf).await.is_ok_and(|n| n > 0) {}
        Ok(End::Browser)
    };
    let play = async {
        let mut before: u32 = 0;
        let mut piece = vec![];
        loop {
            let at = file.read_u32().await?;
            let len = file.read_u32().await?;
            if len > 64 * 1024 * 1024 {
                return Err(damaged());
            }
            piece.resize(len as usize, 0);
            file.read_exact(&mut piece).await?;
            let pause = Duration::from_millis(u64::from(at.saturating_sub(before)));
            before = at;
            sleep(pause.min(LONGEST_PAUSE).div_f32(speed.clamp(0.25, 16.0))).await;
            if to_browser.write_all(&piece).await.is_err() {
                return Ok(End::Browser);
            }
        }
    };
    tokio::select! {
        end = ignore => end,
        end = play => match end {
            // The end of the file; a recording that was cut off is shown as far as it goes.
            Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => Ok(End::Panel),
            end => end,
        },
    }
}
