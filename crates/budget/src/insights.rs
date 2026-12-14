//! Insights (handover §5.6): the one-line summary (S3), Where it went's slices with their percents and what a screen
//! reader hears (§4 #18), and By account's bars. Whole dollars, as Insights shows them.

use crate::ledger::{percents, Totals};
use crate::money::{self, Style};
use crate::period::Range;
use crate::words::{fill, w};

/// Where it went shows this many categories, then "Other" for the rest (when there are more than one more).
pub const SLICES: usize = 5;

/// One slice of the donut (and its row in the list beside it).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Slice {
    /// The category's name ("Other" for the rest).
    pub name: String,
    /// Its cents.
    pub cents: i64,
    /// Its whole percent (they add to 100).
    pub percent: i64,
    /// Its place in the chart palette.
    pub colour: usize,
}

/// The slices: the biggest five categories, then Other; six or fewer are shown as they are.
pub fn slices(t: &Totals, name: impl Fn(&str) -> String) -> Vec<Slice> {
    let mut parts: Vec<(String, i64)> = t.by_category.iter().map(|(c, v)| (name(c), *v)).collect();
    if parts.len() > SLICES + 1 {
        let rest: i64 = parts.iter().skip(SLICES).map(|p| p.1).sum();
        parts.truncate(SLICES);
        parts.push((w("ins_other"), rest));
    }
    let pc = percents(&parts.iter().map(|p| p.1).collect::<Vec<_>>());
    parts
        .into_iter()
        .zip(pc)
        .enumerate()
        .map(|(i, ((name, cents), percent))| Slice {
            name,
            cents,
            percent,
            colour: i,
        })
        .collect()
}

/// What a screen reader hears for the donut: "Out $1,226. Groceries $412, 34 percent. Fuel $213, 17 percent."
pub fn donut_spoken(out: i64, slices: &[Slice], style: &Style) -> String {
    let mut s = fill("ins_out_spoken", &[&money::whole(out, style)]);
    for p in slices {
        s.push(' ');
        s.push_str(&fill(
            "ins_slice_spoken",
            &[
                &p.name,
                &money::whole(p.cents, style),
                &p.percent.to_string(),
            ],
        ));
    }
    s
}

/// One account's bar under By account.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bar {
    /// The account's name.
    pub name: String,
    /// "$722 · 59%".
    pub value: String,
    /// Its length against the longest, 0 to 1000.
    pub permille: i64,
    /// What a screen reader hears: "Spending, $722, 59 percent".
    pub spoken: String,
}

/// By account's bars, longest = the most spent.
pub fn bars(t: &Totals, name: impl Fn(&str) -> String, style: &Style) -> Vec<Bar> {
    let pc = percents(&t.by_account.iter().map(|a| a.1).collect::<Vec<_>>());
    let most = t.by_account.iter().map(|a| a.1).max().unwrap_or(0).max(1);
    t.by_account
        .iter()
        .zip(pc)
        .map(|((id, cents), p)| {
            let n = name(id);
            let m = money::whole(*cents, style);
            Bar {
                value: format!("{m} · {p}%"),
                permille: i64::try_from(i128::from(*cents) * 1000 / i128::from(most)).unwrap_or(0),
                spoken: fill("ins_bar_spoken", &[&n, &m, &p.to_string()]),
                name: n,
            }
        })
        .collect()
}

/// What the range before is called in the summary: a month's name, "the week before", or the year.
pub fn before_name(range: Range, before_from: jiff::civil::Date) -> String {
    match range {
        Range::Month => crate::dates::long_month(before_from.month()).to_string(),
        Range::Week => w("ins_week_before"),
        Range::Year => before_from.year().to_string(),
    }
}

