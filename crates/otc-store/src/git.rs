//! The git repository of one device: a manifest, pointers to the original files and their
//! readable text. It can be cloned and read with any git client.
//!
//! A pointer is written like one of Git LFS, but nothing asks that program to put the original
//! file in its place. During a clone it looks for the files only inside the repository, does not
//! find them, and leaves the whole folder empty.

use std::{
    io::{Read, Write},
    path::{Path, PathBuf},
};

use git2::{
    FileMode, Indexer, ObjectType, Oid, Repository, RepositoryInitOptions, Signature, Time,
    TreeWalkMode, TreeWalkResult, build::TreeUpdateBuilder,
};

use crate::{StoreError, StoreResult};

const ATTRIBUTES: &str = "files/** -text\ntext/** text eol=lf\n";

pub struct Repo(Repository);

/// One file of a commit.
pub struct Tracked<'a> {
    pub path: &'a str,
    pub sha256: &'a str,
    pub size: u64,
    /// Readable text as `(path below the file, body)`.
    pub texts: &'a [(String, String)],
}

pub struct NewCommit<'a> {
    pub branch: &'a str,
    pub parent: Option<&'a str>,
    pub manifest: &'a str,
    pub files: Vec<Tracked<'a>>,
    pub author: &'a str,
    pub at_ms: i64,
    pub message: &'a str,
}

/// A text of a version, addressed by its file and its path below that file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextEntry {
    pub file: String,
    pub path: String,
    /// Equal ids mean equal text.
    pub id: String,
}

fn pointer(sha256: &str, size: u64) -> String {
    format!("version https://git-lfs.github.com/spec/v1\noid sha256:{sha256}\nsize {size}\n")
}

/// Marks the folder with the texts derived from a file, next to nothing a vendor would name so.
const SEPARATOR: &str = "@text/";

impl Repo {
    pub fn open(dir: &Path) -> StoreResult<Self> {
        if let Ok(repo) = Repository::open_bare(dir) {
            return Ok(Self(repo));
        }
        let mut options = RepositoryInitOptions::new();
        // A template folder of an installed git could bring hooks along.
        options
            .bare(true)
            .external_template(false)
            .initial_head("device")?;
        Ok(Self(Repository::init_opts(dir, &options)?))
    }

    /// Writes a commit and points the branch to it. An unrecorded commit left behind by a
    /// crash is dropped, because the parent comes from the database.
    pub fn commit(&self, c: &NewCommit) -> StoreResult<String> {
        let repo = &self.0;
        let empty = repo.find_tree(repo.treebuilder(None)?.write()?)?;
        let mut tree = TreeUpdateBuilder::new();
        let mut add = |path: &str, bytes: &[u8]| -> StoreResult<()> {
            tree.upsert(path, repo.blob(bytes)?, FileMode::Blob)?;
            Ok(())
        };
        add(".gitattributes", ATTRIBUTES.as_bytes())?;
        add("manifest.json", c.manifest.as_bytes())?;
        for f in &c.files {
            add(
                &format!("files/{}", f.path),
                pointer(f.sha256, f.size).as_bytes(),
            )?;
            for (path, body) in f.texts {
                add(
                    &format!("text/{}{SEPARATOR}{path}", f.path),
                    body.as_bytes(),
                )?;
            }
        }
        let tree = repo.find_tree(tree.create_updated(repo, &empty)?)?;
        let time = Time::new(c.at_ms / 1000, 0);
        let name = if c.author.is_empty() {
            "unknown"
        } else {
            c.author
        };
        let author = Signature::new(name, "history@otcenter.invalid", &time)?;
        let committer = Signature::new("OTCenter", "history@otcenter.invalid", &time)?;
        let parent = c
            .parent
            .map(|p| repo.find_commit(Oid::from_str(p)?))
            .transpose()?;
        let id = repo.commit(
            None,
            &author,
            &committer,
            c.message,
            &tree,
            &parent.iter().collect::<Vec<_>>(),
        )?;
        repo.reference(&format!("refs/heads/{}", c.branch), id, true, "version")?;
        Ok(id.to_string())
    }

    pub fn has(&self, commit: &str) -> bool {
        Oid::from_str(commit).is_ok_and(|id| self.0.find_commit(id).is_ok())
    }

    /// Whether `old` is an earlier state of `new`, or the same.
    pub fn leads_to(&self, old: &str, new: &str) -> bool {
        let ids = Oid::from_str(old).and_then(|o| Ok((o, Oid::from_str(new)?)));
        ids.is_ok_and(|(old, new)| {
            old == new || self.0.graph_descendant_of(new, old).unwrap_or(false)
        })
    }

    /// Packs everything that `wanted` commits need besides what `known` ones have, into a new
    /// `.pack` in `dir` with its `.idx` beside it. `None` when nothing is missing.
    pub fn pack(
        &self,
        wanted: &[&str],
        known: &[&str],
        dir: &Path,
    ) -> StoreResult<Option<PathBuf>> {
        let mut walk = self.0.revwalk()?;
        for id in wanted {
            walk.push(Oid::from_str(id)?)?;
        }
        for id in known.iter().filter(|id| self.has(id)) {
            walk.hide(Oid::from_str(id)?)?;
        }
        let mut pack = self.0.packbuilder()?;
        pack.insert_walk(&mut walk)?;
        if pack.object_count() == 0 {
            return Ok(None);
        }
        pack.write(dir, 0)?;
        let name = pack.name()?.unwrap_or_default();
        Ok(Some(dir.join(format!("pack-{name}.pack"))))
    }

    /// Takes in a pack that [`Repo::pack`] has made. Its objects are checked and get a new
    /// index. Packs of the same history may come in any order.
    pub fn unpack(&self, mut pack: impl Read) -> StoreResult<()> {
        let dir = self.0.path().join("objects").join("pack");
        std::fs::create_dir_all(&dir)?;
        let mut indexer = Indexer::new(None, &dir, 0, false)?;
        std::io::copy(&mut pack, &mut indexer)?;
        indexer.flush()?;
        indexer.commit()?;
        self.0.odb()?.refresh()?;
        Ok(())
    }

    pub fn set_branch(&self, branch: &str, commit: &str) -> StoreResult<()> {
        let id = self.0.find_commit(Oid::from_str(commit)?)?.id();
        let name = format!("refs/heads/{branch}");
        self.0.reference(&name, id, true, "restore")?;
        Ok(())
    }

    pub fn texts(&self, commit: &str) -> StoreResult<Vec<TextEntry>> {
        let tree = self.0.find_commit(Oid::from_str(commit)?)?.tree()?;
        let Ok(root) = tree.get_path(Path::new("text")) else {
            return Ok(vec![]);
        };
        let mut found = vec![];
        self.0
            .find_tree(root.id())?
            .walk(TreeWalkMode::PreOrder, |dir, e| {
                if e.kind() == Some(ObjectType::Blob)
                    && let Ok(name) = e.name()
                    && let Some((file, below)) = format!("{dir}{name}").split_once(SEPARATOR)
                {
                    found.push(TextEntry {
                        file: file.into(),
                        path: below.into(),
                        id: e.id().to_string(),
                    });
                }
                TreeWalkResult::Ok
            })?;
        Ok(found)
    }

    pub fn text(&self, id: &str) -> StoreResult<String> {
        let blob = self.0.find_blob(Oid::from_str(id)?)?;
        Ok(String::from_utf8_lossy(blob.content()).into_owned())
    }
}

impl From<git2::Error> for StoreError {
    fn from(e: git2::Error) -> Self {
        Self::Git(e.message().to_string())
    }
}
