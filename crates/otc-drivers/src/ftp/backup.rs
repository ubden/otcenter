//! Reads the files of the table. Only what the device lists is asked for, and a file
//! counts only when the device confirmed its end and its size is right.

use std::collections::BTreeSet;

use otc_core::{Artifact, ArtifactClass, Capture, DriverError, DriverResult, Progress, Text};
use tokio::time::sleep;

use super::{
    client::FtpClient,
    identity::identity,
    listing::{Entry, Kind},
    place::{class_of, join},
    profile::{APPLICATION, BOOT_CHECK, Brand, Profile, SOURCE, VERSION, fits},
    reply::Reply,
};
use crate::boards::some_of;

const MOST_FOLDERS: usize = 200;
/// The store of versions takes little more.
const LONGEST_PATH: usize = 380;

#[derive(Debug, PartialEq, Eq)]
struct Found {
    folder: String,
    entry: Entry,
    class: ArtifactClass,
    steady: bool,
}

impl Found {
    fn path(&self) -> String {
        join(&self.folder, &self.entry.name)
    }
}

/// `A:/snapshot/1.bmp` becomes `A/snapshot/1.bmp`.
fn stored(path: &str) -> String {
    path.replace(':', "").trim_start_matches('/').to_owned()
}

/// What stays out of the backup, by reason.
#[derive(Default)]
struct Gaps {
    refused: BTreeSet<String>,
    other: BTreeSet<String>,
    unread: BTreeSet<String>,
    unsure: BTreeSet<String>,
    changing: BTreeSet<String>,
    beyond: BTreeSet<String>,
}

impl Gaps {
    /// The code for "not there" and "no right" is the same, so the words of the device
    /// stay with it.
    fn refuse(&mut self, path: &str, reply: &Reply) {
        self.refused.insert(format!("{path} ({})", reply.shown()));
    }

    fn texts(&self) -> Vec<Text> {
        [
            (
                &self.refused,
                "Cihazda yok ya da hesabın izni yetmiyor",
                "Not on the device, or the account has no right to it",
            ),
            (
                &self.other,
                "Bu sürücünün tanımadığı, alınmayan öğeler",
                "Left out because this driver does not know them",
            ),
            (
                &self.unread,
                "Dosya listesinin anlaşılamayan satırları",
                "Lines of the file list that could not be read",
            ),
            (
                &self.unsure,
                "Boyu öğrenilemediği için alınmayan dosyalar",
                "Left out because the device does not tell their size",
            ),
            (
                &self.changing,
                "Okunurken değiştiği için alınmayan dosyalar",
                "Left out because they changed while they were being read",
            ),
            (
                &self.beyond,
                "Yedek sınırını aştığı için alınmayan öğeler",
                "Left out because the backup would become too large",
            ),
        ]
        .into_iter()
        .filter(|(names, ..)| !names.is_empty())
        .map(|(names, tr, en)| {
            let names: Vec<_> = names.iter().map(String::as_str).collect();
            let names = some_of(&names);
            Text::new(format!("{tr}: {names}"), format!("{en}: {names}"))
        })
        .collect()
    }
}

/// Lists the folders of the table, or only those that belong to the program.
async fn survey(c: &mut FtpClient, only_steady: bool, gaps: &mut Gaps) -> DriverResult<Vec<Found>> {
    let mut found = Vec::new();
    let mut open: Vec<(usize, String)> = (c.settings.places.iter().enumerate().rev())
        .filter(|(_, place)| place.folder.steady || !only_steady)
        .map(|(at, place)| (at, place.path.clone()))
        .collect();
    let mut visited = 0;
    while let Some((at, folder)) = open.pop() {
        if visited == MOST_FOLDERS {
            gaps.beyond.insert(folder);
            continue;
        }
        visited += 1;
        let listing = match c.enter(&folder).await? {
            Ok(()) => c.list().await?,
            Err(reply) => Err(reply),
        };
        let listing = match listing {
            Ok(listing) => listing,
            Err(reply) => {
                gaps.refuse(&folder, &reply);
                continue;
            }
        };
        gaps.unread.extend(listing.unread);
        let places = &c.settings.places;
        for entry in listing.entries {
            let path = join(&folder, &entry.name);
            match (entry.kind, class_of(places, &folder, &entry.name)) {
                (Kind::Folder, _) if places[at].depth_of(&path).is_some() => open.push((at, path)),
                (Kind::File, Some(class)) if path.len() <= LONGEST_PATH => found.push(Found {
                    folder: folder.clone(),
                    entry,
                    class,
                    steady: places[at].folder.steady,
                }),
                _ => {
                    gaps.other.insert(path);
                }
            }
        }
    }
    found.sort_by_key(Found::path);
    Ok(found)
}

