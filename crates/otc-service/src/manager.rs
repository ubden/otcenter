//! Registering, removing, starting and stopping services.

use std::{
    ffi::{OsStr, OsString},
    io,
    os::windows::ffi::{OsStrExt, OsStringExt},
    path::{Path, PathBuf},
    ptr::{null, null_mut},
    thread,
    time::Duration,
};

use windows_service::{
    Error,
    service::{
        Service, ServiceAccess, ServiceAction, ServiceActionType, ServiceErrorControl,
        ServiceExitCode, ServiceFailureActions, ServiceFailureResetPeriod, ServiceInfo,
        ServiceStartType, ServiceState, ServiceStatus, ServiceType,
    },
    service_manager::{ServiceManager, ServiceManagerAccess},
};
use windows_sys::Win32::{
    Foundation::{
        ERROR_ACCESS_DENIED, ERROR_SERVICE_ALREADY_RUNNING, ERROR_SERVICE_DOES_NOT_EXIST,
        ERROR_SERVICE_EXISTS, ERROR_SERVICE_MARKED_FOR_DELETE, ERROR_SERVICE_NEVER_STARTED,
        ERROR_SERVICE_NOT_ACTIVE,
    },
    Security::DACL_SECURITY_INFORMATION,
    System::{
        Registry::{HKEY_LOCAL_MACHINE, KEY_READ, RegCloseKey, RegFlushKey, RegOpenKeyExW},
        Services::{
            ChangeServiceConfig2W, ChangeServiceConfigW, SERVICE_AUTO_START,
            SERVICE_CONFIG_REQUIRED_PRIVILEGES_INFO, SERVICE_DEMAND_START, SERVICE_NO_CHANGE,
            SERVICE_REQUIRED_PRIVILEGES_INFOW, SetServiceObjectSecurity,
        },
    },
};

use crate::{Descriptor, Failed, SERVER, access::wide, is_administrator, tell};

/// How long starting and stopping may take without a sign of life. The server ends within 15
/// seconds, unless a program is on its way into a controller; then it says every five seconds
/// that it is still at work.
const LIMIT: Duration = Duration::from_secs(60);
/// The first start after an update can copy and change a large database.
const LONG: Duration = Duration::from_secs(600);
/// So often a person learns what is awaited.
const NEWS: Duration = Duration::from_secs(30);
const PAUSE: Duration = Duration::from_millis(100);
const DAY: Duration = Duration::from_secs(24 * 3600);
/// Before the computer shuts down Windows waits so long for a service, but no longer than the
/// service needs. A controller must not be left with half a program.
const SHUTDOWN: Duration = Duration::from_secs(140 * 60);

/// How a service is registered. Making it changes nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub name: &'static str,
    pub description: &'static str,
    pub program: PathBuf,
    pub arguments: Vec<OsString>,
    /// `None` stands for LocalSystem.
    pub account: Option<String>,
    /// With Windows, a little after everything else. Otherwise when somebody needs it.
    pub automatic: bool,
    /// Pauses before it is started again after a crash; the last one repeats.
    pub again_after: Vec<Duration>,
    /// Access list of the service itself, if not the usual one.
    pub access: Option<String>,
    /// All that its account may do beyond the rights on files. `None` leaves the usual ones,
    /// such as acting in the name of others.
    pub privileges: Option<&'static [&'static str]>,
}

impl Plan {
    pub fn info(&self) -> ServiceInfo {
        ServiceInfo {
            name: self.name.into(),
            display_name: self.name.into(),
            service_type: ServiceType::OWN_PROCESS,
            start_type: match self.automatic {
                true => ServiceStartType::AutoStart,
                false => ServiceStartType::OnDemand,
            },
            error_control: ServiceErrorControl::Normal,
            executable_path: self.program.clone(),
            launch_arguments: self.arguments.clone(),
            dependencies: vec![],
            account_name: self.account.as_ref().map(Into::into),
            account_password: None,
        }
    }

