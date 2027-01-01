//! Devices that hand out files over FTP: the application of a Modicon M241, M251 or M262
//! (encrypted), the backup that lies on the card of an Omron NJ or NX, and the data files
//! of GOT2000, Weintek and DOP-100 panels. One client, one table of folders.
//!
//! No backup is started in the device and no usual password is tried. The driver writes nothing;
//! only [`SchneiderWriter`] does, and only with the permit of a guided restore.
//! Sources: `docs/protokol/dosya-aktarimi.md`.

mod backup;
mod client;
mod data;
mod haul;
mod identity;
mod listing;
mod look;
mod permit;
mod place;
mod profile;
mod reply;
mod restore;
mod settings;
mod tls;

use async_trait::async_trait;
use otc_core::*;

pub use client::FtpClient;
pub use haul::{Again, DataFile, Haul, Limits, Why};
pub use profile::{Brand, DOP100, Folder, GOT2000, OMRON, Profile, SCHNEIDER, WEINTEK};
pub use reply::Reply;
pub use restore::SchneiderWriter;

use crate::boards::capability;

pub const SCHNEIDER_ID: &str = "schneider-ftp";

/// The families that share a driver; the option `panel` tells them apart.
pub struct FtpDriver(pub &'static [Profile]);

const PANEL: &str = "panel";
const GOT: &str = "got2000";

impl FtpDriver {
    pub const SCHNEIDER: Self = Self(&[SCHNEIDER]);
    pub const OMRON: Self = Self(&[OMRON]);
    pub const HMI: Self = Self(&[GOT2000, WEINTEK, DOP100]);

    fn brand(&self) -> Brand {
        self.0[0].brand
    }
}

#[async_trait]
impl Driver for FtpDriver {
    fn info(&self) -> DriverInfo {
        let (id, name) = match self.brand() {
            Brand::Schneider => (SCHNEIDER_ID, "Schneider M241, M251, M262 (FTPS)"),
            Brand::Omron => ("omron-ftp", "Omron NJ, NX (FTP)"),
            _ => ("hmi-ftp", "GOT2000, Weintek, DOP-100 (FTP)"),
        };
        DriverInfo {
            id: id.into(),
            name: name.into(),
            transport: Transport::Tcp,
            default_port: settings::PORT,
            options: settings::option_specs(self.0),
            needs_credentials: true,
            capabilities: capabilities(self.brand()),
        }
    }

    async fn identify(&self, ep: &Endpoint) -> DriverResult<Identity> {
        if self.brand() != Brand::Schneider {
            // The greeting comes before the sign-in, and there is nothing more to learn.
            let c = FtpClient::connect(ep, self.0).await?;
            let id = identity::identity(c.settings.profile.brand, &c.greeting.text, None);
            c.leave().await;
            return Ok(id);
        }
        let mut c = FtpClient::open(ep, self.0).await?;
        let version = look::version(&mut c).await;
        let greeting = c.greeting.text.clone();
        c.leave().await;
        let version = version?;
        Ok(identity::identity(
            Brand::Schneider,
            &greeting,
            version.as_deref(),
        ))
    }

    /// The greeting comes before any sign-in. Some panels say in it what they are.
    async fn greet(&self, ep: &Endpoint) -> DriverResult<Greeting> {
        let mut ep = Endpoint {
            credentials: None,
            ..ep.clone()
        };
        let is_open = self.0.len() > 1 && !ep.options.contains_key(PANEL);
        if is_open {
            ep.options.insert(PANEL.into(), GOT.into());
        }
        let c = FtpClient::connect(&ep, self.0).await?;
        let identity = identity::identity(c.settings.profile.brand, &c.greeting.text, None);
        c.leave().await;
        let mut greeting = Greeting {
            identity,
            ..Greeting::locked()
        };
        if is_open && greeting.identity.model.is_some() {
            greeting.options.insert(PANEL.into(), GOT.into());
        }
        Ok(greeting)
    }

    async fn health(&self, ep: &Endpoint) -> DriverResult<HealthReport> {
        look::health(ep, self.0).await
    }

    async fn try_again(&self, ep: &Endpoint) {
        look::forget(ep);
        if let Some(account) = settings::account(ep) {
            account.forget();
        }
    }

    async fn leave(&self, ep: &Endpoint) -> DriverResult<()> {
        self.try_again(ep).await;
        Ok(())
    }

    async fn fingerprint(&self, ep: &Endpoint) -> DriverResult<Fingerprint> {
        if matches!(self.brand(), Brand::Schneider | Brand::Omron) {
            let mut c = FtpClient::open(ep, self.0).await?;
            let print = look::fingerprint(&mut c).await;
            c.leave().await;
            return print;
        }
        Err(DriverError::Unsupported(
            "only data files are open here; they change all the time and say nothing about the \
             project of the panel"
                .into(),
        ))
    }

    async fn read_io(&self, _: &Endpoint, _: &[IoRange]) -> DriverResult<IoReport> {
        Err(DriverError::Unsupported(
            "a file server does not give the state of inputs and outputs".into(),
        ))
    }

    async fn capture(&self, ep: &Endpoint, progress: &Progress) -> DriverResult<Capture> {
        let mut c = FtpClient::open(ep, self.0).await?;
        let capture = backup::read(&mut c, progress).await;
        c.leave().await;
        capture
    }
}

fn capabilities(brand: Brand) -> Vec<Capability> {
    match brand {
        Brand::Schneider => vec![
            capability(
                Function::Identify,
                "Yalnızca karşılama metni ve M241/M251'in Version.ini dosyası okunur; model ve seri numarası FTP ile alınamaz. Kontrolcüde ilk kullanıcı oluşturulmadan giriş yapılamaz. Yalnızca FTP için VIEW hakkı olan ayrı bir hesap yeterlidir.",
                "Reads only the greeting and the file Version.ini of M241 and M251; FTP gives neither model nor serial number. Nobody can sign in before the first user is created in the controller. An account of its own with only the right VIEW for FTP is enough.",
            ),
            capability(
                Function::Health,
                "Yalnızca dosya sunucusunun yanıt verdiğini ve çökme kaydı olup olmadığını gösterir. RUN/STOP ve arızalar için Modbus sürücüsünü kullanın.",
                "Only shows that the file server answers and whether there are crash records. Use the Modbus driver for RUN/STOP and faults.",
            ),
            capability(
                Function::Fingerprint,
                "/usr/App içindeki dosyaların adı, boyu, tarihi ve Application.crc içeriği karşılaştırılır. Açılış uygulamasına kaydedilmeyen çevrimiçi değişiklik görünmez.",
                "Compares name, size and date of the files in /usr/App and the content of Application.crc. An online change that was not saved to the boot application is not seen.",
            ),
            capability(
                Function::ProgramRead,
                "Derlenmiş açılış uygulaması, ayarlar, reçeteler ve günlükler. Kaynak proje yalnızca cihaza konmuşsa alınır. Bağlantı, kontrolcünün dört FTP yerinden birini kullanır; hepsi doluysa boşta duran bir oturumu kapatabilir. M262 dosya yolları yeni yazılımlarda doğrulanmadı.",
                "The compiled boot application, settings, recipes and logs. The source project is only read if somebody stored it in the device. A connection takes one of four FTP places; if all are taken, the controller may close an idle session. The file paths are not confirmed for new M262 firmware.",
            ),
            capability(
                Function::Restore,
                "Açılış uygulaması /usr/App klasörüne geri yazılır, yeniden okunup karşılaştırılır. Yarıda kalırsa önceki dosyalar geri konur. Kontrolcüyü siz yeniden başlatınca geçerli olur. FTP için ADD_REMOVE hakkı olan bir hesap ister.",
                "Writes the boot application back to /usr/App, reads it again and compares it. If it breaks off, the files of before are put back. It takes effect once you start the controller again. Needs an account with the right ADD_REMOVE for FTP.",
            ),
        ],
        Brand::Omron => vec![
            capability(
                Function::Identify,
                "CPU modeli sunucunun karşılama metninden okunur. Seri numarası ve sürüm alınamaz.",
                "The CPU model comes from the greeting of the server. Serial number and version are not given.",
            ),
            capability(
                Function::Health,
                "Yalnızca dosya sunucusunun yanıt verdiğini gösterir. FTP sunucusu PLC ayarlarında açık olmalıdır. Sunucu şifreleme bilmez; ad ve parola ağda okunabilir.",
                "Only shows that the file server answers. The FTP server has to be switched on in the PLC settings. It knows no encryption, so name and password can be read on the network.",
            ),
            capability(
                Function::Fingerprint,
                "SD karttaki yedek dosyalarının boyu ve tarihi. Yeni yedek alındığını gösterir, program değişikliğini göstermez.",
                "Size and date of the backup files on the SD card. Shows that a new backup was made, not that the program changed.",
            ),
            capability(
                Function::ProgramRead,
                "Yalnızca SD kartta hazır duran yedeği alır; yedeği kendisi başlatmaz. Yedek düzenlenebilir proje değildir ve eski olabilir. Dosyanın tamamlandığından emin olmak için bir dakika beklenir.",
                "Only takes the backup that already lies on the SD card and never starts one. It is not an editable project and may be old. The driver waits a minute to be sure that the file is complete.",
            ),
        ],
        _ => vec![
            capability(
                Function::Identify,
                "Yalnızca GOT2000 kendini tanıtır, o da tam modelini söylemez. Diğerlerinde karşılama metni gösterilir.",
                "Only a GOT2000 names itself, and not its exact model. For the others the greeting is shown.",
            ),
            capability(
                Function::Health,
                "Yalnızca dosya sunucusunun yanıt verdiğini gösterir. Bağlantı kısa süre bir FTP yerini kullanır; bazı GOT modellerinde tek yer vardır. Şifreleme yoktur; ad ve parola ağda okunabilir.",
                "Only shows that the file server answers. A connection briefly takes one FTP place; some GOT models have only one. There is no encryption, so name and password can be read on the network.",
            ),
            // The files that can be read are data. To call them the program would let
            // somebody believe that the panel is backed up.
            Capability {
                access: Access::None,
                evidence: Evidence::Documented,
                ..capability(
                    Function::ProgramRead,
                    "Panel projesi FTP ile alınamaz. Sürücü yalnızca alarm, geçmiş, reçete ve resim dosyalarını okur.",
                    "FTP does not give the project of the panel. The driver only reads alarm, history, recipe and picture files.",
                )
            },
        ],
    }
}
