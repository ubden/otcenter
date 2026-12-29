use std::{io, time::Duration};

use tokio::{
    io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, split},
    time::{Instant, sleep_until, timeout},
};

use crate::{Filter, Recorder, ScreenInfo};

#[derive(Debug, Clone, Copy)]
pub struct Session {
    /// Keys and touches reach the panel.
    pub control: bool,
    /// A controller who does nothing for this long loses the session.
    pub idle: Duration,
}

/// Why a session ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    Browser,
    Panel,
    Idle,
    /// Somebody else, a logout or the server ended it.
    Stopped,
    /// The browser sent something that is not allowed.
    Misuse(&'static str),
}

/// The server side of the handshake towards the browser. It asks for no password,
/// because the web session has already been checked.
pub async fn greet<B: AsyncRead + AsyncWrite + Unpin>(
    browser: &mut B,
    info: &ScreenInfo,
) -> io::Result<()> {
    let refuse = |what| Err(io::Error::new(io::ErrorKind::InvalidData, what));
    browser.write_all(b"RFB 003.008\n").await?;
    let mut hello = [0; 12];
    browser.read_exact(&mut hello).await?;
    if &hello != b"RFB 003.008\n" {
        return refuse("unexpected version");
    }
    browser.write_all(&[1, 1]).await?;
    if browser.read_u8().await? != 1 {
        return refuse("unexpected security type");
    }
    browser.write_u32(0).await?;
    browser.read_u8().await?;
    browser.write_all(&info.server_init()).await?;
    browser.flush().await
}

/// Carries a session until one side leaves or `stop` finishes.
pub async fn relay<B, P>(
    browser: B,
    panel: P,
    session: Session,
    mut recorder: Option<&mut Recorder>,
    stop: impl Future<Output = ()>,
) -> End
where
    B: AsyncRead + AsyncWrite,
    P: AsyncRead + AsyncWrite,
{
    let (mut from_browser, mut to_browser) = split(browser);
    let (mut from_panel, mut to_panel) = split(panel);
    let mut filter = Filter::new(session.control);
    // Half a message on the wire would make the panel misread whatever follows it.
    let mut writing = false;
    let up = async {
        let mut buf = [0; 4096];
        let mut last_input = Instant::now();
        loop {
            let n = tokio::select! {
                n = from_browser.read(&mut buf) => match n {
                    Ok(0) | Err(_) => return End::Browser,
                    Ok(n) => n,
                },
                _ = sleep_until(last_input + session.idle), if session.control => return End::Idle,
            };
            let passed = match filter.push(&buf[..n]) {
                Ok(p) => p,
                Err(what) => return End::Misuse(what),
            };
            if passed.input {
                last_input = Instant::now();
            }
            if passed.bytes.is_empty() {
                continue;
            }
            writing = true;
            if to_panel.write_all(&passed.bytes).await.is_err() {
                return End::Panel;
            }
            writing = false;
        }
    };
    let down = async {
        let mut buf = vec![0; 64 * 1024];
        loop {
            let n = match from_panel.read(&mut buf).await {
                Ok(0) | Err(_) => return End::Panel,
                Ok(n) => n,
            };
            if let Some(r) = recorder.as_mut() {
                r.write(&buf[..n]).await;
            }
            if to_browser.write_all(&buf[..n]).await.is_err() {
                return End::Browser;
            }
        }
    };
    let end = tokio::select! {
        _ = stop => End::Stopped,
        end = up => end,
        end = down => end,
    };
    let held = filter.release();
    let _ = timeout(Duration::from_secs(2), async {
        if !writing && !held.is_empty() {
            to_panel.write_all(&held).await?;
        }
        to_panel.shutdown().await
    })
    .await;
    end
}
