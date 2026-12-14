//! Budget periods (handover §8.2): a month from its start day (1 to 28) or a fortnight from any day one started on,
//! the key a plan line is filed under, the days left, Insights' week, month and year, and the period switcher's names.

use jiff::civil::{Date, Weekday};

use crate::dates;

/// Monthly periods.
pub const MONTH: &str = "month";
/// Fortnightly periods.
pub const FORTNIGHT: &str = "fortnight";
/// The fortnight anchor to start with (0.2.1's `DEFAULT_ANCHOR`).
pub const DEFAULT_ANCHOR: &str = "2026-01-01";

/// One budget period: its first and last days.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Period {
    /// Fortnightly (else monthly).
    pub fortnight: bool,
    /// Its first day.
    pub start: Date,
    /// Its last day.
    pub end: Date,
}

impl Period {
    /// The key plan lines are filed under: its first day, `yyyy-MM-dd`.
    pub fn key(&self) -> String {
        dates::key(self.start)
    }

    /// How many days it has.
    pub fn days(&self) -> i64 {
        dates::between(self.start, self.end) + 1
    }

    /// Whether `d` is in it.
    pub fn contains(&self, d: Date) -> bool {
        d >= self.start && d <= self.end
    }

    /// Days left after `today`, never less than 1 (so "a day" never divides by nothing).
    pub fn days_after(&self, today: Date) -> i64 {
        dates::between(today, self.end).max(1)
    }
}

/// How the budget is cut into periods (Settings › Keeping track).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rules {
    /// Fortnightly (else monthly).
    pub fortnight: bool,
    /// Monthly: the day a period starts, held to 1 to 28.
    pub start_day: i8,
    /// Fortnightly: any day a fortnight started on.
    pub anchor: Date,
}

impl Default for Rules {
    fn default() -> Rules {
        Rules {
            fortnight: false,
            start_day: 1,
            anchor: Date::constant(2026, 1, 1),
        }
    }
}

impl Rules {
    /// Monthly from `start_day`.
    pub fn monthly(start_day: i64) -> Rules {
        Rules {
            start_day: i8::try_from(start_day.clamp(1, 28)).unwrap_or(1),
            ..Rules::default()
        }
    }

    /// Fortnightly from `anchor`.
    pub fn fortnightly(anchor: Date) -> Rules {
        Rules {
            fortnight: true,
            anchor,
            ..Rules::default()
        }
    }

    /// From the settings: `period` ("month" or "fortnight"), `start_day`, `anchor` (`yyyy-MM-dd`).
    pub fn from_settings(period: &str, start_day: i64, anchor: &str) -> Rules {
        if period == FORTNIGHT {
            Rules::fortnightly(dates::parse(anchor).unwrap_or(Date::constant(2026, 1, 1)))
        } else {
            Rules::monthly(start_day)
        }
    }

    /// The period `d` falls in.
    pub fn of(&self, d: Date) -> Period {
        if self.fortnight {
            let n = dates::between(self.anchor, d).div_euclid(14);
            let s = dates::add_days(self.anchor, n * 14);
            Period {
                fortnight: true,
                start: s,
                end: dates::add_days(s, 13),
            }
        } else {
            let day = self.start_day.clamp(1, 28);
            let month_start = if d.day() >= day {
                d
            } else {
                dates::add_months(d, -1)
            };
            let first = month_start.with().day(day).build().unwrap_or(month_start);
            Period {
                fortnight: false,
                start: first,
                end: dates::add_days(dates::add_months(first, 1), -1),
            }
        }
    }

    /// The period after `p`.
    pub fn next(&self, p: &Period) -> Period {
        self.of(dates::add_days(p.end, 1))
    }

    /// The period before `p`.
    pub fn previous(&self, p: &Period) -> Period {
        self.of(dates::add_days(p.start, -1))
    }

    /// The period a plan line's key belongs to (the one it falls in, if the rules changed since).
    pub fn by_key(&self, key: &str) -> Option<Period> {
        dates::parse(key).map(|d| self.of(d))
    }

    /// `p` moved `by` periods later (or earlier): the period switcher.
    pub fn step(&self, p: &Period, by: i64) -> Period {
        let mut q = *p;
        for _ in 0..by.unsigned_abs().min(10_000) {
            q = if by > 0 {
                self.next(&q)
            } else {
                self.previous(&q)
            };
        }
        q
    }
}

/// What the period switcher shows: "December 2026" for a calendar month, "25 Nov – 24 Dec" for a month from another
/// day, "4 – 17 Dec" (or "25 Dec – 7 Jan") for a fortnight.
pub fn name(p: &Period) -> String {
    if !p.fortnight && p.start.day() == 1 {
        return format!("{} {}", dates::long_month(p.start.month()), p.start.year());
    }
    if p.fortnight && p.start.month() == p.end.month() {
        return format!(
            "{} – {} {}",
            p.start.day(),
            p.end.day(),
            dates::short_month(p.end.month())
        );
    }
    span(p.start, p.end)
}

