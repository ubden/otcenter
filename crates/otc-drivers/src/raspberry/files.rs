//! Finds and reads the files of a backup: the boot folder, `/etc`, places for programs
//! and the folders that a person named. Links are recorded and never followed.

use std::{
    collections::{BTreeMap, BTreeSet, HashSet},
    fmt::Write,
};

use otc_core::{Artifact, ArtifactClass, DriverResult, Fingerprint, Progress, Text, sha256_hex};
use serde_json::json;
use tokio::io::{AsyncRead, AsyncWrite};

use super::{
    secrets::{Left, holds_secret, is_secret_name, is_source, other_reason},
    sftp::{Attributes, Files, Kind, Refusal},
    text::clean,
};

const NEW_BOOT: &str = "/boot/firmware";
const OLD_BOOT: &str = "/boot";
/// Places where programs are put by hand, besides the boot folder and `/etc`.
const PLACES: [&str; 4] = ["/opt", "/srv", "/usr/local", "/var/spool/cron/crontabs"];
/// Changes with every installed, updated or removed package.
const PACKAGE_STATE: &str = "/var/lib/dpkg/status";

const MAX_ENTRIES: usize = 20_000;
const MAX_DEPTH: usize = 16;
const MAX_FILE: usize = 8 << 20;
/// So much may a file grow between the list and the reading.
const GROWTH: usize = 256 << 10;
const MAX_TOTAL: usize = 64 << 20;
/// What the store of versions takes, without our own folder in front.
const MAX_PATH: usize = 380;

struct Entry {
    path: Vec<u8>,
    place: String,
    attributes: Attributes,
}

/// Everything a backup would hold, found without reading a file.
#[derive(Default)]
pub struct Listing {
    boot: String,
    files: Vec<Entry>,
    links: Vec<Entry>,
    folders: Vec<String>,
    left: BTreeMap<Left, BTreeSet<String>>,
    /// Folders that a person named and that are not there.
    absent: Vec<String>,
    packages: Option<Attributes>,
    /// Entries of all kinds, for the limit.
    seen: usize,
}

impl Listing {
    fn leave(&mut self, why: Left, path: &str) {
        // Rotated records come and go; their common name stays.
        let path = match (why, path.rfind(".log")) {
            (Left::Changing, Some(at)) => format!("{}*", &path[..at + 4]),
            _ => path.to_owned(),
        };
        self.left.entry(why).or_default().insert(path);
    }
}

pub async fn find<S>(files: &mut Files<S>, chosen: &[String]) -> DriverResult<Listing>
where
    S: AsyncRead + AsyncWrite + Unpin + Send,
{
    let is_folder = |a: Result<Attributes, Refusal>| a.is_ok_and(|a| a.kind == Kind::Folder);
    let boot = match is_folder(files.look(NEW_BOOT.as_bytes()).await?) {
        true => NEW_BOOT,
        false => OLD_BOOT,
    };
    let mut listing = Listing {
        boot: boot.into(),
        ..Listing::default()
    };
    listing.packages = files.look(PACKAGE_STATE.as_bytes()).await?.ok();

    // Should the space run out, what a person chose comes before the general places.
    let mut places: Vec<&str> = vec![boot, "/etc"];
    places.extend(chosen.iter().map(String::as_str));
    places.extend(PLACES);
    let mut visited: BTreeSet<Vec<u8>> = BTreeSet::new();
    for place in places {
        let by_hand = chosen.iter().any(|c| c == place);
        // A named folder must not open a door that its own name keeps closed.
        if place
            .match_indices('/')
            .skip(1)
            .map(|(at, _)| &place[..at])
            .chain([place])
            .any(is_secret_name)
        {
            listing.leave(Left::Secret, place);
            continue;
        }
        match files.look(place.as_bytes()).await? {
            Ok(a) if a.kind == Kind::Folder => {
                listing.folders.push(place.into());
                walk(files, place, &mut listing, &mut visited).await?;
            }
            Ok(attributes) if by_hand && attributes.kind == Kind::File => {
                sort_in(&mut listing, place.into(), place, attributes);
            }
            Err(Refusal::NoRight) => listing.leave(Left::NoRight, place),
            Err(Refusal::Failed | Refusal::TooLarge) => listing.leave(Left::Unreadable, place),
            Ok(_) | Err(Refusal::Absent) if by_hand => listing.absent.push(place.into()),
            Ok(_) | Err(Refusal::Absent) => {}
        }
    }
    let mut known = HashSet::new();
    listing.files.retain(|e| known.insert(e.path.clone()));
    Ok(listing)
}

