use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{Duration, SystemTime},
};

use rusqlite::{
    Connection, OpenFlags,
    backup::{Backup, StepResult},
};

use crate::{StoreError, StoreResult, has_users};

/// Schema steps. Append only: a released step must never change.
const MIGRATIONS: &[&str] = &[
    include_str!("schema/001_inventory.sql"),
    include_str!("schema/002_history.sql"),
    include_str!("schema/003_screen.sql"),
    include_str!("schema/004_card_images.sql"),
    include_str!("schema/005_boards.sql"),
    include_str!("schema/006_seen_change.sql"),
    include_str!("schema/007_program_way.sql"),
    include_str!("schema/008_copies.sql"),
    include_str!("schema/009_panel_data.sql"),
    include_str!("schema/010_told.sql"),
    include_str!("schema/011_tools.sql"),
];

/// The database of an installation. Others, such as the one that a restore has fetched, are
/// copies themselves.
const FILE: &str = "otcenter.db";

/// A file beside the database whose name begins like that of the database.
fn beside(path: &Path, end: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(end);
    name.into()
}

fn copy_of(path: &Path, version: usize) -> PathBuf {
    beside(path, &format!(".v{version}"))
}

fn version_of(conn: &Connection) -> StoreResult<usize> {
    Ok(conn.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))? as usize)
}

/// Copies the database as it is now to a file beside it, for going back to the program from
/// before. Earlier copies stay until this program works, see [`Db::forget_copies`].
fn keep(conn: &Connection, path: &Path, version: usize) -> StoreResult<PathBuf> {
    let (part, copy) = (beside(path, ".part"), copy_of(path, version));
    let make = || {
        match fs::remove_file(&part) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e.into()),
            _ => {}
        }
        conn.execute("VACUUM INTO ?1", [part.to_string_lossy()])?;
        // SQLite does not wait until this file is on the disk.
        fs::File::options().write(true).open(&part)?.sync_all()?;
        Ok(fs::rename(&part, &copy)?)
    };
    if let Err(e) = make() {
        // The room is needed for the database itself.
        let _ = fs::remove_file(&part);
        return Err(e);
    }
    Ok(copy)
}

/// Whether the database is missing although copies of it lie there. Then a way back was cut off
/// between its two steps, or somebody has taken it away.
fn is_lost(path: &Path) -> bool {
    let begin = format!(
        "{}.v",
        path.file_name().unwrap_or_default().to_string_lossy()
    );
    let is_copy = |name: &str| {
        let version = name.strip_prefix(&begin);
        version.is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
    };
    let beside = path.parent().and_then(|folder| fs::read_dir(folder).ok());
    !path.exists()
        && beside.is_some_and(|mut all| {
            all.any(|e| e.is_ok_and(|e| is_copy(&e.file_name().to_string_lossy())))
        })
}

/// One SQLite connection shared by the whole process.
#[derive(Clone)]
pub struct Db {
    conn: Arc<Mutex<Connection>>,
    kept: Option<Arc<StoreResult<PathBuf>>>,
}

impl Db {
    /// Opens a database and brings it to the present schema. An earlier program cannot read it
    /// after that, so the database of an installation is copied before.
    pub fn open(path: &Path) -> StoreResult<Self> {
        let own = path.file_name().is_some_and(|name| name == FILE);
        // With an empty one the plant would be gone, and whoever comes first would own it.
        if own && !Self::finish_undo(path)? && is_lost(path) {
            return Err(StoreError::Conflict("database_missing"));
        }
        Self::prepare(Connection::open(path)?, own.then_some(path), MIGRATIONS)
    }

    pub fn in_memory() -> StoreResult<Self> {
        Self::prepare(Connection::open_in_memory()?, None, MIGRATIONS)
    }