fn span(a: Date, b: Date) -> String {
    format!(
        "{} {} – {} {}",
        a.day(),
        dates::short_month(a.month()),
        b.day(),
        dates::short_month(b.month())
    )
}

/// Insights' three ranges.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Range {
    /// A week from Format's first day.
    Week,
    /// The budget's month (a calendar month when the budget is fortnightly).
    Month,
    /// The calendar year.
    Year,
}

impl Range {
    /// The key Insights keeps ("week", "month", "year").
    pub fn key(self) -> &'static str {
        match self {
            Range::Week => "week",
            Range::Month => "month",
            Range::Year => "year",
        }
    }

    /// From its key; anything else is a month.
    pub fn from_key(s: &str) -> Range {
        match s {
            "week" => Range::Week,
            "year" => Range::Year,
            _ => Range::Month,
        }
    }

    /// The first and last day of the range `d` is in.
    pub fn of(self, d: Date, first: Weekday, rules: &Rules) -> (Date, Date) {
        match self {
            Range::Week => {
                let back = (i64::from(d.weekday().to_monday_zero_offset())
                    - i64::from(first.to_monday_zero_offset()))
                .rem_euclid(7);
                let s = dates::add_days(d, -back);
                (s, dates::add_days(s, 6))
            }
            Range::Year => (d.first_of_year(), d.last_of_year()),
            Range::Month => {
                let r = if rules.fortnight {
                    Rules::monthly(1)
                } else {
                    *rules
                };
                let p = r.of(d);
                (p.start, p.end)
            }
        }
    }

    /// The range before the one starting on `from`.
    pub fn previous(self, from: Date, first: Weekday, rules: &Rules) -> (Date, Date) {
        self.of(dates::add_days(from, -1), first, rules)
    }

    /// The range after the one ending on `to`.
    pub fn next(self, to: Date, first: Weekday, rules: &Rules) -> (Date, Date) {
        self.of(dates::add_days(to, 1), first, rules)
    }

    /// `from`..`to` moved `by` ranges.
    pub fn step(
        self,
        from: Date,
        to: Date,
        by: i64,
        first: Weekday,
        rules: &Rules,
    ) -> (Date, Date) {
        let mut r = (from, to);
        for _ in 0..by.unsigned_abs().min(10_000) {
            r = if by > 0 {
                self.next(r.1, first, rules)
            } else {
                self.previous(r.0, first, rules)
            };
        }
        r
    }

    /// The switcher's name: "8 Dec – 14 Dec", a month as [`name`] says it, "2026".
    pub fn name(self, from: Date, to: Date) -> String {
        match self {
            Range::Week => span(from, to),
            Range::Year => from.year().to_string(),
            Range::Month => name(&Period {
                fortnight: false,
                start: from,
                end: to,
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    fn d(s: &str) -> Date {
        dates::parse(s).unwrap()
    }

    // PeriodsTest.calendarMonth
    #[test]
    fn calendar_month() {
        let p = Rules::monthly(1).of(d("2026-12-06"));
        assert_eq!(p.start, d("2026-12-01"));
        assert_eq!(p.end, d("2026-12-31"));
        assert_eq!(p.days(), 31);
        assert_eq!(p.key(), "2026-12-01");
        assert!(p.contains(d("2026-12-31")));
        assert!(!p.contains(d("2027-01-01")));
    }

    // PeriodsTest.monthStartingOnAnotherDay
    #[test]
    fn month_starting_on_another_day() {
        let r = Rules::monthly(15);
        let a = r.of(d("2026-12-20"));
        assert_eq!((a.start, a.end), (d("2026-12-15"), d("2027-01-14")));
        let b = r.of(d("2026-12-10"));
        assert_eq!((b.start, b.end), (d("2026-11-15"), d("2026-12-14")));
        assert_eq!(r.of(d("2026-12-15")).start, d("2026-12-15"));
        assert_eq!(r.of(d("2026-12-14")).start, d("2026-11-15"));
    }

    // PeriodsTest.startDayIsKeptSafe
    #[test]
    fn start_day_kept_safe() {
        assert_eq!(
            Rules::monthly(31).of(d("2026-12-30")).start,
            d("2026-12-28")
        );
        assert_eq!(Rules::monthly(0).of(d("2026-12-30")).start, d("2026-12-01"));
    }

    // PeriodsTest.februaryEndsOnTheRightDay
    #[test]
    fn february_ends_right() {
        let p = Rules::monthly(1).of(d("2027-02-10"));
        assert_eq!(p.end, d("2027-02-28"));
        assert_eq!(p.days(), 28);
        assert_eq!(Rules::monthly(1).of(d("2028-02-10")).end, d("2028-02-29"));
    }

    // PeriodsTest.nextAndPreviousJoinUp
    #[test]
    fn next_and_previous_join_up() {
        for r in [Rules::monthly(1), Rules::monthly(25)] {
            let mut p = r.of(d("2026-11-20"));
            for _ in 0..14 {
                let n = r.next(&p);
                assert_eq!(n.start, dates::add_days(p.end, 1));
                assert_eq!(r.previous(&n), p);
                p = n;
            }
        }
    }

    // PeriodsTest.fortnights
    #[test]
    fn fortnights() {
        let r = Rules::fortnightly(d("2026-12-04"));
        let a = r.of(d("2026-12-06"));
        assert_eq!(
            (a.start, a.end, a.days()),
            (d("2026-12-04"), d("2026-12-17"), 14)
        );
        let b = r.of(d("2026-12-18"));
        assert_eq!(b.start, d("2026-12-18"));
        let c = r.of(d("2026-12-03"));
        assert_eq!((c.start, c.end), (d("2026-11-20"), d("2026-12-03")));
        assert_eq!(r.next(&a), b);
        assert_eq!(r.previous(&b), a);
    }

    // PeriodsTest.daysLeftNeverNothing
    #[test]
    fn days_left_never_nothing() {
        let p = Rules::default().of(d("2026-12-06"));
        assert_eq!(p.days_after(d("2026-12-06")), 25);
        assert_eq!(p.days_after(d("2026-12-31")), 1);
        assert_eq!(p.days_after(d("2027-01-05")), 1);
    }

    // PeriodsTest.byKey
    #[test]
    fn by_key() {
        let r = Rules::default();
        assert_eq!(r.by_key("2026-12-01").unwrap().start, d("2026-12-01"));
        assert_eq!(r.by_key("not a day"), None);
        // an old key belongs to the period it falls in when the rules change
        assert_eq!(
            Rules::monthly(15).by_key("2026-12-01").unwrap().start,
            d("2026-11-15")
        );
    }

    // PeriodsTest.ranges
    #[test]
    fn ranges() {
        let r = Rules::default();
        assert_eq!(
            Range::Week.of(d("2026-12-06"), Weekday::Monday, &r),
            (d("2026-11-30"), d("2026-12-06"))
        );
        assert_eq!(
            Range::Week.of(d("2026-12-06"), Weekday::Sunday, &r),
            (d("2026-12-06"), d("2026-12-12"))
        );
        assert_eq!(
            Range::Year.of(d("2028-06-01"), Weekday::Monday, &r),
            (d("2028-01-01"), d("2028-12-31"))
        );
        assert_eq!(
            Range::Month.of(d("2026-12-20"), Weekday::Monday, &Rules::monthly(15)),
            (d("2026-12-15"), d("2027-01-14"))
        );
        assert_eq!(
            Range::Month.of(
                d("2026-12-20"),
                Weekday::Monday,
                &Rules::fortnightly(d("2026-01-01"))
            ),
            (d("2026-12-01"), d("2026-12-31"))
        );
    }

    // PeriodsTest.stepsBetweenRanges
    #[test]
    fn steps_between_ranges() {
        let r = Rules::default();
        let (a, b) = Range::Week.of(d("2026-12-06"), Weekday::Monday, &r);
        assert_eq!(
            Range::Week.previous(a, Weekday::Monday, &r),
            (dates::add_days(a, -7), dates::add_days(a, -1))
        );
        assert_eq!(
            Range::Week.next(b, Weekday::Monday, &r),
            (dates::add_days(b, 1), dates::add_days(b, 7))
        );
        assert_eq!(
            Range::Week.step(a, b, -1, Weekday::Monday, &r),
            Range::Week.previous(a, Weekday::Monday, &r)
        );
    }

    #[test]
    fn switcher_names() {
        assert_eq!(
            name(&Rules::monthly(1).of(date(2026, 12, 6))),
            "December 2026"
        );
        assert_eq!(
            name(&Rules::monthly(25).of(date(2026, 12, 6))),
            "25 Nov – 24 Dec"
        );
        assert_eq!(
            name(&Rules::fortnightly(date(2026, 12, 4)).of(date(2026, 12, 6))),
            "4 – 17 Dec"
        );
        assert_eq!(
            name(&Rules::fortnightly(date(2026, 12, 25)).of(date(2026, 12, 26))),
            "25 Dec – 7 Jan"
        );
        let r = Rules::default();
        let (a, b) = Range::Week.of(date(2026, 12, 9), Weekday::Monday, &r);
        assert_eq!(Range::Week.name(a, b), "7 Dec – 13 Dec");
        assert_eq!(
            Range::Year.name(date(2026, 1, 1), date(2026, 12, 31)),
            "2026"
        );
        assert_eq!(
            Rules::default().step(&r.of(date(2026, 12, 6)), -2).key(),
            "2026-10-01"
        );
    }
}
