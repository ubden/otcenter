use std::net::IpAddr;

use axum::{
    extract::Request,
    http::{HeaderValue, Method, StatusCode, Uri, header},
    middleware::Next,
    response::{IntoResponse, Response},
};
use rust_embed::RustEmbed;

use crate::error::ApiError;

#[derive(RustEmbed)]
#[folder = "../../web/dist/"]
#[allow_missing = true]
struct Ui;

/// Serves the built interface; unknown paths get the start page because routing happens in the browser.
pub async fn ui(uri: Uri) -> Response {
    let path = uri.path().trim_start_matches('/');
    if path.starts_with("api/") {
        return ApiError::not_found("endpoint").into_response();
    }
    let (name, file) = match Ui::get(path) {
        Some(f) if !path.is_empty() => (path, f),
        _ => match Ui::get("index.html") {
            Some(f) => ("index.html", f),
            None => {
                return (
                    StatusCode::NOT_FOUND,
                    "The interface is not built yet: run `pnpm build` in web/.",
                )
                    .into_response();
            }
        },
    };
    let mime = mime_guess::from_path(name).first_or_octet_stream();
    // Built assets carry a content hash in their name, the start page does not.
    let cache = if name.starts_with("assets/") {
        "public, max-age=31536000, immutable"
    } else {
        "no-cache"
    };
    (
        [
            (header::CONTENT_TYPE, mime.as_ref()),
            (header::CACHE_CONTROL, cache),
        ],
        file.data.into_owned(),
    )
        .into_response()
}

fn trusted_host(host: &str) -> bool {
    let name = if let Some(rest) = host.strip_prefix('[') {
        rest.split(']').next().unwrap_or_default()
    } else {
        host.split(':').next().unwrap_or_default()
    };
    // An IP address cannot be rebound to another site, a name can.
    name.eq_ignore_ascii_case("localhost") || name.parse::<IpAddr>().is_ok()
}

/// Marks requests that came over the encrypted listener.
#[derive(Clone, Copy)]
pub struct Encrypted;

/// Rejects requests that another web site could cause, and adds the browser safety headers.
pub async fn protect(req: Request, next: Next) -> Response {
    let host = req
        .headers()
        .get(header::HOST)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default();
    let encrypted = req.extensions().get::<Encrypted>().is_some();
    // Over TLS the certificate already ties the name in the address bar to this server.
    if !encrypted && !trusted_host(host) {
        return ApiError::new(
            StatusCode::MISDIRECTED_REQUEST,
            "unknown_host",
            "open OTCenter by its address",
        )
        .into_response();
    }
    let reads = matches!(*req.method(), Method::GET | Method::HEAD);
    // A foreign page cannot set this header without a CORS permission we never give.
    if !reads && !req.headers().contains_key("x-otc") {
        return ApiError::new(
            StatusCode::FORBIDDEN,
            "forbidden",
            "x-otc header is missing",
        )
        .into_response();
    }
    let mut res = next.run(req).await;
    let h = res.headers_mut();
    if encrypted {
        let cookies: Vec<_> = h.get_all(header::SET_COOKIE).iter().cloned().collect();
        h.remove(header::SET_COOKIE);
        for c in cookies {
            let secure = [c.as_bytes(), b"; Secure"].concat();
            h.extend(HeaderValue::from_bytes(&secure).map(|v| (header::SET_COOKIE, v)));
        }
    }
    for (name, value) in [
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        (header::REFERRER_POLICY, "no-referrer"),
        (header::X_FRAME_OPTIONS, "DENY"),
        (
            header::CONTENT_SECURITY_POLICY,
            "default-src 'self'; img-src 'self' data: blob:; style-src 'self' 'unsafe-inline'; font-src 'self'; \
             connect-src 'self'; object-src 'none'; base-uri 'none'; form-action 'self'; frame-ancestors 'none'",
        ),
    ] {
        h.insert(name, HeaderValue::from_static(value));
    }
    res
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_addresses_and_localhost_are_trusted() {
        for ok in [
            "localhost:8470",
            "127.0.0.1:8470",
            "[::1]:8470",
            "192.168.1.10",
        ] {
            assert!(trusted_host(ok), "{ok}");
        }
        for bad in [
            "evil.example",
            "localhost.evil.example:8470",
            "127.0.0.1.nip.io",
            "",
        ] {
            assert!(!trusted_host(bad), "{bad}");
        }
    }
}