    /// For work beside a server that may be another version, for instance the earlier one after
    /// an update that was cut off. It could not read the database any more once it is raised.
    pub fn open_as_it_is(path: &Path) -> StoreResult<Self> {
        if !path.exists() {
            return Err(match is_lost(path) {
                true => StoreError::Conflict("database_missing"),
                false => StoreError::NotFound("database"),
            });
        }
        let conn = Connection::open(path)?;
        if version_of(&conn)? < MIGRATIONS.len() {
            return Err(StoreError::Conflict("database_from_earlier_version"));
        }
        Self::prepare(conn, None, MIGRATIONS)
    }

    /// Whether an installation lies here, of whatever version. Changes nothing.
    pub fn is_set_up(path: &Path) -> StoreResult<bool> {
        if !path.exists() {
            return match is_lost(path) {
                true => Err(StoreError::Conflict("database_missing")),
                false => Ok(false),
            };
        }
        let conn = Connection::open(path)?;
        Ok(version_of(&conn)? > 0 && has_users(&conn)?)
    }

    /// A copy that nobody writes to, such as a snapshot.
    pub fn open_copy(path: &Path) -> StoreResult<Self> {
        let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        Ok(Self::of(conn, None))
    }

    fn of(conn: Connection, kept: Option<StoreResult<PathBuf>>) -> Self {
        Self {
            conn: Arc::new(Mutex::new(conn)),
            kept: kept.map(Arc::new),
        }
    }

    /// Where the database from before lies, or why there is no copy of it. `None` unless this
    /// program has just raised the schema of an installation.
    pub fn kept(&self) -> Option<&StoreResult<PathBuf>> {
        self.kept.as_deref()
    }

    /// For going back when another program fails with this database.
    pub fn before(path: &Path) -> StoreResult<Before> {
        let version = match path.exists() {
            true => version_of(&Connection::open(path)?)?,
            false => 0,
        };
        Ok(Before {
            old: made(&copy_of(path, version)),
            path: path.into(),
            version,
        })
    }

    /// For a program that was the last one to work with this database: undoes what newer ones
    /// have made of it since then. Nobody may have it open. Returns the new name of theirs.
    pub fn undo_raise(path: &Path) -> StoreResult<Option<PathBuf>> {
        if Self::finish_undo(path)? {
            return Ok(None);
        }
        let before = Before {
            path: path.into(),
            version: MIGRATIONS.len(),
            // Any copy is from after its last start, see `forget_copies`.
            old: None,
        };
        before.put_back()
    }

    /// Between the two steps of a way back there is no database for a moment. When the computer
    /// goes off just then, the second one is still to be done.
    fn finish_undo(path: &Path) -> StoreResult<bool> {
        let copy = copy_of(path, MIGRATIONS.len());
        let is_open = !path.exists() && copy.exists();
        if is_open {
            fs::rename(copy, path)?;
        }
        Ok(is_open)
    }

    /// Whether this program can work with the database, or with none at all.
    pub fn can_read(path: &Path) -> StoreResult<bool> {
        match path.exists() {
            // Not only for reading: SQLite would leave its two files beside the database then.
            true => Ok(version_of(&Connection::open(path)?)? <= MIGRATIONS.len()),
            false => Ok(!is_lost(path)),
        }
    }

    /// This program works with the database now. Nobody goes back further than to the one before
    /// it any more. A copy in its own format was made by a newer one that did not stay, and
    /// lacks what is written from now on. While that one is still there this fails.
    pub fn forget_copies(path: &Path) -> io::Result<()> {
        let copies = (1..MIGRATIONS.len()).map(|n| copy_of(path, n));
        for older in copies.rev().filter(|at| at.exists()).skip(1) {
            let _ = fs::remove_file(older);
        }
        match fs::remove_file(copy_of(path, MIGRATIONS.len())) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    }

