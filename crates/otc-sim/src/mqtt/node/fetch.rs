//! Fetches a program over HTTPS from the one server whose certificate the board knows.

use std::{sync::Arc, time::Duration};

use otc_core::sha256_hex;
use reqwest::{Client, StatusCode, redirect::Policy};
use rustls::{
    CertificateError, ClientConfig, DigitallySignedStruct, SignatureScheme,
    client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier},
    crypto::{CryptoProvider, verify_tls12_signature, verify_tls13_signature},
    pki_types::{CertificateDer, ServerName, UnixTime},
};
use tokio::sync::watch;

/// A download without progress for this long has failed.
const STANDSTILL: Duration = Duration::from_secs(60);

/// The whole file, or the reason of the contract. `got` follows the bytes that have come.
pub(super) async fn fetch(
    url: &str,
    certificate: &str,
    size: u64,
    got: watch::Sender<u64>,
) -> Result<Vec<u8>, &'static str> {
    let lost = |_| "download";
    let client = client(certificate).ok_or("download")?;
    let mut answer = client.get(url).send().await.map_err(lost)?;
    if answer.status() != StatusCode::OK {
        return Err("download");
    }
    let mut file = Vec::new();
    while let Some(part) = answer.chunk().await.map_err(lost)? {
        file.extend_from_slice(&part);
        if file.len() as u64 > size {
            return Err("size");
        }
        got.send_replace(file.len() as u64);
    }
    if (file.len() as u64) < size {
        return Err("size");
    }
    Ok(file)
}

// The recommended provider needs a C tool chain to build; this one does not.
#[allow(deprecated)]
fn client(certificate: &str) -> Option<Client> {
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let verifier = Pinned {
        sha256: certificate.into(),
        provider: provider.clone(),
    };
    let tls = ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .ok()?
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(verifier))
        .with_no_client_auth();
    Client::builder()
        .tls_backend_preconfigured(tls)
        .https_only(true)
        .no_proxy()
        .redirect(Policy::none())
        .connect_timeout(Duration::from_secs(5))
        .read_timeout(STANDSTILL)
        .build()
        .ok()
}

/// Accepts exactly one certificate.
#[derive(Debug)]
struct Pinned {
    sha256: String,
    provider: Arc<CryptoProvider>,
}

impl ServerCertVerifier for Pinned {
    fn verify_server_cert(
        &self,
        cert: &CertificateDer<'_>,
        _: &[CertificateDer<'_>],
        _: &ServerName<'_>,
        _: &[u8],
        _: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        if sha256_hex(cert) == self.sha256 {
            Ok(ServerCertVerified::assertion())
        } else {
            Err(CertificateError::ApplicationVerificationFailure.into())
        }
    }

    // The signature proves that the server also holds the private key of the certificate.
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