/// `None` when the file has to stay out, with the reason in `gaps`.
async fn fetch(
    c: &mut FtpClient,
    file: &Found,
    room: u64,
    gaps: &mut Gaps,
) -> DriverResult<Option<Vec<u8>>> {
    let path = file.path();
    if let Err(reply) = c.enter(&file.folder).await? {
        gaps.refuse(&path, &reply);
        return Ok(None);
    }
    let Some(size) = c.size_of(&file.entry).await? else {
        gaps.unsure.insert(path);
        return Ok(None);
    };
    if size > room {
        gaps.beyond.insert(path);
        return Ok(None);
    }
    match c.fetch(&file.entry.name, room).await? {
        // Codes from 400 to 499 mean "not now", which is no protection.
        Err(reply) if file.steady && reply.code < 500 => {
            return Err(DriverError::Precondition(format!(
                "{path} cannot be read right now ({})",
                reply.shown()
            )));
        }
        Err(reply) => gaps.refuse(&path, &reply),
        Ok(bytes) if bytes.len() as u64 == size => return Ok(Some(bytes)),
        Ok(bytes) if file.steady => {
            return Err(DriverError::Precondition(format!(
                "{path} has {size} bytes in the list, but {} arrived; it was changed meanwhile",
                bytes.len()
            )));
        }
        Ok(_) => {
            gaps.changing.insert(path);
        }
    }
    Ok(None)
}

pub async fn read(c: &mut FtpClient, progress: &Progress) -> DriverResult<Capture> {
    let profile = c.settings.profile;
    let is_essential =
        |name: &str| (profile.essential).is_none_or(|essential| fits(essential, name));
    let mut gaps = Gaps::default();
    let mut found = survey(c, false, &mut gaps).await?;
    if !found.iter().any(|f| is_essential(&f.entry.name)) {
        return Err(nothing(profile, &gaps));
    }
    let program = found.extract_if(.., |f| f.steady).collect::<Vec<_>>();
    if !profile.settle.is_zero() {
        progress.step(0, program.len() as u32, &program[0].entry.name);
        sleep(profile.settle).await;
        if survey(c, true, &mut Gaps::default()).await? != program {
            return Err(DriverError::Precondition(
                "the backup on the card is being written right now".into(),
            ));
        }
    }
    // Should the space run out, the program comes first.
    let files: Vec<&Found> = program.iter().chain(&found).collect();
    let (taken, beyond) = files.split_at(files.len().min(profile.most_files));
    gaps.beyond.extend(beyond.iter().map(|f| f.path()));

    let total = taken.len() as u32;
    let mut room = profile.most_bytes;
    let mut artifacts = Vec::new();
    for (done, file) in taken.iter().enumerate() {
        progress.step(done as u32, total, &file.entry.name);
        if let Some(bytes) = fetch(c, file, room, &mut gaps).await? {
            room -= bytes.len() as u64;
            artifacts.push(Artifact::new(stored(&file.path()), file.class, bytes));
        }
    }
    if !program.is_empty() && survey(c, true, &mut Gaps::default()).await? != program {
        return Err(DriverError::Precondition(
            "the files were changed while they were being read".into(),
        ));
    }
    let holds = |wanted: &str| {
        artifacts
            .iter()
            .any(|a| a.path.rsplit('/').next().is_some_and(|n| fits(wanted, n)))
    };
    if artifacts.is_empty() || !profile.essential.is_none_or(holds) {
        return Err(nothing(profile, &gaps));
    }
    progress.step(total, total, "");

    let mut missing = Vec::new();
    if profile.brand == Brand::Schneider {
        if !holds(SOURCE) {
            missing.push(Text::new(
                "Kaynak proje cihazda yok. Derlenmiş uygulama Machine Expert'te düzenlenemez.",
                "The source project is not in the device. The compiled application cannot be edited in Machine Expert.",
            ));
        }
        if !holds(BOOT_CHECK) {
            missing.push(Text::new(
                "Application.crc alınamadı. Uygulama bu dosya olmadan geri yüklenemez.",
                "Application.crc could not be read. Without it the application cannot be restored.",
            ));
        }
    }
    if let (Brand::Omron, Some(backup)) = (
        profile.brand,
        program.iter().find(|f| is_essential(&f.entry.name)),
    ) {
        let date = match backup.entry.date.as_str() {
            "" => "?",
            date => date,
        };
        missing.push(Text::new(
            format!("Yedeğin karta yazılmasından sonraki değişiklikler. Dosyanın cihazdaki tarihi: {date}; cihazın saati yanlış olabilir."),
            format!("Changes made after the backup was written to the card. Date of the file on the device: {date}; its clock may be wrong."),
        ));
    }
    missing.extend(gaps.texts());
    missing.extend(always_missing(profile.brand));

    let version = join(&stored(VERSION.0), VERSION.1);
    let version = (artifacts.iter()).find(|a| a.path.eq_ignore_ascii_case(&version));
    let identity = identity(
        profile.brand,
        &c.greeting.text,
        version.map(|a| a.bytes.as_slice()),
    );
    let included: BTreeSet<_> = artifacts.iter().map(|a| a.class).collect();
    Ok(Capture {
        identity,
        artifacts,
        included: included.into_iter().collect(),
        missing,
        // Nobody has shown yet that a device can be brought back from these files.
        restorable: false,
    })
}

