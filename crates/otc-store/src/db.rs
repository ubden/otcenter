use std::{
    path::Path,
    sync::{Arc, Mutex},
};

use rusqlite::Connection;

use crate::{StoreError, StoreResult};

/// Schema steps. Append only: a released step must never change.
const MIGRATIONS: &[&str] = &[
    include_str!("schema/001_inventory.sql"),
    include_str!("schema/002_history.sql"),
    include_str!("schema/003_screen.sql"),
    include_str!("schema/004_card_images.sql"),
    include_str!("schema/005_boards.sql"),
    include_str!("schema/006_seen_change.sql"),
    include_str!("schema/007_program_way.sql"),
];

/// One SQLite connection shared by the whole process.
#[derive(Clone)]
pub struct Db(Arc<Mutex<Connection>>);

impl Db {
    pub fn open(path: &Path) -> StoreResult<Self> {
        Self::prepare(Connection::open(path)?)
    }

    pub fn in_memory() -> StoreResult<Self> {
        Self::prepare(Connection::open_in_memory()?)
    }

    fn prepare(mut conn: Connection) -> StoreResult<Self> {
        conn.execute_batch(
            "PRAGMA journal_mode = WAL; PRAGMA synchronous = FULL; PRAGMA foreign_keys = ON; PRAGMA busy_timeout = 5000;",
        )?;
        let done: usize =
            conn.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))? as usize;
        if done > MIGRATIONS.len() {
            return Err(StoreError::Conflict("database_from_newer_version"));
        }
        for (i, step) in MIGRATIONS.iter().enumerate().skip(done) {
            let tx = conn.transaction()?;
            tx.execute_batch(step)?;
            tx.pragma_update(None, "user_version", (i + 1) as i64)?;
            tx.commit()?;
        }
        Ok(Self(Arc::new(Mutex::new(conn))))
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
        let mut conn = self.0.lock().unwrap_or_else(|p| p.into_inner());
        work(&mut conn)
    }

    /// Consistent copy of the live database, for the server's own backup.
    pub async fn snapshot(&self, to: std::path::PathBuf) -> StoreResult<()> {
        self.run(move |c| {
            c.execute("VACUUM INTO ?1", [to.to_string_lossy()])?;
            Ok(())
        })
        .await
    }
}