    pub fn failure_actions(&self) -> ServiceFailureActions {
        let again = |delay: &Duration| ServiceAction {
            action_type: ServiceActionType::Restart,
            delay: *delay,
        };
        ServiceFailureActions {
            reset_period: ServiceFailureResetPeriod::After(DAY),
            reboot_msg: None,
            command: None,
            actions: Some(self.again_after.iter().map(again).collect()),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Running {
        process: u32,
    },
    /// With the exit code of its last end.
    Stopped(u32),
    /// Starting or stopping.
    Changing,
}

fn code_of(e: &Error) -> Option<u32> {
    match e {
        Error::Winapi(e) => e.raw_os_error().map(|code| code as u32),
        _ => None,
    }
}

fn failed(name: &str, e: Error) -> Failed {
    match (code_of(&e), e) {
        (Some(ERROR_ACCESS_DENIED), _) => rights(),
        (Some(ERROR_SERVICE_DOES_NOT_EXIST), _) => Failed::new(
            Failed::NOT_INSTALLED,
            format!("{name} hizmeti kurulu değil."),
            format!("The service {name} is not installed."),
        ),
        (Some(ERROR_SERVICE_MARKED_FOR_DELETE), _) => Failed::new(
            Failed::OTHER,
            format!(
                "Windows {name} hizmetini hâlâ siliyor. Hizmetler penceresini kapatıp yeniden deneyin."
            ),
            format!(
                "Windows is still deleting the service {name}. Close the Services window and try again."
            ),
        ),
        (_, Error::Winapi(e)) => about(name, &e),
        (_, e) => about(name, &e),
    }
}

fn about(name: &str, e: &dyn std::fmt::Display) -> Failed {
    Failed::new(
        Failed::OTHER,
        format!("{name} hizmeti: {e}"),
        format!("Service {name}: {e}"),
    )
}

fn rights() -> Failed {
    Failed::new(
        Failed::RIGHTS,
        "Bunun için yönetici hakkı gerekiyor. Komut istemini \"Yönetici olarak çalıştır\" ile açıp yeniden deneyin.",
        "This needs administrator rights. Open the command prompt with \"Run as administrator\" and try again.",
    )
}

pub fn needs_administrator() -> Result<(), Failed> {
    match is_administrator() {
        true => Ok(()),
        false => Err(rights()),
    }
}

fn open(name: &str, access: ServiceAccess) -> Result<Service, Error> {
    ServiceManager::local_computer(None::<&str>, ServiceManagerAccess::CONNECT)?
        .open_service(name, access)
}

/// Waits while the service is on its way to another state. `patience` counts for its start.
fn settled(service: &Service, name: &str, patience: Duration) -> Result<ServiceStatus, Failed> {
    let look = || service.query_status().map_err(|e| failed(name, e));
    let (status, end) = wait(look, patience, thread::sleep, |state, waited| {
        let waited = waited.as_secs();
        if state == ServiceState::StopPending {
            tell(
                format_args!(
                    "{name} hizmeti hâlâ kapanıyor ({waited} saniye oldu). Bir cihaza yazılan programın bitmesini bekliyor olabilir."
                ),
                format_args!(
                    "The service {name} is still stopping ({waited} seconds by now). It may be waiting for a program that is being written into a device."
                ),
            );
            return;
        }
        tell(
            format_args!(
                "{name} hizmeti hâlâ başlıyor ({waited} saniye oldu). Güncellemeden sonra büyük bir veritabanı zaman alır, bekleniyor."
            ),
            format_args!(
                "The service {name} is still starting ({waited} seconds by now). After an update a large database takes a while; waiting."
            ),
        );
    })?;
    match (end, status.current_state) {
        (End::Settled, _) => Ok(status),
        (End::TooLong, ServiceState::StartPending) => {
            let minutes = patience.as_secs() / 60;
            Err(Failed::new(
                Failed::NO_START,
                format!(
                    "{name} hizmeti {minutes} dakikadır başlıyor ve hâlâ hazır değil. Başlamayı sürdürüyor; ne yaptığı günlüğünde yazar."
                ),
                format!(
                    "The service {name} has been starting for {minutes} min and is not ready yet. It goes on; its log says what it does."
                ),
            ))
        }
        (End::TooLong, _) => Err(Failed::new(
            Failed::NO_START,
            format!("{name} hizmeti bir dakikadır yanıt vermiyor."),
            format!("The service {name} has not answered for a minute."),
        )),
    }
}

#[derive(Debug, PartialEq, Eq)]
enum End {
    Settled,
    TooLong,
}

/// Looks again and again, with a pause in between, and reports a long start with `tell`.
fn wait(
    look: impl Fn() -> Result<ServiceStatus, Failed>,
    patience: Duration,
    pause: impl Fn(Duration),
    tell: impl Fn(ServiceState, Duration),
) -> Result<(ServiceStatus, End), Failed> {
    // Since the last sign of life, and since the last change of the state.
    let (mut before, mut waited, mut since) = (None, Duration::ZERO, Duration::ZERO);
    loop {
        let status = look()?;
        let state = status.current_state;
        if matches!(
            state,
            ServiceState::Running | ServiceState::Stopped | ServiceState::Paused
        ) {
            return Ok((status, End::Settled));
        }
        match before.replace((state, status.checkpoint)) {
            Some((then, beats)) if then == state => {
                if beats != status.checkpoint {
                    waited = Duration::ZERO;
                }
            }
            _ => (waited, since) = (Duration::ZERO, Duration::ZERO),
        }
        let limit = match state {
            // Windows notices the end of its process, so it is still at work.
            ServiceState::StartPending => patience,
            _ => LIMIT,
        };
        if waited >= limit {
            return Ok((status, End::TooLong));
        }
        pause(PAUSE);
        (waited, since) = (waited + PAUSE, since + PAUSE);
        let is_long = limit > LIMIT || state == ServiceState::StopPending;
        if is_long && since.as_millis().is_multiple_of(NEWS.as_millis()) {
            tell(state, since);
        }
    }
}

fn number(code: ServiceExitCode) -> u32 {
    match code {
        ServiceExitCode::Win32(code) | ServiceExitCode::ServiceSpecific(code) => code,
    }
}

/// `None` when there is no such service.
pub fn state(name: &str) -> Result<Option<State>, Failed> {
    let service = match open(name, ServiceAccess::QUERY_STATUS) {
        Ok(service) => service,
        Err(e) if code_of(&e) == Some(ERROR_SERVICE_DOES_NOT_EXIST) => return Ok(None),
        Err(e) => return Err(failed(name, e)),
    };
    let status = service.query_status().map_err(|e| failed(name, e))?;
    Ok(Some(match (status.current_state, status.process_id) {
        (ServiceState::Running, Some(process)) => State::Running { process },
        (ServiceState::Stopped, _) => State::Stopped(number(status.exit_code)),
        _ => State::Changing,
    }))
}

/// The program of a service and the words behind it. `None` when there is no such service.
pub fn command(name: &str) -> Result<Option<(PathBuf, Vec<OsString>)>, Failed> {
    let service = match open(name, ServiceAccess::QUERY_CONFIG) {
        Ok(service) => service,
        Err(e) if code_of(&e) == Some(ERROR_SERVICE_DOES_NOT_EXIST) => return Ok(None),
        Err(e) => return Err(failed(name, e)),
    };
    let config = service.query_config().map_err(|e| failed(name, e))?;
    let line: Vec<u16> = config.executable_path.as_os_str().encode_wide().collect();
    let mut words = words(&line);
    let arguments = words.split_off(1);
    Ok(words.pop().map(|program| (program.into(), arguments)))
}

/// Only the words behind the program.
pub fn arguments(name: &str) -> Result<Option<Vec<OsString>>, Failed> {
    Ok(command(name)?.map(|(_, arguments)| arguments))
}

/// The word behind an option such as `--data`.
pub fn option(arguments: &[OsString], name: &str) -> Option<OsString> {
    let at = arguments.iter().position(|a| a == name)?;
    arguments.get(at + 1).cloned()
}

/// Takes a command line apart like Windows programs do. There is always a first word.
fn words(line: &[u16]) -> Vec<OsString> {
    let [space, quote, slash] = b" \"\\".map(u16::from);
    let mut all = vec![vec![]];
    let (mut inside, mut slashes) = (false, 0usize);
    for c in line {
        let now = all.last_mut().expect("never empty");
        match *c {
            c if c == slash => slashes += 1,
            // Two backslashes before a quotation mark stand for one, and a single one before
            // it means the mark itself.
            c if c == quote => {
                now.truncate(now.len() - slashes.div_ceil(2));
                match slashes % 2 {
                    0 => inside = !inside,
                    _ => now.push(quote),
                }
                slashes = 0;
                continue;
            }
            c if c == space && !inside => {
                slashes = 0;
                if !now.is_empty() {
                    all.push(vec![]);
                }
                continue;
            }
            _ => slashes = 0,
        }
        now.push(*c);
    }
    all.iter().map(|word| OsString::from_wide(word)).collect()
}

/// The command line that [`words`] takes apart into the same words again.
fn line(program: &Path, arguments: &[OsString]) -> OsString {
    let [quote, slash] = b"\"\\".map(u16::from);
    let mut line = vec![];
    let arguments = arguments.iter().map(OsString::as_os_str);
    for word in std::iter::once(program.as_os_str()).chain(arguments) {
        line.extend((!line.is_empty()).then_some(u16::from(b' ')));
        line.push(quote);
        let mut slashes = 0;
        for c in word.encode_wide() {
            if c == quote {
                line.extend(std::iter::repeat_n(slash, slashes + 1));
            }
            slashes = if c == slash { slashes + 1 } else { 0 };
            line.push(c);
        }
        // Otherwise the last one would take the quotation mark along.
        line.extend(std::iter::repeat_n(slash, slashes));
        line.push(quote);
    }
    OsString::from_wide(&line)
}

/// From now on Windows starts `program` for this service. `automatic`: also whether it does so
/// by itself. Nothing else about it changes, and what runs already goes on. Without the service
/// there is nothing to do.
pub fn relocate(name: &str, program: &Path, automatic: Option<bool>) -> Result<(), Failed> {
    needs_administrator()?;
    let Some(arguments) = arguments(name)? else {
        return Ok(());
    };
    let line = wide(line(program, &arguments));
    let begin = match automatic {
        None => SERVICE_NO_CHANGE,
        Some(true) => SERVICE_AUTO_START,
        Some(false) => SERVICE_DEMAND_START,
    };
    let service = open(name, ServiceAccess::CHANGE_CONFIG).map_err(|e| failed(name, e))?;
    // SAFETY: the handle has the right to change the service, and the text ends with a zero.
    let ok = unsafe {
        ChangeServiceConfigW(
            service.raw_handle(),
            SERVICE_NO_CHANGE,
            begin,
            SERVICE_NO_CHANGE,
            line.as_ptr(),
            null(),
            null_mut(),
            null(),
            null(),
            null(),
            null(),
        )
    };
    if ok == 0 {
        return Err(about(name, &io::Error::last_os_error()));
    }
    let _ = write_out(name);
    Ok(())
}

/// Windows keeps changes of its registry in memory for a while. After a power cut it must not
/// start the program from before the change. When this fails it only takes a little longer.
fn write_out(name: &str) -> io::Result<()> {
    let done = |code| match code {
        0 => Ok(()),
        code => Err(io::Error::from_raw_os_error(code as i32)),
    };
    let path = format!(r"SYSTEM\CurrentControlSet\Services\{name}");
    let path = wide(OsStr::new(&path));
    let mut key = null_mut();
    // SAFETY: the text ends with a zero, and the key is closed after its only use.
    unsafe {
        done(RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            path.as_ptr(),
            0,
            KEY_READ,
            &mut key,
        ))?;
        let written = done(RegFlushKey(key));
        RegCloseKey(key);
        written
    }
}

/// The code of a service that has not run since the start of the computer.
pub const NEVER_STARTED: u32 = ERROR_SERVICE_NEVER_STARTED;

/// How it stands with a service, for somebody who looks after it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Standing {
    /// It runs, or it is not one that always should.
    Fine,
    /// Starting or stopping.
    Changing,
    /// It starts together with Windows, but does not run now. With the code of its last end.
    Stopped(u32),
}

