//! Versions of a device: list, look inside, compare, download, add files.

use std::io::{Cursor, Read, Write};

use axum::{
    Json,
    body::{Body, Bytes},
    extract::{Multipart, Path, Query, State, multipart::MultipartError},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use futures_util::{Stream, TryStreamExt};
use otc_formats::Lang;
use otc_store::{
    Reason, StoreError, StoreResult, Version, VersionFile, approve_version, audit, device,
    set_version_note, version, version_files, versions,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use tokio::io::AsyncWriteExt;
use tokio_util::io::ReaderStream;
use ts_rs::TS;

use crate::{
    App,
    auth::{Engineer, Viewer},
    compare::{self, ComparedFile, TextView},
    error::{ApiError, ApiResult},
    history::{Original, lang_of},
    live::Live,
};

/// Work on the archive reads files and git objects, so it stays off the async threads.
async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> StoreResult<T> + Send + 'static,
) -> ApiResult<T> {
    Ok(tokio::task::spawn_blocking(work)
        .await
        .map_err(|_| StoreError::Task)??)
}

pub async fn list(
    State(app): State<App>,
    _: Viewer,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> ApiResult<Response> {
    let list = app.db.run(move |c| versions(c, &id)).await?;
    let is_packed = takes_gzip(&headers);
    let (body, is_packed) = blocking(move || {
        let json = serde_json::to_vec(&list)?;
        Ok(match is_packed && json.len() >= PACKED_FROM {
            true => (gzip(&json)?, true),
            false => (json, false),
        })
    })
    .await?;
    let mut r = ([(header::CONTENT_TYPE, "application/json")], body).into_response();
    let head = r.headers_mut();
    head.insert(header::VARY, header::ACCEPT_ENCODING.into());
    if is_packed {
        head.insert(header::CONTENT_ENCODING, HeaderValue::from_static("gzip"));
    }
    Ok(r)
}

/// A device with thousands of versions has megabytes of changed paths, which repeat all the time.
/// For a short list the work is not worth it.
const PACKED_FROM: usize = 64 * 1024;

fn takes_gzip(headers: &HeaderMap) -> bool {
    let all = headers.get_all(header::ACCEPT_ENCODING).iter();
    all.filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(','))
        .any(|way| {
            let (name, weight) = way.split_once(";q=").unwrap_or((way, "1"));
            name.trim() == "gzip" && weight.trim().parse().is_ok_and(|w: f32| w > 0.0)
        })
}

/// The archive library packs the same way. Only the frame around it differs (RFC 1952).
fn gzip(plain: &[u8]) -> StoreResult<Vec<u8>> {
    let bad = |e: zip::result::ZipError| StoreError::Io(std::io::Error::other(e));
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let fast = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .compression_level(Some(1));
    zip.start_file("", fast).map_err(bad)?;
    zip.write_all(plain)?;
    let mut zip = zip.finish_into_readable().map_err(bad)?;
    let mut packed = zip.by_index_raw(0).map_err(bad)?;
    // Deflate, no name, no time, fastest, from an unknown system.
    let mut out = vec![0x1f, 0x8b, 8, 0, 0, 0, 0, 0, 4, 255];
    packed.read_to_end(&mut out)?;
    out.extend(packed.crc32().to_le_bytes());
    out.extend((plain.len() as u32).to_le_bytes());
    Ok(out)
}

#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct VersionText {
    pub file: String,
    pub path: String,
    pub lang: Lang,
}

#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct VersionDetail {
    pub version: Version,
    pub files: Vec<VersionFile>,
    pub texts: Vec<VersionText>,
}

pub async fn one(
    State(app): State<App>,
    _: Viewer,
    Path(id): Path<String>,
) -> ApiResult<Json<VersionDetail>> {
    let (v, files) = app
        .db
        .run(move |c| Ok((version(c, &id)?, version_files(c, &id)?)))
        .await?;
    let archive = app.archive().await?;
    blocking(move || {
        let texts = archive
            .repo_of(&v)?
            .texts(&v.commit_id)?
            .into_iter()
            .map(|t| VersionText {
                lang: lang_of(&t.path),
                file: t.file,
                path: t.path,
            })
            .collect();
        Ok(Json(VersionDetail {
            version: v,
            files,
            texts,
        }))
    })
    .await
}

