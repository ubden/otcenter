//! OTCenter in a window of its own: shows the interface of the server on this computer, and
//! starts that server when nobody else does.

#![windows_subsystem = "windows"]
#![cfg_attr(not(windows), allow(dead_code))]

mod ask;
mod decide;
mod options;
mod place;
mod rules;
#[cfg(windows)]
mod win;
mod words;

use std::process::ExitCode;

#[cfg(windows)]
fn main() -> ExitCode {
    win::run(std::env::args_os().skip(1))
}

#[cfg(not(windows))]
fn main() -> ExitCode {
    eprintln!(
        "Bu program yalnızca Windows içindir. Tarayıcıda http://127.0.0.1:8470 adresini açın."
    );
    eprintln!("This program is only for Windows. Open http://127.0.0.1:8470 in a browser.");
    ExitCode::FAILURE
}
