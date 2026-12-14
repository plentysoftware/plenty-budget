//! Bills, pay and regular transfers (handover §8.3, §5.8, §5.13): putting down the ones that put themselves down
//! (once each, ids that never repeat, so two phones never double one), Mark paid, the evening-before reminders
//! (S1), and Bills and pay grouped (S9).

use jiff::civil::Date;

use crate::dates;
use crate::money::{self, Style};
use crate::record::{Recurring, Txn, EXPENSE, INCOME, TRANSFER};
use crate::repeat;
use crate::store::{self, Book};
use crate::words::{fill, w};

/// The most one bill puts down at once.
pub const MAX_AT_ONCE: usize = 400;

/// The entry a bill makes on `day`: id `r_<bill id without r_>_<yyyy-MM-dd>`.
pub fn entry_for(r: &Recurring, day: Date, now_ms: i64) -> Txn {
    let id = format!(
        "r_{}_{}",
        r.id.strip_prefix("r_").unwrap_or(&r.id),
        dates::key(day)
    );
    let mut t = Txn::new(&id, &r.kind, r.cents, &r.account, &dates::key(day), now_ms);
    t.to_account = r.to_account.clone();
    t.category = r.category.clone();
    t.note = r.title.clone();
    t.recurring = r.id.clone();
    t
}

/// Puts down every bill that puts itself down and came due up to `today`, each day once, and moves each on to its
/// next day. Safe to run again. Gives how many entries it made.
pub fn put_down_due(book: &mut Book, today: Date, now_ms: i64) -> usize {
    let mut have: std::collections::HashSet<String> =
        book.txns.iter().map(|t| t.id.clone()).collect();
    let mut made = Vec::new();
    let mut moved = Vec::new();
    for r in &book.recurring {
        if !r.auto {
            continue;
        }
        let Some(mut next) = r.next_day() else {
            continue;
        };
        let mut changed = false;
        let mut guard = 0;
        while next <= today && guard < MAX_AT_ONCE {
            guard += 1;
            let t = entry_for(r, next, now_ms);
            if have.insert(t.id.clone()) {
                made.push(t);
            }
            next = repeat::after(next, &r.repeat, r.day_of_month);
            changed = true;
        }
        if changed {
            let mut m = r.clone();
            m.next = dates::key(next);
            m.updated = now_ms;
            moved.push(m);
        }
    }
    let n = made.len();
    for t in made {
        store::put(&mut book.txns, t, true);
    }
    for m in moved {
        store::put(&mut book.recurring, m, true);
    }
    n
}

/// Mark paid (S1, from the reminder or Coming up): the entry goes down on the due day and the bill moves on.
/// `None` when there's no such bill.
pub fn mark_paid(book: &mut Book, bill_id: &str, now_ms: i64) -> Option<Txn> {
    let r = store::get(&book.recurring, bill_id)?.clone();
    let due = r.next_day()?;
    let t = entry_for(&r, due, now_ms);
    store::put(&mut book.txns, t.clone(), true);
    let mut m = r;
    m.next = dates::key(repeat::after(due, &m.repeat, m.day_of_month));
    m.updated = now_ms;
    store::put(&mut book.recurring, m, true);
    Some(t)
}

/// One evening-before reminder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reminder {
    /// The bill.
    pub bill: String,
    /// Its key, so it's said once: `<bill id>:<due day>`.
    pub key: String,
    /// "Phone, $65.00 tomorrow".
    pub title: String,
    /// "From Bills. Due Tue 22 Dec."
    pub text: String,
}

/// The reminders to give the evening before `tomorrow`: bills that don't put themselves down, due tomorrow
/// (expenses only). Several share the group title from [`group_title`].
pub fn reminders(book: &Book, tomorrow: Date, style: &Style) -> Vec<Reminder> {
    book.recurring
        .iter()
        .filter(|r| !r.auto && r.kind == EXPENSE && r.next_day() == Some(tomorrow))
        .map(|r| Reminder {
            bill: r.id.clone(),
            key: format!("{}:{}", r.id, dates::key(tomorrow)),
            title: fill(
                "nt_bill_title",
                &[&r.title, &money::format(r.cents, style, false)],
            ),
            text: fill(
                "nt_bill_text",
                &[&book.account_name(&r.account), &dates::short_day(tomorrow)],
            ),
        })
        .collect()
}

/// "3 bills due tomorrow", when several are.
pub fn group_title(n: usize) -> String {
    crate::words::count("nt_bills_group", i64::try_from(n).unwrap_or(0))
}

/// Bills and pay grouped (S9): Going out, Coming in, Moving between accounts; a heading with nothing under it is
/// left out. Each list is by next day.
pub fn grouped(book: &Book) -> Vec<(String, Vec<&Recurring>)> {
    let mut out = Vec::new();
    for (kind, head) in [
        (EXPENSE, "bp_going_out"),
        (INCOME, "bp_coming_in"),
        (TRANSFER, "bp_moving"),
    ] {
        let mut l: Vec<&Recurring> = book.recurring.iter().filter(|r| r.kind == kind).collect();
        l.sort_by(|a, b| a.next.cmp(&b.next).then(a.title.cmp(&b.title)));
        if !l.is_empty() {
            out.push((w(head), l));
        }
    }
    out
}

