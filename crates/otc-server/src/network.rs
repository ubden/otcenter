//! Access from other computers: a second, encrypted listener that an administrator switches on.

use std::{
    net::{IpAddr, Ipv4Addr, SocketAddr},
    sync::Arc,
    time::Duration,
};

use axum::Extension;
use axum_server::{Handle, tls_rustls::RustlsConfig};
use otc_drivers::find;
use otc_store::{StoreError, set_setting, setting};
use rcgen::{CertificateParams, DnType, KeyPair, date_time_ymd};
use serde::{Deserialize, Serialize};
use tokio::{
    net::UdpSocket,
    sync::{Mutex, watch},
    task::JoinHandle,
};
use ts_rs::TS;

use crate::{App, error::ApiResult, web::Encrypted};

pub const KEY: &str = "network";
const CERTIFICATE: &str = "certificate";
/// The largest TLS record we send: its header of 5 bytes and the content, before encryption.
/// A receiver has to hold a whole record, and the usual 16 KB do not fit into an ESP8266.
const RECORD: usize = 4096;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NetworkAccess {
    pub enabled: bool,
    pub port: u16,
    /// Address of the network card to use; `null` stands for all of them.
    #[serde(default)]
    #[ts(type = "string | null")]
    pub address: Option<Ipv4Addr>,
}

impl Default for NetworkAccess {
    fn default() -> Self {
        Self {
            enabled: false,
            port: 8471,
            address: None,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, TS)]
#[ts(export)]
pub struct NetworkState {
    pub access: NetworkAccess,
    pub running: bool,
    /// Technical reason why the listener is not running although it should.
    pub error: Option<String>,
    /// SHA-256 of the certificate, to compare with what the browser shows.
    pub fingerprint: Option<String>,
    /// Where the interface opens now.
    pub urls: Vec<String>,
    /// Addresses of this computer to choose from.
    pub addresses: Vec<String>,
}

type Serving = JoinHandle<Result<(), String>>;

pub struct Network {
    pub changed: watch::Sender<()>,
    pub state: watch::Sender<NetworkState>,
    inside: Mutex<Option<(SocketAddr, Serving)>>,
}

impl Default for Network {
    fn default() -> Self {
        Self {
            changed: watch::Sender::new(()),
            state: watch::Sender::default(),
            inside: Mutex::default(),
        }
    }
}

#[derive(Serialize, Deserialize)]
pub struct Certificate {
    pub pem: String,
    /// Id of the private key in the vault.
    key_id: String,
    pub fingerprint: String,
}

pub fn computer_name() -> String {
    hostname::get()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn own_addresses() -> Vec<Ipv4Addr> {
    let mut list: Vec<_> = if_addrs::get_if_addrs()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|i| match i.addr {
            if_addrs::IfAddr::V4(a) if !a.ip.is_loopback() && !a.ip.is_link_local() => Some(a.ip),
            _ => None,
        })
        .collect();
    list.sort();
    list
}

/// The networks that a search for devices can reach without a router.
pub fn own_networks() -> Vec<find::Network> {
    let all = if_addrs::get_if_addrs().unwrap_or_default().into_iter();
    all.filter_map(|i| match i.addr {
        if_addrs::IfAddr::V4(a) if !a.ip.is_loopback() => Some(find::Network {
            address: a.ip,
            prefix: a.prefixlen,
        }),
        _ => None,
    })
    .collect()
}

/// Our own address on the way to `host`. Nothing when `host` is this computer and it has
/// several addresses, or none.
pub async fn own_address_towards(host: &str) -> Option<Ipv4Addr> {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).await.ok()?;
    // This sends nothing. It only asks the system for the way.
    socket.connect((host, 9)).await.ok()?;
    match socket.local_addr().ok()?.ip() {
        IpAddr::V4(ip) if !ip.is_loopback() => Some(ip),
        _ => match own_addresses()[..] {
            [only] => Some(only),
            _ => None,
        },
    }
}

pub async fn certificate(app: &App) -> Result<(Certificate, String), StoreError> {
    kept_certificate(app, CERTIFICATE, "OTCenter").await
}

