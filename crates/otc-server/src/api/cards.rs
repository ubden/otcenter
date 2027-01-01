//! Memory cards in this computer, and the images of the cards of a device.

use axum::{
    Json,
    body::Body,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
};
use futures_util::TryStreamExt;
use jiff::{Timestamp, tz::TimeZone};
use otc_store::{CardImage, Job, audit, card_image, device, image_ending, set_card_image_note};
use serde::Deserialize;
use serde_json::json;
use tokio::io::{AsyncReadExt, AsyncSeekExt};
use tokio_util::io::ReaderStream;
use ts_rs::TS;

use super::history::attachment;
use crate::{
    App,
    auth::{Engineer, Viewer},
    cards::{self, CardList, CardLook, CardWriteInput, ComputerImageInput, DeviceCardImages},
    error::{ApiError, ApiResult},
    live::Live,
};

pub async fn list(State(app): State<App>, _: Engineer) -> ApiResult<Json<CardList>> {
    cards::list(&app).await.map(Json)
}

/// Reads parts of the card, which takes a few seconds.
pub async fn look(
    State(app): State<App>,
    _: Engineer,
    Path(disk): Path<u32>,
) -> ApiResult<Json<CardLook>> {
    cards::look(&app, disk).await.map(Json)
}

pub async fn images(
    State(app): State<App>,
    _: Viewer,
    Path(id): Path<String>,
) -> ApiResult<Json<DeviceCardImages>> {
    cards::images(&app, id).await.map(Json)
}

#[derive(Deserialize, TS)]
#[ts(export)]
pub struct CardCopyInput {
    pub disk: u32,
    #[serde(default)]
    pub note: String,
}

pub async fn copy(
    State(app): State<App>,
    Engineer(me): Engineer,
    Path(id): Path<String>,
    Json(input): Json<CardCopyInput>,
) -> ApiResult<Json<Job>> {
    cards::copy(&app, id, input.disk, &input.note, &me.username)
        .await
        .map(Json)
}

/// Has a program make an image of the computer on which it runs.
pub async fn of_computer(
    State(app): State<App>,
    Engineer(me): Engineer,
    Path(id): Path<String>,
    Json(input): Json<ComputerImageInput>,
) -> ApiResult<Json<Job>> {
    cards::make_of_computer(&app, id, input, &me.username)
        .await
        .map(Json)
}

pub async fn write(
    State(app): State<App>,
    Engineer(me): Engineer,
    Path(id): Path<String>,
    Json(input): Json<CardWriteInput>,
) -> ApiResult<Json<Job>> {
    cards::write(&app, id, input, &me.username).await.map(Json)
}

