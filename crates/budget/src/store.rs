//! Everything Budget keeps, in one place (`Book`): the seven kinds of record and the deletions still to tell
//! Plenty Connect about. The app logic keeps a `Book` in Plenty Core's store; the rules here are 0.2.1's `Data` and
//! `Table`: a change here is marked to send, a record from elsewhere isn't, a deleted record the server knew leaves a
//! note to send, a deleted receipt's photos go unless another receipt names them.

use crate::record::{Account, Category, Goal, Plan, Receipt, Record, Recurring, Tomb, Txn};

/// Everything Budget keeps.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Book {
    /// Accounts.
    pub accounts: Vec<Account>,
    /// Categories.
    pub categories: Vec<Category>,
    /// Entries.
    pub txns: Vec<Txn>,
    /// Plan lines.
    pub plans: Vec<Plan>,
    /// Bills, pay and regular transfers.
    pub recurring: Vec<Recurring>,
    /// Savings goals.
    pub goals: Vec<Goal>,
    /// Receipts.
    pub receipts: Vec<Receipt>,
    /// Deletions Plenty Connect hasn't heard about yet.
    pub tombs: Vec<Tomb>,
}

/// Adds or replaces `r` by its id. With `changed`, it's marked to send to Plenty Connect.
pub fn put<R: Record>(list: &mut Vec<R>, mut r: R, changed: bool) {
    if changed {
        r.meta_mut().dirty = true;
    }
    match list.iter_mut().find(|x| x.id() == r.id()) {
        Some(slot) => *slot = r,
        None => list.push(r),
    }
}

/// The record with `id`.
pub fn get<'a, R: Record>(list: &'a [R], id: &str) -> Option<&'a R> {
    list.iter().find(|r| r.id() == id)
}

/// Takes `id` out without telling anyone (a deletion that came from the server).
pub fn remove_quiet<R: Record>(list: &mut Vec<R>, id: &str) -> Option<R> {
    let at = list.iter().position(|r| r.id() == id)?;
    Some(list.remove(at))
}

/// What's waiting to go to Plenty Connect: changed here and not this phone's own.
pub fn dirty<R: Record>(list: &[R]) -> Vec<&R> {
    list.iter()
        .filter(|r| r.meta().dirty && !r.meta().phone_only)
        .collect()
}

impl Book {
    /// Accounts in use, in order.
    pub fn active_accounts(&self) -> Vec<&Account> {
        let mut a: Vec<&Account> = self.accounts.iter().filter(|a| !a.archived).collect();
        a.sort_by_key(|a| a.order);
        a
    }

    /// Categories in use of a kind (`spend` or `income`), in order.
    pub fn active_categories(&self, kind: &str) -> Vec<&Category> {
        let mut c: Vec<&Category> = self
            .categories
            .iter()
            .filter(|c| !c.archived && c.kind == kind)
            .collect();
        c.sort_by_key(|c| c.order);
        c
    }

    /// An account's name ("" when it's gone).
    pub fn account_name(&self, id: &str) -> String {
        get(&self.accounts, id)
            .map(|a| a.name.clone())
            .unwrap_or_default()
    }

    /// Each category's place, for the sheet's order.
    pub fn category_order(&self) -> std::collections::HashMap<String, i64> {
        self.categories
            .iter()
            .map(|c| (c.id.clone(), c.order))
            .collect()
    }

    fn tomb<R: Record>(&mut self, gone: &R, now_ms: i64) {
        if gone.meta().remote.is_empty() {
            return;
        }
        self.tombs.retain(|t| t.id != gone.id());
        self.tombs.push(Tomb {
            id: gone.id().to_string(),
            kind: R::KIND.to_string(),
            rev: gone.meta().rev,
            updated: now_ms,
        });
    }

    /// Deletes an entry here (a note goes to Plenty Connect if it knew it).
    pub fn remove_txn(&mut self, id: &str, now_ms: i64) -> Option<Txn> {
        let gone = remove_quiet(&mut self.txns, id)?;
        self.tomb(&gone, now_ms);
        Some(gone)
    }

    /// Deletes a bill here.
    pub fn remove_recurring(&mut self, id: &str, now_ms: i64) -> Option<Recurring> {
        let gone = remove_quiet(&mut self.recurring, id)?;
        self.tomb(&gone, now_ms);
        Some(gone)
    }

    /// Deletes a goal here.
    pub fn remove_goal(&mut self, id: &str, now_ms: i64) -> Option<Goal> {
        let gone = remove_quiet(&mut self.goals, id)?;
        self.tomb(&gone, now_ms);
        Some(gone)
    }

    /// Deletes a plan line here.
    pub fn remove_plan(&mut self, id: &str, now_ms: i64) -> Option<Plan> {
        let gone = remove_quiet(&mut self.plans, id)?;
        self.tomb(&gone, now_ms);
        Some(gone)
    }

    /// Deletes an account here (the app removes, never deletes; this is for another device's deletion).
    pub fn remove_account(&mut self, id: &str, now_ms: i64) -> Option<Account> {
        let gone = remove_quiet(&mut self.accounts, id)?;
        self.tomb(&gone, now_ms);
        Some(gone)
    }

    /// Deletes a category here.
    pub fn remove_category(&mut self, id: &str, now_ms: i64) -> Option<Category> {
        let gone = remove_quiet(&mut self.categories, id)?;
        self.tomb(&gone, now_ms);
        Some(gone)
    }

