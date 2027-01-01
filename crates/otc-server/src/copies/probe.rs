//! Trying a target before it is saved.

use std::{
    io::{self, Read},
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use otc_store::{CopyTarget, CopyTargetInput, StoreError, copy_target, new_id, save_copy_target};
use serde::Serialize;
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};
use ts_rs::TS;

use super::{
    disk, is_busy, open_place,
    place::Place,
    share::{share_of, tidy},
    shelf::FOLDER,
    trouble::{self, Trouble},
    work,
};
use crate::{
    App,
    error::{ApiError, ApiResult},
};

const MB: usize = 1 << 20;
/// Written to find out how fast the target is. A slow one gets less.
const TRIAL_MB: usize = 16;
const TRIAL_TIME: Duration = Duration::from_secs(4);

/// What trying a target has shown. It was possible to write, read back and delete a file.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct CopyTest {
    /// On the same physical disk as the backups, so it dies with them. `null` when nobody can tell.
    pub same_disk: Option<bool>,
    pub free: Option<u64>,
    pub total: Option<u64>,
    /// Bytes in a second.
    pub write_speed: u64,
    pub read_speed: u64,
    /// A copy of this installation lies there already. It will be continued.
    pub has_copy: bool,
}

/// What a trial has shown so far, told as soon as it is known.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(tag = "step", rename_all = "snake_case")]
#[ts(export)]
pub enum CopyTrial {
    /// The folder is there, and the account may open it.
    Open,
    /// It does not lie among the originals. `same_disk` as in `CopyTest`.
    Apart { same_disk: Option<bool> },
    /// Bytes in a second.
    Written { speed: u64 },
    /// The same came back as was written.
    Read { speed: u64 },
    /// The last line when all is well; the file of the trial is gone again.
    Done(CopyTest),
    /// The last line otherwise, translated like an error of the API.
    Failed { code: String, detail: String },
}

/// Tidies the input and finds the password: the one that was typed, or the stored one as long
/// as it goes to the server and the account it was entered for.
fn settle(app: &App, id: Option<&str>, input: &mut CopyTargetInput) -> ApiResult<String> {
    input.path = tidy(&input.path);
    if cfg!(not(windows)) && input.path.starts_with(r"\\") {
        return Err(ApiError::invalid("share_not_mounted"));
    }
    let share = share_of(&input.path);
    let is_device = input.path.starts_with(r"\\") && share.is_none();
    if !Path::new(&input.path).is_absolute() || is_device {
        return Err(ApiError::invalid("invalid_path"));
    }
    input.username = input.username.trim().into();
    if share.is_none() || input.username.is_empty() {
        // Nothing to sign in to.
        input.username.clear();
        input.password = Some(String::new());
    }
    if let Some(typed) = &input.password {
        return Ok(typed.clone());
    }
    let Some(id) = id else {
        return Ok(String::new());
    };
    app.db
        .run_blocking(|c| {
            let old = copy_target(c, id)?;
            let Some(secret) = &old.secret_id else {
                return Ok(Ok(String::new()));
            };
            let server = |path: &str| {
                let share = share_of(path)?.to_lowercase();
                Some(share.rsplit_once('\\')?.0.to_owned())
            };
            let same = server(&old.path) == server(&input.path) && old.username == input.username;
            if !same {
                return Ok(Err(ApiError::conflict("password_elsewhere")));
            }
            Ok(Ok(app.vault.get(c, secret)?))
        })
        .map_err(ApiError::from)?
}

/// Whether `inner` lies in `outer`. A small file shows it whatever the two are called: by a
/// letter, a link or the name of a share of this computer.
pub fn is_inside(outer: &Path, inner: &Path) -> io::Result<bool> {
    let name = format!(".otcenter-{}", new_id());
    let mark = outer.join(&name);
    std::fs::write(&mark, b"")?;
    let found = inner.ancestors().any(|dir| dir.join(&name).exists());
    std::fs::remove_file(mark)?;
    Ok(found)
}

/// A copy among the originals would be copied into itself and would be lost with them.
fn refuse_inside(app: &App, storage: &Path, path: &Path) -> Result<(), Trouble> {
    let ours = path.join(FOLDER);
    for own in [storage, &app.dir] {
        // During the first setup the backup folder may not be there yet.
        let inside = own.is_dir() && is_inside(own, path).map_err(Trouble::here)?;
        if inside || (ours.is_dir() && is_inside(&ours, own)?) {
            return Err(Trouble::new(trouble::INSIDE, own.display()));
        }
    }
    Ok(())
}

fn speed(bytes: usize, time: Duration) -> u64 {
    (bytes as f64 / time.as_secs_f64().max(0.001)) as u64
}

