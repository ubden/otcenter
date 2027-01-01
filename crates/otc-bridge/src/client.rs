use std::{fs::File, path::Path, sync::Arc, time::Duration};

use otc_core::{
    bridge::{
        COMPUTER_HEADER, Delivery, Pairing, Report, RunEnd, RunStep, Stored, ToolOffer,
        VERSION_HEADER, Work,
    },
    sha256_hex, sha256_of,
};
use reqwest::{Body, Method, RequestBuilder, Response, header::HeaderMap};
use rustls::{
    ClientConfig, DigitallySignedStruct, SignatureScheme,
    client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier},
    crypto::{CryptoProvider, ring, verify_tls12_signature, verify_tls13_signature},
    pki_types::{CertificateDer, ServerName, UnixTime},
};
use tokio::io::AsyncWriteExt;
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
#[derive(Clone)]
pub struct Client {
    http: reqwest::Client,
    /// For files. The limit of the other one counts from the first byte that is sent, so a
    /// large file would never arrive.
    patient: reqwest::Client,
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
        let builder = || {
            reqwest::Client::builder()
                .tls_backend_preconfigured(tls.clone())
                .default_headers(headers.clone())
                .no_proxy()
                .redirect(reqwest::redirect::Policy::none())
                .connect_timeout(Duration::from_secs(5))
                .tcp_keepalive(Duration::from_secs(30))
        };
        Ok(Self {
            http: builder().read_timeout(Duration::from_secs(120)).build()?,
            patient: builder().build()?,
            urls: pairing.urls.clone(),
            key: pairing.key.clone(),
            current: 0,
        })
    }

    fn request(&self, method: Method, path: &str) -> RequestBuilder {
        self.request_by(&self.http, method, path)
    }

    fn request_by(&self, http: &reqwest::Client, method: Method, path: &str) -> RequestBuilder {
        let url = format!("{}/api/v1/bridge{path}", self.urls[self.current]);
        http.request(method, url).bearer_auth(&self.key)
    }

    /// Asks for the folders to watch and for a program to start.
    pub async fn work(&mut self) -> Result<Work> {
        self.ask("/work").await
    }

    /// Whether the server knows this computer. A program that waits stays for the bridge that
    /// carries it out.
    pub async fn look(&mut self) -> Result<Work> {
        self.ask("/work?look=true").await
    }

    /// Asks at every known address if necessary.
    async fn ask(&mut self, path: &str) -> Result<Work> {
        let mut last = None;
        for _ in 0..self.urls.len() {
            match self.request(Method::GET, path).send().await {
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

    /// Tells which programs may be asked for. A server that does not know them never asks.
    pub async fn offer(&self, tools: &[ToolOffer]) -> Result<()> {
        let r = self.request(Method::PUT, "/tools").json(tools).send();
        let r = r.await?;
        if !matches!(r.status().as_u16(), 404 | 405) {
            accept(r).await?;
        }
        Ok(())
    }

    /// Returns whether the server still waits for this run.
    pub async fn step(&self, run: &str, step: &RunStep) -> Result<bool> {
        let path = format!("/runs/{run}/step");
        let r = self.request(Method::POST, &path).json(step).send().await?;
        if r.status().as_u16() == 404 {
            return Ok(false);
        }
        accept(r).await?;
        Ok(true)
    }

    /// Fetches a file that belongs to this run and checks that it is the right one.
    pub async fn fetch(&self, run: &str, sha256: &str, to: &Path) -> Result<()> {
        let path = format!("/runs/{run}/files/{sha256}");
        let mut r = accept(self.request(Method::GET, &path).send().await?).await?;
        let mut file = tokio::fs::File::create(to).await?;
        while let Some(part) = r.chunk().await? {
            file.write_all(&part).await?;
        }
        file.flush().await?;
        let file = to.to_path_buf();
        let is = tokio::task::spawn_blocking(move || sha256_of(File::open(file)?)).await??;
        match is.eq_ignore_ascii_case(sha256) {
            true => Ok(()),
            false => Err("a file arrived damaged".into()),
        }
    }

    pub async fn end(&self, run: &str, end: &RunEnd) -> Result<()> {
        let path = format!("/runs/{run}/end");
        accept(self.request(Method::POST, &path).json(end).send().await?).await?;
        Ok(())
    }

    /// Which of these files the server does not have yet. `of` is `watches/…` or `runs/…`.
    pub async fn missing(&self, of: &str, hashes: &[String]) -> Result<Vec<String>> {
        let path = format!("/{of}/missing");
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
        let r = self.request_by(&self.patient, Method::PUT, &path);
        accept(r.body(body).send().await?).await?;
        Ok(())
    }

    /// Sends the image that a run has made. Hours of work must not be lost because the network
    /// was away for a moment.
    pub async fn image(&self, run: &str, image: &Stored, file: &Path) -> Result<()> {
        const ATTEMPTS: u32 = 5;
        let path = format!("/runs/{run}/image");
        let name = image.path.rsplit('/').next().unwrap_or_default();
        let about = [
            ("name", name),
            ("sha256", &image.sha256),
            ("size", &image.size.to_string()),
        ];
        let mut attempt = 1;
        loop {
            let data = ReaderStream::with_capacity(tokio::fs::File::open(file).await?, 256 << 10);
            let r = self.request_by(&self.patient, Method::PUT, &path);
            let sent = r.query(&about).body(Body::wrap_stream(data)).send().await;
            match sent {
                Err(e) if attempt < ATTEMPTS => tracing::warn!("{}", describe(&e)),
                // Something between here and the server, or the server while it starts again.
                Ok(r) if matches!(r.status().as_u16(), 502..=504) && attempt < ATTEMPTS => {}
                sent => {
                    accept(sent.map_err(|e| describe(&e))?).await?;
                    return Ok(());
                }
            }
            tokio::time::sleep(Duration::from_secs(5) * attempt).await;
            attempt += 1;
        }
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
