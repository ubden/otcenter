//! The browser inside the window, and what it is allowed to do.

use std::rc::Rc;

use webview2_com::{
    AcceleratorKeyPressedEventHandler, ContainsFullScreenElementChangedEventHandler,
    ContextMenuRequestedEventHandler, CoreWebView2EnvironmentOptions,
    CreateCoreWebView2ControllerCompletedHandler, CreateCoreWebView2EnvironmentCompletedHandler,
    DocumentTitleChangedEventHandler, DownloadStartingEventHandler, ExecuteScriptCompletedHandler,
    Microsoft::Web::WebView2::Win32::*, NavigationCompletedEventHandler,
    NavigationStartingEventHandler, NewWindowRequestedEventHandler,
    PermissionRequestedEventHandler, ProcessFailedEventHandler, SourceChangedEventHandler,
    StateChangedEventHandler, WebMessageReceivedEventHandler, ZoomFactorChangedEventHandler,
    take_pwstr,
};
use windows::{
    Win32::{
        Foundation::{E_POINTER, RECT},
        UI::Input::KeyboardAndMouse::{GetKeyState, VIRTUAL_KEY, VK_CONTROL, VK_MENU, VK_SHIFT},
    },
    core::{BOOL, HSTRING, Interface, PCWSTR, PWSTR, Result},
};

use super::{system::open_in_browser, window::Main};
use crate::{
    rules::{Way, browser_key, is_own, may_save, menu_entry, way},
    words::Wish,
};

/// Tells the window which theme the interface shows. F11 and Ctrl+0 are for the window only
/// when the page does not want them: a panel under control does.
const SCRIPT: &str = "
addEventListener('DOMContentLoaded', () => {
  const root = document.documentElement
  const tell = () => root.dataset.theme && chrome.webview.postMessage('theme:' + root.dataset.theme)
  new MutationObserver(tell).observe(root, { attributes: true, attributeFilter: ['data-theme'] })
  tell()
})
addEventListener('keydown', (e) => {
  if (e.defaultPrevented || e.repeat) return
  if (e.key === 'F11') chrome.webview.postMessage('full')
  if (e.key === '0' && e.ctrlKey && !e.altKey) chrome.webview.postMessage('usual-size')
})";

/// Pages say with this event that something would be lost. WebView2 does not raise it when
/// its window is closed.
const ASK_PAGE: &str = "(() => {
  const e = new Event('beforeunload', { cancelable: true })
  dispatchEvent(e)
  return e.defaultPrevented
})()";

pub struct View {
    controller: ICoreWebView2Controller,
    web: ICoreWebView2,
}

fn text(read: impl FnOnce(*mut PWSTR) -> Result<()>) -> Result<String> {
    let mut out = PWSTR::null();
    read(&mut out)?;
    Ok(take_pwstr(out))
}

fn number<T: Default>(read: impl FnOnce(*mut T) -> Result<()>) -> Result<T> {
    let mut out = T::default();
    read(&mut out)?;
    Ok(out)
}

/// Why there is no WebView2 on this computer, if so.
pub fn missing() -> Option<String> {
    // SAFETY: the version is written into memory of ours and freed there.
    let version = text(|v| unsafe { GetAvailableCoreWebView2BrowserVersionString(None, v) });
    match version {
        Ok(version) if version.is_empty() => Some(String::new()),
        Ok(_) => None,
        Err(e) => Some(e.to_string()),
    }
}

/// The view arrives later in `Main::view_ready`, or the reason in `Main::no_view`.
pub fn open(main: &Rc<Main>) {
    let options = CoreWebView2EnvironmentOptions::default();
    let folder = HSTRING::from(main.start.home.join("WebView2").as_os_str());
    let later = main.clone();
    let made = CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(
        move |result, environment| {
            let made = result
                .and_then(|()| environment.ok_or_else(|| E_POINTER.into()))
                .and_then(|e| fill(&later, &e));
            made.unwrap_or_else(|e| later.no_view(&e));
            Ok(())
        },
    ));
    // SAFETY: called on the thread of the window, where everything of WebView2 happens.
    let begun = unsafe {
        options.set_language(main.start.lang.tag().into());
        // To drive the page in a trial, such as with --remote-debugging-port.
        #[cfg(debug_assertions)]
        if let Ok(arguments) = std::env::var("OTCENTER_VIEW") {
            options.set_additional_browser_arguments(arguments);
        }
        let options = ICoreWebView2EnvironmentOptions::from(options);
        CreateCoreWebView2EnvironmentWithOptions(PCWSTR::null(), &folder, &options, &made)
    };
    begun.unwrap_or_else(|e| main.no_view(&e));
}

