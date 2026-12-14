//! Bill reminders (S1, handover §5.13): the evening before (at Settings › Notifications' time, 6:00 pm to start) a
//! bill that doesn't put itself down is due, one notification per bill, "Phone, $65.00 tomorrow" · "From Bills. Due
//! Tue 22 Dec." with **Mark paid** (puts the entry down on the due day, moves the bill on, says "Phone marked paid")
//! and **Open**. Each is given once (`<bill id>:<due day>` kept with the app's state). The check runs hourly in the
//! background and whenever the app opens; bills that put themselves down never remind.

use budget::bills;
use budget::money::Style;

use crate::keep::{Kept, Problem};
use crate::phone::{minutes, today, Phone};
use crate::{fill, w};

/// The channel for bill reminders.
pub const CHANNEL: &str = "budget_bills";
/// Where Open takes the app.
pub const OPEN_BILLS: &str = "bills";
/// The Mark paid button's action, before the bill's id.
pub const PAID: &str = "paid:";

/// A notification to show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    /// Its number (the same bill shows in the same place).
    pub id: i32,
    /// Its channel.
    pub channel: String,
    /// "Phone, $65.00 tomorrow".
    pub title: String,
    /// "From Bills. Due Tue 22 Dec."
    pub text: String,
    /// Buttons that come back to the app without opening it: (action, words).
    pub actions: Vec<(String, String)>,
    /// Buttons that open the app at a place: (words, place).
    pub opens: Vec<(String, String)>,
    /// Where a tap opens the app.
    pub tap: String,
}

/// A bill's notification number: the same for a bill every time.
pub fn number(bill: &str) -> i32 {
    let mut h: u32 = 2166136261;
    for b in bill.bytes() {
        h = (h ^ u32::from(b)).wrapping_mul(16777619);
    }
    i32::try_from(h & 0x3FFF_FFFF).unwrap_or(1) + 1000
}

/// Runs the check: shows what's due tomorrow once it's past the reminder time, and remembers it. Returns what was
/// shown.
pub fn check(k: &mut Kept, phone: &dyn Phone, style: &Style) -> Result<Vec<Notice>, Problem> {
    let s = &k.state.settings;
    if !s.bill_reminders || minutes(phone) < s.remind_at {
        return Ok(Vec::new());
    }
    let tomorrow = budget::dates::add_days(today(phone), 1);
    let due: Vec<bills::Reminder> = bills::reminders(&k.book, tomorrow, style)
        .into_iter()
        .filter(|r| !k.state.told.contains(&r.key))
        .collect();
    if due.is_empty() {
        return Ok(Vec::new());
    }
    let allowed = phone.notifications_allowed();
    let mut shown = Vec::new();
    for r in &due {
        let n = Notice {
            id: number(&r.bill),
            channel: CHANNEL.into(),
            title: r.title.clone(),
            text: r.text.clone(),
            actions: vec![(format!("{PAID}{}", r.bill), w("nt_mark_paid"))],
            opens: vec![(w("nt_open"), OPEN_BILLS.into())],
            tap: OPEN_BILLS.into(),
        };
        if allowed {
            phone.show(&n);
        }
        k.state.told.insert(r.key.clone());
        shown.push(n);
    }
    // keys for days gone are let go
    let today_key = budget::dates::key(today(phone));
    k.state.told.retain(|key| {
        key.rsplit(':')
            .next()
            .is_some_and(|d| d >= today_key.as_str())
    });
    k.save_state()?;
    phone.log(&format!("reminders: {} given", shown.len()));
    Ok(shown)
}

/// A notification button that works without opening the app (`paid:<bill id>`): the words to show briefly
/// ("Phone marked paid"), or None.
pub fn button(k: &mut Kept, phone: &dyn Phone, action: &str) -> Result<Option<String>, Problem> {
    let Some(bill) = action.strip_prefix(PAID) else {
        return Ok(None);
    };
    phone.hide(number(bill));
    Ok(crate::act::mark_paid(k, bill, phone)?.map(|t| fill("nt_marked_paid", &[&t])))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;
    use budget::record::{Recurring, EXPENSE};

    fn bill(id: &str, title: &str, auto: bool) -> Recurring {
        Recurring {
            id: id.into(),
            title: title.into(),
            kind: EXPENSE.into(),
            cents: 6500,
            account: "a_bills".into(),
            to_account: String::new(),
            category: String::new(),
            repeat: "monthly".into(),
            next: "2026-12-22".into(),
            day_of_month: 22,
            auto,
            note: String::new(),
            updated: 0,
            extra: Default::default(),
            meta: Default::default(),
        }
    }

    #[test]
    fn the_evening_before_once_then_mark_paid() {
        let d = tempfile::tempdir().unwrap();
        let mut k = Kept::open(d.path()).unwrap();
        // 21 Dec 2026, 5 pm in Brisbane (07:00 UTC)
        let f = Fake::new(1_797_836_400_000, None);
        k.book.accounts.push(budget::record::Account::new(
            "a_bills", "Bills", 0x3F5BA9, 0,
        ));
        k.book.recurring.push(bill("r1", "Phone", false));
        k.book.recurring.push(bill("r2", "Rent", true));
        k.commit(0).unwrap();
        let style = Style::default();
        assert!(check(&mut k, &f, &style).unwrap().is_empty(), "before 6 pm");
        f.now.set(f.now.get() + 3_600_000);
        let shown = check(&mut k, &f, &style).unwrap();
        assert_eq!(shown.len(), 1, "a bill that puts itself down never reminds");
        assert_eq!(shown[0].title, "Phone, $65.00 tomorrow");
        assert_eq!(shown[0].text, "From Bills. Due Tue 22 Dec.");
        assert_eq!(f.shown.borrow().len(), 1);
        assert!(check(&mut k, &f, &style).unwrap().is_empty(), "once");
        let said = button(&mut k, &f, &shown[0].actions[0].0).unwrap();
        assert_eq!(said.as_deref(), Some("Phone marked paid"));
        assert_eq!(k.book.txns.len(), 1);
        assert_eq!(k.book.txns[0].date, "2026-12-22");
        k.state.settings.bill_reminders = false;
        assert!(check(&mut k, &f, &style).unwrap().is_empty());
    }
}
