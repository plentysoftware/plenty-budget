//! The changes people make (handover §5, §9.4): entries, accounts, categories, plan lines, bills and goals saved;
//! entries, bills and goals moved to the bin ("Moved to the bin · Undo", the bin explained once on the first delete)
//! and brought back whole; accounts and categories removed and used again (never binned, as 0.2.1); changing several
//! entries at once with Undo (S7); first open's accounts and categories (C1); the bills that put themselves down, on
//! open and in the background, and Mark paid (S1). Each change is kept straight away, a sync is asked for and the
//! widget is drawn again.

use budget::bills;
use budget::record::{Account, Category, Goal, Plan, Record, Recurring, Txn};
use budget::select::{self, Done};
use budget::store;
use budget::sync::{server_id, COLLECTION};

use crate::keep::{Kept, Problem};
use crate::phone::{ids, jobs, today, Phone};

/// After any change: Plenty Connect told soon, the widget drawn again.
pub fn changed(phone: &dyn Phone) {
    phone.run_job(jobs::SYNC, true);
    crate::widgets::changed(phone);
}

fn done(k: &mut Kept, phone: &dyn Phone) -> Result<(), Problem> {
    k.commit(phone.now())?;
    changed(phone);
    Ok(())
}

/// On open (and from the background job): the bills that put themselves down and came due. Gives how many
/// entries were made.
pub fn on_open(k: &mut Kept, phone: &dyn Phone) -> Result<usize, Problem> {
    let now = phone.now();
    let made = bills::put_down_due(&mut k.book, today(phone), now);
    if made > 0 {
        k.commit(now)?;
        phone.log(&format!("bills: {made} put down"));
        changed(phone);
    }
    Ok(made)
}

/// Saves an entry (new or changed).
pub fn save_txn(k: &mut Kept, mut t: Txn, phone: &dyn Phone) -> Result<(), Problem> {
    t.updated = phone.now();
    store::put(&mut k.book.txns, t, true);
    done(k, phone)
}

/// Saves several new entries (a statement brought in).
pub fn add_txns(k: &mut Kept, list: Vec<Txn>, phone: &dyn Phone) -> Result<(), Problem> {
    for mut t in list {
        t.updated = phone.now();
        store::put(&mut k.book.txns, t, true);
    }
    done(k, phone)
}

/// Saves an account (new or changed). A new one goes last.
pub fn save_account(k: &mut Kept, mut a: Account, phone: &dyn Phone) -> Result<(), Problem> {
    if store::get(&k.book.accounts, &a.id).is_none() {
        a.order = k
            .book
            .accounts
            .iter()
            .map(|x| x.order + 1)
            .max()
            .unwrap_or(0);
    }
    a.updated = phone.now();
    store::put(&mut k.book.accounts, a, true);
    done(k, phone)
}

/// Removes an account (or, `back`, uses it again): past entries keep its name.
pub fn remove_account(
    k: &mut Kept,
    id: &str,
    back: bool,
    phone: &dyn Phone,
) -> Result<(), Problem> {
    if let Some(mut a) = store::get(&k.book.accounts, id).cloned() {
        a.archived = !back;
        save_account(k, a, phone)?;
    }
    Ok(())
}

/// Saves a category (new or changed). A new one goes last.
pub fn save_category(k: &mut Kept, mut c: Category, phone: &dyn Phone) -> Result<(), Problem> {
    if store::get(&k.book.categories, &c.id).is_none() {
        c.order = k
            .book
            .categories
            .iter()
            .map(|x| x.order + 1)
            .max()
            .unwrap_or(0);
    }
    c.updated = phone.now();
    store::put(&mut k.book.categories, c, true);
    done(k, phone)
}

/// Removes a category: past entries keep its name.
pub fn remove_category(k: &mut Kept, id: &str, phone: &dyn Phone) -> Result<(), Problem> {
    if let Some(mut c) = store::get(&k.book.categories, id).cloned() {
        c.archived = true;
        save_category(k, c, phone)?;
    }
    Ok(())
}

/// The plan line for `period` (its key), `account` ("" for money in) and `category`, if there is one.
pub fn plan_line<'a>(k: &'a Kept, period: &str, account: &str, category: &str) -> Option<&'a Plan> {
    k.book
        .plans
        .iter()
        .find(|p| p.period == period && p.account == account && p.category == category)
}

