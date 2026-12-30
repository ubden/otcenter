//! The window: its place, its frame, and what it shows at which time.

use std::{
    cell::{Cell, RefCell},
    path::PathBuf,
    rc::Rc,
    sync::mpsc::{Receiver, Sender},
    time::{Duration, Instant},
};

use windows::{
    Win32::{
        Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM},
        Graphics::{
            Dwm::{DWMWA_CAPTION_COLOR, DWMWA_USE_IMMERSIVE_DARK_MODE, DwmSetWindowAttribute},
            Gdi::{
                CreateSolidBrush, DeleteObject, FillRect, GetMonitorInfoW, HDC, InvalidateRect,
                MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow,
            },
        },
        System::{
            Com::{COINIT_APARTMENTTHREADED, CoInitializeEx},
            LibraryLoader::GetModuleHandleW,
        },
        UI::{HiDpi::GetDpiForWindow, WindowsAndMessaging::*},
    },
    core::{BOOL, HSTRING, w},
};

use super::{
    Start,
    server::{self, Order, Told},
    system::{area, ask, is_dark, rect, screens},
    tray,
    view::{self, View},
};
use crate::{
    decide::Notice,
    place::{Area, Memory, Place, Screen},
    rules::{is_own, troubles},
    words::{Refusal, Wish, page, say},
};

const TOLD: u32 = WM_APP + 1;
/// From a second start.
pub const SHOW: u32 = WM_APP + 2;
const BROKEN: u32 = WM_APP + 4;
/// The page was asked whether it may be closed.
const ANSWERED: u32 = WM_APP + 5;
/// It does not answer.
const NO_ANSWER: usize = 1;
/// Breakdowns of the browser within a minute that are repaired without a word.
const REPAIRS: usize = 3;
/// Windows ends programs that take longer when a person signs out.
const LAST_CALL: Duration = Duration::from_secs(4);

/// `--bg` of the interface as red, green and blue.
pub fn ground(dark: bool) -> (u8, u8, u8) {
    match dark {
        true => (8, 13, 17),
        false => (226, 231, 233),
    }
}

fn colour(dark: bool) -> COLORREF {
    let (r, g, b) = ground(dark);
    COLORREF(u32::from_le_bytes([r, g, b, 0]))
}