pub fn standing(name: &str) -> Result<Standing, Failed> {
    let access = ServiceAccess::QUERY_STATUS | ServiceAccess::QUERY_CONFIG;
    let service = match open(name, access) {
        Ok(service) => service,
        Err(e) if code_of(&e) == Some(ERROR_SERVICE_DOES_NOT_EXIST) => return Ok(Standing::Fine),
        Err(e) => return Err(failed(name, e)),
    };
    let config = service.query_config().map_err(|e| failed(name, e))?;
    if config.start_type != ServiceStartType::AutoStart {
        return Ok(Standing::Fine);
    }
    let status = service.query_status().map_err(|e| failed(name, e))?;
    Ok(match status.current_state {
        ServiceState::Stopped => Standing::Stopped(number(status.exit_code)),
        ServiceState::StartPending | ServiceState::StopPending => Standing::Changing,
        _ => Standing::Fine,
    })
}

/// Only gives the order to start. What comes of it is left to Windows, which tries again.
pub fn wake(name: &str) -> Result<(), Failed> {
    let started =
        open(name, ServiceAccess::START).and_then(|service| service.start(&[] as &[&OsStr]));
    match started {
        Err(e) if code_of(&e) != Some(ERROR_SERVICE_ALREADY_RUNNING) => Err(failed(name, e)),
        _ => Ok(()),
    }
}