fn fill(main: &Rc<Main>, environment: &ICoreWebView2Environment) -> Result<()> {
    let later = main.clone();
    let made = CreateCoreWebView2ControllerCompletedHandler::create(Box::new(
        move |result, controller| {
            let made = result
                .and_then(|()| controller.ok_or_else(|| E_POINTER.into()))
                .and_then(|controller| {
                    // SAFETY: called on the thread of the window.
                    let web = unsafe { controller.CoreWebView2()? };
                    let view = View { controller, web };
                    // SAFETY: as above.
                    unsafe { view.set_up(&later)? };
                    Ok(view)
                });
            match made {
                Ok(view) => later.view_ready(view),
                Err(e) => later.no_view(&e),
            }
            Ok(())
        },
    ));
    // SAFETY: called on the thread of the window.
    unsafe { environment.CreateCoreWebView2Controller(main.window, &made) }
}

impl View {
    /// SAFETY: only on the thread of the window, like all that follows here.
    unsafe fn set_up(&self, main: &Rc<Main>) -> Result<()> {
        unsafe {
            let settings = self.web.Settings()?;
            settings.SetAreDevToolsEnabled(cfg!(debug_assertions))?;
            settings.SetAreHostObjectsAllowed(false)?;
            settings.SetIsBuiltInErrorPageEnabled(false)?;
            settings.SetIsStatusBarEnabled(false)?;
            // Older versions of WebView2 lack some of the interfaces; it works without them.
            if let Ok(settings) = settings.cast::<ICoreWebView2Settings6>() {
                settings.SetIsSwipeNavigationEnabled(false)?;
            }
            self.paint(main.is_dark())?;
            self.web
                .AddScriptToExecuteOnDocumentCreated(&HSTRING::from(SCRIPT), None)?;
            self.guard_addresses(main)?;
            self.listen(main)?;
            self.guard_keys_and_menu()?;
            self.count_downloads(main)?;
        }
        Ok(())
    }

    /// What is seen before a page has drawn itself.
    pub fn paint(&self, dark: bool) -> Result<()> {
        let (r, g, b) = super::window::ground(dark);
        let colour = COREWEBVIEW2_COLOR {
            A: 255,
            R: r,
            G: g,
            B: b,
        };
        let controller = self.controller.cast::<ICoreWebView2Controller2>()?;
        // SAFETY: see `set_up`.
        unsafe { controller.SetDefaultBackgroundColor(colour) }
    }

    unsafe fn guard_addresses(&self, main: &Rc<Main>) -> Result<()> {
        let mut token = 0;
        let starting = |main: Rc<Main>, frame: bool| {
            NavigationStartingEventHandler::create(Box::new(move |_, args| {
                let Some(args) = args else { return Ok(()) };
                // SAFETY: see `set_up`; the same in all closures here.
                unsafe {
                    let address = text(|v| args.Uri(v))?;
                    if !frame && main.start_page.take() && !address.starts_with("http") {
                        return Ok(());
                    }
                    let way = way(&address, &main.address);
                    if way != Way::Here {
                        args.SetCancel(true)?;
                    }
                    if way == Way::Browser && number::<BOOL>(|v| args.IsUserInitiated(v))?.as_bool()
                    {
                        open_in_browser(&address);
                    }
                }
                Ok(())
            }))
        };
        let new_window = {
            let main = main.clone();
            NewWindowRequestedEventHandler::create(Box::new(move |web, args| {
                let (Some(web), Some(args)) = (web, args) else {
                    return Ok(());
                };
                unsafe {
                    args.SetHandled(true)?;
                    let address = text(|v| args.Uri(v))?;
                    let by_hand = number::<BOOL>(|v| args.IsUserInitiated(v))?.as_bool();
                    match way(&address, &main.address) {
                        Way::Here => web.Navigate(&HSTRING::from(address))?,
                        Way::Browser if by_hand => open_in_browser(&address),
                        _ => {}
                    }
                }
                Ok(())
            }))
        };
        let permission = {
            let main = main.clone();
            PermissionRequestedEventHandler::create(Box::new(move |_, args| {
                let Some(args) = args else { return Ok(()) };
                unsafe {
                    let own = is_own(&text(|v| args.Uri(v))?, &main.address);
                    let kind = number(|v| args.PermissionKind(v))?;
                    let fine = [
                        COREWEBVIEW2_PERMISSION_KIND_CLIPBOARD_READ,
                        COREWEBVIEW2_PERMISSION_KIND_MULTIPLE_AUTOMATIC_DOWNLOADS,
                    ];
                    args.SetState(match own && fine.contains(&kind) {
                        true => COREWEBVIEW2_PERMISSION_STATE_ALLOW,
                        false => COREWEBVIEW2_PERMISSION_STATE_DENY,
                    })
                }
            }))
        };
        unsafe {
            self.web
                .add_NavigationStarting(&starting(main.clone(), false), &mut token)?;
            self.web
                .add_FrameNavigationStarting(&starting(main.clone(), true), &mut token)?;
            self.web.add_NewWindowRequested(&new_window, &mut token)?;
            self.web.add_PermissionRequested(&permission, &mut token)
        }
    }

