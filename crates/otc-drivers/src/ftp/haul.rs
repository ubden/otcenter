//! Fetches the data files of a panel one by one: recipes, alarms and history. The project of
//! the panel is not among them, so nothing here is a backup.

use std::{
    collections::{BTreeMap, BTreeSet},
    time::Duration,
};

use otc_core::{ArtifactClass, DriverError, DriverResult, Endpoint};
use tokio::time::{Instant, sleep};

use super::{
    FtpDriver,
    backup::{Found, Gaps, fetch, stored, survey},
    client::{FtpClient, Patience},
    listing::Kind,
    settings::Settings,
};

/// Added to the time of a haul for the last look at the folders.
const CLOSING: Duration = Duration::from_secs(30);

/// How long one haul may take.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    /// For the lists and all files. A file that is still on its way then is given up.
    pub time: Duration,
    /// How long one file may come far too slowly before it is given up.
    pub patience: Duration,
}

/// A file as the panel lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataFile {
    /// `A:/alarm/1.csv` becomes `A/alarm/1.csv`.
    pub path: String,
    /// The name alone says that it is a recipe. Not every family can be told apart that way.
    pub is_recipe: bool,
    /// `None` when the list does not tell it.
    pub size: Option<u64>,
    /// In the words of the panel, whose clock may be wrong.
    pub date: String,
}

/// What a second look at a file has found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Again {
    Same,
    Changed,
    Gone,
    /// Its folder could not be listed any more.
    Unknown,
}

/// Why something stays out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Why {
    /// Not there, or the account has no right to it. The panel gives one answer for both.
    Refused,
    /// A kind of file that is not read.
    Unknown,
    /// A line of the list that nobody understands, such as a name in a foreign encoding.
    Unread,
    /// The panel does not tell its size, so nobody would see that something is missing.
    NoSize,
    Changing,
    TooLarge,
    /// It came so slowly that it was given up.
    Slow,
    /// The time was over before it came or while it was on its way.
    Late,
}

/// One connection, from the sign-in to the last file.
pub struct Haul {
    client: FtpClient,
    found: Vec<Found>,
    gaps: Gaps,
    ep: Endpoint,
    limits: Limits,
    /// The end of everything.
    end: Instant,
    /// No file is on its way after this.
    until: Instant,
    has_given_up: bool,
}

impl Haul {
    /// Whether these settings make sense, without asking the panel.
    pub fn check(ep: &Endpoint) -> DriverResult<()> {
        Settings::of(ep, FtpDriver::HMI.0).map(drop)
    }

    /// Signs in and lists everything that may be read.
    pub async fn open(ep: &Endpoint, limits: Limits) -> DriverResult<Self> {
        let began = Instant::now();
        let last = began + limits.time;
        let mut client = FtpClient::open(ep, FtpDriver::HMI.0).await?;
        client.hurry(
            last,
            Patience {
                until: last,
                slow: limits.patience,
            },
        );
        let mut gaps = Gaps::default();
        let found = survey(&mut client, false, &mut gaps).await;
        let mut roots = client.settings.places.iter().map(|p| &p.path);
        let found = match found {
            Ok(_) if roots.all(|root| gaps.refused.contains_key(root)) => {
                Err(DriverError::Precondition(format!(
                    "the panel shows none of its data folders: {}. Is the card or the USB stick in?",
                    gaps.refusals().into_iter().collect::<Vec<_>>().join(", ")
                )))
            }
            other => other,
        };
        match found {
            Ok(found) => {
                let mut haul = Self {
                    client,
                    found,
                    gaps,
                    ep: ep.clone(),
                    limits,
                    end: last + CLOSING,
                    // The second look at the folders takes about as long as this first one.
                    until: last - began.elapsed().min(limits.time / 2),
                    has_given_up: false,
                };
                haul.hurry();
                Ok(haul)
            }
            Err(e) => {
                client.leave().await;
                Err(e)
            }
        }
    }

    fn hurry(&mut self) {
        let patience = Patience {
            until: self.until,
            slow: self.limits.patience,
        };
        self.client.hurry(self.end, patience);
    }

    /// Whether the time for files is over.
    pub fn is_late(&self) -> bool {
        Instant::now() >= self.until
    }

    /// How many files were given up because they came too slowly.
    pub fn slow(&self) -> usize {
        self.gaps.slow.len()
    }