fn nothing(profile: &Profile, gaps: &Gaps) -> DriverError {
    let refused: Vec<_> = gaps.refused.iter().map(String::as_str).collect();
    let refused = some_of(&refused);
    match profile.brand {
        Brand::Schneider if gaps.refused.iter().any(|r| r.starts_with(APPLICATION)) => {
            DriverError::Protected(format!(
                "the application cannot be read with this account: {refused}. The account needs \
                 the right VIEW for FTP; it is also possible that this firmware keeps its files \
                 elsewhere"
            ))
        }
        Brand::Schneider => {
            DriverError::Unsupported(format!("there is no application in {APPLICATION}"))
        }
        Brand::Omron if gaps.refused.iter().any(|r| r.contains("Backup.dat")) => {
            DriverError::Protected(format!("the backup cannot be read: {refused}"))
        }
        Brand::Omron => DriverError::Precondition(format!(
            "there is no backup on the SD card, or no card in the controller {refused}. Write \
             one with the DIP switches, Sysmac Studio or BackupToMemoryCard; it is never \
             started from here"
        )),
        _ => {
            let why: Vec<_> = gaps.texts().into_iter().map(|t| t.en).collect();
            let why = why.join(". ");
            DriverError::Precondition(format!("the panel gave no data files. {why}"))
        }
    }
}

fn always_missing(brand: Brand) -> Vec<Text> {
    match brand {
        Brand::Schneider => vec![
            Text::new(
                "Çevrimiçi yapılıp açılış uygulamasına kaydedilmemiş değişiklikler. Okunan, cihazda saklanan uygulamadır.",
                "Online changes that were not saved to the boot application. What is read is the application stored in the device.",
            ),
            Text::new(
                "Kalıcı değişkenlerin değerleri, sertifikalar ve SD kart.",
                "Values of retained variables, certificates and the SD card.",
            ),
        ],
        Brand::Omron => vec![
            Text::new(
                "Düzenlenebilir Sysmac Studio projesi ve Safety birimlerinin verisi.",
                "The editable Sysmac Studio project and the data of the safety units.",
            ),
            Text::new(
                "Yedeğin içindeki program kaynağı korumalı olabilir; bu, dosyadan anlaşılmaz.",
                "The program source inside the backup may be protected; the file does not show it.",
            ),
        ],
        Brand::Got2000 | Brand::Dop100 => vec![no_project()],
        Brand::Weintek => vec![
            no_project(),
            Text::new(
                "Reçetelerin son bir dakikadaki değişiklikleri; panel dosyaya dakikada bir yazar.",
                "Recipe changes of the last minute; the panel writes the file once a minute.",
            ),
        ],
    }
}

fn no_project() -> Text {
    Text::new(
        "Panel projesi. FTP ile yalnızca veri dosyaları alınabilir.",
        "The project of the panel. FTP only gives its data files.",
    )
}