/// Sets a plan line's Plan (made when there isn't one).
pub fn set_plan(
    k: &mut Kept,
    period: &str,
    account: &str,
    category: &str,
    cents: i64,
    phone: &dyn Phone,
) -> Result<(), Problem> {
    let now = phone.now();
    let p = match plan_line(k, period, account, category).cloned() {
        Some(mut p) => {
            p.cents = cents;
            p.updated = now;
            p
        }
        None => Plan::new(&ids(phone).next("p"), period, account, category, cents, now),
    };
    store::put(&mut k.book.plans, p, true);
    done(k, phone)
}

/// Sets a plan line's typed Spent (Budget sheet or Both).
pub fn set_spent(
    k: &mut Kept,
    period: &str,
    account: &str,
    category: &str,
    cents: i64,
    phone: &dyn Phone,
) -> Result<(), Problem> {
    let now = phone.now();
    let mut p = match plan_line(k, period, account, category).cloned() {
        Some(p) => p,
        None => Plan::new(&ids(phone).next("p"), period, account, category, 0, now),
    };
    p.typed_spent = Some(cents);
    p.updated = now;
    store::put(&mut k.book.plans, p, true);
    done(k, phone)
}

/// Saves a bill or pay (new or changed).
pub fn save_bill(k: &mut Kept, mut r: Recurring, phone: &dyn Phone) -> Result<(), Problem> {
    r.updated = phone.now();
    store::put(&mut k.book.recurring, r, true);
    done(k, phone)
}

/// Saves a goal (new or changed).
pub fn save_goal(k: &mut Kept, mut g: Goal, phone: &dyn Phone) -> Result<(), Problem> {
    g.updated = phone.now();
    store::put(&mut k.book.goals, g, true);
    done(k, phone)
}

/// Mark paid (S1): the bill's entry put down on its due day and the bill moved on. Gives the bill's title.
pub fn mark_paid(k: &mut Kept, bill: &str, phone: &dyn Phone) -> Result<Option<String>, Problem> {
    let title = store::get(&k.book.recurring, bill).map(|r| r.title.clone());
    if bills::mark_paid(&mut k.book, bill, phone.now()).is_none() {
        return Ok(None);
    }
    done(k, phone)?;
    Ok(title)
}

/// First open's accounts (C1) and the starting categories (§9.6), made once.
pub fn set_up(
    k: &mut Kept,
    accounts: Vec<Account>,
    tracking: &str,
    phone: &dyn Phone,
) -> Result<(), Problem> {
    let now = phone.now();
    if k.book.accounts.is_empty() {
        for a in &accounts {
            store::put(&mut k.book.accounts, a.clone(), true);
        }
        if k.book.categories.is_empty() {
            for c in budget::starter::categories(&accounts, now) {
                store::put(&mut k.book.categories, c, true);
            }
        }
    }
    if budget::ledger::TRACKING.contains(&tracking) {
        k.state.settings.tracking = tracking.into();
    }
    k.state.settings.welcomed = true;
    done(k, phone)
}

/// What a delete did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Moved {
    /// The message: "Moved to the bin" or "2 moved to the bin" (with Undo).
    pub message: String,
    /// The first delete: explain the bin once, in a Plenty dialog, instead of the message.
    pub explain: bool,
    /// The server ids moved, for Undo.
    pub ids: Vec<String>,
}

/// Moves entries (`txn`), bills (`bill`) or goals (`goal`) to the bin: kept there 30 days, told to Plenty Connect.
pub fn to_bin(
    k: &mut Kept,
    kind: &str,
    ids: &[String],
    phone: &dyn Phone,
) -> Result<Moved, Problem> {
    let now = phone.now();
    let mut moved = Vec::new();
    for id in ids {
        let gone = match kind {
            Txn::KIND => k.book.remove_txn(id, now).is_some(),
            Recurring::KIND => k.book.remove_recurring(id, now).is_some(),
            Goal::KIND => k.book.remove_goal(id, now).is_some(),
            _ => false,
        };
        if gone {
            let sid = server_id(kind, id);
            k.store.delete(COLLECTION, &sid, now)?;
            moved.push(sid);
        }
    }
    let explain = !moved.is_empty() && !k.state.bin_explained;
    if explain {
        k.state.bin_explained = true;
    }
    k.save_state()?;
    if !moved.is_empty() {
        changed(phone);
    }
    let message = if moved.len() == 1 {
        budget::words::w("bd_moved_to_bin")
    } else {
        budget::select::moved_to_bin(moved.len())
    };
    Ok(Moved {
        message,
        explain,
        ids: moved,
    })
}

