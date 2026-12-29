//! Encryption in front of a simulator, for devices that never speak without it.

use std::{io, net::SocketAddr, sync::Arc};

use rustls::{
    ServerConfig,
    pki_types::{CertificateDer, PrivateKeyDer, pem::PemObject},
};
use tokio::{
    io::copy_bidirectional,
    net::{TcpListener, TcpStream},
    task::{JoinHandle, JoinSet},
};
use tokio_rustls::TlsAcceptor;

/// Takes the encryption off and passes everything on. Stops when it is dropped.
pub struct TlsFront {
    pub addr: SocketAddr,
    task: JoinHandle<()>,
}

impl TlsFront {
    /// `certificate` and `key` are PEM texts; `inner` is where the simulator listens.
    pub async fn start(
        at: SocketAddr,
        inner: SocketAddr,
        certificate: &str,
        key: &str,
    ) -> io::Result<Self> {
        let acceptor = acceptor(certificate, key).map_err(io::Error::other)?;
        let listener = TcpListener::bind(at).await?;
        let addr = listener.local_addr()?;
        let task = tokio::spawn(async move {
            let mut open = JoinSet::new();
            while let Ok((outer, _)) = listener.accept().await {
                let acceptor = acceptor.clone();
                open.spawn(async move {
                    let mut outer = acceptor.accept(outer).await?;
                    let mut inner = TcpStream::connect(inner).await?;
                    copy_bidirectional(&mut outer, &mut inner).await
                });
                while open.try_join_next().is_some() {}
            }
        });
        Ok(Self { addr, task })
    }
}

impl Drop for TlsFront {
    fn drop(&mut self) {
        self.task.abort();
    }
}

// The provider that needs no C tool chain; see `otc_drivers::siemens_web`.
#[allow(deprecated)]
fn acceptor(
    certificate: &str,
    key: &str,
) -> Result<TlsAcceptor, Box<dyn std::error::Error + Send + Sync>> {
    let certificate = CertificateDer::from_pem_slice(certificate.as_bytes())?;
    let key = PrivateKeyDer::from_pem_slice(key.as_bytes())?;
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let config = ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()?
        .with_no_client_auth()
        .with_single_cert(vec![certificate], key)?;
    Ok(TlsAcceptor::from(Arc::new(config)))
}