async fn walk<S>(
    files: &mut Files<S>,
    place: &str,
    listing: &mut Listing,
    visited: &mut BTreeSet<Vec<u8>>,
) -> DriverResult<()>
where
    S: AsyncRead + AsyncWrite + Unpin + Send,
{
    let mut open = vec![(place.as_bytes().to_vec(), 0)];
    while let Some((folder, depth)) = open.pop() {
        if !visited.insert(folder.clone()) {
            continue;
        }
        let shown = show(&folder);
        let room = MAX_ENTRIES.saturating_sub(listing.seen);
        if room == 0 {
            listing.leave(Left::TooLarge, &shown);
            continue;
        }
        let entries = match files.list(&folder, room).await? {
            Ok(entries) => entries,
            Err(Refusal::Absent) => continue,
            Err(why) => {
                listing.leave(reason(why), &shown);
                continue;
            }
        };
        listing.seen += entries.len();
        for (name, attributes) in entries {
            let path = [&folder, b"/".as_slice(), &name].concat();
            if attributes.kind != Kind::Folder {
                sort_in(listing, path, place, attributes);
                continue;
            }
            let shown = show(&path);
            if is_secret_name(&shown) {
                listing.leave(Left::Secret, &shown);
            } else if let Some(why) = other_reason(&shown, &listing.boot) {
                listing.leave(why, &shown);
            } else if depth + 1 >= MAX_DEPTH || path.len() > MAX_PATH {
                listing.leave(Left::TooLarge, &shown);
            } else {
                open.push((path, depth + 1));
            }
        }
    }
    Ok(())
}

fn sort_in(listing: &mut Listing, path: Vec<u8>, place: &str, attributes: Attributes) {
    let shown = show(&path);
    if is_secret_name(&shown) {
        return listing.leave(Left::Secret, &shown);
    }
    if let Some(why) = other_reason(&shown, &listing.boot) {
        return listing.leave(why, &shown);
    }
    if stored(&path).len() > MAX_PATH || attributes.size > MAX_FILE as u64 {
        return listing.leave(Left::TooLarge, &shown);
    }
    let entry = Entry {
        path,
        place: place.into(),
        attributes,
    };
    match attributes.kind {
        Kind::File => listing.files.push(entry),
        Kind::Link => listing.links.push(entry),
        // Pipes and sockets are made anew by the programs that use them.
        Kind::Folder | Kind::Other => {}
    }
}

fn reason(why: Refusal) -> Left {
    match why {
        Refusal::NoRight => Left::NoRight,
        Refusal::TooLarge => Left::TooLarge,
        Refusal::Absent | Refusal::Failed => Left::Unreadable,
    }
}

/// For people: what is not UTF-8 is replaced, and nothing invisible stays.
fn show(path: &[u8]) -> String {
    clean(&String::from_utf8_lossy(path), 1000)
}

/// The path below `files/`, in signs that every file system and the store take. Each
/// name stays its own: what is replaced is written as `%` and its byte.
fn stored(path: &[u8]) -> String {
    let path = path.strip_prefix(b"/").unwrap_or(path);
    let mut out = String::with_capacity(path.len());
    for (n, part) in path.split(|b| *b == b'/').enumerate() {
        if n > 0 {
            out.push('/');
        }
        let text = String::from_utf8_lossy(part);
        let is_text = std::str::from_utf8(part).is_ok();
        let special = text.eq_ignore_ascii_case(".git") || part.iter().all(|b| *b == b'.');
        let last = part.len().saturating_sub(1);
        let mut at = 0;
        let keep = |c: char, at: usize| {
            is_text
                && !c.is_control()
                && !"\\:*?\"<>|%".contains(c)
                && !(matches!(c, '.' | ' ') && at == last)
                && !(special && at == 0)
        };
        if is_text {
            for c in text.chars() {
                match keep(c, at) {
                    true => out.push(c),
                    false => encode(&mut out, c.encode_utf8(&mut [0; 4]).as_bytes()),
                }
                at += c.len_utf8();
            }
        } else {
            encode(&mut out, part);
        }
    }
    out
}