pub async fn compared(
    State(app): State<App>,
    _: Viewer,
    Path((id, older)): Path<(String, String)>,
) -> ApiResult<Json<Vec<ComparedFile>>> {
    let (new, new_files, old, old_files) = app
        .db
        .run(move |c| {
            Ok((
                version(c, &id)?,
                version_files(c, &id)?,
                version(c, &older)?,
                version_files(c, &older)?,
            ))
        })
        .await?;
    if old.device_id != new.device_id {
        return Err(ApiError::invalid("invalid_version"));
    }
    let archive = app.archive().await?;
    blocking(move || {
        archive.repo_of(&old)?;
        let repo = archive.repo_of(&new)?;
        compare::versions(&repo, (&old, &old_files), (&new, &new_files)).map(Json)
    })
    .await
}

#[derive(Deserialize)]
pub struct TextQuery {
    file: String,
    path: String,
    /// Compares with this version.
    older: Option<String>,
    #[serde(default)]
    full: bool,
}

pub async fn text(
    State(app): State<App>,
    _: Viewer,
    Path(id): Path<String>,
    Query(q): Query<TextQuery>,
) -> ApiResult<Json<TextView>> {
    let older = q.older.clone();
    let (new, old) = app
        .db
        .run(move |c| {
            let old = older.map(|o| version(c, &o)).transpose()?;
            Ok((version(c, &id)?, old))
        })
        .await?;
    if old.as_ref().is_some_and(|o| o.device_id != new.device_id) {
        return Err(ApiError::invalid("invalid_version"));
    }
    let archive = app.archive().await?;
    blocking(move || {
        let repo = archive.repo_of(&new)?;
        let find = |commit: &str| -> StoreResult<Option<String>> {
            let entry = repo
                .texts(commit)?
                .into_iter()
                .find(|t| t.file == q.file && t.path == q.path);
            entry.map(|t| repo.text(&t.id)).transpose()
        };
        let current = find(&new.commit_id)?;
        let before = old.as_ref().map(|o| find(&o.commit_id)).transpose()?;
        if current.is_none() && before.as_ref().is_none_or(Option::is_none) {
            return Err(StoreError::NotFound("text"));
        }
        let before = before.map(Option::unwrap_or_default);
        let current = current.unwrap_or_default();
        Ok(Json(compare::text(
            &q.path,
            before.as_deref(),
            &current,
            q.full,
        )))
    })
    .await
}

pub(super) fn attachment(name: &str) -> String {
    let safe: String = name
        .bytes()
        .map(|b| match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'.' | b'-' | b'_' => (b as char).to_string(),
            b => format!("%{b:02X}"),
        })
        .collect();
    format!("attachment; filename*=UTF-8''{safe}")
}

pub(super) async fn send(file: tokio::fs::File, name: &str) -> ApiResult<Response> {
    let size = file.metadata().await?.len();
    Ok((
        [
            (header::CONTENT_TYPE, "application/octet-stream".to_string()),
            (header::CONTENT_LENGTH, size.to_string()),
            (header::CONTENT_DISPOSITION, attachment(name)),
        ],
        Body::from_stream(ReaderStream::new(file)),
    )
        .into_response())
}

#[derive(Deserialize)]
pub struct FileQuery {
    path: String,
}

/// The original, byte for byte, after its hash was checked.
pub async fn file(
    State(app): State<App>,
    Engineer(me): Engineer,
    Path(id): Path<String>,
    Query(q): Query<FileQuery>,
) -> ApiResult<Response> {
    let path = q.path.clone();
    let (sha, file_path) = app
        .db
        .run(move |c| {
            let v = version(c, &id)?;
            let f = version_files(c, &id)?
                .into_iter()
                .find(|f| f.path == path)
                .ok_or(StoreError::NotFound("file"))?;
            let d = device(c, &v.device_id)?;
            let detail = json!({ "version": v.number, "file": f.path, "sha256": f.sha256 });
            audit(c, &me.username, "version.download", &d.name, detail)?;
            Ok((f.sha256, f.path))
        })
        .await?;
    let archive = app.archive().await?;
    let stored = blocking(move || archive.blobs.verified(&sha)).await?;
    let name = file_path.rsplit('/').next().unwrap_or("file");
    send(tokio::fs::File::open(stored).await?, name).await
}

