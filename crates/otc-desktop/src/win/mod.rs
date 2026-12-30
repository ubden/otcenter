mod listener;
mod server;
mod system;
mod tray;
mod view;
mod window;

use std::{
    ffi::OsString,
    path::PathBuf,
    process::ExitCode,
    sync::mpsc::{Receiver, Sender, channel},
    thread,
    time::{Duration, Instant},
};

use windows::{
    Win32::{
        Foundation::{HANDLE, WAIT_ABANDONED, WAIT_OBJECT_0},
        System::Threading::{CreateMutexW, WaitForSingleObject},
        UI::WindowsAndMessaging::{
            AllowSetForegroundWindow, FindWindowW, GetWindowThreadProcessId, IDRETRY, IDYES,
            MB_ICONERROR, MB_ICONINFORMATION, MB_ICONWARNING, MB_OK, MB_RETRYCANCEL, MB_YESNO,
            PostMessageW,
        },
    },
    core::HSTRING,
};

use self::{
    server::{Order, Told},
    system::ask,
};
use crate::{
    options::Options,
    words::{Lang, Wish, say},
};

/// What the whole program knows from its start.
#[derive(Clone)]
pub struct Start {
    pub options: Options,
    pub lang: Lang,
    pub home: PathBuf,
    /// Class of the window. A second start finds the first one by it.
    pub name: HSTRING,
}

pub fn run(arguments: impl IntoIterator<Item = OsString>) -> ExitCode {
    // Nobody would see the words of a program without a console.
    std::panic::set_hook(Box::new(|panic| {
        ask(None, &format!("{panic}"), MB_ICONERROR | MB_OK);
    }));
    let lang = system::language();
    let trouble = |text: String| {
        ask(None, &text, MB_ICONERROR | MB_OK);
        ExitCode::from(2)
    };
    let options = match Options::read(arguments, server::installed) {
        Ok(options) => options,
        Err(what) => {
            let text = lang.pick("Bu seçenek anlaşılmadı", "This option makes no sense");
            return trouble(format!("{text}: {what}"));
        }
    };
    let home = match system::home() {
        Ok(home) => home,
        Err(e) => {
            let text = lang.pick(
                "%LOCALAPPDATA% altında klasör açılamadı",
                "Cannot create a folder in %LOCALAPPDATA%",
            );
            return trouble(format!("{text}: {e}"));
        }
    };
    let name = HSTRING::from(format!("OTCenter {}", options.server));
    let start = Start {
        options,
        lang,
        home,
        name,
    };
    let Some(_only) = claim(&start.name) else {
        return ExitCode::SUCCESS;
    };
    let (tell, told) = channel();
    let Some(why) = view::missing() else {
        return match window::run(start, tell, told) {
            Ok(()) => ExitCode::SUCCESS,
            Err(left) => without_view(&left.start, &left.orders, &left.told, &left.why),
        };
    };
    let (options, home) = (start.options.clone(), start.home.clone());
    let orders = server::begin(options, home, None, move |t| drop(tell.send(t)));
    without_view(&start, &orders, &told, &why)
}

/// There is one window for each server and person. A second start brings it to the front.
/// The claim ends with the program.
fn claim(name: &HSTRING) -> Option<HANDLE> {
    let begun = Instant::now();
    let lock = HSTRING::from(format!(r"Local\{name}"));
    // SAFETY: calls without memory of ours, and strings that live longer.
    unsafe {
        let Ok(lock) = CreateMutexW(None, false, &lock) else {
            return Some(HANDLE::default());
        };
        while begun.elapsed() < Duration::from_secs(10) {
            if [WAIT_OBJECT_0, WAIT_ABANDONED].contains(&WaitForSingleObject(lock, 0)) {
                return Some(lock);
            }
            // The first one may have no window yet, or none any more.
            if let Ok(window) = FindWindowW(name, None) {
                let mut process = 0;
                GetWindowThreadProcessId(window, Some(&mut process));
                let _ = AllowSetForegroundWindow(process);
                let _ = PostMessageW(
                    Some(window),
                    window::SHOW,
                    Default::default(),
                    Default::default(),
                );
                return None;
            }
            thread::sleep(Duration::from_millis(100));
        }
    }
    None
}

/// Without WebView2 the interface opens in the normal browser, and boxes of Windows say what
/// the start page would say.
fn without_view(
    start: &Start,
    orders: &Sender<Order>,
    told: &Receiver<Told>,
    why: &str,
) -> ExitCode {
    let lang = start.lang;
    let address = start.options.address();
    let again =
        |yes: bool, wish| drop(orders.send(if yes { Order::Wish(wish) } else { Order::End }));
    while let Ok(news) = told.recv() {
        match news {
            Told::Open => {
                system::open_in_browser(&address);
                let text = lang.pick(
                    "OTCenter tarayıcınızda açıldı, çünkü bu bilgisayarda kendi penceresi için gereken Microsoft Edge WebView2 Runtime yok ya da çalışmıyor. Microsoft'un sitesinden ücretsiz kurulur.\n\nBu kutuyu açık bırakın: OTCenter'ın sunucusunu bu program başlattıysa, Tamam'a basınca sunucu da durur.",
                    "OTCenter is open in your browser, because Microsoft Edge WebView2 Runtime, which its own window needs, is missing on this computer or does not work. It is free on the website of Microsoft.\n\nLeave this box open: if this program has started the server of OTCenter, the server stops when you press OK.",
                );
                ask(
                    None,
                    &format!("{text}\n\n{address}\n{why}"),
                    MB_ICONINFORMATION | MB_OK,
                );
                let _ = orders.send(Order::End);
            }
            Told::Say(notice, refusal) => {
                let said = say(&notice, refusal, &address, lang);
                let Some(wish) = said.wish else { continue };
                let detail = said.detail.unwrap_or_default();
                let text = format!("{}\n\n{}\n\n{detail}", said.title, said.text);
                match wish {
                    Wish::Again => {
                        let answer = ask(None, text.trim(), MB_ICONWARNING | MB_RETRYCANCEL);
                        again(answer == IDRETRY, wish);
                    }
                    Wish::StartService => {
                        let text = format!("{}\n\n{}?", text.trim(), wish.label(lang));
                        let answer = ask(None, &text, MB_ICONWARNING | MB_YESNO);
                        again(answer == IDYES, wish);
                    }
                }
            }
            Told::Ended => break,
        }
    }
    ExitCode::SUCCESS
}
