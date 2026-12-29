use std::{
    collections::HashMap,
    sync::Mutex,
    time::{Duration, Instant},
};

use axum::{
    extract::FromRequestParts,
    http::{HeaderMap, StatusCode, header, request::Parts},
};
use otc_store::{Role, User, session_user};

use crate::{App, error::ApiError};

const COOKIE: &str = "otc_session";

pub fn session_token(headers: &HeaderMap) -> Option<String> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .find_map(|p| {
            p.trim()
                .strip_prefix(COOKIE)?
                .strip_prefix('=')
                .map(String::from)
        })
}

/// `Set-Cookie` value; an empty token removes the cookie.
pub fn session_cookie(token: &str) -> String {
    let age = if token.is_empty() { 0 } else { 12 * 3600 };
    format!("{COOKIE}={token}; Path=/; HttpOnly; SameSite=Strict; Max-Age={age}")
}

async fn require(parts: &Parts, app: &App, role: Role) -> Result<User, ApiError> {
    let anonymous = || ApiError::new(StatusCode::UNAUTHORIZED, "login_required", "");
    let token = session_token(&parts.headers).ok_or_else(anonymous)?;
    let user = app
        .db
        .run(move |c| session_user(c, &token))
        .await?
        .ok_or_else(anonymous)?;
    if user.role < role {
        Err(ApiError::forbidden())
    } else {
        Ok(user)
    }
}

/// Extractors that let a request through only for users with at least that role.
macro_rules! roles {
    ($($name:ident),*) => {$(
        pub struct $name(pub User);

        impl FromRequestParts<App> for $name {
            type Rejection = ApiError;
            async fn from_request_parts(parts: &mut Parts, app: &App) -> Result<Self, ApiError> {
                require(parts, app, Role::$name).await.map(Self)
            }
        }
    )*};
}
roles!(Viewer, Operator, Engineer, Admin);

/// Slows down password guessing: after five misses a name is locked for a growing time.
#[derive(Default)]
pub struct LoginGuard(Mutex<HashMap<String, (u32, Instant)>>);

impl LoginGuard {
    /// Seconds to wait, or `None` when an attempt is allowed.
    pub fn blocked(&self, name: &str) -> Option<u64> {
        let map = self.0.lock().unwrap();
        let (misses, last) = map.get(&name.to_lowercase())?;
        let wait = Duration::from_secs(match misses {
            0..5 => return None,
            n => (30u64 << (n - 5).min(5)).min(900),
        });
        wait.checked_sub(last.elapsed()).map(|d| d.as_secs() + 1)
    }

    pub fn missed(&self, name: &str) {
        let mut map = self.0.lock().unwrap();
        // Invented names must not fill the memory.
        map.retain(|_, (_, last)| last.elapsed() < Duration::from_secs(3600));
        if map.len() < 10_000 {
            let entry = map
                .entry(name.to_lowercase())
                .or_insert((0, Instant::now()));
            *entry = (entry.0 + 1, Instant::now());
        }
    }

    pub fn succeeded(&self, name: &str) {
        self.0.lock().unwrap().remove(&name.to_lowercase());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guessing_is_slowed_down_per_name() {
        let g = LoginGuard::default();
        for _ in 0..4 {
            g.missed("Admin");
        }
        assert_eq!(g.blocked("admin"), None);
        g.missed("admin");
        assert!(g.blocked("ADMIN").is_some_and(|s| (29..=31).contains(&s)));
        assert_eq!(g.blocked("other"), None);
        g.succeeded("admin");
        assert_eq!(g.blocked("admin"), None);
    }

    #[test]
    fn the_session_cookie_is_found_among_others() {
        let mut h = HeaderMap::new();
        h.insert(
            header::COOKIE,
            "a=1; otc_session=abc; otc_sessionx=no".parse().unwrap(),
        );
        assert_eq!(session_token(&h).as_deref(), Some("abc"));
        assert!(session_cookie("abc").contains("HttpOnly; SameSite=Strict"));
    }
}
