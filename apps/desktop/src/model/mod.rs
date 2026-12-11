//! Local view model: preferences, the device/route model, and transfer presentation helpers.
//!
//! Wire types come straight from `qd-daemon` so a change there fails to compile here. The
//! view model keeps the full shape of each record even where the window renders only part of it.

#![allow(dead_code)]

mod devices;
mod format;
mod prefs;
mod speed;
mod transfers;
mod types;

pub use devices::*;
pub use format::*;
pub use prefs::*;
pub use speed::*;
pub use transfers::*;
pub use types::*;

pub use qd_core::trust::TrustedPeer;
