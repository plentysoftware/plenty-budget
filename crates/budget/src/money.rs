//! Money in whole cents (`i64`), never floating point (handover §8.1): reading what people type by their region's
//! marks, and showing it the way their region and Format ask.

/// The most one amount can be: 999,999,999.99.
pub const MAX: i64 = 99_999_999_999;

/// How money is shown: the currency's symbol (before or after), the region's decimal and thousands marks, and
/// whether thousands marks are shown at all (Format, family answer 50).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Style {
    /// "$", "kr"…
    pub symbol: String,
    /// After the amount, with a space ("10.00 kr").
    pub symbol_after: bool,
    /// The decimal mark.
    pub decimal: char,
    /// The thousands mark.
    pub thousands: char,
    /// Show thousands marks ("1,284.60") or not ("1284.60").
    pub grouping: bool,
}

impl Default for Style {
    fn default() -> Style {
        Style {
            symbol: "$".into(),
            symbol_after: false,
            decimal: '.',
            thousands: ',',
            grouping: true,
        }
    }
}

/// What someone typed, as cents, or `None` when it isn't an amount. Takes "12", "12.5", "12,50", "$1,284.60",
/// "1.284,60" (by the region's `decimal` and `thousands` marks), "(80.00)" and "80.00-". More than two decimals is
/// refused, never rounded. Never negative unless `allow_negative`.
pub fn parse(text: &str, decimal: char, thousands: char, allow_negative: bool) -> Option<i64> {
    let t = text.trim().replace('−', "-");
    if t.is_empty() {
        return None;
    }
    let mut s: &str = &t;
    let mut negative = false;
    if s.starts_with('-') || (s.starts_with('(') && s.ends_with(')')) {
        negative = true;
        s = s.strip_prefix('-').unwrap_or(s);
        s = s.strip_prefix('(').unwrap_or(s);
        s = s.strip_suffix(')').unwrap_or(s);
    }
    if let Some(rest) = s.strip_suffix('-') {
        negative = true;
        s = rest;
    }
    let kept: String = s
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '.' || *c == ',')
        .collect();
    if !kept.chars().any(|c| c.is_ascii_digit()) {
        return None;
    }
    let last = kept.rfind(['.', ',']);
    let mut whole: &str = &kept;
    let mut frac: &str = "";
    if let Some(at) = last {
        let mark = if kept.get(at..at + 1) == Some(".") {
            '.'
        } else {
            ','
        };
        let after = kept.len() - at - 1;
        let is_decimal = if after == 0 || mark == decimal {
            true
        } else if mark == thousands {
            after != 3 && (1..=2).contains(&after)
        } else {
            (1..=2).contains(&after)
        };
        if is_decimal {
            whole = kept.get(..at).unwrap_or("");
            frac = kept.get(at + 1..).unwrap_or("");
            // a second mark of the same kind before it can't be a decimal ("1.2.50")
            if whole.contains(mark) {
                return None;
            }
        }
    }
    let digits: String = whole.chars().filter(char::is_ascii_digit).collect();
    if frac.len() > 2 || !frac.chars().all(|c| c.is_ascii_digit()) || digits.len() > 12 {
        return None;
    }
    let w: i64 = if digits.is_empty() {
        0
    } else {
        digits.parse().ok()?
    };
    let f: i64 = match frac.len() {
        0 => 0,
        1 => frac.parse::<i64>().ok()? * 10,
        _ => frac.parse().ok()?,
    };
    let cents = w.checked_mul(100)?.checked_add(f)?;
    if cents > MAX || (negative && !allow_negative) {
        return None;
    }
    Some(if negative { -cents } else { cents })
}

fn grouped(whole: u64, thousands: char, grouping: bool) -> String {
    let digits = whole.to_string();
    if !grouping {
        return digits;
    }
    let mut out = String::new();
    let n = digits.len();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (n - i).is_multiple_of(3) {
            out.push(thousands);
        }
        out.push(c);
    }
    out
}

/// "1,284.60" (no symbol), "−80.00" with a real minus: the budget sheet's columns.
pub fn plain(cents: i64, decimal: char, thousands: char, grouping: bool) -> String {
    let abs = cents.unsigned_abs();
    format!(
        "{}{}{}{:02}",
        if cents < 0 { "−" } else { "" },
        grouped(abs / 100, thousands, grouping),
        decimal,
        abs % 100
    )
}

/// "1,284.60" in a style's marks.
pub fn sheet(cents: i64, style: &Style) -> String {
    plain(cents, style.decimal, style.thousands, style.grouping)
}

/// "$1,284.60", "−$80.00"; with `plus`, "+$2,310.00" for money in.
pub fn format(cents: i64, style: &Style, plus: bool) -> String {
    let body = plain(
        i64::try_from(cents.unsigned_abs()).unwrap_or(i64::MAX),
        style.decimal,
        style.thousands,
        style.grouping,
    );
    let with = if style.symbol_after {
        format!("{body} {}", style.symbol)
    } else {
        format!("{}{body}", style.symbol)
    };
    if cents < 0 {
        format!("−{with}")
    } else if plus && cents > 0 {
        format!("+{with}")
    } else {
        with
    }
}

/// Whole dollars, half up ("$3,400", "$1,427"), as the Insights totals show them.
pub fn whole(cents: i64, style: &Style) -> String {
    let dollars = (cents.unsigned_abs() + 50) / 100;
    let body = grouped(dollars, style.thousands, style.grouping);
    let with = if style.symbol_after {
        format!("{body} {}", style.symbol)
    } else {
        format!("{}{body}", style.symbol)
    };
    if cents < 0 {
        format!("−{with}")
    } else {
        with
    }
}