    unsafe fn listen(&self, main: &Rc<Main>) -> Result<()> {
        let mut token = 0;
        let message = {
            let main = main.clone();
            WebMessageReceivedEventHandler::create(Box::new(move |_, args| {
                let Some(args) = args else { return Ok(()) };
                let (from, message) = unsafe {
                    let from = text(|v| args.Source(v))?;
                    (from, text(|v| args.TryGetWebMessageAsString(v))?)
                };
                if is_own(&from, &main.address) {
                    match &*message {
                        "theme:dark" => main.dress(true),
                        "theme:light" => main.dress(false),
                        "full" => main.fill_screen(!main.is_full()),
                        "usual-size" => main.usual_size(),
                        _ => {}
                    }
                } else if let Some(wish) = Wish::from_name(&message)
                    && !from.starts_with("http")
                {
                    main.wish(wish);
                }
                Ok(())
            }))
        };
        let title = {
            let main = main.clone();
            DocumentTitleChangedEventHandler::create(Box::new(move |web, _| {
                let Some(web) = web else { return Ok(()) };
                main.entitle(&text(|v| unsafe { web.DocumentTitle(v) })?);
                Ok(())
            }))
        };
        let full = {
            let main = main.clone();
            ContainsFullScreenElementChangedEventHandler::create(Box::new(move |web, _| {
                let Some(web) = web else { return Ok(()) };
                let full = number::<BOOL>(|v| unsafe { web.ContainsFullScreenElement(v) })?;
                main.fill_screen(full.as_bool());
                Ok(())
            }))
        };
        let moved = {
            let main = main.clone();
            SourceChangedEventHandler::create(Box::new(move |web, _| {
                let Some(web) = web else { return Ok(()) };
                main.keep_address(text(|v| unsafe { web.Source(v) })?);
                Ok(())
            }))
        };
        let completed = {
            let main = main.clone();
            NavigationCompletedEventHandler::create(Box::new(move |_, args| {
                let Some(args) = args else { return Ok(()) };
                let (well, why) = unsafe {
                    let well = number::<BOOL>(|v| args.IsSuccess(v))?.as_bool();
                    (well, number(|v| args.WebErrorStatus(v))?)
                };
                // Downloads and addresses for the browser end as "aborted" or "cancelled".
                // A refused connection comes as "unknown".
                let gone = [
                    COREWEBVIEW2_WEB_ERROR_STATUS_UNKNOWN,
                    COREWEBVIEW2_WEB_ERROR_STATUS_CANNOT_CONNECT,
                    COREWEBVIEW2_WEB_ERROR_STATUS_SERVER_UNREACHABLE,
                    COREWEBVIEW2_WEB_ERROR_STATUS_CONNECTION_RESET,
                    COREWEBVIEW2_WEB_ERROR_STATUS_DISCONNECTED,
                    COREWEBVIEW2_WEB_ERROR_STATUS_TIMEOUT,
                ];
                if !well && gone.contains(&why) {
                    main.lost();
                }
                Ok(())
            }))
        };
        let failed = {
            let main = main.clone();
            ProcessFailedEventHandler::create(Box::new(move |_, args| {
                let Some(args) = args else { return Ok(()) };
                let kind = number(|v| unsafe { args.ProcessFailedKind(v) })?;
                // The others are started again by WebView2 itself.
                if [
                    COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED,
                    COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED,
                ]
                .contains(&kind)
                {
                    main.view_broken();
                }
                Ok(())
            }))
        };
        let zoom = {
            let main = main.clone();
            ZoomFactorChangedEventHandler::create(Box::new(move |controller, _| {
                let Some(controller) = controller else {
                    return Ok(());
                };
                main.keep_zoom(number(|v| unsafe { controller.ZoomFactor(v) })?);
                Ok(())
            }))
        };
        unsafe {
            self.web.add_WebMessageReceived(&message, &mut token)?;
            self.web.add_DocumentTitleChanged(&title, &mut token)?;
            self.web
                .add_ContainsFullScreenElementChanged(&full, &mut token)?;
            self.web.add_SourceChanged(&moved, &mut token)?;
            self.web.add_NavigationCompleted(&completed, &mut token)?;
            self.web.add_ProcessFailed(&failed, &mut token)?;
            self.controller.add_ZoomFactorChanged(&zoom, &mut token)
        }
    }

