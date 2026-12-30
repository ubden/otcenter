//! What the start page says, in Turkish and in English.

use crate::decide::Notice;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Tr,
    En,
}

impl Lang {
    pub fn pick<'a>(self, turkish: &'a str, english: &'a str) -> &'a str {
        match self {
            Self::Tr => turkish,
            Self::En => english,
        }
    }

    /// For the browser inside the window, so that the interface begins in the same language.
    pub fn tag(self) -> &'static str {
        self.pick("tr", "en-US")
    }

    /// The server says everything twice, first in Turkish. Its other words stay as they are.
    fn one_of(self, words: &str) -> String {
        let lines: Vec<_> = words.lines().map(str::trim).collect();
        match (self, &lines[..]) {
            (Self::Tr, [turkish, _]) => (*turkish).into(),
            (Self::En, [_, english]) => (*english).into(),
            _ => words.trim().into(),
        }
    }
}

/// What a button on the start page asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wish {
    StartService,
    Again,
}

impl Wish {
    fn name(self) -> &'static str {
        match self {
            Self::StartService => "service",
            Self::Again => "again",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        [Self::StartService, Self::Again]
            .into_iter()
            .find(|w| w.name() == name)
    }

    pub fn label(self, lang: Lang) -> &'static str {
        match self {
            Self::StartService => lang.pick("Hizmeti başlat", "Start the service"),
            Self::Again => lang.pick("Yeniden dene", "Try again"),
        }
    }
}

/// How Windows has answered when it was asked to start the service.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// The person has not agreed.
    Declined,
    /// Error of Windows.
    Failed(u32),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Said {
    pub title: String,
    pub text: String,
    /// Technical words of the server or of Windows.
    pub detail: Option<String>,
    pub wish: Option<Wish>,
}

