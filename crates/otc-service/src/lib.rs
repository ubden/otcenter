//! Running as a Windows service: the accounts, who may reach what, and the service manager.
//!
//! Access lists and the way a service is registered are made by functions that change nothing,
//! so that tests can read them. Only what is left needs administrator rights.

#[cfg(windows)]
mod access;
mod failed;
#[cfg(windows)]
mod host;
#[cfg(windows)]
mod manager;
#[cfg(windows)]
mod place;
#[cfg(windows)]
mod setup;
mod tell;

#[cfg(windows)]
pub use access::{
    Descriptor, Harm, PIPE_RIGHTS, folder_list, harm, is_administrator, is_network, is_only_here,
    keep_for, let_in, own_sid, owner, pipe_list, service_list, service_sid, sid_of,
};
pub use failed::Failed;
#[cfg(windows)]
pub use host::{Control, run};
#[cfg(windows)]
pub use manager::{
    NEVER_STARTED, Plan, Standing, State, arguments, command, install, needs_administrator, option,
    relocate, remove, standing, start, state, stop, wake,
};
#[cfg(windows)]
pub use place::{Held, home, in_program_files, make_for, movable_by_others, warn_about_place};
#[cfg(windows)]
pub use setup::is_setup_open;
pub use tell::{tell, warn};

/// The server. Also the name of its account: `NT SERVICE\OTCenter`.
pub const SERVER: &str = "OTCenter";
/// The helper that opens card readers.
pub const CARDS: &str = "OTCenterCard";
/// The folder beside the programs with those from before an update.
pub const PREVIOUS: &str = "previous";
