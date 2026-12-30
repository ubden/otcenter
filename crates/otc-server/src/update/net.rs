//! The way to the releases: only to GitHub, only encrypted, and never more than expected.

use std::{error::Error, io, sync::Arc, time::Duration};

use axum::body::Bytes;
use reqwest::{Client, Response, StatusCode, Url, header, redirect::Policy};
use rustls::ClientConfig;
use tokio::time::timeout;

use super::trouble::Trouble;

const CONNECT: Duration = Duration::from_secs(15);
const DETOURS: usize = 5;
/// A small answer may take this many times as long as the other side may say nothing.
const PATIENCE: u32 = 4;

pub struct Net {
    http: Client,
    api: Url,
    silence: Duration,
}

pub struct Answer {
    pub status: StatusCode,
    pub etag: Option<String>,
    pub body: Vec<u8>,
}

impl Net {
    /// `api` is another address only in tests.
    pub fn new(api: &str, version: &str, silence: Duration) -> Result<Self, Trouble> {
        let own = |e: &dyn Error| Trouble::new(Trouble::INTERNAL, e.to_string());
        let api = Url::parse(api).map_err(|e| own(&e))?;
        let from = api.clone();
        let detours = Policy::custom(move |next| {
            if next.previous().len() > DETOURS {
                next.error("too many detours")
            } else if is_known(next.url(), &from) {
                next.follow()
            } else {
                next.error("a detour to a foreign address")
            }
        });
        let http = Client::builder()
            .tls_backend_preconfigured(tls().map_err(|e| own(&e))?)
            .user_agent(format!("OTCenter/{version}"))
            .redirect(detours)
            .connect_timeout(CONNECT)
            .read_timeout(silence)
            // The next request comes tomorrow.
            .pool_max_idle_per_host(0)
            .no_gzip()
            .no_brotli()
            .no_zstd()
            .no_deflate()
            .build()
            .map_err(|e| own(&e))?;
        Ok(Self { http, api, silence })
    }

    pub fn api(&self, path: &str) -> Result<Url, Trouble> {
        let url = self.api.join(path);
        url.map_err(|e| Trouble::new(Trouble::INTERNAL, e.to_string()))
    }

    /// The address of a file, when it lies where releases lie.
    pub fn file(&self, url: &str) -> Result<Url, Trouble> {
        let known = Url::parse(url).ok().filter(|url| is_known(url, &self.api));
        known.ok_or_else(|| Trouble::new(Trouble::RELEASE, "a file lies at a foreign address"))
    }

    /// An answer that has to fit into memory.
    pub async fn small(
        &self,
        url: Url,
        accept: &str,
        etag: Option<&str>,
        most: usize,
    ) -> Result<Answer, Trouble> {
        let mut request = self.http.get(url).header(header::ACCEPT, accept);
        if let Some(etag) = etag {
            request = request.header(header::IF_NONE_MATCH, etag);
        }
        let whole = async {
            let mut response = request.send().await.map_err(trouble)?;
            let etag = response.headers().get(header::ETAG);
            let etag = etag.and_then(|v| v.to_str().ok()).filter(|t| t.len() < 200);
            let (status, etag) = (response.status(), etag.map(Into::into));
            let mut body = vec![];
            while let Some(piece) = next(&mut response).await? {
                if body.len() + piece.len() > most {
                    return Err(Trouble::new(Trouble::ANSWER, "the answer is too long"));
                }
                body.extend_from_slice(&piece);
            }
            Ok(Answer { status, etag, body })
        };
        let silent = |_| Trouble::new(Trouble::UNREACHABLE, "no whole answer in time");
        timeout(self.silence * PATIENCE, whole)
            .await
            .map_err(silent)?
    }

    /// A large file, to be read with [`next`].
    pub async fn large(&self, url: Url) -> Result<Response, Trouble> {
        let response = self.http.get(url).send().await.map_err(trouble)?;
        match response.status() {
            StatusCode::OK => Ok(response),
            status => Err(odd(status)),
        }
    }
}

pub async fn next(response: &mut Response) -> Result<Option<Bytes>, Trouble> {
    response.chunk().await.map_err(trouble)
}

/// For a status that nobody expects here.
pub fn odd(status: StatusCode) -> Trouble {
    let code = match status {
        StatusCode::FORBIDDEN | StatusCode::TOO_MANY_REQUESTS => Trouble::LIMIT,
        s if s.is_server_error() => Trouble::UNREACHABLE,
        _ => Trouble::ANSWER,
    };
    Trouble::new(code, format!("status {status}"))
}

/// GitHub and the places from which it hands out files. What was asked first is known as well.
fn is_known(url: &Url, api: &Url) -> bool {
    let is_github = |host: &str| {
        ["github.com", "githubusercontent.com"]
            .iter()
            .filter_map(|known| host.strip_suffix(known))
            .any(|before| before.is_empty() || before.ends_with('.'))
    };
    url.origin() == api.origin() || url.scheme() == "https" && url.host_str().is_some_and(is_github)
}

/// Trusts what this computer trusts, so that a firewall that looks inside does not hinder.
/// Whether the content is ours is up to the signature.
#[allow(deprecated)] // As in the drivers: the provider without a C tool chain.
fn tls() -> Result<ClientConfig, rustls::Error> {
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let verifier = rustls_platform_verifier::Verifier::new(provider.clone())?;
    Ok(ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()?
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(verifier))
        .with_no_client_auth())
}

fn trouble(error: reqwest::Error) -> Trouble {
    // Addresses of downloads carry a pass, which is not for the log.
    let error = error.without_url();
    let mut text = error.to_string();
    let mut source = error.source();
    let mut is_certificate = false;
    while let Some(e) = source {
        text = format!("{text}: {e}");
        is_certificate |= matches!(
            e.downcast_ref::<rustls::Error>(),
            Some(rustls::Error::InvalidCertificate(_))
        );
        // TLS errors travel inside of i/o errors, where `source` would skip them.
        source = match e.downcast_ref::<io::Error>().and_then(io::Error::get_ref) {
            Some(inner) => Some(inner),
            None => e.source(),
        };
    }
    let code = match () {
        () if is_certificate => Trouble::CERTIFICATE,
        () if error.is_redirect() => Trouble::ANSWER,
        () => Trouble::UNREACHABLE,
    };
    Trouble::new(code, text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_come_from_github_only() {
        let api = Url::parse(super::super::API).unwrap();
        let known = |url: &str| is_known(&Url::parse(url).unwrap(), &api);
        for good in [
            "https://api.github.com/repositories/1/releases/latest",
            "https://github.com/a/b/releases/download/v1.0.0/x.exe",
            "https://objects.githubusercontent.com/x?y=z",
            "https://GitHub.com/a",
        ] {
            assert!(known(good), "{good}");
        }
        for bad in [
            "http://github.com/a/b/releases/download/v1.0.0/x.exe",
            "https://evilgithub.com/x",
            "https://github.com.evil.example/x",
            "https://github.com@evil.example/x",
            "https://127.0.0.1/x",
            "http://169.254.169.254/latest",
            "file:///C:/Windows/notepad.exe",
        ] {
            assert!(!known(bad), "{bad}");
        }
    }

    #[test]
    fn the_client_for_the_real_address_can_be_made() {
        let net = Net::new(super::super::API, "0.1.0", CONNECT).unwrap();
        let url = net.api("/repos/a/b/releases/latest").unwrap();
        assert_eq!(
            url.as_str(),
            "https://api.github.com/repos/a/b/releases/latest"
        );
    }
}