    unsafe fn guard_keys_and_menu(&self) -> Result<()> {
        let mut token = 0;
        let keys = AcceleratorKeyPressedEventHandler::create(Box::new(|_, args| {
            let Some(args) = args else { return Ok(()) };
            let held = |key: VIRTUAL_KEY| unsafe { GetKeyState(key.0.into()) } < 0;
            unsafe {
                let key = number(|v| args.VirtualKey(v))? as u16;
                let fine = browser_key(key, held(VK_CONTROL), held(VK_SHIFT), held(VK_MENU));
                match args.cast::<ICoreWebView2AcceleratorKeyPressedEventArgs2>() {
                    Ok(args) => args.SetIsBrowserAcceleratorKeyEnabled(fine),
                    Err(_) => Ok(()),
                }
            }
        }));
        let menu = ContextMenuRequestedEventHandler::create(Box::new(|_, args| {
            let Some(args) = args else { return Ok(()) };
            unsafe {
                let items = args.MenuItems()?;
                let mut left = 0;
                for i in (0..number(|v| items.Count(v))?).rev() {
                    let name = text(|v| items.GetValueAtIndex(i)?.Name(v))?;
                    match menu_entry(&name) {
                        true => left += 1,
                        false => items.RemoveValueAtIndex(i)?,
                    }
                }
                args.SetHandled(left == 0)
            }
        }));
        unsafe {
            self.controller
                .add_AcceleratorKeyPressed(&keys, &mut token)?;
            if let Ok(web) = self.web.cast::<ICoreWebView2_11>() {
                web.add_ContextMenuRequested(&menu, &mut token)?;
            }
        }
        Ok(())
    }

    /// WebView2 saves into the Downloads folder of the person and shows the file with a way
    /// to its folder. Here only those that would be cut off by closing the window are counted.
    unsafe fn count_downloads(&self, main: &Rc<Main>) -> Result<()> {
        let mut token = 0;
        let main = main.clone();
        let begins = DownloadStartingEventHandler::create(Box::new(move |_, args| {
            let Some(args) = args else { return Ok(()) };
            let main = main.clone();
            // A link with a file behind it does not count as going to another address.
            // SAFETY: see `set_up`.
            let address = text(|v| unsafe { args.DownloadOperation()?.Uri(v) })?;
            if !may_save(&address, &main.address) {
                return unsafe { args.SetCancel(true) };
            }
            main.downloads.set(main.downloads.get() + 1);
            let mut runs = true;
            let changed = StateChangedEventHandler::create(Box::new(move |download, _| {
                let Some(download) = download else {
                    return Ok(());
                };
                let state = number(|v| unsafe { download.State(v) })?;
                if runs && state != COREWEBVIEW2_DOWNLOAD_STATE_IN_PROGRESS {
                    runs = false;
                    main.downloads.set(main.downloads.get().saturating_sub(1));
                }
                Ok(())
            }));
            unsafe { args.DownloadOperation()?.add_StateChanged(&changed, &mut 0) }
        }));
        match self.web.cast::<ICoreWebView2_4>() {
            Ok(web) => unsafe { web.add_DownloadStarting(&begins, &mut token) },
            Err(_) => Ok(()),
        }
    }

    pub fn go(&self, address: &str) {
        // SAFETY: see `set_up`; the same below.
        let _ = unsafe { self.web.Navigate(&HSTRING::from(address)) };
    }

    pub fn show_page(&self, html: &str) {
        let _ = unsafe { self.web.NavigateToString(&HSTRING::from(html)) };
    }

    pub fn resize(&self, area: RECT) {
        let _ = unsafe { self.controller.SetBounds(area) };
    }

    /// Menus and lists of the page are windows of their own.
    pub fn moved(&self) {
        let _ = unsafe { self.controller.NotifyParentWindowPositionChanged() };
    }

    pub fn focus(&self) {
        let reason = COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC;
        let _ = unsafe { self.controller.MoveFocus(reason) };
    }

    pub fn zoom(&self, factor: f64) {
        let _ = unsafe { self.controller.SetZoomFactor(factor) };
    }

    /// Nothing is drawn for a minimised window, and it gives memory back.
    pub fn set_visible(&self, visible: bool) {
        let level = match visible {
            true => COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL,
            false => COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW,
        };
        unsafe {
            let _ = self.controller.SetIsVisible(visible);
            if let Ok(web) = self.web.cast::<ICoreWebView2_19>() {
                let _ = web.SetMemoryUsageTargetLevel(level);
            }
        }
    }

    /// `then` learns whether the page has something that would be lost.
    pub fn ask_page(&self, then: impl FnOnce(bool) + 'static) {
        let done = ExecuteScriptCompletedHandler::create(Box::new(move |_, answer| {
            then(answer == "true");
            Ok(())
        }));
        let _ = unsafe { self.web.ExecuteScript(&HSTRING::from(ASK_PAGE), &done) };
    }

    pub fn close(self) {
        let _ = unsafe { self.controller.Close() };
    }
}
