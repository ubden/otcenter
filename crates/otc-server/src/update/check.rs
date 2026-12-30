//! Asks GitHub for the newest release and remembers what it was.

use std::time::Instant;

use base64::{Engine, prelude::BASE64_STANDARD};
use otc_core::Severity;
use otc_store::{Connection, StoreResult, add_event, audit, now_ms, set_setting, setting};
use otc_update::{LONGEST, Manifest, Version};
use reqwest::StatusCode;
use serde::{Deserialize, Serialize};
use serde_json::json;

use super::{
    Repository, UpdateAccess, UpdateFailure,
    net::{Net, odd},
    trouble::Trouble,
};
use crate::{
    App,
    error::{ApiError, ApiResult},
    live::Live,
};

const KEY: &str = "update.seen";
/// Longest answer about a release. An ordinary one has a few kilobytes.
const LONGEST_ANSWER: usize = 1 << 20;
const LONGEST_SIGNATURE: usize = 1024;

/// What GitHub has answered so far.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Seen {
    /// When it answered last.
    pub checked_at: Option<i64>,
    /// Why there was no answer after that.
    pub failed: Option<UpdateFailure>,
    /// It has answered that there is no release at all.
    pub nothing_yet: bool,
    release: Option<Release>,
    etag: Option<String>,
    /// The program that has asked. Another one may know other keys and asks for all of it again.
    by: String,
    /// The version that has its event already.
    told: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Release {
    tag: String,
    version: String,
    released: String,
    /// Of the setup, like the address.
    size: u64,
    url: String,
    /// Byte for byte as it was signed, in base64. Empty when this program knows no key.
    manifest: String,
    signature: String,
}

/// A release that is newer than this program.
#[derive(Debug, Clone)]
pub struct Offer {
    pub version: Version,
    pub released: String,
    pub size: u64,
    /// The page for people.
    pub page: String,
    /// Where the setup lies.
    pub url: String,
    /// Without it the release is only shown.
    pub signed: Option<Signed>,
}

#[derive(Debug, Clone)]
pub struct Signed {
    pub manifest: Manifest,
    /// As it came, in base64, for the helper.
    pub raw: String,
    pub signature: String,
}

impl Seen {
    pub fn load(c: &Connection) -> StoreResult<Self> {
        Ok(setting(c, KEY)?.unwrap_or_default())
    }

    /// The signature is looked at every time: the database is only our memory.
    pub fn offer(&self, access: &UpdateAccess, at: &Repository) -> Option<Offer> {
        let r = self.release.as_ref()?;
        let version: Version = r.version.parse().ok()?;
        if version <= access.version.parse().ok()? {
            return None;
        }
        let signed = match access.keys.is_empty() {
            true => None,
            false => {
                let bytes = BASE64_STANDARD.decode(&r.manifest).ok()?;
                let manifest = Manifest::open(&bytes, &r.signature, &access.keys).ok()?;
                (manifest.version == version).then_some(())?;
                Some(Signed {
                    manifest,
                    raw: r.manifest.clone(),
                    signature: r.signature.clone(),
                })
            }
        };
        Some(Offer {
            version,
            released: r.released.clone(),
            size: r.size,
            page: at.page(&r.tag),
            url: r.url.clone(),
            signed,
        })
    }
}

/// The part of GitHub's answer that matters here.
#[derive(Deserialize)]
struct Listed {
    tag_name: String,
    #[serde(default)]
    published_at: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    size: u64,
    browser_download_url: String,
}

enum Found {
    /// Nothing has changed since the last answer.
    Same,
    /// Nothing has been released yet, or not for everybody.
    Nothing,
    /// `None` when there is no newer one.
    Newest(Option<Release>, Option<String>),
}