/// Starts a service unless it runs already, and returns the number of its process.
pub fn start(name: &str) -> Result<u32, Failed> {
    let access = ServiceAccess::QUERY_STATUS | ServiceAccess::START;
    let service = open(name, access).map_err(|e| failed(name, e))?;
    // The helper for cards has nothing to do before it is ready.
    let patience = if name == SERVER { LONG } else { LIMIT };
    if settled(&service, name, patience)?.current_state == ServiceState::Stopped {
        match service.start(&[] as &[&OsStr]) {
            Err(e) if code_of(&e) != Some(ERROR_SERVICE_ALREADY_RUNNING) => {
                return Err(failed(name, e));
            }
            _ => {}
        }
    }
    let status = settled(&service, name, patience)?;
    status
        .process_id
        .ok_or_else(|| ended(name, number(status.exit_code)))
}

/// Why a service that was just started does not run.
fn ended(name: &str, code: u32) -> Failed {
    if name == SERVER && code == Failed::ADDRESS.into() {
        let given = arguments(name).ok().flatten().unwrap_or_default();
        let at = option(&given, "--listen").unwrap_or_default();
        let at = at.to_string_lossy();
        return Failed::new(
            Failed::NO_START,
            format!(
                "{name} hizmeti başlayamadı: {at} adresini ve portunu şu anda başka bir program kullanıyor."
            ),
            format!(
                "The service {name} could not start: another program uses the address and port {at} at the moment."
            ),
        );
    }
    Failed::new(
        Failed::NO_START,
        format!("{name} hizmeti başlarken durdu (kod {code}). Nedeni günlüğünde yazar."),
        format!("The service {name} ended while it was starting (code {code}). Its log says why."),
    )
}