    /// Signs in again when the session did not survive a file that was given up. The account
    /// was accepted a moment ago. Any other loss of the connection stays one.
    async fn come_back(&mut self) -> DriverResult<()> {
        if self.client.is_open() || !self.has_given_up {
            return Ok(());
        }
        let mut tries = 0;
        self.client = loop {
            // A panel with a single place has to notice first that it is free.
            sleep(Duration::from_secs(1)).await;
            match FtpClient::open(&self.ep, FtpDriver::HMI.0).await {
                Err(DriverError::Precondition(_)) if tries < 5 => tries += 1,
                other => break other?,
            }
        };
        self.hurry();
        Ok(())
    }

    pub fn files(&self) -> Vec<DataFile> {
        let files = self.found.iter().map(|f| DataFile {
            path: stored(&f.path()),
            is_recipe: f.class == ArtifactClass::Recipes,
            size: f.entry.size,
            date: f.entry.date.clone(),
        });
        files.collect()
    }

    /// Whether a file that is not in the list is surely gone: its place was looked at, and
    /// every line of the lists was understood.
    pub fn has_seen_place_of(&self, path: &str) -> bool {
        let below = |folder: &str| {
            let folder = stored(folder);
            let folder = folder.trim_end_matches('/');
            folder.is_empty()
                || path
                    .strip_prefix(folder)
                    .is_some_and(|r| r.starts_with('/'))
        };
        let mut unseen = self.gaps.refused.keys().chain(&self.gaps.beyond);
        // With so many folders left out the comparison would take long.
        self.gaps.beyond.len() <= 1000
            && self.gaps.unread.is_empty()
            && (self.client.settings.places.iter()).any(|p| below(&p.path))
            && !unseen.any(|folder| below(folder))
    }

    /// Fetches file number `at` of the list. `None` when it stays out; [`Haul::close`] says
    /// why. A file that `grows` may have become longer since it was listed.
    pub async fn fetch(
        &mut self,
        at: usize,
        most: u64,
        grows: bool,
    ) -> DriverResult<Option<Vec<u8>>> {
        let path = self.found[at].path();
        if self.is_late() {
            self.gaps.late.insert(path);
            return Ok(None);
        }
        self.come_back().await?;
        let began = Instant::now();
        let file = &self.found[at];
        let bytes = fetch(&mut self.client, file, most, grows, &mut self.gaps).await?;
        // With half of the time for itself alone, it would be late again and again.
        if began.elapsed() >= self.limits.time / 2 && self.gaps.late.remove(&path) {
            self.gaps.slow.insert(path.clone());
        }
        self.has_given_up |= self.gaps.slow.contains(&path) || self.gaps.late.contains(&path);
        Ok(bytes)
    }

    /// Lists the folders of these files once more. A file that has disappeared is no gap, and
    /// one that has changed can be fetched again.
    pub async fn look_again(&mut self, files: &[usize]) -> DriverResult<BTreeMap<usize, Again>> {
        let folders: BTreeSet<_> = files
            .iter()
            .map(|i| self.found[*i].folder.clone())
            .collect();
        let mut result = BTreeMap::new();
        if !folders.is_empty() {
            self.come_back().await?;
        }
        for folder in folders {
            let listing = match self.client.enter(&folder).await? {
                Ok(()) => self.client.list().await?.ok(),
                Err(_) => None,
            };
            for at in files {
                let file = &mut self.found[*at];
                if file.folder != folder {
                    continue;
                }
                let now = listing.as_ref().map(|l| {
                    let mut files = l.entries.iter().filter(|e| e.kind == Kind::File);
                    files.find(|e| e.name == file.entry.name)
                });
                let again = match now {
                    None => Again::Unknown,
                    Some(None) => Again::Gone,
                    Some(Some(entry)) if *entry == file.entry => Again::Same,
                    Some(Some(entry)) => {
                        file.entry = entry.clone();
                        Again::Changed
                    }
                };
                if matches!(again, Again::Gone | Again::Changed) {
                    self.gaps.refused.remove(&file.path());
                    self.gaps.changing.remove(&file.path());
                }
                result.insert(*at, again);
            }
        }
        Ok(result)
    }

    /// Says goodbye, and returns what stayed out. Names are as the panel writes them.
    pub async fn close(self) -> Vec<(Why, String)> {
        self.client.leave().await;
        let refusals = self.gaps.refusals();
        let gaps = self.gaps;
        [
            (Why::Refused, refusals),
            (Why::Unknown, gaps.other),
            (Why::Unread, gaps.unread),
            (Why::NoSize, gaps.unsure),
            (Why::Changing, gaps.changing),
            (Why::TooLarge, gaps.beyond),
            (Why::Slow, gaps.slow),
            (Why::Late, gaps.late),
        ]
        .into_iter()
        .flat_map(|(why, names)| names.into_iter().map(move |name| (why, name)))
        .collect()
    }
}