#[derive(Clone, PartialEq)]
enum Shown {
    Nothing,
    Page(Notice, Option<Refusal>),
    Interface,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Closing {
    No,
    /// The page is asked whether something would be lost.
    Asking,
    /// Only the server is still ending. The window is hidden.
    Ending,
}

pub struct Main {
    pub window: HWND,
    pub start: Start,
    pub address: String,
    pub downloads: Cell<u32>,
    /// The next address is the start page of this program.
    pub start_page: Cell<bool>,
    orders: Sender<Order>,
    /// Leaves with `run` when the program goes on without a window.
    told: RefCell<Option<Receiver<Told>>>,
    file: PathBuf,
    memory: RefCell<Memory>,
    screens: RefCell<Vec<Screen>>,
    view: RefCell<Option<View>>,
    shown: RefCell<Shown>,
    /// Page of the interface to return to.
    last: RefCell<String>,
    dark: Cell<bool>,
    /// Place of the window before it filled the screen.
    before_full: Cell<Option<WINDOWPLACEMENT>>,
    closing: Cell<Closing>,
    again: Cell<bool>,
    troubles: Cell<u32>,
    breakdowns: RefCell<Vec<Instant>>,
    no_view: RefCell<Option<String>>,
}

/// What is left when WebView2 does not work: enough to go on without it.
pub struct Left {
    pub start: Start,
    pub orders: Sender<Order>,
    pub told: Receiver<Told>,
    pub why: String,
}

thread_local! {
    static MAIN: RefCell<Option<Rc<Main>>> = const { RefCell::new(None) };
}

unsafe extern "system" fn procedure(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let main = MAIN.with_borrow(Clone::clone);
    let done = main.and_then(|main| main.handle(message, w, l));
    // SAFETY: Windows calls this with its own values.
    done.unwrap_or_else(|| unsafe { DefWindowProcW(window, message, w, l) })
}

pub fn run(start: Start, tell: Sender<Told>, told: Receiver<Told>) -> Result<(), Box<Left>> {
    let file = start.home.join("window.json");
    let memory = Memory::read(&file);
    let screens = screens();
    let place = memory.place(&screens);
    let window = create(&start.name, place).expect("a window");
    let to = window.0 as isize;
    let (options, home) = (start.options.clone(), start.home.clone());
    let orders = server::begin(options, home, Some(window), move |news| {
        let _ = tell.send(news);
        // SAFETY: a number of a window; without the window nothing happens.
        let _ = unsafe { PostMessageW(Some(HWND(to as *mut _)), TOLD, WPARAM(0), LPARAM(0)) };
    });
    let address = start.options.address();
    let main = Rc::new(Main {
        window,
        address: address.clone(),
        start,
        downloads: Cell::new(0),
        start_page: Cell::new(false),
        orders,
        told: RefCell::new(Some(told)),
        file,
        memory: RefCell::new(memory),
        screens: RefCell::new(screens),
        view: RefCell::new(None),
        shown: RefCell::new(Shown::Nothing),
        last: RefCell::new(address),
        dark: Cell::new(is_dark()),
        before_full: Cell::new(None),
        closing: Cell::new(Closing::No),
        again: Cell::new(false),
        troubles: Cell::new(0),
        breakdowns: RefCell::default(),
        no_view: RefCell::new(None),
    });
    MAIN.set(Some(main.clone()));
    main.dress(main.dark.get());
    // SAFETY: the usual loop of a window on its own thread.
    unsafe {
        let _ = ShowWindow(
            window,
            match place.maximised {
                true => SW_SHOWMAXIMIZED,
                false => SW_SHOWNORMAL,
            },
        );
        view::open(&main);
        let mut message = MSG::default();
        while GetMessageW(&mut message, None, 0, 0).0 > 0 {
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
    MAIN.set(None);
    let why = main.no_view.take();
    match (why, main.told.take()) {
        (Some(why), Some(told)) => Err(Box::new(Left {
            start: main.start.clone(),
            orders: main.orders.clone(),
            told,
            why,
        })),
        _ => Ok(()),
    }
}

fn create(name: &HSTRING, place: Place) -> windows::core::Result<HWND> {
    // SAFETY: the strings live longer than the calls, and the procedure is a function of ours.
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let own = GetModuleHandleW(None)?;
        let icon = |kind| {
            let (wide, high) = match kind {
                ICON_BIG => (SM_CXICON, SM_CYICON),
                _ => (SM_CXSMICON, SM_CYSMICON),
            };
            let size = (GetSystemMetrics(wide), GetSystemMetrics(high));
            LoadImageW(
                Some(own.into()),
                tray::ICON,
                IMAGE_ICON,
                size.0,
                size.1,
                LR_SHARED,
            )
            .map(|i| HICON(i.0))
            .unwrap_or_default()
        };
        RegisterClassExW(&WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(procedure),
            hInstance: own.into(),
            hIcon: icon(ICON_BIG),
            hIconSm: icon(ICON_SMALL),
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            lpszClassName: windows::core::PCWSTR(name.as_ptr()),
            ..Default::default()
        });
        let a = place.area;
        CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            name,
            w!("OTCenter"),
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
            a.x,
            a.y,
            a.width,
            a.height,
            None,
            None,
            Some(own.into()),
            None,
        )
    }
}