/// Begins to look for a new version. `by` is the person who wants that, and nobody for the
/// daily look. While one look is going on another one is not needed.
pub async fn check(app: &App, by: Option<&str>) -> ApiResult<()> {
    let at = app.updates.repository.clone();
    let at = at.ok_or_else(|| ApiError::conflict("update_no_repository"))?;
    let (app, by) = (app.clone(), by.map(String::from));
    // On its own: a browser that goes away must not leave a look that never ends.
    let begun = tokio::spawn(async move {
        {
            let mut now = app.updates.now.lock().unwrap();
            if now.is_checking {
                return Ok(());
            }
            let pause = app.updates.access.pace.again;
            if by.is_some() && now.asked_at.is_some_and(|t| t.elapsed() < pause) {
                let status = StatusCode::TOO_MANY_REQUESTS;
                return Err(ApiError::new(status, "update_too_soon", ""));
            }
            (now.is_checking, now.asked_at) = (true, Some(Instant::now()));
        }
        let looking = Looking(app.clone());
        if let Some(by) = by {
            let noted = app
                .db
                .run(move |c| audit(c, &by, "update.check", "", json!({})));
            noted.await?;
        }
        app.publish(Live::Update);
        tokio::spawn(async move {
            if let Err(e) = look(&looking.0, &at).await {
                tracing::error!("cannot store what GitHub answered: {} {}", e.code, e.detail);
            }
        });
        Ok(())
    });
    begun.await.map_err(ApiError::internal)?
}

/// Ends the look however it ends.
struct Looking(App);

impl Drop for Looking {
    fn drop(&mut self) {
        self.0.updates.now.lock().unwrap().is_checking = false;
        self.0.publish(Live::Update);
    }
}

async fn look(app: &App, at: &Repository) -> ApiResult<()> {
    let access = &app.updates.access;
    let mut seen = app.db.run(|c| Seen::load(c)).await?;
    let known = std::mem::replace(&mut seen.by, access.identity());
    let etag = seen.etag.clone().filter(|_| known == seen.by);
    let found = ask(access, at, etag.as_deref()).await;
    let before = seen.failed.take().map(|f| f.code);
    match found {
        Ok(found) => {
            seen.checked_at = Some(now_ms());
            let is_nothing = matches!(found, Found::Nothing);
            match found {
                Found::Same => {}
                Found::Nothing => (seen.release, seen.etag) = (None, None),
                Found::Newest(release, etag) => (seen.release, seen.etag) = (release, etag),
            }
            seen.nothing_yet = is_nothing;
            if before.is_some() {
                tracing::info!("looking for new versions works again");
            }
        }
        Err(t) => {
            // A plant without a way to the internet gets this line once and not every day.
            match before.as_deref() == Some(t.code) {
                true => {}
                false if t.is_passing() => {
                    tracing::info!("cannot look for a new version: {}: {}", t.code, t.text);
                }
                false => tracing::warn!("a release is not taken: {}: {}", t.code, t.text),
            }
            // The next look has to see everything again and not only that nothing is new.
            seen.etag = None;
            seen.failed = Some(UpdateFailure {
                code: t.code.into(),
                at: now_ms(),
            });
        }
    }
    let version = seen.offer(access, at).map(|o| o.version.to_string());
    let is_news = version.is_some() && version != seen.told;
    if is_news {
        seen.told.clone_from(&version);
    }
    let stored = app.db.run(move |c| {
        let tx = c.transaction()?;
        set_setting(&tx, KEY, &seen)?;
        let to = json!({ "to": version });
        let event = is_news.then(|| add_event(&tx, None, "update.available", Severity::Info, to));
        let event = event.transpose()?;
        tx.commit()?;
        Ok(event)
    });
    if let Some(event) = stored.await? {
        app.publish(Live::Event(event));
    }
    Ok(())
}

