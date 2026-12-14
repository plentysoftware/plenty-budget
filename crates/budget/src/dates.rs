//! Days as 0.2.1 keeps them (`yyyy-MM-dd`), worked out with `jiff`'s calendar, and the short ways days are said on
//! screen ("Thu 18 Dec", "Today").

use jiff::civil::{Date, Weekday};
use jiff::ToSpan;

/// A `yyyy-MM-dd` day, exactly (as Java's `LocalDate.parse`): anything else is `None`.
pub fn parse(s: &str) -> Option<Date> {
    let b = s.as_bytes();
    if b.len() != 10 || b.get(4) != Some(&b'-') || b.get(7) != Some(&b'-') {
        return None;
    }
    let num = |r: std::ops::Range<usize>| -> Option<i16> {
        let t = s.get(r)?;
        if t.chars().all(|c| c.is_ascii_digit()) {
            t.parse().ok()
        } else {
            None
        }
    };
    let y = num(0..4)?;
    let m = i8::try_from(num(5..7)?).ok()?;
    let d = i8::try_from(num(8..10)?).ok()?;
    Date::new(y, m, d).ok()
}

/// A day as `yyyy-MM-dd`.
pub fn key(d: Date) -> String {
    format!("{:04}-{:02}-{:02}", d.year(), d.month(), d.day())
}

/// The day `n` days later (or earlier); stays put at the calendar's ends.
pub fn add_days(d: Date, n: i64) -> Date {
    d.checked_add(n.days()).unwrap_or(d)
}

/// The day `n` months later, held to the month's last day (31 Jan + 1 month = 28 Feb).
pub fn add_months(d: Date, n: i64) -> Date {
    d.checked_add(n.months()).unwrap_or(d)
}

/// Days from `a` to `b` (negative when `b` is earlier).
pub fn between(a: Date, b: Date) -> i64 {
    a.until(b).map(|s| i64::from(s.get_days())).unwrap_or(0)
}

/// How many days `d`'s month has.
pub fn month_length(d: Date) -> i8 {
    d.days_in_month()
}

/// The month's short English name, 1 to 12 ("Dec").
pub fn short_month(m: i8) -> &'static str {
    const M: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    usize::try_from(m - 1)
        .ok()
        .and_then(|i| M.get(i))
        .copied()
        .unwrap_or("")
}

/// The month's full English name, 1 to 12 ("December").
pub fn long_month(m: i8) -> &'static str {
    const M: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    usize::try_from(m - 1)
        .ok()
        .and_then(|i| M.get(i))
        .copied()
        .unwrap_or("")
}

/// The weekday's short English name ("Thu").
pub fn short_weekday(w: Weekday) -> &'static str {
    match w {
        Weekday::Monday => "Mon",
        Weekday::Tuesday => "Tue",
        Weekday::Wednesday => "Wed",
        Weekday::Thursday => "Thu",
        Weekday::Friday => "Fri",
        Weekday::Saturday => "Sat",
        Weekday::Sunday => "Sun",
    }
}

/// "Thu 18 Dec": a day on Coming up, in Activity and on a bill.
pub fn short_day(d: Date) -> String {
    format!(
        "{} {} {}",
        short_weekday(d.weekday()),
        d.day(),
        short_month(d.month())
    )
}

/// "1 Mar 2027": a goal's want-it-by day.
pub fn day_month_year(d: Date) -> String {
    format!("{} {} {}", d.day(), short_month(d.month()), d.year())
}

/// Activity's day heading: "Today", "Yesterday", else "Fri 12 Dec".
pub fn day_heading(d: Date, today: Date) -> String {
    if d == today {
        crate::words::w("bd_today")
    } else if d == add_days(today, -1) {
        crate::words::w("bd_yesterday")
    } else {
        short_day(d)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    #[test]
    fn days_read_exactly() {
        assert_eq!(parse("2026-12-06"), Some(date(2026, 12, 6)));
        assert_eq!(parse("2026-2-06"), None);
        assert_eq!(parse("2026-02-30"), None);
        assert_eq!(parse("not a day"), None);
        assert_eq!(key(date(2027, 1, 4)), "2027-01-04");
    }

    #[test]
    fn day_words() {
        assert_eq!(short_day(date(2026, 12, 18)), "Fri 18 Dec");
        assert_eq!(day_heading(date(2026, 12, 15), date(2026, 12, 15)), "Today");
        assert_eq!(
            day_heading(date(2026, 12, 14), date(2026, 12, 15)),
            "Yesterday"
        );
        assert_eq!(day_month_year(date(2027, 3, 1)), "1 Mar 2027");
        assert_eq!(between(date(2026, 12, 6), date(2026, 12, 31)), 25);
        assert_eq!(add_months(date(2027, 1, 31), 1), date(2027, 2, 28));
    }
}