/// The certificate stays the same for as long as possible, because every bridge
/// and every browser on the network remembers it. `slot` is the setting that holds it.
pub async fn kept_certificate(
    app: &App,
    slot: &'static str,
    subject: &'static str,
) -> Result<(Certificate, String), StoreError> {
    let vault = app.vault.clone();
    app.db
        .run(move |c| {
            if let Some(known) = setting::<Certificate>(c, slot)? {
                let key = vault.get(c, &known.key_id)?;
                return Ok((known, key));
            }
            let failed = |e: rcgen::Error| StoreError::Io(std::io::Error::other(e));
            let mut names = vec!["localhost".to_string(), computer_name()];
            names.push("127.0.0.1".into());
            names.extend(own_addresses().iter().map(|a| a.to_string()));
            names.retain(|n| !n.is_empty());
            let mut params = CertificateParams::new(names).map_err(failed)?;
            params.not_before = date_time_ymd(2026, 1, 1);
            params.not_after = date_time_ymd(2046, 1, 1);
            params.distinguished_name.push(DnType::CommonName, subject);
            let key = KeyPair::generate().map_err(failed)?;
            let cert = params.self_signed(&key).map_err(failed)?;
            let tx = c.transaction()?;
            let made = Certificate {
                pem: cert.pem(),
                key_id: vault.put(&tx, &key.serialize_pem())?,
                fingerprint: otc_core::sha256_hex(cert.der()),
            };
            set_setting(&tx, slot, &made)?;
            tx.commit()?;
            Ok((made, key.serialize_pem()))
        })
        .await
}

pub async fn load(app: &App) -> ApiResult<NetworkAccess> {
    Ok(app.db.run(|c| setting(c, KEY)).await?.unwrap_or_default())
}

/// Starts, stops and restarts the listener as the setting changes.
pub async fn run(app: App) {
    let mut changes = app.network.changed.subscribe();
    loop {
        let access = load(&app).await.unwrap_or_default();
        let port = access.port;
        let at = (access.address.unwrap_or(Ipv4Addr::UNSPECIFIED), port).into();
        let show = |running: bool, error: Option<String>, fingerprint: Option<String>| {
            let own = own_addresses();
            let open = access.address.map_or_else(|| own.clone(), |a| vec![a]);
            app.network.state.send_replace(NetworkState {
                access: access.clone(),
                running,
                error,
                fingerprint,
                urls: open.iter().map(|a| format!("https://{a}:{port}")).collect(),
                addresses: own.iter().map(|a| a.to_string()).collect(),
            });
        };
        if !access.enabled {
            show(false, None, None);
            if changes.changed().await.is_err() {
                return;
            }
            continue;
        }
        let handle = Handle::new();
        let mut serving = tokio::spawn(serve(app.clone(), at, handle.clone()));
        let fingerprint = certificate(&app).await.ok().map(|(c, _)| c.fingerprint);
        tokio::select! {
            Some(at) = handle.listening() => {
                tracing::info!("open to the network at {at}");
                show(true, None, fingerprint.clone());
            }
            r = &mut serving => {
                let e = match r {
                    Ok(Err(e)) => e,
                    _ => "the listener stopped".into(),
                };
                tracing::error!("network access: {e}");
                show(false, Some(e), fingerprint);
                let _ = tokio::time::timeout(Duration::from_secs(60), changes.changed()).await;
                continue;
            }
        }
        tokio::select! {
            _ = changes.changed() => {
                handle.graceful_shutdown(Some(Duration::from_secs(3)));
                let _ = serving.await;
            }
            _ = &mut serving => {
                show(false, Some("the listener stopped".into()), fingerprint);
                tokio::time::sleep(Duration::from_secs(5)).await;
            }
        }
    }
}

/// The encrypted listener for the virtual devices, which run on this computer. It starts when
/// one of them needs it, and no other computer can reach it, so trying a virtual board does
/// not need the network access.
pub async fn inside(app: &App) -> Option<SocketAddr> {
    let mut place = app.network.inside.lock().await;
    if let Some((at, serving)) = &*place
        && !serving.is_finished()
    {
        return Some(*at);
    }
    let handle = Handle::new();
    let at = (Ipv4Addr::LOCALHOST, 0).into();
    let serving = tokio::spawn(serve(app.clone(), at, handle.clone()));
    let at = handle.listening().await?;
    *place = Some((at, serving));
    Some(at)
}

async fn serve(app: App, at: SocketAddr, handle: Handle<SocketAddr>) -> Result<(), String> {
    let (cert, key) = certificate(&app).await.map_err(|e| e.to_string())?;
    let tls = RustlsConfig::from_pem(cert.pem.into_bytes(), key.into_bytes())
        .await
        .map_err(|e| e.to_string())?;
    let mut config = Arc::unwrap_or_clone(tls.get_inner());
    config.max_fragment_size = Some(RECORD);
    tls.reload_from_config(Arc::new(config));
    let service = crate::router(app)
        .layer(Extension(Encrypted))
        .into_make_service_with_connect_info::<SocketAddr>();
    axum_server::bind_rustls(at, tls)
        .handle(handle)
        .serve(service)
        .await
        .map_err(|e| e.to_string())
}