/// Undo, or Bring it back from the Recycle bin: each comes back whole and is sent again; its delete note goes.
pub fn bring_back(k: &mut Kept, sids: &[String], phone: &dyn Phone) -> Result<(), Problem> {
    for sid in sids {
        k.store.put_back(COLLECTION, sid)?;
        if let Some((_, id)) = budget::sync::split_id(sid) {
            k.book.tombs.retain(|t| t.id != id);
        }
    }
    k.save_state()?;
    k.reload();
    // marked to send again: Plenty Connect was told it was gone
    for sid in sids {
        if let Some((kind, id)) = budget::sync::split_id(sid) {
            match kind {
                Txn::KIND => resend(&mut k.book.txns, id),
                Recurring::KIND => resend(&mut k.book.recurring, id),
                Goal::KIND => resend(&mut k.book.goals, id),
                _ => {}
            }
        }
    }
    done(k, phone)
}

fn resend<R: Record>(list: &mut [R], id: &str) {
    if let Some(r) = list.iter_mut().find(|r| r.id() == id) {
        r.meta_mut().dirty = true;
    }
}

/// Change category for the selected entries (a receipt's row brings its whole group). Undo puts them back.
pub fn change_category(
    k: &mut Kept,
    ids: &[String],
    category: &str,
    phone: &dyn Phone,
) -> Result<Done, Problem> {
    let all = select::with_groups(&k.book, ids);
    let d = select::change_category(&mut k.book, &all, category, phone.now());
    done(k, phone)?;
    Ok(d)
}

/// Move to another account for the selected entries.
pub fn move_account(
    k: &mut Kept,
    ids: &[String],
    account: &str,
    phone: &dyn Phone,
) -> Result<Done, Problem> {
    let all = select::with_groups(&k.book, ids);
    let d = select::move_account(&mut k.book, &all, account, phone.now());
    done(k, phone)?;
    Ok(d)
}

/// Undo for Change category and Move to another account.
pub fn undo_changes(k: &mut Kept, before: Vec<Txn>, phone: &dyn Phone) -> Result<(), Problem> {
    select::undo(&mut k.book, before);
    done(k, phone)
}