    /// Deletes a receipt, and gives back the photos nothing else names any more (to throw away).
    pub fn remove_receipt(&mut self, id: &str, now_ms: i64) -> (Option<Receipt>, Vec<String>) {
        let Some(gone) = remove_quiet(&mut self.receipts, id) else {
            return (None, Vec::new());
        };
        self.tomb(&gone, now_ms);
        let others: std::collections::HashSet<&str> = self
            .receipts
            .iter()
            .flat_map(|r| r.files.iter().map(|f| f.hash.as_str()))
            .collect();
        let loose = gone
            .files
            .iter()
            .filter(|f| !others.contains(f.hash.as_str()))
            .map(|f| f.hash.clone())
            .collect();
        (Some(gone), loose)
    }

    /// Every photo a receipt names (the rest can be thrown away).
    pub fn named_photos(&self) -> std::collections::HashSet<String> {
        self.receipts
            .iter()
            .flat_map(|r| r.files.iter().map(|f| f.hash.clone()))
            .collect()
    }

    /// Anything changed here that Plenty Connect hasn't been sent.
    pub fn has_unsent(&self) -> bool {
        !dirty(&self.accounts).is_empty()
            || !dirty(&self.categories).is_empty()
            || !dirty(&self.txns).is_empty()
            || !dirty(&self.plans).is_empty()
            || !dirty(&self.recurring).is_empty()
            || !dirty(&self.goals).is_empty()
            || !dirty(&self.receipts).is_empty()
            || !self.tombs.is_empty()
    }

    /// Left the server: every record counts as new for the next one, and the deletions are forgotten.
    pub fn forget_server(&mut self) {
        fn redo<R: Record>(l: &mut [R]) {
            for r in l {
                *r.meta_mut() = crate::record::Meta::default();
            }
        }
        redo(&mut self.accounts);
        redo(&mut self.categories);
        redo(&mut self.txns);
        redo(&mut self.plans);
        redo(&mut self.recurring);
        redo(&mut self.goals);
        redo(&mut self.receipts);
        self.tombs.clear();
    }

    /// How many records it holds.
    pub fn count(&self) -> usize {
        self.accounts.len()
            + self.categories.len()
            + self.txns.len()
            + self.plans.len()
            + self.recurring.len()
            + self.goals.len()
            + self.receipts.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::{Meta, PhotoRef, EXPENSE};

    fn t(id: &str, cents: i64) -> Txn {
        Txn::new(id, EXPENSE, cents, "x", "2026-12-01", 0)
    }

    // DataTest.replacesAndRemoves
    #[test]
    fn replaces_and_removes() {
        let mut b = Book::default();
        put(&mut b.txns, t("t1", 100), true);
        put(&mut b.txns, t("t1", 200), true);
        assert_eq!(b.txns.len(), 1);
        assert_eq!(get(&b.txns, "t1").unwrap().cents, 200);
        assert!(b.remove_txn("t1", 0).is_some());
        assert!(b.remove_txn("t1", 0).is_none());
        assert!(b.txns.is_empty());
        // the server never knew it: no note
        assert!(b.tombs.is_empty());
    }

    // DataTest.cleanPutKeepsCleanFlag and phoneOnlyIsNeverSent
    #[test]
    fn clean_and_phone_only() {
        let mut b = Book::default();
        let mut x = t("t1", 1);
        x.meta = Meta {
            dirty: false,
            rev: 4,
            ..Meta::default()
        };
        put(&mut b.txns, x, false);
        assert!(!get(&b.txns, "t1").unwrap().meta.dirty);
        assert!(dirty(&b.txns).is_empty());
        let mut y = t("t2", 1);
        y.meta.phone_only = true;
        put(&mut b.txns, y, true);
        assert!(dirty(&b.txns).is_empty());
        assert!(!b.has_unsent());
    }

    #[test]
    fn a_deletion_the_server_knew_is_noted_and_forgotten_on_leaving() {
        let mut b = Book::default();
        let mut x = t("t1", 1);
        x.meta.remote = "txn.t1".into();
        x.meta.rev = 7;
        put(&mut b.txns, x, false);
        b.remove_txn("t1", 99);
        assert_eq!(b.tombs.len(), 1);
        assert_eq!((b.tombs[0].kind.as_str(), b.tombs[0].rev), ("txn", 7));
        put(&mut b.txns, t("t2", 1), false);
        b.forget_server();
        assert!(b.tombs.is_empty());
        assert!(b.txns[0].meta.dirty);
    }

    // ReceiptPhotosTest.deletingAReceiptDropsItsPhotoButNotOneAnotherReceiptUses
    #[test]
    fn deleting_a_receipt_drops_only_its_own_photos() {
        let p = |h: &str| PhotoRef {
            hash: h.repeat(43),
            kind: "image/jpeg".into(),
            size: 80,
        };
        let mut b = Book::default();
        let mut a = Receipt::new("a", "", "2026-12-01", 0);
        a.files = vec![p("A"), p("B")];
        let mut c = Receipt::new("b", "", "2026-12-01", 0);
        c.files = vec![p("B")];
        put(&mut b.receipts, a, true);
        put(&mut b.receipts, c, true);
        let (_, loose) = b.remove_receipt("a", 0);
        assert_eq!(loose, vec!["A".repeat(43)]);
        assert!(b.named_photos().contains(&"B".repeat(43)));
    }
}