    fn prepare(mut conn: Connection, own: Option<&Path>, steps: &[&str]) -> StoreResult<Self> {
        conn.execute_batch(
            "PRAGMA journal_mode = WAL; PRAGMA synchronous = FULL; PRAGMA foreign_keys = ON; PRAGMA busy_timeout = 5000;",
        )?;
        let done = version_of(&conn)?;
        if done > steps.len() {
            return Err(StoreError::Conflict("database_from_newer_version"));
        }
        if done == steps.len() {
            return Ok(Self::of(conn, None));
        }
        // Without room for a copy the server still starts: a plant without it is worse.
        let kept = own.filter(|_| done > 0).map(|at| keep(&conn, at, done));
        // All steps or none. A database that stands still between two versions would take the
        // place of the copy at the next start, and the earlier program could not read it.
        let tx = conn.transaction()?;
        for step in &steps[done..] {
            tx.execute_batch(step)?;
        }
        tx.pragma_update(None, "user_version", steps.len() as i64)?;
        tx.commit()?;
        Ok(Self::of(conn, kept))
    }

    /// Runs database work off the async threads.
    pub async fn run<T, F>(&self, work: F) -> StoreResult<T>
    where
        T: Send + 'static,
        F: FnOnce(&mut Connection) -> StoreResult<T> + Send + 'static,
    {
        let db = self.clone();
        tokio::task::spawn_blocking(move || db.run_blocking(work))
            .await
            .map_err(|_| StoreError::Task)?
    }

    pub fn run_blocking<T>(
        &self,
        work: impl FnOnce(&mut Connection) -> StoreResult<T>,
    ) -> StoreResult<T> {
        // A panic inside `work` rolled its transaction back, so the connection is still sound.
        let mut conn = self.conn.lock().unwrap_or_else(|p| p.into_inner());
        work(&mut conn)
    }

    /// Consistent copy of the live database, for the server's own backup.
    pub async fn snapshot(&self, to: PathBuf) -> StoreResult<()> {
        let db = self.clone();
        tokio::task::spawn_blocking(move || db.snapshot_blocking(&to))
            .await
            .map_err(|_| StoreError::Task)?
    }

    pub fn snapshot_blocking(&self, to: &Path) -> StoreResult<()> {
        let copy = |c: &mut Connection| {
            c.execute("VACUUM INTO ?1", [to.to_string_lossy()])?;
            Ok(())
        };
        let file = self.run_blocking(|c| Ok(c.path().map(PathBuf::from)))?;
        match file.filter(|f| !f.as_os_str().is_empty()) {
            // Over a connection of its own: a large database must not hold up the server.
            Some(file) => {
                let mut c = Connection::open(file)?;
                c.busy_timeout(Duration::from_secs(5))?;
                copy(&mut c)
            }
            None => self.run_blocking(copy),
        }
    }

    /// Whether the file can be read from its beginning to its end.
    pub fn is_sound(&self) -> StoreResult<bool> {
        let said: String =
            self.run_blocking(|c| Ok(c.query_row("PRAGMA quick_check(1)", [], |r| r.get(0))?))?;
        Ok(said == "ok")
    }

    /// Takes over everything from a database that [`Db::open`] has brought up to date, or
    /// nothing at all. Refused once this installation has users. `key` changes the master key,
    /// which has to happen at the same moment.
    pub fn replace_with(
        &self,
        from: &Path,
        key: impl FnOnce() -> StoreResult<()>,
    ) -> StoreResult<()> {
        let from = Connection::open(from)?;
        self.run_blocking(|c| {
            if has_users(c)? {
                return Err(StoreError::Conflict("already_set_up"));
            }
            key()?;
            match Backup::new(&from, c)?.step(-1)? {
                StepResult::Done => Ok(()),
                _ => Err(StoreError::Conflict("database_busy")),
            }
        })
    }
}

/// A database as it was before another program works with it. Nobody may have it open while
/// this is made or used.
pub struct Before {
    path: PathBuf,
    /// 0 without a database.
    version: usize,
    /// When the copy was made that lies there already, from an earlier change.
    old: Option<SystemTime>,
}