impl Main {
    fn handle(self: &Rc<Self>, message: u32, w: WPARAM, l: LPARAM) -> Option<LRESULT> {
        let done = Some(LRESULT(0));
        match message {
            WM_SIZE => {
                self.resized(w.0 as u32);
                done
            }
            WM_MOVE => {
                self.with_view(View::moved);
                None
            }
            WM_EXITSIZEMOVE => {
                self.remember();
                done
            }
            WM_GETMINMAXINFO => {
                // SAFETY: Windows passes this structure with this message.
                unsafe {
                    let limits = &mut *(l.0 as *mut MINMAXINFO);
                    let scale = GetDpiForWindow(self.window) as i32;
                    limits.ptMinTrackSize.x = 420 * scale / 96;
                    limits.ptMinTrackSize.y = 400 * scale / 96;
                }
                done
            }
            WM_DPICHANGED => {
                // SAFETY: as above; the size that fits the new screen.
                let new = unsafe { area(*(l.0 as *const RECT)) };
                self.set_position(rect(new), SWP_NOZORDER | SWP_NOACTIVATE);
                done
            }
            WM_DISPLAYCHANGE => {
                self.screens_changed();
                done
            }
            WM_SETTINGCHANGE => {
                // The interface tells its own theme, which need not be that of Windows.
                if *self.shown.borrow() != Shown::Interface {
                    self.dress(is_dark());
                }
                None
            }
            WM_ERASEBKGND => {
                self.erase(HDC(w.0 as *mut _));
                Some(LRESULT(1))
            }
            WM_SETFOCUS => {
                self.with_view(View::focus);
                done
            }
            WM_CLOSE => {
                self.close();
                done
            }
            WM_TIMER if w.0 == NO_ANSWER => {
                self.answered(false);
                done
            }
            ANSWERED => {
                self.answered(w.0 == 1);
                done
            }
            WM_ENDSESSION if w.0 != 0 => {
                self.last_call();
                done
            }
            WM_DESTROY => {
                tray::remove(self.window);
                // SAFETY: ends the loop in `run`.
                unsafe { PostQuitMessage(0) };
                done
            }
            TOLD => {
                let next = || self.told.borrow().as_ref()?.try_recv().ok();
                while let Some(news) = next() {
                    self.told(news);
                }
                done
            }
            SHOW => {
                self.come_forward();
                done
            }
            BROKEN => {
                self.repair();
                done
            }
            tray::MESSAGE => {
                if tray::is_click(l) {
                    self.come_forward();
                }
                done
            }
            _ => None,
        }
    }

    fn with_view(&self, work: impl FnOnce(&View)) {
        if let Some(view) = &*self.view.borrow() {
            work(view);
        }
    }

    fn told(self: &Rc<Self>, news: Told) {
        match news {
            Told::Open => self.show(Shown::Interface),
            Told::Say(notice, refusal) => self.show(Shown::Page(notice, refusal)),
            Told::Ended if self.again.take() => {
                self.closing.set(Closing::No);
                self.wish(Wish::Again);
                view::open(self);
                self.come_forward();
            }
            // SAFETY: our own window.
            Told::Ended => drop(unsafe { DestroyWindow(self.window) }),
        }
    }

    fn show(&self, shown: Shown) {
        *self.shown.borrow_mut() = shown;
        self.refresh();
    }

    fn refresh(&self) {
        let shown = self.shown.borrow().clone();
        self.with_view(|view| match &shown {
            Shown::Nothing => {}
            Shown::Interface => view.go(&self.last.borrow()),
            Shown::Page(notice, refusal) => {
                let lang = self.start.lang;
                let said = say(notice, *refusal, &self.address, lang);
                self.start_page.set(true);
                view.show_page(&page(&said, lang));
            }
        });
        if shown != Shown::Interface {
            self.dress(is_dark());
        }
    }

    pub fn view_ready(self: &Rc<Self>, view: View) {
        if self.closing.get() == Closing::Ending {
            return view.close();
        }
        if let Some(zoom) = self.memory.borrow().zoom {
            view.zoom(zoom);
        }
        view.resize(self.inside());
        // SAFETY: our own window.
        view.set_visible(unsafe { !IsIconic(self.window).as_bool() });
        *self.view.borrow_mut() = Some(view);
        self.with_view(View::focus);
        self.refresh();
    }

    /// The program goes on without a window.
    pub fn no_view(&self, why: &windows::core::Error) {
        // Closing the window ends a view that is just being made, too.
        if self.closing.get() == Closing::Ending {
            return;
        }
        self.no_view.replace(Some(why.to_string()));
        // What was told already is told again.
        let _ = self.orders.send(Order::Lost);
        // SAFETY: our own window.
        let _ = unsafe { DestroyWindow(self.window) };
    }

    /// Repaired later, because the view is still in use here.
    pub fn view_broken(&self) {
        // SAFETY: our own window.
        let _ = unsafe { PostMessageW(Some(self.window), BROKEN, WPARAM(0), LPARAM(0)) };
    }

