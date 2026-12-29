use std::{path::Path, sync::Arc, time::Duration};

use otc_core::{
    bridge::{COMPUTER_HEADER, Delivery, Pairing, Report, VERSION_HEADER, Work},
    sha256_hex,
};
use reqwest::{Body, Method, RequestBuilder, Response, header::HeaderMap};
use rustls::{
    ClientConfig, DigitallySignedStruct, SignatureScheme,
    client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier},
    crypto::{CryptoProvider, ring, verify_tls12_signature, verify_tls13_signature},
    pki_types::{CertificateDer, ServerName, UnixTime},
};
use tokio_util::io::ReaderStream;

use crate::Result;

/// Trusts exactly one certificate: the one whose fingerprint came with the pairing code.
#[derive(Debug)]
struct Pinned {
    fingerprint: String,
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
    ) -> std::result::Result<ServerCertVerified, rustls::Error> {
        if sha256_hex(cert).eq_ignore_ascii_case(&self.fingerprint) {
            Ok(ServerCertVerified::assertion())
        } else {
            Err(rustls::Error::General(
                "the server has another certificate than the paired one".into(),
            ))
        }
    }

    // The signature proves that the server also holds the private key of the certificate.
    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> std::result::Result<HandshakeSignatureValid, rustls::Error> {
        let known = &self.provider.signature_verification_algorithms;
        verify_tls12_signature(message, cert, dss, known)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> std::result::Result<HandshakeSignatureValid, rustls::Error> {
        let known = &self.provider.signature_verification_algorithms;
        verify_tls13_signature(message, cert, dss, known)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.provider
            .signature_verification_algorithms
            .supported_schemes()
    }
}

/// Speaks to the paired server.
pub struct Client {
    http: reqwest::Client,
    urls: Vec<String>,
    key: String,
    /// The address that answered last.
    current: usize,
}

impl Client {
    pub fn new(pairing: &Pairing) -> Result<Self> {
        // The key must never travel unencrypted.
        if pairing.urls.is_empty() || pairing.urls.iter().any(|u| !u.starts_with("https://")) {
            return Err("the pairing code contains no encrypted address".into());
        }
        // The recommended provider needs CMake and NASM to build; this one does not.
        #[allow(deprecated)]
        let provider = Arc::new(ring::default_provider());
        let tls = ClientConfig::builder_with_provider(provider.clone())
            .with_safe_default_protocol_versions()?
            .dangerous()
            .with_custom_certificate_verifier(Arc::new(Pinned {
                fingerprint: pairing.fingerprint.clone(),
                provider,
            }))
            .with_no_client_auth();
        let mut headers = HeaderMap::new();
        headers.insert("x-otc", "1".parse()?);
        headers.insert(VERSION_HEADER, env!("CARGO_PKG_VERSION").parse()?);
        let name: String = computer().chars().filter(char::is_ascii).collect();
        headers.insert(COMPUTER_HEADER, name.parse()?);
        let http = reqwest::Client::builder()
            .tls_backend_preconfigured(tls)
            .default_headers(headers)
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .connect_timeout(Duration::from_secs(5))
            .read_timeout(Duration::from_secs(120))
            .build()?;
        Ok(Self {
            http,
            urls: pairing.urls.clone(),
            key: pairing.key.clone(),
            current: 0,
        })
    }

    fn request(&self, method: Method, path: &str) -> RequestBuilder {
        let url = format!("{}/api/v1/bridge{path}", self.urls[self.current]);
        self.http.request(method, url).bearer_auth(&self.key)
    }

    /// Asks for the folders to watch, at every known address if necessary.
    pub async fn work(&mut self) -> Result<Work> {
        let mut last = None;
        for _ in 0..self.urls.len() {
            match self.request(Method::GET, "/work").send().await {
                Ok(r) => return Ok(accept(r).await?.json().await?),
                Err(e) => last = Some(e),
            }
            self.current = (self.current + 1) % self.urls.len();
        }
        Err(last.map_or("no address".into(), |e| describe(&e).into()))
    }

    pub async fn report(&self, watch: &str, report: &Report) -> Result<()> {
        let path = format!("/watches/{watch}/state");
        accept(
            self.request(Method::POST, &path)
                .json(report)
                .send()
                .await?,
        )
        .await?;
        Ok(())
    }

    /// Which of these files the server does not have yet.
    pub async fn missing(&self, watch: &str, hashes: &[String]) -> Result<Vec<String>> {
        let path = format!("/watches/{watch}/missing");
        let r = self
            .request(Method::POST, &path)
            .json(hashes)
            .send()
            .await?;
        Ok(accept(r).await?.json().await?)
    }

    pub async fn upload(&self, sha256: &str, file: &Path) -> Result<()> {
        let body = Body::wrap_stream(ReaderStream::new(tokio::fs::File::open(file).await?));
        let path = format!("/blobs/{sha256}");
        accept(self.request(Method::PUT, &path).body(body).send().await?).await?;
        Ok(())
    }

    pub async fn deliver(&self, watch: &str, delivery: &Delivery) -> Result<()> {
        let path = format!("/watches/{watch}/version");
        // Reading and comparing a large project takes the server a while.
        let r = self
            .request(Method::POST, &path)
            .json(delivery)
            .send()
            .await?;
        accept(r).await?;
        Ok(())
    }
}

pub fn computer() -> String {
    hostname::get()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// The reason at the bottom of the error, which is the part that helps.
fn describe(e: &dyn std::error::Error) -> String {
    let mut e = e;
    while let Some(inner) = e.source() {
        e = inner;
    }
    e.to_string()
}

async fn accept(r: Response) -> Result<Response> {
    if r.status().is_success() {
        return Ok(r);
    }
    let status = r.status();
    let text = r.text().await.unwrap_or_default();
    let code = serde_json::from_str::<serde_json::Value>(&text)
        .ok()
        .and_then(|v| v["code"].as_str().map(String::from))
        .unwrap_or_default();
    Err(match code.as_str() {
        "unknown_bridge" => "the server does not know this bridge any more, pair it again".into(),
        _ => format!("the server answered {status} {code}").into(),
    })
}
