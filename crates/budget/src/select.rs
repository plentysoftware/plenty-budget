//! Selecting in Activity (handover §5.10, S7): a receipt's row selects all its entries; Change category changes only
//! the entries that match the category's kind (spending ones for expenses, money-in ones for income); Move to another
//! account moves each entry's from (or into) account, leaving a transfer that would end where it starts. Each gives
//! back the entries as they were, for Undo.

use crate::record::{Txn, EXPENSE, INCOME, MONEY_IN, TRANSFER};
use crate::store::{self, Book};
use crate::words::{count, fill, w};

/// The ids selected, with every entry of a selected receipt's group added.
pub fn with_groups(book: &Book, ids: &[String]) -> Vec<String> {
    let groups: Vec<&str> = book
        .txns
        .iter()
        .filter(|t| ids.contains(&t.id) && !t.group.is_empty())
        .map(|t| t.group.as_str())
        .collect();
    book.txns
        .iter()
        .filter(|t| {
            ids.contains(&t.id) || (!t.group.is_empty() && groups.contains(&t.group.as_str()))
        })
        .map(|t| t.id.clone())
        .collect()
}

/// What a change did: the entries as they were (for Undo) and the message.
#[derive(Debug, Clone, PartialEq)]
pub struct Done {
    /// The entries before, to put back on Undo.
    pub before: Vec<Txn>,
    /// "Changed 3", or "Changed 3. Transfers and money in kept theirs."
    pub message: String,
}

/// Change category for the selected entries.
pub fn change_category(book: &mut Book, ids: &[String], category: &str, now_ms: i64) -> Done {
    let income = store::get(&book.categories, category).is_some_and(|c| c.kind == MONEY_IN);
    let fits = if income { INCOME } else { EXPENSE };
    let mut before = Vec::new();
    let mut kept_kinds: Vec<&str> = Vec::new();
    for t in book.txns.iter_mut().filter(|t| ids.contains(&t.id)) {
        if t.kind == fits {
            if t.category != category {
                before.push(t.clone());
                t.category = category.into();
                t.updated = now_ms;
                t.meta.dirty = true;
            }
        } else if !kept_kinds.contains(&t.kind.as_str()) {
            kept_kinds.push(if t.kind == TRANSFER {
                TRANSFER
            } else if t.kind == INCOME {
                INCOME
            } else {
                EXPENSE
            });
        }
    }
    let n = i64::try_from(before.len()).unwrap_or(0);
    let changed = count("sel_changed", n);
    let message = if kept_kinds.is_empty() {
        changed
    } else {
        let names: Vec<String> = [TRANSFER, INCOME, EXPENSE]
            .iter()
            .filter(|k| kept_kinds.contains(k))
            .enumerate()
            .map(|(i, k)| {
                let word = w(match *k {
                    TRANSFER => "sel_transfers",
                    INCOME => "sel_money_in",
                    _ => "sel_expenses",
                });
                if i == 0 {
                    word
                } else {
                    word.to_lowercase()
                }
            })
            .collect();
        fill(
            "sel_kept_theirs",
            &[&changed, &names.join(&format!(" {} ", w("bd_and")))],
        )
    };
    Done { before, message }
}

/// Move to another account for the selected entries.
pub fn move_account(book: &mut Book, ids: &[String], account: &str, now_ms: i64) -> Done {
    let mut before = Vec::new();
    for t in book.txns.iter_mut().filter(|t| ids.contains(&t.id)) {
        if t.account == account || (t.kind == TRANSFER && t.to_account == account) {
            continue;
        }
        before.push(t.clone());
        t.account = account.into();
        t.updated = now_ms;
        t.meta.dirty = true;
    }
    Done {
        message: count("sel_moved", i64::try_from(before.len()).unwrap_or(0)),
        before,
    }
}

/// Undo: the entries put back as they were (marked to send again).
pub fn undo(book: &mut Book, before: Vec<Txn>) {
    for t in before {
        store::put(&mut book.txns, t, true);
    }
}

/// "2 moved to the bin".
pub fn moved_to_bin(n: usize) -> String {
    count("bd_moved_n", i64::try_from(n).unwrap_or(0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::Category;

    fn book() -> Book {
        let mut b = Book::default();
        let mut pay = Category::new("c_pay", "Pay", 0);
        pay.kind = MONEY_IN.into();
        b.categories.push(Category::new("c_fun", "Fun", 0));
        b.categories.push(pay);
        let mut e1 = Txn::new("e1", EXPENSE, 1, "a", "2026-12-01", 0);
        e1.group = "x".into();
        let mut e2 = Txn::new("e2", EXPENSE, 1, "b", "2026-12-01", 0);
        e2.group = "x".into();
        let i = Txn::new("i", INCOME, 1, "a", "2026-12-01", 0);
        let mut t = Txn::new("t", TRANSFER, 1, "a", "2026-12-01", 0);
        t.to_account = "b".into();
        b.txns = vec![e1, e2, i, t];
        b
    }

    #[test]
    fn a_receipt_row_selects_its_entries() {
        assert_eq!(
            with_groups(&book(), &["e1".into()]),
            vec!["e1".to_string(), "e2".to_string()]
        );
    }

    #[test]
    fn change_category_keeps_the_kinds_that_do_not_fit() {
        let mut b = book();
        let all: Vec<String> = b.txns.iter().map(|t| t.id.clone()).collect();
        let d = change_category(&mut b, &all, "c_fun", 9);
        assert_eq!(d.message, "Changed 2. Transfers and money in kept theirs.");
        assert_eq!(b.txns[0].category, "c_fun");
        assert_eq!(b.txns[2].category, "");
        let d2 = change_category(&mut b, &["i".into()], "c_pay", 9);
        assert_eq!(d2.message, "Changed 1");
        undo(&mut b, d.before);
        assert_eq!(b.txns[0].category, "");
    }

    #[test]
    fn move_leaves_a_transfer_that_would_go_nowhere() {
        let mut b = book();
        let all: Vec<String> = b.txns.iter().map(|t| t.id.clone()).collect();
        let d = move_account(&mut b, &all, "b", 9);
        assert_eq!(d.message, "Moved 2");
        assert_eq!(b.txns[3].account, "a");
        assert_eq!(b.txns[0].account, "b");
        assert_eq!(moved_to_bin(2), "2 moved to the bin");
        assert_eq!(moved_to_bin(1), "1 moved to the bin");
    }
}