/// Writes a file of its own, reads it back, compares and deletes it.
fn try_out(place: &dyn Place, tell: &dyn Fn(CopyTrial)) -> Result<(u64, u64), Trouble> {
    let path = format!("{FOLDER}/test-{}.tmp", new_id());
    let tried = (|| {
        // No two pieces alike, or a target that packs its files would seem faster than it is.
        let mut piece = vec![0u8; MB];
        let mut out = place.write(&path, 0)?;
        let (begin, mut written, mut state) = (Instant::now(), 0, 0x9E37_79B9_7F4A_7C15u64);
        let mut sent = sha2::Sha256::default();
        while written < TRIAL_MB * MB && begin.elapsed() < TRIAL_TIME {
            for word in piece.as_chunks_mut::<8>().0 {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                *word = state.to_le_bytes();
            }
            sha2::Digest::update(&mut sent, &piece);
            out.write_all(&piece)?;
            written += MB;
        }
        out.finish()?;
        let write = speed(written, begin.elapsed());
        tell(CopyTrial::Written { speed: write });
        let (begin, mut read, mut back) = (Instant::now(), 0, sha2::Sha256::default());
        let mut from = place.read(&path)?;
        loop {
            match from.read(&mut piece)? {
                0 => break,
                n => {
                    sha2::Digest::update(&mut back, &piece[..n]);
                    read += n;
                }
            }
        }
        if sha2::Digest::finalize(sent) != sha2::Digest::finalize(back) {
            return Err(Trouble::new(trouble::WRONG_CONTENT, &path));
        }
        Ok((write, speed(read, begin.elapsed())))
    })();
    let removed = place.remove(&path);
    let speeds = tried?;
    removed?;
    tell(CopyTrial::Read { speed: speeds.1 });
    Ok(speeds)
}

/// `storage` is the backup folder of this computer.
fn examine(
    app: &App,
    storage: &Path,
    input: &CopyTargetInput,
    password: &str,
    tell: &dyn Fn(CopyTrial),
) -> Result<CopyTest, Trouble> {
    let place = open_place(&input.path, &input.username, password)?;
    tell(CopyTrial::Open);
    let path = Path::new(&input.path);
    refuse_inside(app, storage, path)?;
    let known = storage.ancestors().find(|dir| dir.is_dir());
    let same_disk = known.and_then(|dir| disk::same_disk(dir, path));
    tell(CopyTrial::Apart { same_disk });
    let (write_speed, read_speed) = try_out(&*place, tell)?;
    let room = place.room();
    let own = format!("{FOLDER}/{}/README.txt", work::installation(app)?);
    Ok(CopyTest {
        same_disk,
        free: room.map(|r| r.0),
        total: room.map(|r| r.1),
        write_speed,
        read_speed,
        has_copy: place.size(&own)?.is_some(),
    })
}

/// Tries the target that is described, with the stored password of the one with this id.
/// `storage` is the backup folder that was chosen in the first setup and is not stored yet.
pub async fn test(
    app: &App,
    id: Option<String>,
    mut input: CopyTargetInput,
    storage: Option<PathBuf>,
) -> ApiResult<UnboundedReceiver<CopyTrial>> {
    let this = app.clone();
    let settled = tokio::task::spawn_blocking(move || {
        let password = settle(&this, id.as_deref(), &mut input)?;
        Ok::<_, ApiError>((input, password))
    });
    let (input, password) = settled.await.map_err(ApiError::internal)??;
    let (out, told) = unbounded_channel();
    let app = app.clone();
    // It ends on its own when the browser goes away, and leaves no file behind.
    tokio::task::spawn_blocking(move || {
        let tell = |t| drop(out.send(t));
        let tried = storage
            .map_or_else(|| work::storage(&app), Ok)
            .and_then(|storage| examine(&app, &storage, &input, &password, &tell));
        tell(match tried {
            Ok(test) => CopyTrial::Done(test),
            Err(t) => {
                let e = ApiError::from(t);
                CopyTrial::Failed {
                    code: e.code,
                    detail: e.detail,
                }
            }
        });
    });
    Ok(told)
}

/// A copy may have begun while the new place was tried. It would go on at the old one, and what
/// it notes would count for the new one. Work takes its place first and then waits for the
/// database to read the target, so here it is either seen or gets the change.
pub(super) fn store(app: &App, id: Option<&str>, input: &CopyTargetInput) -> ApiResult<CopyTarget> {
    Ok(app.db.run_blocking(|c| {
        if id.is_some_and(|id| is_busy(app, id)) {
            return Err(StoreError::Conflict("copy_busy"));
        }
        save_copy_target(c, &app.vault, id, input)
    })?)
}

/// Saves a target. A place that is new, or is switched on again, has to work first.
pub async fn save(
    app: &App,
    id: Option<String>,
    mut input: CopyTargetInput,
) -> ApiResult<CopyTarget> {
    let app = app.clone();
    let saved = tokio::task::spawn_blocking(move || {
        let id = id.as_deref();
        if id.is_some_and(|id| is_busy(&app, id)) {
            return Err(ApiError::conflict("copy_busy"));
        }
        let password = settle(&app, id, &mut input)?;
        let old = id.map(|id| app.db.run_blocking(|c| copy_target(c, id)));
        let is_known = old.transpose()?.is_some_and(|old| {
            old.path == input.path
                && old.username == input.username
                && (input.password.is_none() || !old.has_password && password.is_empty())
                && (old.enabled || !input.enabled)
        });
        if !is_known {
            let storage = work::storage(&app)?;
            examine(&app, &storage, &input, &password, &|_| {})?;
        }
        store(&app, id, &input)
    });
    saved.await.map_err(ApiError::internal)?
}
