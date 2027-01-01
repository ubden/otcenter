//! What this program is, and the licences of everything in it.

use std::path::{Path, PathBuf};

use axum::{
    Json,
    extract::{self, State},
    http::header,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use ts_rs::TS;

use super::history::send;
use crate::{
    App,
    auth::Viewer,
    error::{ApiError, ApiResult},
    serve::is_service,
};

const AGPL: &str = include_str!("../../../../LICENSE");
/// Made by the setup out of the libraries that are really in the program.
const THIRD_PARTY: &str = "THIRD-PARTY-LICENSES.txt";
const RUST: &str = "RUST-LIBRARY-LICENSES.html";

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Installed {
    Service,
    /// Started by a person, such as out of the package without a setup.
    ByHand,
}

#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct About {
    pub version: String,
    /// Day on which this program was made; `null` when nobody has noted it.
    pub built: Option<String>,
    /// Where the source and the releases are; `null` while there is no such place.
    pub repository: Option<String>,
    pub installed: Installed,
    /// Whether the licences of the libraries came with this program.
    pub third_party: bool,
}

/// Where the licences are: beside this program, or where a package for Linux or a Mac puts them.
fn papers() -> Option<PathBuf> {
    // On a Mac a link leads to the program.
    let program = std::env::current_exe().ok()?.canonicalize().ok()?;
    let mut places = program.ancestors().skip(1);
    let beside = places.next()?.to_path_buf();
    let shared = places.take(2).map(|p| p.join("share/doc/otcenter"));
    let has = |p: &PathBuf| p.join(THIRD_PARTY).is_file();
    let place = match cfg!(unix) && !has(&beside) {
        true => shared.into_iter().find(has),
        false => None,
    };
    Some(place.unwrap_or(beside))
}

pub async fn look(State(app): State<App>, _: Viewer) -> Json<About> {
    let updates = &app.updates;
    let papers = papers();
    let has = |name: &str| papers.as_ref().is_some_and(|dir| dir.join(name).is_file());
    Json(About {
        version: updates.access.version.clone(),
        built: option_env!("OTCENTER_BUILT").map(Into::into),
        repository: updates.repository.as_ref().map(|r| r.url()),
        installed: match is_service() {
            true => Installed::Service,
            false => Installed::ByHand,
        },
        third_party: has(THIRD_PARTY) && has(RUST),
    })
}

pub async fn licence(
    _: Viewer,
    extract::Path(which): extract::Path<String>,
) -> ApiResult<Response> {
    licence_in(papers().as_deref(), &which).await
}

/// Only these three names lead to a file.
async fn licence_in(beside: Option<&Path>, which: &str) -> ApiResult<Response> {
    let plain = [(header::CONTENT_TYPE, "text/plain; charset=utf-8")];
    let name = match which {
        "agpl" => return Ok((plain, AGPL).into_response()),
        "third-party" => THIRD_PARTY,
        "rust" => RUST,
        _ => return Err(ApiError::not_found("licence")),
    };
    let missing = || ApiError::not_found("licence");
    let path = beside.ok_or_else(missing)?.join(name);
    let file = tokio::fs::File::open(path).await.map_err(|_| missing())?;
    match name {
        // A page from somewhere else must not run as a page of OTCenter.
        RUST => send(file, name).await,
        _ => {
            let text = tokio_util::io::ReaderStream::new(file);
            Ok((plain, axum::body::Body::from_stream(text)).into_response())
        }
    }
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;

    use super::*;

    #[tokio::test]
    async fn licences_are_text_or_a_download() {
        let dir = tempfile::tempdir().unwrap();
        let get = async |which: &str| licence_in(Some(dir.path()), which).await;
        let head = |r: &Response, name| r.headers().get(name).map(|v| v.to_str().unwrap().into());
        let head = |r: &Response, name| -> Option<String> { head(r, name) };

        let agpl = get("agpl").await.unwrap();
        assert_eq!(
            head(&agpl, header::CONTENT_TYPE).as_deref(),
            Some("text/plain; charset=utf-8")
        );
        assert!(AGPL.contains("GNU AFFERO GENERAL PUBLIC LICENSE"));

        for missing in [
            "third-party",
            "rust",
            "",
            "..%2FLICENSE",
            "../Cargo.toml",
            "LICENSE",
        ] {
            let e = get(missing).await.unwrap_err();
            assert_eq!(e.status, StatusCode::NOT_FOUND, "{missing}");
        }

        std::fs::write(dir.path().join(THIRD_PARTY), "MIT").unwrap();
        std::fs::write(dir.path().join(RUST), "<script>").unwrap();
        let text = get("third-party").await.unwrap();
        assert_eq!(head(&text, header::CONTENT_DISPOSITION), None);
        let page = get("rust").await.unwrap();
        assert_eq!(
            head(&page, header::CONTENT_TYPE).as_deref(),
            Some("application/octet-stream")
        );
        let how = head(&page, header::CONTENT_DISPOSITION).unwrap();
        assert!(how.starts_with("attachment"), "{how}");
    }
}
