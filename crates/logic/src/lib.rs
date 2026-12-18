//! Plenty Budget's app logic, with no screens: what the Slint app (`crates/app`) and the shell's hooks (bill
//! reminders and Mark paid, the widget, background work, the family door) use.
//!
//! - [`phone::Phone`]: everything the logic asks of the phone (the shell on Android, `fake` in tests).
//! - [`keep`]: what's kept, in Plenty Core's store (every record in the `budget` collection under its server id,
//!   receipt photos by hash), and the app's own state beside it (`budget-app.json`).
//! - [`takeover`]: 0.2.1's files read once and moved in (handover §9.1); the old files are only read.
//! - [`act`]: the changes people make: entries, accounts, categories, plans, bills, goals; the bin with Undo;
//!   changing several entries at once (S7); the bills that put themselves down.
//! - [`receipt`]: Check receipt (C4, S5): a draft from what the text reader read, photos kept, saved as one group.
//! - [`views`]: what each screen shows, in words (Home, Activity, Budget, Insights, the lists).
//! - [`remind`]: the evening-before bill reminders (S1) and Mark paid.
//! - [`connect`]: one round with Plenty Connect (0.2.1's `BudgetSync`), photos by hash, leaving.
//! - [`data`]: Your data (Budget's backup file both ways, a statement in, the activity CSV out), Backups, the
//!   settings file, What's stored.
//! - [`devices`]: Sync with another device and through a folder (Plenty Core's runner, Budget's records and photos).
//! - [`pages`]: Budget's own Settings pages (Keeping track, Notifications, Permissions) and the main page's parts.
//! - [`widgets`]: the Left to spend widget (S2's bar) and the icon's two shortcuts (S6).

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
pub mod connect;
pub mod data;
pub mod devices;
pub mod keep;
pub mod pages;
pub mod phone;
pub mod receipt;
pub mod remind;
pub mod takeover;
pub mod views;
pub mod widgets;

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
pub const VERSION: &str = "0.22.0";

/// A word: Budget's own (the engine's words), else Plenty Core's.
pub fn w(key: &str) -> String {
    if budget::words::has(key) {
        budget::words::w(key)
    } else {
        plenty_ui::words::word(key).to_string()
    }
}

/// A word with its blanks filled (`%s`, `%1$s`, `%d`).
pub fn fill(key: &str, args: &[&str]) -> String {
    budget::words::fill_text(&w(key), args)
}

/// A counted word (`key#one` or `key#other`).
pub fn count(key: &str, n: i64) -> String {
    budget::words::count(key, n)
}
