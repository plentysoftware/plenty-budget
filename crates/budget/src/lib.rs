//! Plenty Budget's engine: the rules and the data, with no screens and no phone calls (design handover §8 and §9).
//!
//! It keeps 0.2.1's facts exactly: money in whole cents (`i64`), monthly and fortnightly periods, repeats that keep
//! their day of the month, the ledger and the budget sheet with rollover, Left to spend and its day's share, the
//! statement readers (CSV, QIF, OFX 1 and 2), the receipt reader's rules, the records and their field names, the
//! takeover of 0.2.1's files, Plenty Connect's record shapes (collection `budget`, ids `<kind>.<id>`), the backup
//! file both ways, the activity CSV with its formula guard, and the starting accounts and categories. It adds the
//! rewrite's new rules (handover §6): tick-box accounts at first open (C1), receipts split by account (C4), bill
//! reminders (S1), the Left to spend bar (S2), the Insights line (S3), up to four photos a receipt (S5) and changing
//! several entries at once (S7).
//!
//! ```
//! use budget::money;
//! assert_eq!(money::parse("$1,284.60", '.', ',', false), Some(128_460));
//! assert_eq!(money::format(-8000, &money::Style::default(), false), "−$80.00");
//! ```

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

use flate2 as _;

pub mod backup;
pub mod bills;
pub mod dates;
pub mod export;
pub mod ids;
pub mod insights;
pub mod json;
pub mod ledger;
pub mod money;
pub mod period;
pub mod photos;
pub mod receipt;
pub mod record;
pub mod repeat;
pub mod select;
pub mod settings;
pub mod starter;
pub mod statement;
pub mod store;
pub mod sync;
pub mod takeover;
pub mod words;

/// The sources that ask for words, so a test can check every word they ask for is there.
#[cfg(test)]
pub(crate) const SOURCES: &[&str] = &[
    include_str!("backup.rs"),
    include_str!("bills.rs"),
    include_str!("export.rs"),
    include_str!("insights.rs"),
    include_str!("period.rs"),
    include_str!("receipt.rs"),
    include_str!("select.rs"),
    include_str!("starter.rs"),
    include_str!("statement.rs"),
];
