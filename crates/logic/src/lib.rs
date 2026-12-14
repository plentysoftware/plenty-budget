//! Plenty Budget's app logic, with no screens: what the Slint app (`crates/app`, part 2 of the rewrite) and the
//! shell's hooks (bill reminders, the widget, background work) use.
//!
//! - [`phone::Phone`]: everything the logic asks of the phone (the shell on Android, `fake` in tests).
//! - [`keep`]: what's kept, in Plenty Core's store (every record in the `budget` collection under its server id,
//!   receipt photos by hash), and the app's own state beside it (`budget-app.json`: settings, deletes still to send,
//!   reminders already given, whether the takeover ran).
//! - [`takeover`]: 0.2.1's files read once and moved in (handover §9.1); the old files are only read.
//! - [`act`]: the changes people make: save, delete to the bin with Undo (entries, bills, goals), bring back, and the
//!   bills that put themselves down.

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

pub mod act;
pub mod keep;
pub mod phone;
pub mod takeover;

#[cfg(test)]
pub mod fake;

/// The app colour, Shiraz (handover §3).
pub const BAR: u32 = 0x6E1F33;
/// The accent, Gold.
pub const ACCENT: u32 = 0xF2B33D;
/// The app's name in backups and the Keystore key.
pub const APP: &str = "budget";
/// The app's ID.
pub const APP_ID: &str = "org.plentysoftware.budget";
/// The version.
pub const VERSION: &str = "0.21.0";
