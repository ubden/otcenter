use std::sync::OnceLock;

use argon2::{
    Argon2,
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
};
use rand::{TryRng, rngs::SysRng};
use rusqlite::{Connection, OptionalExtension, Row, params};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use ts_rs::TS;

use crate::{
    StoreError, StoreResult,
    areas::clean_name,
    new_id, now_ms,
    status::{enum_from, enum_text},
};

/// Ordered from least to most trusted; comparisons rely on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Role {
    /// Sees everything, changes nothing.
    Viewer,
    /// Also acknowledges alarms, starts backups and opens screens in view-only mode.
    Operator,
    /// Also edits devices, takes control of screens and prepares restores.
    Engineer,
    /// Also manages users, storage and network access.
    Admin,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct User {
    pub id: String,
    pub username: String,
    pub name: String,
    pub role: Role,
    pub disabled: bool,
    pub created_at: i64,
}

/// A user as the administrator sees it.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct Account {
    #[serde(flatten)]
    pub user: User,
    /// Last time somebody signed in with this account, as the audit trail says.
    pub last_login: Option<i64>,
}

const COLUMNS: &str = "id, username, name, role, disabled, created_at";
const SESSION_MS: i64 = 12 * 3600 * 1000;

fn row(r: &Row) -> rusqlite::Result<User> {
    Ok(User {
        id: r.get(0)?,
        username: r.get(1)?,
        name: r.get(2)?,
        role: enum_from(r.get(3)?)?,
        disabled: r.get(4)?,
        created_at: r.get(5)?,
    })
}

/// Fills an array from the operating system's generator.
pub fn random_bytes<const N: usize>() -> StoreResult<[u8; N]> {
    let mut b = [0u8; N];
    SysRng
        .try_fill_bytes(&mut b)
        .map_err(|_| StoreError::Crypto("no random source"))?;
    Ok(b)
}

fn hash_password(password: &str) -> StoreResult<String> {
    if password.chars().count() < 10 || password.len() > 1024 {
        return Err(StoreError::Invalid("password_too_short"));
    }
    Ok(Argon2::default()
        .hash_password(password.as_bytes())
        .map_err(|_| StoreError::Crypto("password hash"))?
        .to_string())
}

pub fn has_users(c: &Connection) -> StoreResult<bool> {
    Ok(c.query_row("SELECT EXISTS (SELECT 1 FROM user)", [], |r| r.get(0))?)
}

pub fn users(c: &Connection) -> StoreResult<Vec<User>> {
    let mut q = c.prepare(&format!("SELECT {COLUMNS} FROM user ORDER BY name"))?;
    Ok(q.query_map([], row)?.collect::<Result<_, _>>()?)
}

pub fn accounts(c: &Connection) -> StoreResult<Vec<Account>> {
    // A name can be given away again, so only what happened since counts.
    let mut q = c.prepare(&format!(
        "SELECT {COLUMNS}, (SELECT MAX(at) FROM audit WHERE action = 'login'
             AND actor = user.username AND at >= user.created_at)
         FROM user ORDER BY name"
    ))?;
    let found = q.query_map([], |r| {
        Ok(Account {
            user: row(r)?,
            last_login: r.get(6)?,
        })
    })?;
    Ok(found.collect::<Result<_, _>>()?)
}

pub fn create_user(
    c: &Connection,
    username: &str,
    name: &str,
    password: &str,
    role: Role,
) -> StoreResult<User> {
    let username = username.trim();
    if username.len() < 3 || username.len() > 64 || username.chars().any(char::is_whitespace) {
        return Err(StoreError::Invalid("username"));
    }
    let taken: bool = c.query_row(
        "SELECT EXISTS (SELECT 1 FROM user WHERE username = ?1)",
        [username],
        |r| r.get(0),
    )?;
    if taken {
        return Err(StoreError::Conflict("username_taken"));
    }
    let id = new_id();
    c.execute(
        "INSERT INTO user (id, username, name, password_hash, role, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![id, username, clean_name(name)?, hash_password(password)?, enum_text(&role)?, now_ms()],
    )?;
    user(c, &id)
}

pub fn user(c: &Connection, id: &str) -> StoreResult<User> {
    c.query_row(
        &format!("SELECT {COLUMNS} FROM user WHERE id = ?1"),
        [id],
        row,
    )
    .optional()?
    .ok_or(StoreError::NotFound("user"))
}

