//! Gateway between a browser and the VNC (RFB) server of a panel.
//!
//! OTCenter logs in at the panel itself, so the panel password never reaches the
//! browser, and it reads every message of the browser before passing it on. A viewer
//! who may only watch cannot press anything, whatever the browser sends.

mod error;
mod filter;
mod login;
mod recording;
mod relay;

pub use error::VncError;
pub use filter::{Filter, Passed};
pub use login::{ScreenInfo, Target, connect, login};
pub use recording::{RECORDING_FORMAT, Recorder, replay};
pub use relay::{End, Session, greet, relay};