    fn repair(self: &Rc<Self>) {
        if self.closing.get() == Closing::Ending {
            return;
        }
        self.drop_view();
        let mut last = self.breakdowns.borrow_mut();
        last.retain(|at| at.elapsed() < Duration::from_secs(60));
        last.push(Instant::now());
        let often = last.len() > REPAIRS;
        if often {
            last.clear();
        }
        drop(last);
        if often {
            let text = self.start.lang.pick(
                "OTCenter penceresi art arda çöküyor. Bilgisayarda bellek azalmış olabilir. Yeniden denensin mi?",
                "The window of OTCenter breaks down again and again. The computer may be short of memory. Try again?",
            );
            let look = MB_ICONWARNING | MB_RETRYCANCEL;
            if ask(Some(self.window), text, look) != IDRETRY {
                return self.leave();
            }
            // The page itself could be the reason.
            self.last.borrow_mut().clone_from(&self.address);
        }
        view::open(self);
    }

    fn drop_view(&self) {
        let view = self.view.borrow_mut().take();
        self.fill_screen(false);
        self.downloads.set(0);
        if let Some(view) = view {
            view.close();
        }
    }

    pub fn wish(&self, wish: Wish) {
        let _ = self.orders.send(Order::Wish(wish));
    }

    /// After a breakdown the person comes back to the same page.
    pub fn keep_address(&self, address: String) {
        if is_own(&address, &self.address) {
            *self.last.borrow_mut() = address;
        }
    }

    /// The interface did not load.
    pub fn lost(&self) {
        let _ = self.orders.send(Order::Lost);
    }

    pub fn entitle(&self, title: &str) {
        // SAFETY: the string lives longer than the call.
        let _ = unsafe { SetWindowTextW(self.window, &HSTRING::from(title)) };
        // The start page and the sign-in page know nothing about devices.
        let before = self.troubles.replace(troubles(title));
        // SAFETY: our own window.
        let away = unsafe { IsIconic(self.window).as_bool() };
        let now = self.troubles.get();
        if !away || now <= before {
            return;
        }
        let lang = self.start.lang;
        let head = match (lang.pick("tr", "en"), now) {
            ("tr", n) => format!("{n} cihaz ilgi bekliyor"),
            (_, 1) => "1 device needs attention".into(),
            (_, n) => format!("{n} devices need attention"),
        };
        let text = lang.pick("Görmek için tıklayın.", "Click to see it.");
        tray::show(self.window, &head, text);
    }

    // The place of the window.

    fn inside(&self) -> RECT {
        let mut inside = RECT::default();
        // SAFETY: our own window and memory.
        let _ = unsafe { GetClientRect(self.window, &mut inside) };
        inside
    }

    fn set_position(&self, r: RECT, how: SET_WINDOW_POS_FLAGS) {
        let (wide, high) = (r.right - r.left, r.bottom - r.top);
        // SAFETY: our own window.
        let _ = unsafe { SetWindowPos(self.window, None, r.left, r.top, wide, high, how) };
    }

    fn resized(&self, how: u32) {
        let minimised = how == SIZE_MINIMIZED;
        self.with_view(|view| {
            view.set_visible(!minimised);
            if !minimised {
                view.resize(self.inside());
            }
        });
        if minimised {
            return;
        }
        tray::remove(self.window);
        if how == SIZE_MAXIMIZED {
            self.remember();
        }
    }

    fn placement(&self) -> WINDOWPLACEMENT {
        let mut now = WINDOWPLACEMENT {
            length: size_of::<WINDOWPLACEMENT>() as u32,
            ..Default::default()
        };
        // SAFETY: our own window and memory.
        let _ = unsafe { GetWindowPlacement(self.window, &mut now) };
        now
    }

    /// Windows counts the normal place from the free part of the first screen.
    fn shift(&self) -> (i32, i32) {
        let screens = self.screens.borrow();
        let first = screens.iter().find(|s| s.primary);
        first.map_or((0, 0), |s| (s.free.x - s.whole.x, s.free.y - s.whole.y))
    }

