//! Opens the screen of a panel, or finds out why that does not work.

use std::{io, time::Duration};

use otc_core::{Condition, Endpoint};
use otc_store::{Device, ScreenCheck, ScreenFinding, ScreenSettings, now_ms, statuses};
use otc_vnc::{ScreenInfo, Target, VncError};
use tokio::{io::AsyncReadExt, net::TcpStream, time::timeout};

use crate::App;

const VNC_PORT: u16 = 5900;

/// Logs in at the panel. A failure carries what the user can do something about: a panel
/// that is switched off looks different from one whose VNC server is switched off.
pub async fn reach(
    app: &App,
    d: &Device,
    s: &ScreenSettings,
    control: bool,
) -> Result<(TcpStream, ScreenInfo, ScreenCheck), ScreenCheck> {
    let port = s.port.unwrap_or(VNC_PORT);
    let found = |finding, detail: String, port| ScreenCheck {
        at: now_ms(),
        finding,
        detail,
        port,
    };
    let host = if s.host.is_empty() { &d.host } else { &s.host };
    if host.is_empty() {
        return Err(found(ScreenFinding::NoAddress, String::new(), port));
    }
    // One password is enough for panels that know only one.
    let secret = if control {
        s.control_secret.as_ref().or(s.view_secret.as_ref())
    } else {
        s.view_secret.as_ref().or(s.control_secret.as_ref())
    };
    let password = match secret.cloned() {
        None => None,
        Some(id) => {
            let vault = app.vault.clone();
            match app.db.run(move |c| vault.get(c, &id)).await {
                Ok(p) => Some(p),
                Err(e) => {
                    return Err(found(ScreenFinding::PasswordNeeded, e.to_string(), port));
                }
            }
        }
    };
    let target = Target {
        host: host.clone(),
        port,
        password,
        timeout: Duration::from_secs(6),
    };
    let error = match otc_vnc::connect(&target).await {
        Ok((stream, info)) => {
            let finding = if info.open {
                ScreenFinding::Open
            } else {
                ScreenFinding::Ready
            };
            let detail = format!("{} x {} {}", info.width, info.height, info.name);
            return Ok((stream, info, found(finding, detail, port)));
        }
        Err(e) => e,
    };
    let detail = error.to_string();
    let finding = match error {
        VncError::Unreachable(e) => {
            let refused = e.kind() == io::ErrorKind::ConnectionRefused;
            if !refused && !answers(app, d, host).await {
                return Err(found(ScreenFinding::Offline, detail, port));
            }
            if let Some(other) = other_port(host, port).await {
                return Err(found(ScreenFinding::OtherPort, detail, other));
            }
            if refused {
                ScreenFinding::Off
            } else {
                ScreenFinding::Blocked
            }
        }
        VncError::Timeout => ScreenFinding::Silent,
        VncError::NotVnc(_) => ScreenFinding::NotVnc,
        VncError::PasswordNeeded => ScreenFinding::PasswordNeeded,
        VncError::WrongPassword => ScreenFinding::WrongPassword,
        VncError::Security(_) => ScreenFinding::Encrypted,
        VncError::Closed | VncError::Refused(_) => ScreenFinding::Refused,
    };
    Err(found(finding, detail, port))
}

/// Whether the device is there at all.
async fn answers(app: &App, d: &Device, host: &str) -> bool {
    let mut ep = Endpoint::new(host);
    ep.timeout = Duration::from_secs(1);
    if otc_drivers::ping::ping(&ep).await.is_ok() {
        return true;
    }
    // Some devices ignore a ping although monitoring reaches them.
    host == d.host
        && app.db.run(|c| statuses(c)).await.is_ok_and(|list| {
            list.iter().any(|s| {
                s.device_id == d.id
                    && !matches!(s.condition, Condition::Offline | Condition::Unknown)
                    && now_ms() - s.checked_at < 120_000
            })
        })
}

/// A VNC server on one of the ports next to the usual one.
async fn other_port(host: &str, tried: u16) -> Option<u16> {
    let look = |port: u16| async move {
        if port == tried {
            return None;
        }
        let greeting = async {
            let mut s = TcpStream::connect((host, port)).await?;
            let mut hello = [0; 4];
            s.read_exact(&mut hello).await?;
            io::Result::Ok(hello)
        };
        match timeout(Duration::from_millis(1200), greeting).await {
            Ok(Ok(hello)) if &hello == b"RFB " => Some(port),
            _ => None,
        }
    };
    let (a, b, c) = tokio::join!(look(VNC_PORT), look(VNC_PORT + 1), look(VNC_PORT + 2));
    a.or(b).or(c)
}