/// What goes in a text box for an amount: "12.50", and nothing for zero.
pub fn for_box(cents: i64, decimal: char) -> String {
    if cents == 0 {
        String::new()
    } else {
        plain(cents, decimal, ',', false)
    }
}

/// `total` split over `parts` as evenly as whole cents allow, the extra cents to the first parts.
pub fn split(total: i64, parts: usize) -> Vec<i64> {
    if parts == 0 {
        return Vec::new();
    }
    let n = i64::try_from(parts).unwrap_or(i64::MAX);
    let base = total / n;
    let mut extra = total - base * n;
    (0..parts)
        .map(|_| {
            if extra > 0 {
                extra -= 1;
                base + 1
            } else {
                base
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(s: &str) -> Option<i64> {
        parse(s, '.', ',', false)
    }

    // MoneyTest.parsesPlainAmounts
    #[test]
    fn parses_plain_amounts() {
        assert_eq!(p("12"), Some(1200));
        assert_eq!(p("12.5"), Some(1250));
        assert_eq!(p("12.50"), Some(1250));
        assert_eq!(p("0.05"), Some(5));
        assert_eq!(p(".05"), Some(5));
        assert_eq!(p("12."), Some(1200));
        assert_eq!(p("0"), Some(0));
    }

    // MoneyTest.parsesSymbolsAndGroups
    #[test]
    fn parses_symbols_and_groups() {
        assert_eq!(p("$1,284.60"), Some(128_460));
        assert_eq!(p(" $ 1 284.60 "), Some(128_460));
        assert_eq!(p("1,000,000"), Some(100_000_000));
    }

    // MoneyTest.commaDecimalRegions
    #[test]
    fn comma_decimal_regions() {
        assert_eq!(parse("1.284,60", ',', '.', false), Some(128_460));
        assert_eq!(parse("12,5", ',', '.', false), Some(1250));
        assert_eq!(parse("1.234", ',', '.', false), Some(123_400));
    }

    // MoneyTest.otherMarkIsUnderstoodWhenUnambiguous
    #[test]
    fn other_mark_when_unambiguous() {
        assert_eq!(p("12,50"), Some(1250));
        assert_eq!(p("1,234"), Some(123_400));
    }

    // MoneyTest.refusesWhatIsNotMoney
    #[test]
    fn refuses_what_is_not_money() {
        for s in ["", "abc", ".", "12.345", "1.2.50", "-5", "1000000000000"] {
            assert_eq!(p(s), None, "{s}");
        }
    }

    // MoneyTest.negativeWhenAllowed
    #[test]
    fn negative_when_allowed() {
        for s in ["-80", "(80.00)", "80.00-", "−80"] {
            assert_eq!(parse(s, '.', ',', true), Some(-8000), "{s}");
        }
    }

    // MoneyTest.largestAmount
    #[test]
    fn largest_amount() {
        assert_eq!(p("999,999,999.99"), Some(MAX));
        assert_eq!(p("1,000,000,000.00"), None);
    }

    // MoneyTest.formats
    #[test]
    fn formats() {
        let s = Style::default();
        assert_eq!(plain(128_460, '.', ',', true), "1,284.60");
        assert_eq!(plain(5, '.', ',', true), "0.05");
        assert_eq!(plain(-8000, '.', ',', true), "−80.00");
        assert_eq!(plain(128_460, ',', '.', true), "1.284,60");
        assert_eq!(format(128_460, &s, false), "$1,284.60");
        assert_eq!(format(-8000, &s, false), "−$80.00");
        assert_eq!(format(170_000, &s, true), "+$1,700.00");
        assert_eq!(format(0, &s, true), "$0.00");
        let kr = Style {
            symbol: "kr".into(),
            symbol_after: true,
            ..Style::default()
        };
        assert_eq!(format(1000, &kr, false), "10.00 kr");
        let flat = Style {
            grouping: false,
            ..Style::default()
        };
        assert_eq!(format(128_460, &flat, false), "$1284.60");
    }

    // MoneyTest.wholeDollars
    #[test]
    fn whole_dollars() {
        let s = Style::default();
        assert_eq!(whole(340_000, &s), "$3,400");
        assert_eq!(whole(142_600, &s), "$1,426");
        assert_eq!(whole(142_650, &s), "$1,427");
        assert_eq!(whole(-500, &s), "−$5");
    }

    // MoneyTest.boxText
    #[test]
    fn box_text() {
        assert_eq!(for_box(0, '.'), "");
        assert_eq!(for_box(1250, '.'), "12.50");
        assert_eq!(for_box(128_460, '.'), "1284.60");
        assert_eq!(for_box(1250, ','), "12,50");
    }

    // MoneyTest.roundTrips
    #[test]
    fn round_trips() {
        for c in [0, 1, 99, 100, 12_345, 99_999_999_999] {
            assert_eq!(p(&plain(c, '.', ',', true)), Some(c));
            assert_eq!(parse(&plain(c, ',', '.', true), ',', '.', false), Some(c));
        }
    }

    // MoneyTest.splitsWithoutLosingACent
    #[test]
    fn splits_without_losing_a_cent() {
        assert_eq!(split(100, 3), vec![34, 33, 33]);
        assert_eq!(split(100, 3).iter().sum::<i64>(), 100);
        assert_eq!(split(10_000, 2), vec![5000, 5000]);
        assert!(split(100, 0).is_empty());
    }
}