    fn place(&self) -> Place {
        let now = self.placement();
        let minimised = now.showCmd == SW_SHOWMINIMIZED.0 as u32;
        let from_maximised = now.flags.contains(WPF_RESTORETOMAXIMIZED);
        let mut area = area(now.rcNormalPosition);
        let (x, y) = self.shift();
        area.x += x;
        area.y += y;
        Place {
            area,
            maximised: now.showCmd == SW_SHOWMAXIMIZED.0 as u32 || (minimised && from_maximised),
        }
    }

    fn remember(&self) {
        let screens = screens();
        // While the screens change, Windows moves windows by itself.
        if self.before_full.get().is_some() || *self.screens.borrow() != screens {
            return;
        }
        let place = self.place();
        self.memory.borrow_mut().keep(&screens, place);
        self.memory.borrow().write(&self.file);
    }

    /// Also when somebody comes back by remote desktop from another computer.
    fn screens_changed(&self) {
        let now = screens();
        if now.is_empty() || *self.screens.borrow() == now {
            return;
        }
        let place = self.memory.borrow().place(&now);
        *self.screens.borrow_mut() = now;
        // SAFETY: our own window.
        let hidden = unsafe { IsIconic(self.window).as_bool() };
        if hidden || self.before_full.get().is_some() {
            return;
        }
        let (x, y) = self.shift();
        let mut to = self.placement();
        to.rcNormalPosition = rect(Area {
            x: place.area.x - x,
            y: place.area.y - y,
            ..place.area
        });
        // SAFETY: our own window and memory.
        unsafe {
            to.showCmd = match place.maximised {
                true => SW_SHOWMAXIMIZED.0 as u32,
                false => SW_SHOWNOACTIVATE.0 as u32,
            };
            let _ = SetWindowPlacement(self.window, &to);
        }
    }

    pub fn is_full(&self) -> bool {
        self.before_full.get().is_some()
    }

    pub fn fill_screen(&self, full: bool) {
        if full == self.is_full() {
            return;
        }
        let frame = WS_OVERLAPPEDWINDOW.0 as isize;
        let how = SWP_FRAMECHANGED | SWP_NOOWNERZORDER | SWP_NOZORDER;
        // SAFETY: our own window and memory.
        unsafe {
            let style = GetWindowLongPtrW(self.window, GWL_STYLE);
            if full {
                let mut info = MONITORINFO {
                    cbSize: size_of::<MONITORINFO>() as u32,
                    ..Default::default()
                };
                let screen = MonitorFromWindow(self.window, MONITOR_DEFAULTTONEAREST);
                let _ = GetMonitorInfoW(screen, &mut info);
                self.before_full.set(Some(self.placement()));
                SetWindowLongPtrW(self.window, GWL_STYLE, style & !frame);
                self.set_position(info.rcMonitor, how);
            } else if let Some(before) = self.before_full.get() {
                SetWindowLongPtrW(self.window, GWL_STYLE, style | frame);
                let _ = SetWindowPlacement(self.window, &before);
                self.set_position(RECT::default(), how | SWP_NOMOVE | SWP_NOSIZE);
                self.before_full.set(None);
            }
        }
    }

    pub fn keep_zoom(&self, factor: f64) {
        let zoom = ((factor - 1.0).abs() > 0.001).then_some(factor);
        if self.memory.borrow().zoom == zoom {
            return;
        }
        self.memory.borrow_mut().zoom = zoom;
        // WebView2 forgets what a person has chosen with the next page, unless it is set here.
        self.with_view(|view| view.zoom(factor));
    }

    /// The browser would return to the size that was set last.
    pub fn usual_size(&self) {
        self.with_view(|view| view.zoom(1.0));
    }

    // The frame.

    pub fn is_dark(&self) -> bool {
        self.dark.get()
    }