pub fn say(notice: &Notice, refusal: Option<Refusal>, server: &str, lang: Lang) -> Said {
    let (title, text, wish) = match notice {
        Notice::Updating => (
            lang.pick("OTCenter güncelleniyor", "OTCenter is being updated"),
            lang.pick(
                "Kurulum sürüyor. Bitince arayüz kendiliğinden açılır.",
                "The setup is at work. The interface opens by itself when it has finished.",
            ),
            None,
        ),
        Notice::Starting => (
            lang.pick("OTCenter açılıyor", "OTCenter is starting"),
            lang.pick(
                "Sunucu, bu pencere açık kaldığı sürece çalışır.",
                "The server works as long as this window is open.",
            ),
            None,
        ),
        Notice::StillStarting => (
            lang.pick("OTCenter hâlâ açılıyor", "OTCenter is still starting"),
            lang.pick(
                "Bu kez uzun sürüyor. Güncellemeden sonra veriler yeni düzene geçirilirken böyle olabilir. Pencereyi kapatmayın.",
                "This time it takes long. That can happen after an update, while the data is brought into its new form. Leave the window open.",
            ),
            None,
        ),
        Notice::ServiceStarting => (
            lang.pick("OTCenter hizmeti başlıyor", "The OTCenter service is starting"),
            lang.pick(
                "Hazır olunca arayüz kendiliğinden açılır.",
                "The interface opens by itself when it is ready.",
            ),
            None,
        ),
        Notice::ServiceStopped(None) => (
            lang.pick("OTCenter hizmeti çalışmıyor", "The OTCenter service is not running"),
            lang.pick(
                "Cihazlar şu anda izlenmiyor, yedek alınmıyor. Bilgisayar yeni açıldıysa hizmet birkaç dakika içinde kendiliğinden başlar. Şimdi başlatırsanız Windows sizden izin ister.",
                "Devices are not watched at the moment, and no backups are made. If the computer has just been switched on, the service starts by itself within a few minutes. If you start it now, Windows asks for your permission.",
            ),
            Some(Wish::StartService),
        ),
        Notice::ServiceStopped(Some(_)) => (
            lang.pick("OTCenter hizmeti bir hatayla durdu", "The OTCenter service has stopped with an error"),
            lang.pick(
                "Cihazlar şu anda izlenmiyor, yedek alınmıyor. Yeniden başlatmayı deneyin. Yine durursa nedeni, veri klasöründeki logs altında yazar.",
                "Devices are not watched at the moment, and no backups are made. Try to start it again. If it stops again, the reason is written in the logs folder of the data folder.",
            ),
            Some(Wish::StartService),
        ),
        Notice::ServiceSilent => (
            lang.pick("OTCenter hizmeti yanıt vermiyor", "The OTCenter service does not answer"),
            lang.pick(
                "Hizmet çalışıyor görünüyor ama bu adresten yanıt gelmiyor. Bilgisayarı yeniden başlatın. Sonuç değişmezse nedeni, veri klasöründeki logs altında yazar.",
                "The service seems to run, but there is no answer from this address. Restart the computer. If that does not help, the reason is written in the logs folder of the data folder.",
            ),
            Some(Wish::Again),
        ),
        Notice::PortTaken => (
            lang.pick("Adresi başka bir program kullanıyor", "Another program uses the address"),
            lang.pick(
                "Bu adreste OTCenter yerine başka bir program var. O programı kapatın ya da bilgisayarı yeniden başlatın.",
                "There is another program at this address instead of OTCenter. Close that program or restart the computer.",
            ),
            Some(Wish::Again),
        ),
        Notice::NoServer => (
            lang.pick("OTCenter sunucusu bulunamadı", "The OTCenter server was not found"),
            lang.pick(
                "Hizmet kurulu değil ve otcenter.exe bu programın klasöründe yok. OTCenter'ı yeniden kurun; verileriniz silinmez.",
                "The service is not installed, and otcenter.exe is not in the folder of this program. Install OTCenter again; your data stays.",
            ),
            Some(Wish::Again),
        ),
        Notice::DataInUse => (
            lang.pick("Veriler başka bir OTCenter'da açık", "Another OTCenter has the data open"),
            lang.pick(
                "Aynı veri klasörüyle iki OTCenter çalışamaz. Açık olan öbür OTCenter'ı kapatın, sonra yeniden deneyin.",
                "Two OTCenters cannot work with the same data folder. Close the other one, then try again.",
            ),
            Some(Wish::Again),
        ),
        Notice::ServerEnded(..) => (
            lang.pick("OTCenter sunucusu durdu", "The OTCenter server has stopped"),
            lang.pick(
                "Cihazlar şu anda izlenmiyor. Kaydedilmiş verileriniz duruyor.",
                "Devices are not watched at the moment. Your saved data is still there.",
            ),
            Some(Wish::Again),
        ),
        Notice::ServerNotStarted(_) => (
            lang.pick("OTCenter sunucusu başlatılamadı", "The OTCenter server could not be started"),
            lang.pick(
                "Windows otcenter.exe programını açmadı. Virüs koruması engellemiş olabilir.",
                "Windows did not open otcenter.exe. The virus protection may have blocked it.",
            ),
            Some(Wish::Again),
        ),
    };
    let code = |code: &dyn std::fmt::Display| match lang {
        Lang::Tr => format!("Kod {code}"),
        Lang::En => format!("Code {code}"),
    };
    let detail = match (notice, refusal) {
        (Notice::ServiceStopped(_), Some(Refusal::Declined)) => Some(
            lang.pick(
                "Windows'un sorusuna izin verilmediği için hizmet başlatılmadı.",
                "The service was not started, because the question of Windows was not answered with yes.",
            )
            .into(),
        ),
        (Notice::ServiceStopped(_), Some(Refusal::Failed(n))) => Some(match lang {
            Lang::Tr => format!("Windows hizmeti başlatamadı (kod {n})."),
            Lang::En => format!("Windows could not start the service (code {n})."),
        }),
        (Notice::ServiceStopped(Some(n)), None) => Some(code(n)),
        (Notice::ServerEnded(n, words), _) => {
            let words = lang.one_of(words);
            match (words.is_empty(), n) {
                (false, _) => Some(words),
                (true, Some(n)) => Some(code(n)),
                (true, None) => None,
            }
        }
        (Notice::ServerNotStarted(why), _) => Some(why.clone()),
        (Notice::PortTaken | Notice::ServiceSilent, _) => Some(server.into()),
        _ => None,
    };
    Said {
        title: title.into(),
        text: text.into(),
        detail,
        wish,
    }
}