impl Before {
    /// If the schema was raised since then, the copy from before takes the place of the
    /// database, and this returns the new name of the raised one.
    pub fn put_back(&self) -> StoreResult<Option<PathBuf>> {
        if !self.path.exists() {
            return Ok(None);
        }
        let conn = Connection::open(&self.path)?;
        let now = version_of(&conn)?;
        if now <= self.version {
            return Ok(None);
        }
        let copy = copy_of(&self.path, self.version);
        let is_fresh = made(&copy).is_some_and(|at| Some(at) != self.old);
        if self.version > 0 && !is_fresh {
            return Err(StoreError::NotFound("copy"));
        }
        // SQLite would take a -wal that stays here for that of the copy.
        conn.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))?;
        conn.close().map_err(|(_, e)| e)?;
        if beside(&self.path, "-wal").exists() {
            return Err(StoreError::Conflict("database_busy"));
        }
        let raised = (1..)
            .map(|n| beside(&self.path, &format!(".v{now}-{n}")))
            .find(|at| !at.exists())
            .expect("there is always one more number");
        fs::rename(&self.path, &raised)?;
        if self.version > 0
            && let Err(e) = fs::rename(&copy, &self.path)
        {
            fs::rename(&raised, &self.path)?;
            return Err(e.into());
        }
        // The earlier program is registered next, and after a power cut it must not find the
        // raised database. When this fails it only takes a little longer.
        let new = fs::File::options().write(true).open(&self.path);
        let _ = new.and_then(|db| db.sync_all());
        Ok(Some(raised))
    }
}