/// S3: "Most went on Groceries: $412 of $1,226 (34%). That's $38 less than November." The second sentence only
/// when the range before had spending in that category. Nothing spent: "Nothing spent in this time."
pub fn summary(
    now: &Totals,
    before: &Totals,
    name: impl Fn(&str) -> String,
    before_name: &str,
    style: &Style,
) -> String {
    let Some((top, cents)) = now.by_category.first() else {
        return w("bd_nothing_spent");
    };
    let pc = percents(&now.by_category.iter().map(|c| c.1).collect::<Vec<_>>());
    let mut s = fill(
        "ins_most",
        &[
            &name(top),
            &money::whole(*cents, style),
            &money::whole(now.out, style),
            &pc.first().copied().unwrap_or(0).to_string(),
        ],
    );
    if let Some((_, was)) = before.by_category.iter().find(|(c, v)| c == top && *v > 0) {
        let diff = cents - was;
        let more = money::whole(diff.abs(), style);
        s.push(' ');
        s.push_str(&match diff {
            0 => fill("ins_same", &[before_name]),
            d if d < 0 => fill("ins_less", &[&more, before_name]),
            _ => fill("ins_more", &[&more, before_name]),
        });
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn totals(cats: &[(&str, i64)]) -> Totals {
        Totals {
            money_in: 0,
            out: cats.iter().map(|c| c.1).sum(),
            put_aside: 0,
            by_category: cats.iter().map(|(c, v)| (c.to_string(), *v)).collect(),
            by_account: vec![("spending".into(), 72200), ("bills".into(), 41000)],
        }
    }

    fn name(id: &str) -> String {
        let mut c = id.chars();
        c.next()
            .map(|f| f.to_uppercase().chain(c).collect())
            .unwrap_or_default()
    }

    #[test]
    fn the_summary_line() {
        let s = Style::default();
        let now = totals(&[("groceries", 41200), ("fuel", 21300), ("other", 60100)]);
        let nov = totals(&[("groceries", 45000)]);
        assert_eq!(
            summary(&now, &nov, name, "November", &s),
            "Most went on Groceries: $412 of $1,226 (34%). That's $38 less than November."
        );
        let more = totals(&[("groceries", 41200)]);
        let less = totals(&[("groceries", 37400)]);
        assert_eq!(
            summary(&more, &less, name, "November", &s),
            "Most went on Groceries: $412 of $412 (100%). $38 more than November."
        );
        assert!(summary(&more, &more, name, "November", &s).ends_with("The same as November."));
        assert_eq!(
            summary(&more, &totals(&[]), name, "November", &s),
            "Most went on Groceries: $412 of $412 (100%)."
        );
        assert_eq!(
            summary(&totals(&[]), &more, name, "November", &s),
            "Nothing spent in this time."
        );
    }

    #[test]
    fn slices_and_what_is_heard() {
        let t = totals(&[
            ("groceries", 41200),
            ("fuel", 21300),
            ("bills", 18000),
            ("pets", 14900),
            ("eating", 9700),
            ("fun", 9000),
            ("gifts", 8500),
        ]);
        let sl = slices(&t, name);
        assert_eq!(sl.len(), 6);
        assert_eq!(sl[5].name, "Other");
        assert_eq!(sl[5].cents, 17500);
        assert_eq!(sl.iter().map(|x| x.percent).sum::<i64>(), 100);
        assert!(donut_spoken(t.out, &sl, &Style::default())
            .starts_with("Out $1,226. Groceries $412, 34 percent. Fuel $213, 17 percent."));
        let six = totals(&[("a", 1), ("b", 1), ("c", 1), ("d", 1), ("e", 1), ("f", 1)]);
        assert_eq!(slices(&six, name).len(), 6);
        let b = bars(&t, name, &Style::default());
        assert_eq!(b[0].value, "$722 · 64%");
        assert_eq!(b[0].permille, 1000);
        assert_eq!(b[1].spoken, "Bills, $410, 36 percent");
        assert_eq!(
            before_name(Range::Month, jiff::civil::date(2026, 11, 1)),
            "November"
        );
    }
}