fn encode(out: &mut String, bytes: &[u8]) {
    for b in bytes {
        // Writing to a text cannot fail.
        let _ = write!(out, "%{b:02X}");
    }
}

/// Moves when a file comes, goes or is written. That a program changed is only likely:
/// a file written again without a change moves it as well.
pub fn fingerprint(listing: &Listing) -> Fingerprint {
    let mut groups: BTreeMap<String, String> = BTreeMap::new();
    for (kind, entries) in [("file", &listing.files), ("link", &listing.links)] {
        for e in entries {
            let line = groups.entry(group(e)).or_default();
            let a = &e.attributes;
            let _ = writeln!(
                line,
                "{kind} {} {} {:o} {}",
                stored(&e.path),
                a.size,
                a.mode,
                a.modified.unwrap_or(0)
            );
        }
    }
    if let Some(a) = listing.packages {
        let state = format!("{} {}", a.size, a.modified.unwrap_or(0));
        groups.insert("packages".into(), state);
    }
    let parts: BTreeMap<String, String> = groups
        .into_iter()
        .map(|(name, lines)| (name, sha256_hex(lines.as_bytes())))
        .collect();
    let all: String = parts.iter().map(|(n, h)| format!("{n} {h}\n")).collect();
    Fingerprint {
        method: "linux-file-list".into(),
        value: sha256_hex(all.as_bytes()),
        confidence: otc_core::Confidence::Hint,
        parts,
    }
}

/// The place and the first folder in it: enough to say what changed.
fn group(e: &Entry) -> String {
    let rest = &e.path[e.place.len().min(e.path.len())..];
    let mut parts = rest.split(|b| *b == b'/').skip(1);
    match (parts.next(), parts.next()) {
        (Some(folder), Some(_)) => format!("{}/{}", e.place, show(folder)),
        _ => e.place.clone(),
    }
}

pub struct Read {
    pub artifacts: Vec<Artifact>,
    pub manifest: serde_json::Value,
    pub missing: Vec<Text>,
}

/// Reads what was found. Secrets that only the content shows are left out here.
pub async fn read<S>(
    files: &mut Files<S>,
    mut listing: Listing,
    progress: &Progress,
) -> DriverResult<Read>
where
    S: AsyncRead + AsyncWrite + Unpin + Send,
{
    let mut artifacts = Vec::new();
    let mut described = Vec::new();
    let mut total = 0;
    let entries = std::mem::take(&mut listing.files);
    let count = entries.len() as u32;
    for (n, entry) in entries.iter().enumerate() {
        let shown = show(&entry.path);
        progress.step(n as u32, count, &shown);
        let most = MAX_FILE.min(entry.attributes.size as usize + GROWTH);
        if total + entry.attributes.size as usize > MAX_TOTAL {
            listing.leave(Left::TooLarge, &shown);
            continue;
        }
        let bytes = match files.read(&entry.path, most).await? {
            Ok(bytes) => bytes,
            Err(why) => {
                listing.leave(reason(why), &shown);
                continue;
            }
        };
        if holds_secret(&shown, &bytes) {
            listing.leave(Left::Secret, &shown);
            continue;
        }
        total += bytes.len();
        let path = stored(&entry.path);
        let a = &entry.attributes;
        described.push(json!({
            "path": path,
            "size": bytes.len(),
            "mode": format!("{:04o}", a.mode),
            "owner": a.owner.map(|(user, group)| format!("{user}:{group}")),
        }));
        let class = class_of(&shown, &entry.place);
        artifacts.push(Artifact::new(format!("files/{path}"), class, bytes));
    }
    let mut links = BTreeMap::new();
    for link in &listing.links {
        let target = match files.target(&link.path).await? {
            Ok(target) => show(&target),
            Err(_) => continue,
        };
        links.insert(show(&link.path), target);
    }
    progress.step(count, count, "");
    let left: BTreeMap<&str, &BTreeSet<String>> =
        listing.left.iter().map(|(why, l)| (why.key(), l)).collect();
    Ok(Read {
        manifest: json!({
            "form": 1,
            "folders": listing.folders,
            "files": described,
            "links": links,
            "left_out": left,
        }),
        missing: missing(&listing),
        artifacts,
    })
}