/// Brings back the settings Reset all settings gave up (nothing in the budget changes).
pub fn reset_settings(k: &mut Kept) -> Result<(), Problem> {
    let keep = k.state.settings.clone();
    k.state.settings = budget::settings::Settings {
        welcomed: keep.welcomed,
        tab: keep.tab,
        ..budget::settings::Settings::default()
    };
    k.state.shared = plenty_ui::shared::Shared::default();
    k.save_state()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;
    use budget::record::{Txn, EXPENSE};

    fn kept() -> (tempfile::TempDir, Kept) {
        let d = tempfile::tempdir().unwrap();
        let k = Kept::open(d.path()).unwrap();
        (d, k)
    }

    #[test]
    fn delete_explains_once_then_undo_brings_it_back() {
        let (_d, mut k) = kept();
        let phone = Fake::new(1_765_000_000_000, None);
        for id in ["t1", "t2", "t3"] {
            let mut t = Txn::new(id, EXPENSE, 100, "a", "2026-12-01", 0);
            t.meta.remote = format!("txn.{id}");
            save_txn(&mut k, t, &phone).unwrap();
        }
        let m = to_bin(&mut k, "txn", &["t1".into()], &phone).unwrap();
        assert!(m.explain);
        assert_eq!(m.message, "Moved to the bin");
        let m2 = to_bin(&mut k, "txn", &["t2".into(), "t3".into()], &phone).unwrap();
        assert!(!m2.explain);
        assert_eq!(m2.message, "2 moved to the bin");
        assert_eq!(k.book.tombs.len(), 3);
        k.reload();
        assert!(k.book.txns.is_empty());
        assert_eq!(k.store.bin(COLLECTION).unwrap().len(), 3);
        assert_eq!(k.bin_rows().len(), 3);
        bring_back(&mut k, &m2.ids, &phone).unwrap();
        assert_eq!(k.book.txns.len(), 2);
        assert!(k.book.txns.iter().all(|t| t.meta.dirty));
        assert_eq!(k.book.tombs.len(), 1);
        assert!(phone.jobs.borrow().iter().any(|j| j == jobs::SYNC));
    }

    #[test]
    fn bills_put_themselves_down_on_open_and_mark_paid() {
        let (_d, mut k) = kept();
        // 6 Dec 2026, 9 am in Brisbane
        let phone = Fake::new(1_796_511_600_000, None);
        let mut bill = Recurring {
            id: "r1".into(),
            title: "Internet".into(),
            kind: EXPENSE.into(),
            cents: 13500,
            account: "bills".into(),
            to_account: String::new(),
            category: String::new(),
            repeat: "monthly".into(),
            next: "2026-10-04".into(),
            day_of_month: 4,
            auto: true,
            note: String::new(),
            updated: 0,
            extra: Default::default(),
            meta: Default::default(),
        };
        save_bill(&mut k, bill.clone(), &phone).unwrap();
        assert_eq!(on_open(&mut k, &phone).unwrap(), 3);
        k.reload();
        assert_eq!(k.book.txns.len(), 3);
        assert_eq!(k.book.recurring[0].next, "2027-01-04");
        assert_eq!(on_open(&mut k, &phone).unwrap(), 0);
        assert!(phone.widgets.get() >= 1);
        bill.id = "r2".into();
        bill.title = "Phone".into();
        bill.auto = false;
        bill.next = "2026-12-22".into();
        bill.day_of_month = 22;
        save_bill(&mut k, bill, &phone).unwrap();
        assert_eq!(
            mark_paid(&mut k, "r2", &phone).unwrap().as_deref(),
            Some("Phone")
        );
        k.reload();
        assert_eq!(k.book.txns.len(), 4);
        assert_eq!(
            store::get(&k.book.recurring, "r2").unwrap().next,
            "2027-01-22"
        );
    }

    #[test]
    fn plans_accounts_and_several_at_once() {
        let (_d, mut k) = kept();
        let phone = Fake::new(1_796_511_600_000, None);
        let list = budget::starter::accounts(&budget::starter::choices(), 1).unwrap();
        set_up(&mut k, list, "sheet", &phone).unwrap();
        assert_eq!(k.book.accounts.len(), 3);
        assert!(!k.book.categories.is_empty());
        assert!(k.state.settings.welcomed);
        assert_eq!(k.state.settings.tracking, "sheet");
        set_plan(
            &mut k,
            "2026-12-01",
            "a_spending",
            "c_groceries",
            50000,
            &phone,
        )
        .unwrap();
        set_plan(
            &mut k,
            "2026-12-01",
            "a_spending",
            "c_groceries",
            60000,
            &phone,
        )
        .unwrap();
        set_spent(
            &mut k,
            "2026-12-01",
            "a_spending",
            "c_groceries",
            1200,
            &phone,
        )
        .unwrap();
        k.reload();
        assert_eq!(k.book.plans.len(), 1);
        assert_eq!(k.book.plans[0].cents, 60000);
        assert_eq!(k.book.plans[0].typed_spent, Some(1200));
        remove_account(&mut k, "a_savings", false, &phone).unwrap();
        assert!(store::get(&k.book.accounts, "a_savings").unwrap().archived);
        for id in ["t1", "t2"] {
            let t = Txn::new(id, EXPENSE, 100, "a_spending", "2026-12-01", 0);
            save_txn(&mut k, t, &phone).unwrap();
        }
        let d = move_account(&mut k, &["t1".into(), "t2".into()], "a_bills", &phone).unwrap();
        assert_eq!(d.message, "Moved 2");
        assert!(k.book.txns.iter().all(|t| t.account == "a_bills"));
        undo_changes(&mut k, d.before, &phone).unwrap();
        k.reload();
        assert!(k.book.txns.iter().all(|t| t.account == "a_spending"));
    }
}
