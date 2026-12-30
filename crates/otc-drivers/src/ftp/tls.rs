//! Encryption for the control and the data connections (explicit FTPS, RFC 4217).

use std::{
    io,
    net::IpAddr,
    sync::{Arc, Mutex, PoisonError},
    time::Duration,
};

use otc_core::{DriverError, DriverResult, sha256_hex};
// The same crate that the MQTT client uses; it hands it on.
use rumqttc::tokio_rustls::TlsConnector;
use rustls::{
    CertificateError, ClientConfig, DigitallySignedStruct, SignatureScheme,
    client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier},
    crypto::{CryptoProvider, verify_tls12_signature, verify_tls13_signature},
    pki_types::{CertificateDer, ServerName, UnixTime},
};
use tokio::{
    io::{AsyncRead, AsyncReadExt, AsyncWrite},
    time::timeout,
};

pub trait Stream: AsyncRead + AsyncWrite + Send + Unpin {}
impl<T: AsyncRead + AsyncWrite + Send + Unpin> Stream for T {}
pub type Wire = Box<dyn Stream>;

/// 0 at the end of the connection. Many servers end the encryption without a farewell.
pub async fn read(wire: &mut Wire, into: &mut Vec<u8>) -> io::Result<usize> {
    match wire.read_buf(into).await {
        Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => Ok(0),
        read => read,
    }
}

pub struct Tls {
    connector: TlsConnector,
    doorman: Arc<Doorman>,
}

impl Tls {
    pub fn new(pin: Option<String>) -> DriverResult<Self> {
        let provider = provider();
        let doorman = Arc::new(Doorman {
            pin,
            provider: provider.clone(),
            refused: Mutex::default(),
        });
        // One configuration for all connections: some servers accept a data connection only
        // if it continues the session of the control connection.
        let config = ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .map_err(|e| DriverError::Io(e.to_string()))?
            .dangerous()
            .with_custom_certificate_verifier(doorman.clone())
            .with_no_client_auth();
        Ok(Self {
            connector: Arc::new(config).into(),
            doorman,
        })
    }

    pub async fn wrap(&self, wire: Wire, device: IpAddr, limit: Duration) -> DriverResult<Wire> {
        let name = ServerName::IpAddress(device.into());
        match timeout(limit, self.connector.connect(name, wire)).await {
            Err(_) => Err(DriverError::Timeout),
            Ok(Ok(stream)) => Ok(Box::new(stream)),
            Ok(Err(e)) => Err(match self.doorman.take_refused() {
                Some(sha256) => DriverError::Precondition(format!(
                    "the certificate of the device is not known here or was renewed. Its SHA-256 \
                     is {sha256}. Compare it with the certificate in the vendor software before \
                     you enter it; if it differs, somebody may sit in between"
                )),
                None => DriverError::protocol(format!("no encrypted connection: {e}")),
            }),
        }
    }
}

/// The provider that needs no C tool chain. rustls marks it as deprecated because it lacks
/// post-quantum algorithms.
#[allow(deprecated)]
fn provider() -> Arc<CryptoProvider> {
    Arc::new(rustls::crypto::ring::default_provider())
}

/// Lets in the one certificate that a person entered. A controller signs its own, so the
/// first contact ends here, before a name or a password is sent.
#[derive(Debug)]
struct Doorman {
    pin: Option<String>,
    provider: Arc<CryptoProvider>,
    refused: Mutex<Option<String>>,
}

impl Doorman {
    fn take_refused(&self) -> Option<String> {
        let mut refused = self.refused.lock().unwrap_or_else(PoisonError::into_inner);
        refused.take()
    }
}

impl ServerCertVerifier for Doorman {
    fn verify_server_cert(
        &self,
        cert: &CertificateDer<'_>,
        _: &[CertificateDer<'_>],
        _: &ServerName<'_>,
        _: &[u8],
        _: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        let sha256 = sha256_hex(cert);
        if self.pin.as_ref() == Some(&sha256) {
            return Ok(ServerCertVerified::assertion());
        }
        *self.refused.lock().unwrap_or_else(PoisonError::into_inner) = Some(sha256);
        Err(CertificateError::ApplicationVerificationFailure.into())
    }

    // The signature proves that the device also holds the private key of the certificate.
    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        let known = &self.provider.signature_verification_algorithms;
        verify_tls12_signature(message, cert, dss, known)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        let known = &self.provider.signature_verification_algorithms;
        verify_tls13_signature(message, cert, dss, known)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.provider
            .signature_verification_algorithms
            .supported_schemes()
    }
}
