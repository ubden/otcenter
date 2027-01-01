//! The inside of a service: what Windows calls, and what it wants to hear.

use std::{
    ffi::OsString,
    sync::{
        Mutex, OnceLock, PoisonError,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};

use tokio::sync::Notify;
use windows_service::{
    define_windows_service,
    service::{
        ServiceControl, ServiceControlAccept, ServiceExitCode, ServiceState, ServiceStatus,
        ServiceType,
    },
    service_control_handler::{self, ServiceControlHandlerResult, ServiceStatusHandle},
    service_dispatcher,
};

use crate::Failed;

/// Windows should wait for the beginning so long, and for the end.
const BEGINNING: Duration = Duration::from_secs(60);
const END: Duration = Duration::from_secs(20);
/// So often it hears that the service is still ending.
const PULSE: Duration = Duration::from_secs(5);
const ERROR_FAILED_SERVICE_CONTROLLER_CONNECT: i32 = 1063;

type Work = Box<dyn Fn(Control) -> u8 + Send + Sync>;

// Windows starts the work through a bare function, and there is one service in a process.
static WORK: OnceLock<(&'static str, Work)> = OnceLock::new();
static STATUS: OnceLock<ServiceStatusHandle> = OnceLock::new();
static STOP: Notify = Notify::const_new();
static IS_STOPPING: AtomicBool = AtomicBool::new(false);
/// How often Windows has heard that the service is still ending. `None` when it is over.
static BEATS: Mutex<Option<u32>> = Mutex::new(Some(0));

/// The connection of the running service with Windows.
#[derive(Clone, Copy)]
pub struct Control(());

impl Control {
    /// The beginning is over: whoever has started the service may go on.
    pub fn ready(self) {
        if !IS_STOPPING.load(Ordering::SeqCst) {
            tell(ServiceState::Running, 0, 0);
        }
    }

    /// Returns when Windows wants the service to end. One place can wait for it.
    pub async fn stopped(self) {
        STOP.notified().await;
    }
}

define_windows_service!(service_main, main);

/// Runs `work` as the service `name`. It returns the exit code; anything but 0 lets Windows
/// start the service again, like a crash.
pub fn run(
    name: &'static str,
    work: impl Fn(Control) -> u8 + Send + Sync + 'static,
) -> Result<(), Failed> {
    let _ = WORK.set((name, Box::new(work)));
    service_dispatcher::start(name, service_main).map_err(|e| match &e {
        windows_service::Error::Winapi(e)
            if e.raw_os_error() == Some(ERROR_FAILED_SERVICE_CONTROLLER_CONNECT) =>
        {
            Failed::new(
                Failed::OTHER,
                "Bu komutu yalnızca Windows'un hizmet yöneticisi başlatır.",
                "Only the service manager of Windows starts this command.",
            )
        }
        windows_service::Error::Winapi(e) => Failed::other(e),
        e => Failed::other(e),
    })
}

fn main(_: Vec<OsString>) {
    let Some((name, work)) = WORK.get() else {
        return;
    };
    let Ok(status) = service_control_handler::register(name, on_control) else {
        return;
    };
    let _ = STATUS.set(status);
    tell(ServiceState::StartPending, 0, 0);
    thread::spawn(beat);
    let code = work(Control(()));
    *BEATS.lock().unwrap_or_else(PoisonError::into_inner) = None;
    tell(ServiceState::Stopped, code, 0);
}

/// The end can take minutes while a program is on its way into a controller. Without a word
/// Windows would take the service for one that hangs.
fn beat() {
    loop {
        thread::sleep(PULSE);
        let mut beats = BEATS.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(beats) = beats.as_mut() else {
            return;
        };
        if IS_STOPPING.load(Ordering::SeqCst) {
            *beats += 1;
            tell(ServiceState::StopPending, 0, *beats);
        }
    }
}

/// Keeps nothing: `windows-service` frees what belongs to a handler with the first order to
/// stop, but Windows can call it again after that.
fn on_control(control: ServiceControl) -> ServiceControlHandlerResult {
    match control {
        ServiceControl::Stop | ServiceControl::Preshutdown => {
            IS_STOPPING.store(true, Ordering::SeqCst);
            tell(ServiceState::StopPending, 0, 0);
            STOP.notify_one();
            ServiceControlHandlerResult::NoError
        }
        ServiceControl::Interrogate => ServiceControlHandlerResult::NoError,
        _ => ServiceControlHandlerResult::NotImplemented,
    }
}

fn tell(state: ServiceState, code: u8, beats: u32) {
    if let Some(status) = STATUS.get() {
        // When Windows does not listen there is nobody else to tell.
        let _ = status.set_service_status(status_of(state, code, beats));
    }
}

fn status_of(state: ServiceState, code: u8, beats: u32) -> ServiceStatus {
    ServiceStatus {
        service_type: ServiceType::OWN_PROCESS,
        current_state: state,
        // The order before the computer shuts down leaves more time than the one during it.
        controls_accepted: match state {
            ServiceState::Running => ServiceControlAccept::STOP | ServiceControlAccept::PRESHUTDOWN,
            _ => ServiceControlAccept::empty(),
        },
        exit_code: match code {
            0 => ServiceExitCode::NO_ERROR,
            code => ServiceExitCode::ServiceSpecific(code.into()),
        },
        checkpoint: beats,
        wait_hint: match state {
            ServiceState::StartPending => BEGINNING,
            ServiceState::StopPending => END,
            _ => Duration::ZERO,
        },
        process_id: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_running_service_can_be_stopped() {
        let running = status_of(ServiceState::Running, 0, 0);
        assert!(
            running
                .controls_accepted
                .contains(ServiceControlAccept::STOP)
        );
        for state in [
            ServiceState::StartPending,
            ServiceState::StopPending,
            ServiceState::Stopped,
        ] {
            assert!(status_of(state, 0, 1).controls_accepted.is_empty());
        }
        assert_eq!(
            status_of(ServiceState::Stopped, 5, 0).exit_code,
            ServiceExitCode::ServiceSpecific(5)
        );
        assert_eq!(
            status_of(ServiceState::StopPending, 0, 0).wait_hint,
            Duration::from_secs(20)
        );
        assert_eq!(status_of(ServiceState::StopPending, 0, 3).checkpoint, 3);
    }

    #[test]
    fn nobody_starts_it_by_hand() {
        let e = run("OTCenterTest", |_| 0).unwrap_err();
        assert!(e.text.contains("hizmet yöneticisi"), "{e}");
    }
}
