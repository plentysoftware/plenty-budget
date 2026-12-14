//! What Budget's logic asks of the phone. On Android the app's `android.rs` answers through Plenty Core's shell; in
//! tests, `fake` answers and remembers what was asked. Everything has a harmless default.

use std::path::PathBuf;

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
    /// Draws the Left to spend widget again.
    fn widgets_changed(&self) {}
    /// Runs a background job soon (a sync after a change).
    fn run_job(&self, _job: &str, _network: bool) {}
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

/// The background jobs.
pub mod jobs {
    /// Plenty Connect's sync.
    pub const SYNC: &str = "sync";
    /// Bills put down and the evening's reminders.
    pub const BILLS: &str = "bills";
}
