//! The changes people make (handover §5, §9.4): an entry, bill or goal saved; entries, bills and goals moved to the
//! bin ("Moved to the bin · Undo", the bin explained once on the first delete) and brought back whole; the bills
//! that put themselves down, on open and in the background. Each change is kept straight away and a sync is asked
//! for; the widget is drawn again.

use budget::bills;
use budget::record::{Goal, Record, Recurring, Txn};
use budget::store;
use budget::sync::{server_id, COLLECTION};

use crate::keep::{Kept, Problem};
use crate::phone::{jobs, today, Phone};

fn changed(phone: &dyn Phone) {
    phone.run_job(jobs::SYNC, true);
    phone.widgets_changed();
}

/// On open (and from the background job): the bills that put themselves down and came due. Gives how many
/// entries were made.
pub fn on_open(k: &mut Kept, phone: &dyn Phone) -> Result<usize, Problem> {
    let now = phone.now();
    let made = bills::put_down_due(&mut k.book, today(phone), now);
    if made > 0 {
        for r in k.book.recurring.iter().filter(|r| r.updated == now) {
            k.save(r, now)?;
        }
        for t in k
            .book
            .txns
            .iter()
            .filter(|t| t.updated == now && t.meta.dirty)
        {
            k.save(t, now)?;
        }
        phone.log(&format!("bills: {made} put down"));
        changed(phone);
    }
    Ok(made)
}

/// Saves an entry (new or changed).
pub fn save_txn(k: &mut Kept, mut t: Txn, phone: &dyn Phone) -> Result<(), Problem> {
    t.updated = phone.now();
    store::put(&mut k.book.txns, t.clone(), true);
    if let Some(x) = store::get(&k.book.txns, &t.id) {
        k.save(x, t.updated)?;
    }
    changed(phone);
    Ok(())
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
    let now = phone.now();
    for sid in sids {
        if let Some((kind, id)) = budget::sync::split_id(sid) {
            match kind {
                Txn::KIND => resend(k, |b| &mut b.txns, id, now)?,
                Recurring::KIND => resend(k, |b| &mut b.recurring, id, now)?,
                Goal::KIND => resend(k, |b| &mut b.goals, id, now)?,
                _ => {}
            }
        }
    }
    changed(phone);
    Ok(())
}

fn resend<R: Record>(
    k: &mut Kept,
    list: impl Fn(&mut budget::store::Book) -> &mut Vec<R>,
    id: &str,
    now: i64,
) -> Result<(), Problem> {
    let r = list(&mut k.book)
        .iter_mut()
        .find(|r| r.id() == id)
        .map(|r| {
            r.meta_mut().dirty = true;
            r.clone()
        });
    if let Some(r) = r {
        k.save(&r, now)?;
    }
    Ok(())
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
        bring_back(&mut k, &m2.ids, &phone).unwrap();
        assert_eq!(k.book.txns.len(), 2);
        assert!(k.book.txns.iter().all(|t| t.meta.dirty));
        assert_eq!(k.book.tombs.len(), 1);
        assert!(phone.jobs.borrow().iter().any(|j| j == jobs::SYNC));
    }

    #[test]
    fn bills_put_themselves_down_on_open() {
        let (_d, mut k) = kept();
        // 6 Dec 2026, 9 am in Brisbane
        let phone = Fake::new(1_796_511_600_000, None);
        let bill = Recurring {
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
        k.book.recurring.push(bill.clone());
        k.save(&bill, 0).unwrap();
        assert_eq!(on_open(&mut k, &phone).unwrap(), 3);
        k.reload();
        assert_eq!(k.book.txns.len(), 3);
        assert_eq!(k.book.recurring[0].next, "2027-01-04");
        assert_eq!(on_open(&mut k, &phone).unwrap(), 0);
        assert!(phone.widgets.get() >= 1);
    }
}