    /// The title bar has the colour of the interface on Windows 11, and is at least dark or
    /// light like it before that.
    pub fn dress(&self, dark: bool) {
        let changed = self.dark.replace(dark) != dark;
        let (is_dark, caption) = (BOOL::from(dark), colour(dark));
        // SAFETY: our own window; the values live longer than the calls.
        unsafe {
            let size = size_of::<u32>() as u32;
            let value = (&raw const is_dark).cast();
            let _ = DwmSetWindowAttribute(self.window, DWMWA_USE_IMMERSIVE_DARK_MODE, value, size);
            let value = (&raw const caption).cast();
            let _ = DwmSetWindowAttribute(self.window, DWMWA_CAPTION_COLOR, value, size);
            if changed {
                self.with_view(|view| drop(view.paint(dark)));
                let _ = InvalidateRect(Some(self.window), None, true);
                // Windows 10 draws the title bar again only when the window seems to change.
                let active = GetForegroundWindow() == self.window;
                for state in [!active, active] {
                    let state = WPARAM(state.into());
                    SendMessageW(self.window, WM_NCACTIVATE, Some(state), Some(LPARAM(0)));
                }
            }
        }
    }

    fn erase(&self, on: HDC) {
        // SAFETY: Windows lends the surface for this message; the brush is ours.
        unsafe {
            let brush = CreateSolidBrush(colour(self.dark.get()));
            FillRect(on, &self.inside(), brush);
            let _ = DeleteObject(brush.into());
        }
    }

    // Coming and going.

    fn come_forward(&self) {
        if self.closing.get() == Closing::Ending {
            return self.again.set(true);
        }
        // SAFETY: our own window.
        unsafe {
            let how = match IsIconic(self.window).as_bool() {
                true => SW_RESTORE,
                false => SW_SHOW,
            };
            let _ = ShowWindow(self.window, how);
            let _ = SetForegroundWindow(self.window);
        }
    }

    fn close(self: &Rc<Self>) {
        if self.closing.get() != Closing::No {
            return;
        }
        if *self.shown.borrow() != Shown::Interface || self.view.borrow().is_none() {
            return self.leave();
        }
        self.closing.set(Closing::Asking);
        // SAFETY: our own window.
        unsafe { SetTimer(Some(self.window), NO_ANSWER, 1500, None) };
        let to = self.window;
        self.with_view(|view| {
            view.ask_page(move |unfinished| {
                let answer = WPARAM(unfinished.into());
                // SAFETY: without the window nothing happens.
                let _ = unsafe { PostMessageW(Some(to), ANSWERED, answer, LPARAM(0)) };
            });
        });
    }

    fn answered(&self, unfinished: bool) {
        // SAFETY: our own window.
        let _ = unsafe { KillTimer(Some(self.window), NO_ANSWER) };
        if self.closing.get() != Closing::Asking {
            return;
        }
        let lang = self.start.lang;
        let question = if unfinished {
            lang.pick(
                "Bu sayfada henüz bitmemiş bir iş var. Şimdi kapatırsanız kaybolur.\n\nYine de kapatılsın mı?",
                "Something on this page is not finished. If you close now, it is lost.\n\nClose anyway?",
            )
        } else if self.downloads.get() > 0 {
            lang.pick(
                "Bir dosya hâlâ indiriliyor. Şimdi kapatırsanız yarıda kalır.\n\nYine de kapatılsın mı?",
                "A file is still being downloaded. If you close now, it stays incomplete.\n\nClose anyway?",
            )
        } else {
            return self.leave();
        };
        let look = MB_ICONWARNING | MB_YESNO | MB_DEFBUTTON2;
        match ask(Some(self.window), question, look) == IDYES {
            true => self.leave(),
            false => self.closing.set(Closing::No),
        }
    }

    /// The window is gone at once. The program stays until its server has ended in peace.
    fn leave(&self) {
        self.fill_screen(false);
        self.remember();
        self.closing.set(Closing::Ending);
        // SAFETY: our own window.
        let _ = unsafe { ShowWindow(self.window, SW_HIDE) };
        tray::remove(self.window);
        // The server waits for open connections.
        self.drop_view();
        let _ = self.orders.send(Order::End);
    }

    /// The person signs out or the computer shuts down.
    fn last_call(&self) {
        if self.closing.get() != Closing::Ending {
            self.leave();
        }
        let told = self.told.borrow();
        let Some(told) = &*told else { return };
        let begun = Instant::now();
        while let Some(left) = LAST_CALL.checked_sub(begun.elapsed()) {
            if matches!(told.recv_timeout(left), Ok(Told::Ended) | Err(_)) {
                return;
            }
        }
    }
}