/// Returns whether it was running, or on its way.
fn end(service: &Service, name: &str) -> Result<bool, Failed> {
    let is_down = |status: ServiceStatus| status.current_state == ServiceState::Stopped;
    let was_down = is_down(service.query_status().map_err(|e| failed(name, e))?);
    if is_down(settled(service, name, LIMIT)?) {
        return Ok(!was_down);
    }
    match service.stop() {
        Err(e) if code_of(&e) != Some(ERROR_SERVICE_NOT_ACTIVE) => return Err(failed(name, e)),
        _ => {}
    }
    settled(service, name, LIMIT)?;
    Ok(true)
}

/// Stops a service and waits for its end. Returns whether it was running, or on its way to that.
/// Without the service there is nothing to do. A pause of Windows after a crash goes on
/// meanwhile, and when it is over the service is started once more.
pub fn stop(name: &str) -> Result<bool, Failed> {
    match open(name, ServiceAccess::QUERY_STATUS | ServiceAccess::STOP) {
        Ok(service) => end(&service, name),
        Err(e) if code_of(&e) == Some(ERROR_SERVICE_DOES_NOT_EXIST) => Ok(false),
        Err(e) => Err(failed(name, e)),
    }
}

/// Registers a service, or brings one that is there already up to date. It does not run
/// afterwards.
pub fn install(plan: &Plan) -> Result<(), Failed> {
    needs_administrator()?;
    let wrong = |e| failed(plan.name, e);
    let access = ServiceManagerAccess::CONNECT | ServiceManagerAccess::CREATE_SERVICE;
    let manager = ServiceManager::local_computer(None::<&str>, access).map_err(wrong)?;
    let info = plan.info();
    let service = match manager.create_service(&info, ServiceAccess::ALL_ACCESS) {
        Err(e) if code_of(&e) == Some(ERROR_SERVICE_EXISTS) => {
            let service = manager.open_service(plan.name, ServiceAccess::ALL_ACCESS);
            let service = service.map_err(wrong)?;
            end(&service, plan.name)?;
            service.change_config(&info).map_err(wrong)?;
            // Windows may have started the earlier program in between. Now it starts only this one.
            end(&service, plan.name)?;
            service
        }
        made => made.map_err(wrong)?,
    };
    let settle = || {
        service.set_description(plan.description)?;
        if plan.automatic {
            service.set_delayed_auto_start(true)?;
        }
        service.update_failure_actions(plan.failure_actions())?;
        // An end with an error counts as a crash, too: the port may be free a minute later.
        service.set_failure_actions_on_non_crash_failures(!plan.again_after.is_empty())?;
        service.set_preshutdown_timeout(SHUTDOWN)
    };
    settle().map_err(wrong)?;
    if let Some(list) = &plan.access {
        let list = Descriptor::of(list)?;
        // SAFETY: the handle has the right to change the list, the descriptor is valid.
        let ok = unsafe {
            SetServiceObjectSecurity(service.raw_handle(), DACL_SECURITY_INFORMATION, list.raw())
        };
        if ok == 0 {
            return Err(about(plan.name, &io::Error::last_os_error()));
        }
    }
    if let Some(names) = plan.privileges {
        // Each name ends with a zero, and one more ends the list.
        let mut list: Vec<u16> = names.iter().flat_map(wide).collect();
        list.push(0);
        let about_these = SERVICE_REQUIRED_PRIVILEGES_INFOW {
            pmszRequiredPrivileges: list.as_mut_ptr(),
        };
        // SAFETY: the handle has the right to change the service, and the list outlives the call.
        let ok = unsafe {
            ChangeServiceConfig2W(
                service.raw_handle(),
                SERVICE_CONFIG_REQUIRED_PRIVILEGES_INFO,
                (&raw const about_these).cast(),
            )
        };
        if ok == 0 {
            return Err(about(plan.name, &io::Error::last_os_error()));
        }
    }
    // Before it starts: a new server changes the database at once, and after a power cut the
    // earlier one could not read that.
    let _ = write_out(plan.name);
    Ok(())
}