fn class_of(path: &str, place: &str) -> ArtifactClass {
    if place.starts_with("/etc") || place.starts_with("/boot") {
        return ArtifactClass::Configuration;
    }
    match is_source(path) || path.ends_with("/flows.json") {
        true => ArtifactClass::EditableSource,
        false => ArtifactClass::Configuration,
    }
}

fn missing(listing: &Listing) -> Vec<Text> {
    let mut out: Vec<Text> = Vec::new();
    for why in Left::ALL {
        let Some(paths) = listing.left.get(&why) else {
            continue;
        };
        let n = paths.len();
        let (tr, en) = match why {
            Left::Secret => (
                "parola veya anahtar içeriyor. Bunları ayrı ve güvenli bir yerde saklayın",
                "hold passwords or keys. Keep them in another, safe place",
            ),
            // Nothing is lost: they come back with the system.
            Left::FromPackages => continue,
            Left::Rebuilt => (
                "kütüphane klasörü veya sürüm geçmişi (venv, node_modules, .git). Kendi araçlarıyla yeniden kurulur",
                "are libraries or a version history (venv, node_modules, .git). Their own tools bring them back",
            ),
            Left::Changing => (
                "çalışırken sürekli değişiyor (kayıt, veritabanı). Veritabanını kendi aracıyla yedekleyin",
                "change all the time (records, databases). Back up a database with its own tool",
            ),
            Left::TooLarge => (
                "çok büyük veya yedeğin sınırını aşıyor (dosya başına 8 MB, toplam 64 MB)",
                "are too large or beyond the limit of a backup (8 MB for a file, 64 MB in all)",
            ),
            Left::NoRight => ("bu hesapla okunamıyor", "cannot be read with this account"),
            Left::Unreadable => (
                "okunurken hata verdi. Hafıza kartını denetleyin",
                "failed to read. Check the storage card",
            ),
        };
        out.push(Text::new(
            format!("{n} dosya veya klasör alınmadı: {tr}. Adları manifest.json içinde."),
            format!("{n} files or folders were left out: they {en}. manifest.json names them."),
        ));
    }
    if !listing.absent.is_empty() {
        let names = listing.absent.join(", ");
        out.push(Text::new(
            format!("Seçilen klasör cihazda yok: {names}."),
            format!("A chosen folder is not on the device: {names}."),
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stored_names_are_safe_and_stay_apart() {
        for (path, expected) in [
            (&b"/etc/hosts"[..], "etc/hosts"),
            (b"/etc/a:b", "etc/a%3Ab"),
            (b"/etc/100%", "etc/100%25"),
            (b"/etc/end.", "etc/end%2E"),
            (b"/etc/end ", "etc/end%20"),
            (b"/x/.git/y", "x/%2Egit/y"),
            (b"/x/.GIT", "x/%2EGIT"),
            (b"/x/...", "x/%2E.%2E"),
            (b"/x/a\nb", "x/a%0Ab"),
            (b"/x/\xff", "x/%FF"),
            (b"/x/systemd-\\x2d.mount", "x/systemd-%5Cx2d.mount"),
            ("/x/ölçüm".as_bytes(), "x/ölçüm"),
        ] {
            assert_eq!(stored(path), expected);
        }
    }

    #[test]
    fn rotated_records_have_one_name() {
        let mut listing = Listing::default();
        for path in ["/opt/a/run.log", "/opt/a/run.log.1", "/opt/a/run.log.2.gz"] {
            listing.leave(Left::Changing, path);
        }
        assert_eq!(listing.left[&Left::Changing].len(), 1);
        assert!(listing.left[&Left::Changing].contains("/opt/a/run.log*"));
    }
}
