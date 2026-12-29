//! Remembers which sign-ins a device has turned down, so that nobody sends the same wrong
//! password again and again. Only a person can ask for another attempt.

use std::{
    collections::HashMap,
    sync::{Arc, LazyLock, Mutex, MutexGuard, PoisonError},
};

use otc_core::{DriverError, DriverResult, sha256_hex};
use tokio::sync::{Mutex as AsyncMutex, OwnedMutexGuard};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Standing {
    New,
    Accepted,
    Refused,
}

type Entry = Arc<AsyncMutex<Standing>>;

/// By a hash of the address and the account, so that no password stays in memory here.
static KNOWN: LazyLock<Mutex<HashMap<String, Entry>>> = LazyLock::new(Mutex::default);

fn known() -> MutexGuard<'static, HashMap<String, Entry>> {
    KNOWN.lock().unwrap_or_else(PoisonError::into_inner)
}

/// One account at one device.
pub struct Account(String);

impl Account {
    /// `place` is the driver together with the address.
    pub fn of(place: &str, user: &str, password: &str) -> Self {
        let lengths = format!("{} {}", place.len(), user.len());
        let all = [lengths.as_str(), place, user, password].join("\0");
        Self(sha256_hex(all.as_bytes()))
    }

    /// Permission to send the password. The first attempt goes alone: others wait for its
    /// outcome, so two jobs cannot both send a wrong one.
    pub async fn attempt(&self) -> DriverResult<Attempt> {
        let entry = known()
            .entry(self.0.clone())
            .or_insert_with(|| Arc::new(AsyncMutex::new(Standing::New)))
            .clone();
        let guard = entry.clone().lock_owned().await;
        match *guard {
            Standing::Refused => Err(DriverError::Auth),
            Standing::Accepted => Ok(Attempt { entry, first: None }),
            Standing::New => Ok(Attempt {
                entry,
                first: Some(guard),
            }),
        }
    }

    pub fn forget(&self) {
        known().remove(&self.0);
    }
}

/// Dropped without an outcome, for example after a time-out, it changes nothing.
pub struct Attempt {
    entry: Entry,
    first: Option<OwnedMutexGuard<Standing>>,
}

impl Attempt {
    pub async fn accepted(self) {
        self.settle(Standing::Accepted).await;
    }

    pub async fn refused(self) -> DriverError {
        self.settle(Standing::Refused).await;
        DriverError::Auth
    }

    async fn settle(self, standing: Standing) {
        let mut entry = match self.first {
            Some(guard) => guard,
            None => self.entry.lock_owned().await,
        };
        *entry = standing;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_refused_password_is_not_sent_again() {
        let account = Account::of("t://a", "u", "p");
        drop(account.attempt().await.unwrap());
        assert_eq!(
            account.attempt().await.unwrap().refused().await,
            DriverError::Auth
        );
        assert!(account.attempt().await.is_err());
        assert!(Account::of("t://a", "u", "q").attempt().await.is_ok());
        assert!(Account::of("t://b", "u", "p").attempt().await.is_ok());
        account.forget();
        assert!(account.attempt().await.is_ok());
    }

    #[tokio::test]
    async fn the_second_job_waits_for_the_outcome_of_the_first() {
        let account = Account::of("t://c", "u", "p");
        let first = account.attempt().await.unwrap();
        let second = tokio::spawn(async { Account::of("t://c", "u", "p").attempt().await.is_ok() });
        tokio::task::yield_now().await;
        assert!(!second.is_finished());
        first.refused().await;
        assert!(!second.await.unwrap());
    }

    #[tokio::test]
    async fn an_accepted_password_can_be_refused_later() {
        let account = Account::of("t://d", "u", "p");
        account.attempt().await.unwrap().accepted().await;
        let (one, two) = (account.attempt().await, account.attempt().await);
        one.unwrap().refused().await;
        two.unwrap().refused().await;
        assert!(account.attempt().await.is_err());
    }
}