fn escaped(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            c => out.push(c),
        }
    }
    out
}

const MARK: &str = include_str!("../../../web/public/icon.svg");
const LOOK: &str = include_str!("start.css");

/// The start page as one document, without anything from elsewhere.
pub fn page(said: &Said, lang: Lang) -> String {
    let detail = said.detail.as_deref().map(|d| {
        let d = escaped(d);
        format!("<p class=detail>{d}</p>")
    });
    let button = said.wish.map(|w| {
        let (name, label) = (w.name(), w.label(lang));
        format!("<button autofocus onclick=\"this.disabled=true;chrome.webview.postMessage('{name}')\">{label}</button>")
    });
    format!(
        "<!doctype html><html lang={}><meta charset=utf-8><title>OTCenter</title><style>{LOOK}</style>\
         <main><p class=mark>{MARK}OTCenter</p><div role=status><h1>{}</h1><p>{}</p>{}</div>{}</main></html>",
        lang.pick("tr", "en"),
        escaped(&said.title),
        escaped(&said.text),
        detail.unwrap_or_default(),
        button.unwrap_or_default(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn every() -> Vec<Notice> {
        vec![
            Notice::Updating,
            Notice::Starting,
            Notice::StillStarting,
            Notice::ServiceStarting,
            Notice::ServiceStopped(None),
            Notice::ServiceStopped(Some(1066)),
            Notice::ServiceSilent,
            Notice::PortTaken,
            Notice::NoServer,
            Notice::DataInUse,
            Notice::ServerEnded(Some(1), "Hata: <b>\nError: <b>".into()),
            Notice::ServerNotStarted("Access is denied.".into()),
        ]
    }

    #[test]
    fn every_trouble_offers_a_way_out() {
        for notice in every() {
            for lang in [Lang::Tr, Lang::En] {
                let said = say(&notice, None, "http://127.0.0.1:8470", lang);
                let waits = [
                    Notice::Updating,
                    Notice::Starting,
                    Notice::StillStarting,
                    Notice::ServiceStarting,
                ];
                assert_eq!(said.wish.is_none(), waits.contains(&notice), "{notice:?}");
                assert!(!said.title.is_empty() && !said.text.is_empty());
                let page = page(&said, lang);
                assert_eq!(page.contains("<button"), said.wish.is_some());
                assert!(!page.contains("<b>"), "{page}");
            }
        }
    }

    #[test]
    fn the_server_speaks_the_language_of_the_person() {
        let ended = Notice::ServerEnded(Some(1), "Adres açılamadı.\nCannot open.\n".into());
        let detail = |lang| say(&ended, None, "", lang).detail.unwrap();
        assert_eq!(detail(Lang::Tr), "Adres açılamadı.");
        assert_eq!(detail(Lang::En), "Cannot open.");
        let ended = Notice::ServerEnded(Some(-1), String::new());
        assert_eq!(say(&ended, None, "", Lang::En).detail.unwrap(), "Code -1");
    }

    #[test]
    fn a_no_to_windows_is_explained() {
        let stopped = Notice::ServiceStopped(None);
        let detail = |refusal| say(&stopped, refusal, "", Lang::En).detail;
        assert_eq!(detail(None), None);
        assert!(detail(Some(Refusal::Declined)).unwrap().contains("yes"));
        assert!(detail(Some(Refusal::Failed(5))).unwrap().contains("code 5"));
    }

    #[test]
    fn buttons_come_back_as_wishes() {
        for wish in [Wish::StartService, Wish::Again] {
            assert_eq!(Wish::from_name(wish.name()), Some(wish));
        }
        assert_eq!(Wish::from_name("theme:dark"), None);
    }
}