/// Somebody has to be left who can manage the others.
fn another_admin(c: &Connection, leaving: &User) -> StoreResult<()> {
    if leaving.role != Role::Admin || leaving.disabled {
        return Ok(());
    }
    let others: bool = c.query_row(
        "SELECT EXISTS (SELECT 1 FROM user WHERE role = 'admin' AND disabled = 0 AND id <> ?1)",
        [&leaving.id],
        |r| r.get(0),
    )?;
    if others {
        Ok(())
    } else {
        Err(StoreError::Conflict("last_admin"))
    }
}

/// Changes role or access. The last active administrator cannot be removed from office.
pub fn update_user(c: &Connection, id: &str, role: Role, disabled: bool) -> StoreResult<User> {
    let current = user(c, id)?;
    if role != Role::Admin || disabled {
        another_admin(c, &current)?;
    }
    c.execute(
        "UPDATE user SET role = ?2, disabled = ?3 WHERE id = ?1",
        params![id, enum_text(&role)?, disabled],
    )?;
    if disabled || role != current.role {
        c.execute("DELETE FROM session WHERE user_id = ?1", [id])?;
    }
    user(c, id)
}

/// Removes the account and ends its sessions. The audit trail keeps what this user did.
pub fn delete_user(c: &Connection, id: &str) -> StoreResult<User> {
    let gone = user(c, id)?;
    another_admin(c, &gone)?;
    c.execute("DELETE FROM user WHERE id = ?1", [id])?;
    Ok(gone)
}

/// Sets a new password and ends every session of that user.
pub fn set_password(c: &Connection, id: &str, password: &str) -> StoreResult<()> {
    let n = c.execute(
        "UPDATE user SET password_hash = ?2 WHERE id = ?1",
        [id, &hash_password(password)?],
    )?;
    if n == 0 {
        return Err(StoreError::NotFound("user"));
    }
    c.execute("DELETE FROM session WHERE user_id = ?1", [id])?;
    Ok(())
}

/// Checks a login. Unknown names cost the same time as wrong passwords.
pub fn verify_login(c: &Connection, username: &str, password: &str) -> StoreResult<Option<User>> {
    let found: Option<(String, String)> = c
        .query_row(
            "SELECT id, password_hash FROM user WHERE username = ?1 AND disabled = 0",
            [username.trim()],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?;
    static DUMMY: OnceLock<String> = OnceLock::new();
    let dummy =
        DUMMY.get_or_init(|| hash_password("no user has this password").unwrap_or_default());
    let stored = found.as_ref().map_or(dummy, |f| &f.1);
    let ok = PasswordHash::new(stored).is_ok_and(|h| {
        Argon2::default()
            .verify_password(password.as_bytes(), &h)
            .is_ok()
    });
    match found {
        Some((id, _)) if ok => user(c, &id).map(Some),
        _ => Ok(None),
    }
}

pub(crate) fn token_hash(token: &str) -> Vec<u8> {
    Sha256::digest(token.as_bytes()).to_vec()
}

pub(crate) fn new_token() -> StoreResult<String> {
    Ok(random_bytes::<32>()?
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}

/// Returns the token for the cookie; only its hash is stored.
pub fn start_session(c: &Connection, user_id: &str) -> StoreResult<String> {
    let token = new_token()?;
    let now = now_ms();
    c.execute("DELETE FROM session WHERE expires_at < ?1", [now])?;
    c.execute(
        "INSERT INTO session (token_hash, user_id, created_at, expires_at) VALUES (?1, ?2, ?3, ?4)",
        params![token_hash(&token), user_id, now, now + SESSION_MS],
    )?;
    Ok(token)
}

pub fn session_user(c: &Connection, token: &str) -> StoreResult<Option<User>> {
    let columns = COLUMNS
        .split(", ")
        .map(|n| format!("user.{n}"))
        .collect::<Vec<_>>()
        .join(", ");
    Ok(c.query_row(
        &format!(
            "SELECT {columns} FROM session JOIN user ON user.id = session.user_id
             WHERE token_hash = ?1 AND expires_at > ?2 AND disabled = 0"
        ),
        params![token_hash(token), now_ms()],
        row,
    )
    .optional()?)
}

pub fn end_session(c: &Connection, token: &str) -> StoreResult<()> {
    c.execute(
        "DELETE FROM session WHERE token_hash = ?1",
        [token_hash(token)],
    )?;
    Ok(())
}
