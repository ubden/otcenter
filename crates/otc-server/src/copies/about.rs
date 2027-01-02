//! What a copy says about itself to whoever finds it, with or without OTCenter.

use jiff::{Timestamp, tz::TimeZone};
use serde::{Deserialize, Serialize};

use super::{
    shelf::Shelf,
    trouble::{self, Trouble},
};

/// `installation.json`
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct About {
    pub format: u32,
    pub installation: String,
    /// The running installation that writes here, and since when. The same one after a restore
    /// would be two. Empty in a file from before this was told.
    pub instance: String,
    pub since: i64,
    pub plant: String,
    /// The one of `instance`.
    pub computer: String,
    pub otcenter: String,
    /// The moment that the database shows. OTCenter also knows by it whether this is the place
    /// it has written to the last time.
    pub at: i64,
    /// Day of the database that was written last. The highest name can be another one, from a
    /// time when the clock was wrong.
    pub database: String,
    pub devices: u32,
    pub versions: u32,
    /// Size of all programs.
    pub size: u64,
}

impl About {
    pub const FILE: &str = "installation.json";

    pub fn new(
        installation: &str,
        plant: String,
        at: i64,
        (devices, versions, size): (u32, u32, u64),
    ) -> Self {
        Self {
            format: 1,
            installation: installation.into(),
            plant,
            computer: crate::network::computer_name(),
            otcenter: env!("CARGO_PKG_VERSION").into(),
            at,
            devices,
            versions,
            size,
            ..Self::default()
        }
    }

    pub fn read(shelf: &Shelf) -> Result<Option<Self>, Trouble> {
        let text = shelf.read_small(Self::FILE)?;
        Ok(text.and_then(|text| serde_json::from_slice(&text).ok()))
    }

    pub fn write(&self, shelf: &Shelf) -> Result<(), Trouble> {
        let json = serde_json::to_vec_pretty(self).map_err(Trouble::here)?;
        shelf.put_small(Self::FILE, &json)
    }

    /// Whether another running installation writes here than this one.
    pub fn is_of_other(&self, instance: &str) -> bool {
        !self.instance.is_empty() && self.instance != instance
    }

    pub fn other_writer(&self) -> Trouble {
        let since = Timestamp::from_millisecond(self.since).unwrap_or_default();
        let since = since.to_zoned_datetime(TimeZone::system());
        let text = format!("{}, {}", self.computer, since.strftime("%Y-%m-%d %H:%M"));
        Trouble::new(trouble::OTHER_WRITER, text)
    }
}

pub const README: &str = "OTCenter - ikinci kopya / second copy\r\n\
======================================\r\n\
\r\n\
TÜRKÇE\r\n\
Bu klasörü OTCenter yazar. İçinde cihaz programları, geçmişleri, veritabanı ve seçildiyse\r\n\
kart imajları ile ekran kayıtları vardır. Panellerden alınan reçete ve kayıt dosyaları\r\n\
da buradadır; panelin projesi onların içinde değildir.\r\n\
Dosyaları elle değiştirmeyin veya silmeyin.\r\n\
\r\n\
Yeni bir bilgisayara geri dönmek için:\r\n\
1. OTCenter'ı kurun.\r\n\
2. İlk kurulumda \"Bu bilgisayara eski bir OTCenter'ı geri getir\" seçeneğini\r\n\
   açın ve bu klasörü gösterin.\r\n\
   Komutla: otcenter restore --from \"<bu klasör>\"\r\n\
3. Kurulumda size verilen kurtarma kodunu girin. Kod olmadan cihaz parolaları açılmaz.\r\n\
\r\n\
OTCenter olmadan da okunur:\r\n\
- objects    Özgün dosyalar. Dosyanın adı, içeriğinin SHA-256 değeridir.\r\n\
- history    Cihaz başına bir git deposu: git clone history/<cihaz>.git\r\n\
             manifest.json, hangi dosyanın hangi SHA-256 adıyla durduğunu söyler.\r\n\
             Oradaki files/ dosyaların kendisini değil, bu adları söyleyen kısa metinleri\r\n\
             tutar.\r\n\
- images     Hafıza kartı imajları (.img), yanında denetim değerleri (.json).\r\n\
- database   Veritabanının son günlük kopyaları (SQLite). Cihaz parolaları içinde şifrelidir.\r\n\
- damaged    Bozuk bulunup yenisiyle değiştirilen dosyalar.\r\n\
\r\n\
ENGLISH\r\n\
OTCenter writes this folder. It holds the programs of the devices, their history, the database\r\n\
and, if chosen, card images and screen recordings. Recipes and logs that were fetched from\r\n\
panels are here, too; the project of the panel is not among them.\r\n\
Do not change or delete files by hand.\r\n\
\r\n\
To come back on a new computer:\r\n\
1. Install OTCenter.\r\n\
2. During the first setup choose \"Bring an old OTCenter back to this computer\" and show\r\n\
   it this folder.\r\n\
   By command: otcenter restore --from \"<this folder>\"\r\n\
3. Enter the recovery code you were given at setup. Without it the device passwords stay locked.\r\n\
\r\n\
It can be read without OTCenter, too:\r\n\
- objects    Original files. The name of a file is the SHA-256 of its content.\r\n\
- history    One git repository for each device: git clone history/<device>.git\r\n\
             manifest.json tells which file lies under which SHA-256 name.\r\n\
             files/ in there holds short texts with these names, not the files.\r\n\
- images     Images of memory cards (.img) with their check values beside them (.json).\r\n\
- database   The last daily copies of the database (SQLite). Device passwords in it are encrypted.\r\n\
- damaged    Files that were found damaged and have been replaced.\r\n";