async fn ask(access: &UpdateAccess, at: &Repository, etag: Option<&str>) -> Result<Found, Trouble> {
    let net = Net::new(&access.api, &access.version, access.pace.silence)?;
    let url = net.api(&at.newest())?;
    let accept = "application/vnd.github+json";
    let answer = net.small(url, accept, etag, LONGEST_ANSWER).await?;
    match answer.status {
        StatusCode::OK => {}
        StatusCode::NOT_MODIFIED if etag.is_some() => return Ok(Found::Same),
        StatusCode::NOT_FOUND => return Ok(Found::Nothing),
        status => return Err(odd(status)),
    }
    // The reason would quote the answer.
    let listed: Listed = serde_json::from_slice(&answer.body)
        .map_err(|_| Trouble::new(Trouble::ANSWER, "the answer is not about a release"))?;
    let release = newer(access, &net, listed).await?;
    Ok(Found::Newest(release, answer.etag))
}

/// Puts a release together out of its files, when it is newer than this program.
async fn newer(
    access: &UpdateAccess,
    net: &Net,
    listed: Listed,
) -> Result<Option<Release>, Trouble> {
    let wrong = |text: String| Trouble::new(Trouble::RELEASE, text);
    if listed.draft || listed.prerelease {
        return Ok(None);
    }
    let version = Version::of_tag(&listed.tag_name);
    let version = version.ok_or_else(|| wrong("the tag is no version".into()))?;
    if access
        .version
        .parse()
        .is_ok_and(|own: Version| version <= own)
    {
        return Ok(None);
    }
    let asset = |name: String| {
        let found = listed.assets.iter().find(|a| a.name == name);
        found.ok_or_else(|| wrong(format!("{name} is missing")))
    };
    let setup = asset(version.setup())?;
    let mut release = Release {
        version: version.to_string(),
        released: day(listed.published_at.as_deref()),
        size: setup.size,
        url: net.file(&setup.browser_download_url)?.into(),
        manifest: String::new(),
        signature: String::new(),
        tag: listed.tag_name.clone(),
    };
    if access.keys.is_empty() {
        return Ok(Some(release));
    }
    let bytes = fetch(net, asset(version.manifest())?, LONGEST).await?;
    let signature = fetch(net, asset(version.signature())?, LONGEST_SIGNATURE).await?;
    let signature =
        String::from_utf8(signature).map_err(|_| Trouble::from(otc_update::Refused::Signature))?;
    let manifest = Manifest::open(&bytes, &signature, &access.keys)?;
    if manifest.version != version {
        let says = manifest.version;
        return Err(wrong(format!(
            "the tag says {version}, the manifest {says}"
        )));
    }
    if manifest.setup.size != setup.size {
        return Err(wrong("the setup has another size than promised".into()));
    }
    release.released = manifest.released;
    release.manifest = BASE64_STANDARD.encode(&bytes);
    release.signature = signature.trim().into();
    Ok(Some(release))
}

async fn fetch(net: &Net, asset: &Asset, most: usize) -> Result<Vec<u8>, Trouble> {
    let url = net.file(&asset.browser_download_url)?;
    let answer = net.small(url, "*/*", None, most).await?;
    match answer.status {
        StatusCode::OK => Ok(answer.body),
        status => Err(odd(status)),
    }
}

/// `2027-01-15` out of `2027-01-15T10:00:00Z`; empty for anything else.
fn day(text: Option<&str>) -> String {
    let day = text.and_then(|t| t.get(..10)).unwrap_or_default();
    let fits = |(i, b): (usize, u8)| match i {
        4 | 7 => b == b'-',
        _ => b.is_ascii_digit(),
    };
    let is_day = day.len() == 10 && day.bytes().enumerate().all(fits);
    if is_day { day.into() } else { String::new() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_day_of_a_release_is_a_day() {
        assert_eq!(day(Some("2027-01-15T10:00:00Z")), "2027-01-15");
        for odd in [
            None,
            Some(""),
            Some("2027-01"),
            Some("<script>alert"),
            Some("ééééé"),
        ] {
            assert_eq!(day(odd), "", "{odd:?}");
        }
    }
}
