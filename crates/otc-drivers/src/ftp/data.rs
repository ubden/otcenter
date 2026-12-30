//! The second connection, over which files and lists arrive.

use std::{
    net::{IpAddr, Ipv4Addr},
    time::Duration,
};

use otc_core::{DriverError, DriverResult};
use tokio::{
    net::{TcpListener, TcpStream},
    time::{Instant, timeout},
};

use super::tls::{Tls, Wire, read};

/// Bytes in a millisecond, about 1 KB in a second. Even an old panel is a hundred times faster.
const SLOWEST: u128 = 1;

/// Ready, but without content before the command for a transfer.
pub enum Data {
    Open(TcpStream),
    Expected(TcpListener),
}

/// Where a transfer ends, if it does not end by itself.
pub struct Bounds {
    pub most: u64,
    /// The longest silence between two parts.
    pub pause: Duration,
    pub until: Instant,
    /// How long it may stay below [`SLOWEST`]. `None`: as long as it likes.
    pub patience: Option<Duration>,
}

/// What became of a transfer.
pub enum Received {
    Whole(Vec<u8>),
    /// Given up, because it came far too slowly.
    Slow,
    /// Given up, because the time was over.
    Late,
}

impl Data {
    pub async fn call(device: IpAddr, port: u16, limit: Duration) -> DriverResult<Self> {
        match timeout(limit, TcpStream::connect((device, port))).await {
            Ok(Ok(stream)) => Ok(Self::Open(stream)),
            _ => Err(DriverError::Io(format!(
                "no connection to port {port} of the device, where it offers the files; a \
                 firewall may be in between"
            ))),
        }
    }

    /// Also returns the argument for `PORT`.
    pub async fn expect(own: Ipv4Addr) -> DriverResult<(Self, String)> {
        let listener = TcpListener::bind((own, 0)).await?;
        let [high, low] = listener.local_addr()?.port().to_be_bytes();
        let own = own.to_string().replace('.', ",");
        Ok((Self::Expected(listener), format!("{own},{high},{low}")))
    }

    /// Everything up to the end of the connection. Giving up closes it.
    pub async fn receive(
        self,
        device: IpAddr,
        tls: Option<&Tls>,
        bounds: Bounds,
    ) -> DriverResult<Received> {
        let limit = bounds.pause;
        let stream = match self {
            Self::Open(stream) => stream,
            Self::Expected(listener) => timeout(limit, called_by(device, &listener))
                .await
                .map_err(|_| DriverError::Io("the device did not call back".into()))??,
        };
        let mut wire: Wire = Box::new(stream);
        if let Some(tls) = tls {
            wire = tls.wrap(wire, device, limit).await?;
        }
        let mut bytes = Vec::new();
        // Looked at piece by piece: a file can begin fast and then hardly go on.
        let mut piece = (Instant::now(), 0);
        loop {
            let now = Instant::now();
            if let Some(patience) = bounds.patience
                && now - piece.0 >= patience
            {
                if ((bytes.len() - piece.1) as u128) < patience.as_millis() * SLOWEST {
                    return Ok(Received::Slow);
                }
                piece = (now, bytes.len());
            }
            let left = bounds.until.saturating_duration_since(now);
            if left.is_zero() {
                return Ok(Received::Late);
            }
            match timeout(limit.min(left), read(&mut wire, &mut bytes)).await {
                Err(_) if left <= limit => return Ok(Received::Late),
                Err(_) => return Err(DriverError::Timeout),
                // The second reply and the size tell whether something is missing.
                Ok(Ok(0)) => return Ok(Received::Whole(bytes)),
                Ok(Err(e)) => return Err(e.into()),
                Ok(Ok(_)) if bytes.len() as u64 > bounds.most => {
                    return Err(DriverError::Precondition(
                        "the device sends more than a backup can hold".into(),
                    ));
                }
                Ok(Ok(_)) => {}
            }
        }
    }
}

/// Anybody could call here; only the device may bring a file.
async fn called_by(device: IpAddr, listener: &TcpListener) -> std::io::Result<TcpStream> {
    loop {
        let (stream, from) = listener.accept().await?;
        if from.ip() == device {
            return Ok(stream);
        }
    }
}