/// When a file was made, if it is there.
fn made(path: &Path) -> Option<SystemTime> {
    path.metadata().and_then(|about| about.modified()).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(dir: &Path) -> Vec<String> {
        let names = fs::read_dir(dir).unwrap();
        let names = names.map(|e| e.unwrap().file_name().into_string().unwrap());
        let mut names: Vec<_> = names.collect();
        names.sort();
        names
    }

    /// What a program with so many schema steps makes or finds.
    fn program(path: &Path, steps: usize) -> StoreResult<Db> {
        Db::prepare(
            Connection::open(path).unwrap(),
            Some(path),
            &MIGRATIONS[..steps],
        )
    }

    fn note(db: &Db, text: &str) {
        db.run_blocking(|c| crate::set_setting(c, "note", &text))
            .unwrap();
    }

    fn noted(db: &Db) -> Option<String> {
        db.run_blocking(|c| crate::setting(c, "note")).unwrap()
    }

    #[test]
    fn a_look_at_the_database_of_an_earlier_version_does_not_raise_it() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(FILE);
        let said = |done: StoreResult<Db>| done.err().unwrap().to_string();
        assert!(said(Db::open_as_it_is(&path)).contains("database"));
        assert!(!Db::is_set_up(&path).unwrap());
        assert!(names(dir.path()).is_empty(), "nothing is made anew");

        let last = MIGRATIONS.len();
        drop(program(&path, last - 1).unwrap());
        assert!(said(Db::open_as_it_is(&path)).contains("database_from_earlier_version"));
        assert!(!Db::is_set_up(&path).unwrap());
        let add = "INSERT INTO user (id, username, name, role, password_hash, created_at)
             VALUES ('1', 'admin', 'Admin', 'admin', '', 0)";
        let earlier = program(&path, last - 1).unwrap();
        earlier.run_blocking(|c| Ok(c.execute(add, [])?)).unwrap();
        assert!(Db::is_set_up(&path).unwrap());
        // The earlier version goes on with it.
        drop(earlier);
        assert!(program(&path, last - 1).is_ok());
        assert_eq!(names(dir.path()), [FILE]);

        drop(Db::open(&path).unwrap());
        drop(Db::open_as_it_is(&path).unwrap());
        fs::rename(&path, dir.path().join("away")).unwrap();
        assert!(said(Db::open_as_it_is(&path)).contains("database_missing"));
        assert!(Db::is_set_up(&path).is_err());
    }

    #[test]
    fn a_copy_stays_beside_a_database_that_is_raised() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(FILE);
        let last = MIGRATIONS.len();
        let db = program(&path, last - 2).unwrap();
        assert!(db.kept().is_none(), "nothing was lost with an empty one");
        note(&db, "before");
        assert!(program(&path, last - 2).unwrap().kept().is_none());

        // Still open: the newest rows are only in the -wal.
        assert!(fs::metadata(beside(&path, "-wal")).unwrap().len() > 0);
        fs::write(copy_of(&path, 1), "from an earlier update").unwrap();
        fs::write(beside(&path, ".part"), "left by a crash").unwrap();
        let raised = program(&path, last - 1).unwrap();
        let copy = copy_of(&path, last - 2);
        assert_eq!(raised.kept().unwrap().as_ref().unwrap(), &copy);
        note(&raised, "after");
        drop((db, raised));
        let first = format!("{FILE}.v{}", last - 2);
        let oldest = format!("{FILE}.v1");
        assert_eq!(names(dir.path()), [FILE, &oldest, &first]);
        Db::forget_copies(&path).unwrap();
        assert_eq!(names(dir.path()), [FILE, &first]);
        assert_eq!(
            noted(&Db::open_copy(&copy).unwrap()).as_deref(),
            Some("before")
        );
        // The earlier program reads the copy, but not the raised database.
        assert!(program(&path, last - 2).is_err());
        drop(program(&copy, last - 2).unwrap());

        // The program in between may never have worked, so its copy does not replace the first.
        assert!(Db::open(&path).unwrap().kept().unwrap().is_ok());
        let second = format!("{FILE}.v{}", last - 1);
        let mut both = [&first, &second];
        both.sort();
        assert_eq!(names(dir.path()), [FILE, both[0], both[1]]);
        Db::forget_copies(&path).unwrap();
        assert_eq!(names(dir.path()), [FILE, &second]);
        assert!(Db::open(&path).unwrap().kept().is_none());
    }

    #[test]
    fn without_a_copy_the_database_opens_all_the_same() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(FILE);
        note(&program(&path, 3).unwrap(), "before");
        // Nothing can be written under this name.
        fs::create_dir(beside(&path, ".part")).unwrap();
        let db = Db::open(&path).unwrap();
        assert!(db.kept().unwrap().is_err());
        assert_eq!(noted(&db).as_deref(), Some("before"));
    }

    #[test]
    fn what_a_restore_has_fetched_leaves_no_copy() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("restore.db");
        drop(program(&path, 3).unwrap());
        assert!(Db::open(&path).unwrap().kept().is_none());
        assert_eq!(names(dir.path()), ["restore.db"]);
    }

    #[test]
    fn a_step_that_fails_leaves_the_version_from_before() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(FILE);
        drop(program(&path, 2).unwrap());
        let steps = [&MIGRATIONS[..3], &["CREATE nonsense"]].concat();
        let conn = Connection::open(&path).unwrap();
        assert!(Db::prepare(conn, Some(&path), &steps).is_err());
        assert_eq!(Db::before(&path).unwrap().version, 2);
        assert!(program(&path, 2).is_ok());
    }

    #[test]
    fn the_copy_takes_the_place_of_the_raised_database() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(FILE);
        note(&program(&path, 3).unwrap(), "before");
        let before = Db::before(&path).unwrap();
        assert_eq!(before.put_back().unwrap(), None, "nobody has raised it");

        for round in 1..3 {
            note(&Db::open(&path).unwrap(), "after");
            let raised = before.put_back().unwrap().unwrap();
            let name = format!(".v{}-{round}", MIGRATIONS.len());
            assert_eq!(raised, beside(&path, &name));
            assert_eq!(
                noted(&Db::open_copy(&raised).unwrap()).as_deref(),
                Some("after")
            );
            assert!(!copy_of(&path, 3).exists());
            let earlier = program(&path, 3).unwrap();
            assert_eq!(noted(&earlier).as_deref(), Some("before"));
        }
    }

    #[test]
    fn a_copy_from_another_time_is_never_put_back() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(FILE);
        note(&program(&path, 3).unwrap(), "today");
        fs::write(copy_of(&path, 3), "from last year").unwrap();
        let before = Db::before(&path).unwrap();
        // This time there was no room for a copy.
        fs::create_dir(beside(&path, ".part")).unwrap();
        let raised = Db::open(&path).unwrap();
        assert!(raised.kept().unwrap().is_err());
        drop(raised);
        assert!(matches!(before.put_back(), Err(StoreError::NotFound(_))));
        assert_eq!(noted(&Db::open(&path).unwrap()).as_deref(), Some("today"));
    }

    #[test]
    fn the_last_program_that_has_worked_gets_its_database_back() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(FILE);
        let raise = || {
            let newer = [MIGRATIONS, &["CREATE TABLE newer (x)"]].concat();
            let raised = Db::prepare(Connection::open(&path).unwrap(), Some(&path), &newer);
            assert!(raised.unwrap().kept().unwrap().is_ok());
        };
        let is_before = || noted(&Db::open(&path).unwrap()).as_deref() == Some("before");
        note(&Db::open(&path).unwrap(), "before");
        assert_eq!(Db::undo_raise(&path).unwrap(), None);
        raise();
        assert!(Db::open(&path).is_err() && !Db::can_read(&path).unwrap());
        assert!(Db::undo_raise(&path).unwrap().unwrap().exists());
        assert!(Db::can_read(&path).unwrap() && is_before());

        // A newer one has left its copy behind. What is written later is not in there, so the
        // copy goes as soon as this program works.
        let copy = copy_of(&path, MIGRATIONS.len());
        Db::open(&path).unwrap().snapshot_blocking(&copy).unwrap();
        Db::forget_copies(&path).unwrap();
        assert!(!copy.exists());
        // The next one had no room for a copy.
        raise();
        fs::remove_file(&copy).unwrap();
        let undone = Db::undo_raise(&path);
        assert!(matches!(undone, Err(StoreError::NotFound(_))));
        assert!(Db::open(&path).is_err(), "nothing was changed");
    }

    #[test]
    fn a_database_that_is_missing_beside_its_copies_is_not_made_anew() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(FILE);
        assert!(Db::can_read(&path).unwrap(), "a new installation");
        note(&Db::open(&path).unwrap(), "before");
        // The computer went off in the middle of the way back.
        fs::rename(&path, copy_of(&path, MIGRATIONS.len())).unwrap();
        fs::write(beside(&path, ".v99-1"), "raised").unwrap();
        assert!(!Db::can_read(&path).unwrap());
        assert_eq!(Db::undo_raise(&path).unwrap(), None);
        assert_eq!(noted(&Db::open(&path).unwrap()).as_deref(), Some("before"));
        // This program does the same when it starts, and any other one leaves everything.
        fs::rename(&path, copy_of(&path, MIGRATIONS.len())).unwrap();
        assert_eq!(noted(&Db::open(&path).unwrap()).as_deref(), Some("before"));
        fs::rename(&path, copy_of(&path, 1)).unwrap();
        let refused = Db::open(&path).err();
        assert!(matches!(
            refused,
            Some(StoreError::Conflict("database_missing"))
        ));
        assert!(!path.exists());
        // Only one that was put out of the way: that is a new beginning.
        fs::remove_file(copy_of(&path, 1)).unwrap();
        assert!(Db::can_read(&path).unwrap() && Db::open(&path).is_ok());
    }

    #[test]
    fn a_database_that_was_not_there_goes_out_of_the_way() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(FILE);
        let before = Db::before(&path).unwrap();
        assert_eq!(before.put_back().unwrap(), None);
        drop(Db::open(&path).unwrap());
        assert!(before.put_back().unwrap().unwrap().exists());
        assert!(!path.exists());
        assert!(program(&path, 3).is_ok());
    }
}
