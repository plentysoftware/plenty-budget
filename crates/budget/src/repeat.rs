//! How often a bill, pay or transfer comes (handover §8.3). Monthly, quarterly and yearly ones keep their day: a bill
//! on the 31st comes on 28 Feb (29 in a leap year), then 31 Mar.

use jiff::civil::Date;

use crate::dates;

/// Every week.
pub const WEEKLY: &str = "weekly";
/// Every fortnight.
pub const FORTNIGHTLY: &str = "fortnightly";
/// Every month.
pub const MONTHLY: &str = "monthly";
/// Every 3 months.
pub const QUARTERLY: &str = "quarterly";
/// Every year.
pub const YEARLY: &str = "yearly";
/// All of them, in the form's order.
pub const ALL: [&str; 5] = [WEEKLY, FORTNIGHTLY, MONTHLY, QUARTERLY, YEARLY];

/// Whether `repeat` is one of [`ALL`].
pub fn is_valid(repeat: &str) -> bool {
    ALL.contains(&repeat)
}

/// The day after `from` it comes again. `day_of_month` (1 to 31) keeps months on their day; 0 means `from`'s own.
/// Anything unknown repeats monthly.
pub fn after(from: Date, repeat: &str, day_of_month: i64) -> Date {
    match repeat {
        WEEKLY => dates::add_days(from, 7),
        FORTNIGHTLY => dates::add_days(from, 14),
        QUARTERLY => months(from, 3, day_of_month),
        YEARLY => months(from, 12, day_of_month),
        _ => months(from, 1, day_of_month),
    }
}

fn months(from: Date, n: i64, day_of_month: i64) -> Date {
    let first = dates::add_months(from.first_of_month(), n);
    let want = if (1..=31).contains(&day_of_month) {
        day_of_month
    } else {
        i64::from(from.day())
    };
    let day = want.min(i64::from(first.days_in_month()));
    first
        .with()
        .day(i8::try_from(day).unwrap_or(1))
        .build()
        .unwrap_or(first)
}

/// Every day it falls on from `from` to `to` (both in), starting at `start` (when it's next due). Never more than
/// `max`, and never runs away.
pub fn between(
    start: Date,
    repeat: &str,
    day_of_month: i64,
    from: Date,
    to: Date,
    max: usize,
) -> Vec<Date> {
    let mut out = Vec::new();
    let mut d = start;
    let mut guard = 0;
    while d <= to && guard < 5000 && out.len() < max {
        guard += 1;
        if d >= from {
            out.push(d);
        }
        let n = after(d, repeat, day_of_month);
        if n <= d {
            break;
        }
        d = n;
    }
    out
}

/// Roughly how many days apart they come.
pub fn days(repeat: &str) -> i64 {
    match repeat {
        WEEKLY => 7,
        FORTNIGHTLY => 14,
        QUARTERLY => 91,
        YEARLY => 365,
        _ => 30,
    }
}

/// The words for a repeat ("Every month"), from the form's list.
pub fn words(repeat: &str) -> String {
    crate::words::w(match repeat {
        WEEKLY => "bm_repeat_weekly",
        FORTNIGHTLY => "bm_repeat_fortnightly",
        QUARTERLY => "bm_repeat_quarterly",
        YEARLY => "bm_repeat_yearly",
        _ => "bm_repeat_monthly",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> Date {
        dates::parse(s).unwrap()
    }

    // RepeatTest.weeksAndFortnights
    #[test]
    fn weeks_and_fortnights() {
        assert_eq!(after(d("2026-12-06"), WEEKLY, 0), d("2026-12-13"));
        assert_eq!(after(d("2026-12-06"), FORTNIGHTLY, 0), d("2026-12-20"));
    }

    // RepeatTest.monthsKeepTheirDay
    #[test]
    fn months_keep_their_day() {
        assert_eq!(after(d("2027-01-31"), MONTHLY, 31), d("2027-02-28"));
        assert_eq!(after(d("2027-02-28"), MONTHLY, 31), d("2027-03-31"));
        assert_eq!(after(d("2028-01-31"), MONTHLY, 31), d("2028-02-29"));
        assert_eq!(after(d("2027-01-31"), MONTHLY, 0), d("2027-02-28"));
        assert_eq!(after(d("2026-12-12"), MONTHLY, 12), d("2027-01-12"));
    }

    // RepeatTest.quartersAndYears
    #[test]
    fn quarters_and_years() {
        assert_eq!(after(d("2026-12-15"), QUARTERLY, 15), d("2027-03-15"));
        assert_eq!(after(d("2026-12-15"), YEARLY, 15), d("2027-12-15"));
        assert_eq!(after(d("2026-02-28"), YEARLY, 29), d("2027-02-28"));
        assert_eq!(after(d("2027-02-28"), YEARLY, 29), d("2028-02-29"));
    }

    // RepeatTest.anythingUnknownIsMonthly
    #[test]
    fn unknown_is_monthly() {
        assert_eq!(after(d("2026-12-06"), "sometimes", 0), d("2027-01-06"));
        assert!(!is_valid("sometimes"));
        assert!(is_valid(YEARLY));
        assert_eq!(words(QUARTERLY), "Every 3 months");
    }

    // RepeatTest.listsOccurrences
    #[test]
    fn lists_occurrences() {
        let l = between(
            d("2026-12-04"),
            FORTNIGHTLY,
            0,
            d("2026-12-01"),
            d("2027-01-31"),
            500,
        );
        assert_eq!(
            l,
            vec![
                d("2026-12-04"),
                d("2026-12-18"),
                d("2027-01-01"),
                d("2027-01-15"),
                d("2027-01-29")
            ]
        );
    }

    // RepeatTest.occurrencesBeforeTheWindowAreSkipped
    #[test]
    fn before_the_window_skipped() {
        let l = between(
            d("2026-10-01"),
            MONTHLY,
            1,
            d("2026-12-01"),
            d("2026-12-31"),
            500,
        );
        assert_eq!(l, vec![d("2026-12-01")]);
    }

    // RepeatTest.nothingBeforeItStarts
    #[test]
    fn nothing_before_it_starts() {
        assert!(between(
            d("2027-06-01"),
            MONTHLY,
            1,
            d("2026-12-01"),
            d("2026-12-31"),
            500
        )
        .is_empty());
    }

    // RepeatTest.neverRunsAway
    #[test]
    fn never_runs_away() {
        assert_eq!(
            between(
                d("1990-01-01"),
                WEEKLY,
                0,
                d("1990-01-01"),
                d("2100-01-01"),
                50
            )
            .len(),
            50
        );
    }
}