/// Stops and removes a service. `false` when there was none.
pub fn remove(name: &str) -> Result<bool, Failed> {
    needs_administrator()?;
    let access = ServiceAccess::QUERY_STATUS | ServiceAccess::STOP | ServiceAccess::DELETE;
    let service = match open(name, access) {
        Ok(service) => service,
        Err(e) if code_of(&e) == Some(ERROR_SERVICE_DOES_NOT_EXIST) => return Ok(false),
        Err(e) => return Err(failed(name, e)),
    };
    end(&service, name)?;
    match service.delete() {
        // An earlier try, and something still holds it.
        Err(e) if code_of(&e) != Some(ERROR_SERVICE_MARKED_FOR_DELETE) => {
            return Err(failed(name, e));
        }
        _ => {}
    }
    // Windows may have started it in between, and would let it run on without a service.
    end(&service, name)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use windows_service::service::ServiceControlAccept;

    use super::*;

    const NONE: &str = "OTCenterNoSuchService";

    /// Waits for a service that is `first` for so many seconds and `then` something else.
    /// Returns the end and how often there was news.
    fn after(
        first: ServiceState,
        seconds: u64,
        then: ServiceState,
        patience: Duration,
    ) -> (ServiceState, End, u32) {
        after_with(first, seconds, then, patience, false)
    }

    /// The same for a service that also says every five seconds that it is at work.
    fn after_with(
        first: ServiceState,
        seconds: u64,
        then: ServiceState,
        patience: Duration,
        is_alive: bool,
    ) -> (ServiceState, End, u32) {
        let (now, news) = (Cell::new(Duration::ZERO), Cell::new(0));
        let look = || {
            let is_over = now.get() >= Duration::from_secs(seconds);
            Ok(ServiceStatus {
                service_type: ServiceType::OWN_PROCESS,
                current_state: if is_over { then } else { first },
                controls_accepted: ServiceControlAccept::empty(),
                exit_code: ServiceExitCode::NO_ERROR,
                checkpoint: match is_alive {
                    true => (now.get().as_secs() / 5) as u32,
                    false => 0,
                },
                wait_hint: Duration::ZERO,
                process_id: None,
            })
        };
        let pause = |time| now.set(now.get() + time);
        let (status, end) = wait(look, patience, pause, |_, _| news.set(news.get() + 1)).unwrap();
        (status.current_state, end, news.get())
    }

    #[test]
    fn a_server_that_is_still_starting_gets_time() {
        use ServiceState::{Running, StartPending, StopPending, Stopped};
        // A large database, a minute and a half.
        assert_eq!(
            after(StartPending, 90, Running, LONG),
            (Running, End::Settled, 3)
        );
        // A crash is noticed without waiting for the rest.
        assert_eq!(
            after(StartPending, 90, Stopped, LONG),
            (Stopped, End::Settled, 3)
        );
        assert_eq!(
            after(StartPending, 700, Running, LONG),
            (StartPending, End::TooLong, 20)
        );
        // Stopping has its own time, and so has the helper for cards.
        assert_eq!(
            after(StopPending, 90, Stopped, LONG),
            (StopPending, End::TooLong, 2)
        );
        // A program is on its way into a controller, and the server says so.
        assert_eq!(
            after_with(StopPending, 300, Stopped, LONG, true),
            (Stopped, End::Settled, 10)
        );
        assert_eq!(
            after(StartPending, 90, Running, LIMIT),
            (StartPending, End::TooLong, 0)
        );
    }

    #[test]
    fn a_service_that_is_not_there_is_told_apart() {
        assert_eq!(state(NONE), Ok(None));
        let e = start(NONE).unwrap_err();
        assert_eq!(e.code, Failed::NOT_INSTALLED);
        assert_eq!(e.text.lines().count(), 2, "both languages");
        assert_eq!(stop(NONE), Ok(false));
        if is_administrator() {
            assert_eq!(remove(NONE), Ok(false));
        } else {
            assert_eq!(remove(NONE).unwrap_err().code, Failed::RIGHTS);
        }
    }

    #[test]
    fn the_reason_why_the_server_did_not_start_is_named() {
        let e = ended(SERVER, Failed::ADDRESS.into());
        assert_eq!(e.code, Failed::NO_START);
        assert!(e.text.contains("another program uses the address"), "{e}");
        assert_eq!(e.text.lines().count(), 2, "both languages");
        // The numbers of another service mean something else.
        for e in [ended(SERVER, 1), ended(NONE, Failed::ADDRESS.into())] {
            assert!(e.text.contains("Its log says why"), "{e}");
        }
    }

    #[test]
    fn only_a_service_that_always_runs_is_looked_after() {
        assert_eq!(standing(NONE), Ok(Standing::Fine));
        // Every Windows runs the event log.
        assert_eq!(standing("EventLog"), Ok(Standing::Fine));
        assert_eq!(wake(NONE).unwrap_err().code, Failed::NOT_INSTALLED);
        let e = relocate(NONE, Path::new("x.exe"), Some(true));
        assert_eq!(e.is_ok(), is_administrator());
    }

    #[test]
    fn what_is_registered_can_be_written_to_the_disk() {
        assert!(write_out("EventLog").is_ok());
        assert!(write_out(NONE).is_err());
    }

    #[test]
    fn a_running_service_is_seen() {
        // Every Windows runs it.
        let Ok(Some(State::Running { process })) = state("EventLog") else {
            panic!("the event log runs always");
        };
        assert!(process > 0);
    }

    #[test]
    fn an_installed_service_tells_its_options() {
        let words = |line: &str| {
            let line: Vec<u16> = line.encode_utf16().collect();
            let words = words(&line).into_iter().map(|w| w.into_string().unwrap());
            words.collect::<Vec<_>>()
        };
        assert_eq!(
            words(r#""C:\Program Files\x.exe" --data "D:\Veri 1\\"  service "a\"b" \\s\t"#),
            [
                r"C:\Program Files\x.exe",
                "--data",
                r"D:\Veri 1\",
                "service",
                r#"a"b"#,
                r"\\s\t"
            ]
        );
        assert_eq!(words("x.exe"), ["x.exe"]);
        let given = [
            r"C:\Program Files\x.exe",
            "--data",
            r"D:\Veri 1\",
            r#"a"b\"c"#,
            r"\\nas\y",
            "",
        ];
        let behind: Vec<_> = given[1..].iter().map(OsString::from).collect();
        let line = line(Path::new(given[0]), &behind);
        assert_eq!(words(line.to_str().unwrap()), given);
        let given = [OsString::from("--data"), "D:/x".into(), "--listen".into()];
        assert_eq!(option(&given, "--data"), Some("D:/x".into()));
        assert_eq!(option(&given, "--listen"), None);
        assert_eq!(option(&given, "--backups"), None);

        assert_eq!(command(NONE), Ok(None));
        assert_eq!(arguments(NONE), Ok(None));
        let (program, real) = command("EventLog").unwrap().unwrap();
        let program = program.to_string_lossy().to_lowercase();
        assert!(program.ends_with("svchost.exe"), "{program}");
        assert!(option(&real, "-k").is_some(), "{real:?}");
        assert_eq!(arguments("EventLog"), Ok(Some(real)));
    }
}
