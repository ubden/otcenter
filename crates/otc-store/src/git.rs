//! The git repository of one device: a manifest, pointers to the original files and their
//! readable text. It can be cloned and read with any git client.

use std::path::Path;

use git2::{
    FileMode, ObjectType, Oid, Repository, RepositoryInitOptions, Signature, Time, TreeWalkMode,
    TreeWalkResult, build::TreeUpdateBuilder,
};

use crate::{StoreError, StoreResult};

const ATTRIBUTES: &str = "files/** filter=lfs diff=lfs merge=lfs -text\ntext/** text eol=lf\n";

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
