//! The second connection, over which files and lists arrive.

use std::{
    io::ErrorKind,
    net::{IpAddr, Ipv4Addr},
    time::Duration,
};

use otc_core::{DriverError, DriverResult};
use tokio::{
    io::AsyncReadExt,
    net::{TcpListener, TcpStream},
    time::{Instant, timeout},
};

use super::tls::{Tls, Wire};

/// Ready, but without content before the command for a transfer.
pub enum Data {
    Open(TcpStream),
    Expected(TcpListener),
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

    /// Everything up to the end of the connection.
    pub async fn receive(
        self,
        device: IpAddr,
        tls: Option<&Tls>,
        most: u64,
        limit: Duration,
        until: Instant,
    ) -> DriverResult<Vec<u8>> {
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
        loop {
            let left = until.saturating_duration_since(Instant::now());
            match timeout(limit.min(left), wire.read_buf(&mut bytes)).await {
                Err(_) => return Err(DriverError::Timeout),
                Ok(Ok(0)) => return Ok(bytes),
                // Many servers end the encryption without a farewell. The second reply and
                // the size tell whether something is missing.
                Ok(Err(e)) if tls.is_some() && e.kind() == ErrorKind::UnexpectedEof => {
                    return Ok(bytes);
                }
                Ok(Err(e)) => return Err(e.into()),
                Ok(Ok(_)) if bytes.len() as u64 > most => {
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