/// All files of a version in one archive.
pub async fn zip(
    State(app): State<App>,
    Engineer(me): Engineer,
    Path(id): Path<String>,
) -> ApiResult<Response> {
    let (v, files, name) = app
        .db
        .run(move |c| {
            let v = version(c, &id)?;
            let d = device(c, &v.device_id)?;
            audit(
                c,
                &me.username,
                "version.download",
                &d.name,
                json!({ "version": v.number }),
            )?;
            Ok((v.clone(), version_files(c, &v.id)?, d.name))
        })
        .await?;
    let archive = app.archive().await?;
    let dir = app.dir.join("temp");
    let number = v.number;
    let temp = blocking(move || {
        std::fs::create_dir_all(&dir)?;
        let mut zip = zip::ZipWriter::new(tempfile::tempfile_in(&dir)?);
        let bad = |e: zip::result::ZipError| StoreError::Io(std::io::Error::other(e));
        for f in files {
            let options =
                zip::write::SimpleFileOptions::default().large_file(f.size >= u32::MAX.into());
            zip.start_file(&f.path, options).map_err(bad)?;
            let from = archive.blobs.verified(&f.sha256)?;
            std::io::copy(&mut std::fs::File::open(from)?, &mut zip)?;
        }
        let mut file = zip.finish().map_err(bad)?;
        file.flush()?;
        std::io::Seek::rewind(&mut file)?;
        Ok(file)
    })
    .await?;
    send(
        tokio::fs::File::from_std(temp),
        &format!("{name} v{number}.zip"),
    )
    .await
}

#[derive(Deserialize, TS)]
#[ts(export)]
pub struct VersionInput {
    pub note: Option<String>,
    /// Marks the version the plant is supposed to run.
    pub approved: Option<bool>,
}

pub async fn update(
    State(app): State<App>,
    Engineer(me): Engineer,
    Path(id): Path<String>,
    Json(input): Json<VersionInput>,
) -> ApiResult<Json<Version>> {
    let v = app
        .db
        .run(move |c| {
            let tx = c.transaction()?;
            if let Some(note) = &input.note {
                set_version_note(&tx, &id, note)?;
            }
            if let Some(on) = input.approved {
                approve_version(&tx, &id, on.then_some(me.username.as_str()))?;
            }
            let v = version(&tx, &id)?;
            let detail =
                json!({ "version": v.number, "note": input.note, "approved": input.approved });
            audit(
                &tx,
                &me.username,
                "version.update",
                &device(&tx, &v.device_id)?.name,
                detail,
            )?;
            tx.commit()?;
            Ok(v)
        })
        .await?;
    app.publish(Live::History(v.device_id.clone()));
    Ok(Json(v))
}

/// Stores a file while it is still arriving, whatever its size.
pub async fn store_stream(
    app: &App,
    data: impl Stream<Item = ApiResult<Bytes>>,
) -> ApiResult<(String, u64)> {
    let dir = app.dir.join("temp");
    tokio::fs::create_dir_all(&dir).await?;
    let temp = tempfile::NamedTempFile::new_in(&dir)?;
    let mut out = tokio::fs::File::from_std(temp.reopen()?);
    let mut data = std::pin::pin!(data);
    while let Some(chunk) = data.try_next().await? {
        out.write_all(&chunk).await?;
    }
    out.flush().await?;
    drop(out);
    let archive = app.archive().await?;
    blocking(move || archive.blobs.put_file(temp.path())).await
}

/// Adds engineering files to the project of a device, for example an archive from the vendor's tool.
pub async fn import(
    State(app): State<App>,
    Engineer(me): Engineer,
    Path(id): Path<String>,
    mut form: Multipart,
) -> ApiResult<Response> {
    let key = id.clone();
    let d = app.db.run(move |c| device(c, &key)).await?;
    let broken = |e: MultipartError| ApiError::new(e.status(), "upload_failed", e.body_text());
    let (mut note, mut files) = (String::new(), vec![]);
    while let Some(field) = form.next_field().await.map_err(broken)? {
        if field.name() == Some("note") {
            note = field.text().await.unwrap_or_default();
            continue;
        }
        let name = field.file_name().unwrap_or_default().replace('\\', "/");
        let name = name.rsplit('/').next().unwrap_or_default().to_string();
        otc_store::check_path(&name)?;
        let (sha256, size) = store_stream(&app, field.map_err(broken)).await?;
        files.retain(|f: &Original| f.path != name);
        files.push(Original {
            path: name,
            class: None,
            sha256,
            size,
        });
    }
    if files.is_empty() {
        return Err(ApiError::invalid("invalid_file"));
    }
    let names: Vec<_> = files.iter().map(|f| f.path.clone()).collect();
    let version = app
        .record_project(&id, None, files, Reason::Import, me.username.clone(), note)
        .await?;
    let number = version.as_ref().map(|v| v.number);
    app.db
        .run(move |c| {
            let detail = json!({ "files": names, "version": number });
            audit(c, &me.username, "version.import", &d.name, detail)
        })
        .await?;
    Ok(match version {
        Some(v) => Json(v).into_response(),
        // The files are already the newest version.
        None => StatusCode::NO_CONTENT.into_response(),
    })
}
