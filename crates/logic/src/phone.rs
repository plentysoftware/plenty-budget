//! What Budget's logic asks of the phone. On Android the app's `android.rs` answers through Plenty Core's shell
//! (`notify`, `widget`, `shortcut`, `background`); in tests, `fake` answers and remembers what was asked.
//! Everything has a harmless default, so a fake only writes what a test looks at.

use std::path::PathBuf;

use crate::remind::Notice;

/// The phone, as Budget's logic sees it.
pub trait Phone {
    /// Now, in ms since 1970.
    fn now(&self) -> i64;
    /// The phone's time zone (an IANA name, "Australia/Brisbane").
    fn zone(&self) -> String;
    /// Random bytes for new ids (the shell's random source; tests give fixed ones).
    fn seed(&self) -> Vec<u8>;
    /// The app's own folder (holding `files/` and `shared_prefs/`), or None on a computer.
    fn app_dir(&self) -> Option<PathBuf>;
    /// Shows a notification, with its buttons.
    fn show(&self, _notice: &Notice) {}
    /// Takes a notification away.
    fn hide(&self, _id: i32) {}
    /// Whether Budget may show notifications at all.
    fn notifications_allowed(&self) -> bool {
        true
    }
    /// Draws the Left to spend widget again.
    fn widgets_changed(&self) {}
    /// Runs a background job soon (a sync after a change), on a network when `network`.
    fn run_job(&self, _job: &str, _network: bool) {}
    /// Runs a background job in `secs` seconds.
    fn run_later(&self, _job: &str, _secs: i64) {}
    /// Runs a background job every `minutes` (0: stops it).
    fn every(&self, _job: &str, _minutes: i64) {}
    /// Sets the icon's shortcuts.
    fn set_shortcuts(&self, _list: &[plenty_shell::shortcut::Shortcut]) {}
    /// The phone's country ("AU").
    fn country(&self) -> String {
        "AU".into()
    }
    /// Whether the phone shows the 24-hour clock (None: not known).
    fn phone_24(&self) -> Option<bool> {
        None
    }
    /// A line in the phone's log: ids and counts only, never amounts, shops or notes.
    fn log(&self, _line: &str) {}
}

/// The phone's time zone, as jiff knows it (UTC when the name isn't known).
pub fn tz(phone: &dyn Phone) -> jiff::tz::TimeZone {
    jiff::tz::TimeZone::get(&phone.zone()).unwrap_or(jiff::tz::TimeZone::UTC)
}

/// Today, on the phone.
pub fn today(phone: &dyn Phone) -> jiff::civil::Date {
    jiff::Timestamp::from_millisecond(phone.now())
        .map(|t| t.to_zoned(tz(phone)).date())
        .unwrap_or_default()
}

/// Minutes after midnight now, on the phone.
pub fn minutes(phone: &dyn Phone) -> i64 {
    jiff::Timestamp::from_millisecond(phone.now())
        .map(|t| {
            let z = t.to_zoned(tz(phone));
            i64::from(z.hour()) * 60 + i64::from(z.minute())
        })
        .unwrap_or(0)
}

/// New ids from the phone's random source.
pub fn ids(phone: &dyn Phone) -> budget::ids::Ids {
    let mut seed = phone.seed();
    seed.extend_from_slice(&phone.now().to_le_bytes());
    budget::ids::Ids::new(&seed)
}

/// The background jobs.
pub mod jobs {
    /// Plenty Connect's sync (soon after a change, and every so often).
    pub const SYNC: &str = "sync";
    /// Bills put down and the evening's reminders.
    pub const BILLS: &str = "bills";
    /// A scheduled backup.
    pub const BACKUP: &str = "backup";
    /// Sync with your other devices and the folder.
    pub const OTHER: &str = "other_sync";
    /// Drawing the widget again.
    pub const WIDGETS: &str = "widgets";
}