pub async fn stop(
    State(app): State<App>,
    Engineer(me): Engineer,
    Path(id): Path<String>,
) -> ApiResult<StatusCode> {
    if !crate::copies::stop(&app, &id, &me.username).await? {
        cards::stop(&app, &id, &me.username).await?;
    }
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
pub struct Upload {
    name: String,
    #[serde(default)]
    note: String,
}

/// The body is the image itself, so that its size is known before the first byte is stored.
pub async fn upload(
    State(app): State<App>,
    Engineer(me): Engineer,
    Path(id): Path<String>,
    Query(about): Query<Upload>,
    headers: HeaderMap,
    body: Body,
) -> ApiResult<Json<CardImage>> {
    let size = headers
        .get(header::CONTENT_LENGTH)
        .and_then(|v| v.to_str().ok()?.parse().ok())
        .ok_or_else(|| ApiError::invalid("invalid_card_image"))?;
    let data = body
        .into_data_stream()
        .map_err(|e| ApiError::new(StatusCode::BAD_REQUEST, "upload_failed", e.to_string()));
    let about = (about.name.as_str(), about.note.as_str());
    cards::upload(&app, id, about, size, data, &me.username)
        .await
        .map(Json)
}

#[derive(Deserialize, TS)]
#[ts(export)]
pub struct CardImageInput {
    pub note: String,
}

pub async fn update(
    State(app): State<App>,
    Engineer(me): Engineer,
    Path(id): Path<String>,
    Json(input): Json<CardImageInput>,
) -> ApiResult<Json<CardImage>> {
    let image = app
        .db
        .run(move |c| {
            let tx = c.transaction()?;
            set_card_image_note(&tx, &id, &input.note)?;
            let image = card_image(&tx, &id)?;
            let name = device(&tx, &image.device_id)?.name;
            let detail = json!({ "image": id, "note": image.note });
            audit(&tx, &me.username, "card_image.note", &name, detail)?;
            tx.commit()?;
            Ok(image)
        })
        .await?;
    app.publish(Live::CardImages(image.device_id.clone()));
    Ok(Json(image))
}

/// The first byte that is still wanted, from `Range: bytes=100-`. Browsers ask like this to
/// go on with a download that was cut off; every other form gets the whole file.
fn rest_from(headers: &HeaderMap, tag: &str) -> Option<u64> {
    let text = |name| headers.get(name)?.to_str().ok();
    if text(header::IF_RANGE).is_some_and(|t| t != tag) {
        return None;
    }
    let start = text(header::RANGE)?.strip_prefix("bytes=")?;
    start.strip_suffix('-')?.parse().ok()
}

pub async fn file(
    State(app): State<App>,
    Engineer(me): Engineer,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> ApiResult<Response> {
    let (image, name) = app
        .db
        .run(move |c| {
            let image = card_image(c, &id)?;
            let name = device(c, &image.device_id)?.name;
            let detail = json!({ "image": id, "sha256": image.sha256 });
            audit(c, &me.username, "card_image.download", &name, detail)?;
            Ok((image, name))
        })
        .await?;
    let path = cards::files(&app, &image.device_id)
        .await?
        .image(&image.id)?;
    let missing = |_| ApiError::conflict("file_missing");
    let mut file = tokio::fs::File::open(path).await.map_err(missing)?;
    let size = file.metadata().await?.len();
    if size != image.size {
        return Err(ApiError::conflict("file_damaged"));
    }

    let tag = format!("\"{}\"", image.sha256);
    let start = rest_from(&headers, &tag);
    let from = start.unwrap_or(0);
    if from >= size {
        let whole = [(header::CONTENT_RANGE, format!("bytes */{size}"))];
        return Ok((StatusCode::RANGE_NOT_SATISFIABLE, whole).into_response());
    }
    file.seek(std::io::SeekFrom::Start(from)).await?;
    let day = Timestamp::from_millisecond(image.at)
        .unwrap_or_default()
        .to_zoned_datetime(TimeZone::system())
        .strftime("%Y-%m-%d %H%M")
        .to_string();
    let ending = image_ending(&image.card, image.kind);
    let head = [
        (header::CONTENT_TYPE, "application/octet-stream".into()),
        (header::CONTENT_LENGTH, (size - from).to_string()),
        (
            header::CONTENT_DISPOSITION,
            attachment(&format!("{name} {day}.{ending}")),
        ),
        (header::ACCEPT_RANGES, "bytes".into()),
        (header::ETAG, tag),
    ];
    let data = ReaderStream::with_capacity(file.take(size - from), 256 * 1024);
    let mut answer = (head, Body::from_stream(data)).into_response();
    if start.is_some() {
        *answer.status_mut() = StatusCode::PARTIAL_CONTENT;
        let range = format!("bytes {from}-{}/{size}", size - 1);
        answer.headers_mut().insert(
            header::CONTENT_RANGE,
            range.parse().map_err(ApiError::internal)?,
        );
    }
    Ok(answer)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_rest_of_the_same_file_is_sent() {
        let ask = |range: &str, tag: Option<&str>| {
            let mut h = HeaderMap::new();
            h.insert(header::RANGE, range.parse().unwrap());
            if let Some(tag) = tag {
                h.insert(header::IF_RANGE, tag.parse().unwrap());
            }
            rest_from(&h, "\"a\"")
        };
        assert_eq!(ask("bytes=100-", None), Some(100));
        assert_eq!(ask("bytes=100-", Some("\"a\"")), Some(100));
        assert_eq!(ask("bytes=100-", Some("\"b\"")), None);
        for other in [
            "bytes=-5",
            "bytes=1-2",
            "bytes=1-,5-",
            "lines=1-",
            "bytes=x-",
        ] {
            assert_eq!(ask(other, None), None, "{other}");
        }
    }
}