/// A bill's line: "Every month · next Mon 22 Dec · Bills" (a transfer: "… · Bills → Savings").
pub fn line(book: &Book, r: &Recurring) -> String {
    let next = r.next_day().map(dates::short_day).unwrap_or_default();
    let place = if r.kind == TRANSFER {
        format!(
            "{} → {}",
            book.account_name(&r.account),
            book.account_name(&r.to_account)
        )
    } else {
        book.account_name(&r.account)
    };
    format!(
        "{} · {} · {}",
        repeat::words(&r.repeat),
        fill("bp_next", &[&next]),
        place
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::Account;

    fn d(s: &str) -> Date {
        dates::parse(s).unwrap()
    }

    fn bill(id: &str, auto: bool, next: &str) -> Recurring {
        Recurring {
            id: id.into(),
            title: "Internet".into(),
            kind: EXPENSE.into(),
            cents: 13500,
            account: "bills".into(),
            to_account: String::new(),
            category: String::new(),
            repeat: repeat::MONTHLY.into(),
            next: next.into(),
            day_of_month: 4,
            auto,
            note: String::new(),
            updated: 0,
            extra: Default::default(),
            meta: Default::default(),
        }
    }

    // DataTest.recurringBillsPostOnceEach
    #[test]
    fn bills_put_down_once_each() {
        let mut b = Book::default();
        b.recurring.push(bill("r1", true, "2026-10-04"));
        assert_eq!(put_down_due(&mut b, d("2026-12-06"), 1), 3);
        assert_eq!(b.recurring[0].next, "2027-01-04");
        assert_eq!(put_down_due(&mut b, d("2026-12-06"), 1), 0);
        assert_eq!(b.txns.len(), 3);
        assert_eq!(b.txns[0].id, "r_r1_2026-10-04");
        assert_eq!(b.txns[0].note, "Internet");
        let mut other = Book::default();
        other.recurring.push(bill("r1", true, "2026-10-04"));
        put_down_due(&mut other, d("2026-12-06"), 2);
        let ids = |x: &Book| x.txns.iter().map(|t| t.id.clone()).collect::<Vec<_>>();
        assert_eq!(ids(&b), ids(&other));
    }

    // DataTest.reminderOnlyBillsAreNotPosted
    #[test]
    fn reminder_only_bills_are_not_put_down() {
        let mut b = Book::default();
        b.recurring.push(bill("r1", false, "2026-11-01"));
        assert_eq!(put_down_due(&mut b, d("2026-12-06"), 0), 0);
    }

    #[test]
    fn mark_paid_and_the_evening_before() {
        let mut b = Book::default();
        b.accounts.push(Account::new("bills", "Bills", 0, 0));
        let mut phone = bill("r_phone", false, "2026-12-22");
        phone.title = "Phone".into();
        phone.cents = 6500;
        phone.day_of_month = 22;
        b.recurring.push(phone);
        b.recurring.push(bill("r2", true, "2026-12-22"));
        let r = reminders(&b, d("2026-12-22"), &Style::default());
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].title, "Phone, $65.00 tomorrow");
        assert_eq!(r[0].text, "From Bills. Due Tue 22 Dec.");
        assert_eq!(r[0].key, "r_phone:2026-12-22");
        assert_eq!(group_title(3), "3 bills due tomorrow");
        let t = mark_paid(&mut b, "r_phone", 5).unwrap();
        assert_eq!(
            (t.id.as_str(), t.date.as_str()),
            ("r_phone_2026-12-22", "2026-12-22")
        );
        assert_eq!(b.recurring[0].next, "2027-01-22");
        assert!(mark_paid(&mut b, "nope", 5).is_none());
    }

    #[test]
    fn grouped_and_lines() {
        let mut b = Book::default();
        b.accounts.push(Account::new("bills", "Bills", 0, 0));
        b.accounts.push(Account::new("savings", "Savings", 0, 0));
        let mut t = bill("r3", false, "2026-12-22");
        t.kind = TRANSFER.into();
        t.to_account = "savings".into();
        b.recurring.push(t);
        b.recurring.push(bill("r1", false, "2026-12-22"));
        let g = grouped(&b);
        assert_eq!(
            g.iter().map(|x| x.0.as_str()).collect::<Vec<_>>(),
            vec!["Going out", "Moving between accounts"]
        );
        assert_eq!(
            line(&b, &b.recurring[1]),
            "Every month · next Tue 22 Dec · Bills"
        );
        assert_eq!(
            line(&b, &b.recurring[0]),
            "Every month · next Tue 22 Dec · Bills → Savings"
        );
    }
}
