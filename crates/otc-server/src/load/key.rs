//! The key that signs the jobs for the boards. It is made at its first use, lies in the vault
//! and never leaves this file: others only get signatures and the public half.

use otc_core::{DriverError, DriverResult};
use otc_drivers::mqtt::load::{Job, Order};
use otc_store::StoreError;
use rcgen::{KeyPair, PKCS_ECDSA_P256_SHA256, SigningKey};
use serde::Serialize;
use ts_rs::TS;

use crate::{
    App,
    error::{ApiError, ApiResult},
};

const NAME: &str = "load_key";

/// What a board has to know before it takes programs from this server.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct LoadTrust {
    /// Public key for the jobs: ECDSA P-256 as an uncompressed point, 65 bytes in hex.
    pub key: String,
    /// SHA-256 of the certificate of the network access; `null` while that is switched off.
    pub certificate: Option<String>,
}

pub struct JobKey(KeyPair);

impl JobKey {
    pub async fn of(app: &App) -> ApiResult<Self> {
        let vault = app.vault.clone();
        // The default of the library is a curve that the boards do not take.
        let make = || match KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256) {
            Ok(key) => Ok(key.serialize_pem()),
            Err(_) => Err(StoreError::Crypto("cannot make a key for loads")),
        };
        let pem = app.db.run(move |c| vault.own(c, NAME, make)).await?;
        KeyPair::from_pem_and_sign_algo(&pem, &PKCS_ECDSA_P256_SHA256)
            .map(Self)
            .map_err(|_| ApiError::internal("the key for loads cannot be read"))
    }

    pub fn sign(&self, job: Job) -> DriverResult<Order> {
        Order::sign(job, |text| {
            let failed = |_| DriverError::Precondition("the job cannot be signed".into());
            self.0.sign(text).map_err(failed)
        })
    }

    pub fn public(&self) -> &[u8] {
        self.0.public_key_raw()
    }
}

pub async fn trust(app: &App) -> ApiResult<LoadTrust> {
    let key = JobKey::of(app).await?;
    Ok(LoadTrust {
        key: key.public().iter().map(|b| format!("{b:02x}")).collect(),
        certificate: app.network.state.borrow().fingerprint.clone(),
    })
}
