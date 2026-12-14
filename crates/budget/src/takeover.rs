//! The takeover of 0.2.1 (handover §9.1): its files in `files/budget/` read once, every record checked, its sync
//! details kept (so nobody rejoins and nothing is sent twice), and the old files left where they are. Also the
//! shared bin's Budget kinds, so things 0.2.1 put in the bin can still be brought back.

use serde_json::Value;

use crate::record::{self, Record, Tomb};
use crate::store::Book;

/// 0.2.1's folder, inside the app's files.
pub const FOLDER: &str = "budget";
/// 0.2.1's files, in the order they're read.
pub const FILES: [&str; 8] = [
    "accounts.json",
    "categories.json",
    "transactions.json",
    "plans.json",
    "recurring.json",
    "goals.json",
    "receipts.json",
    "deleted.json",
];
/// The bin's kind for an entry.
pub const BIN_TXN: &str = "budget_txn";
/// The bin's kind for a bill.
pub const BIN_BILL: &str = "budget_bill";
/// The bin's kind for a goal.
pub const BIN_GOAL: &str = "budget_goal";

/// What the takeover found.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Taken {
    /// Everything that read.
    pub book: Book,
    /// Files that were there but couldn't be read (left where they are; What's stored mentions them).
    pub unreadable: Vec<String>,
    /// Records left out because they failed the checks.
    pub left_out: usize,
}

fn take<R: Record>(v: &Value, out: &mut Vec<R>, left_out: &mut usize) {
    for item in v.as_array().map(Vec::as_slice).unwrap_or_default() {
        match item.as_object().map(R::read) {
            Some(Ok(r))
                if !r.id().trim().is_empty()
                    && (r.sound() || R::KIND == record::Receipt::KIND && r.id().len() <= 100) =>
            {
                if out.iter().any(|x| x.id() == r.id()) {
                    *left_out += 1;
                } else {
                    out.push(r);
                }
            }
            _ => *left_out += 1,
        }
    }
}

/// Reads 0.2.1's files: `read(name)` gives a file's text when it's there.
pub fn read(read: impl Fn(&str) -> Option<String>) -> Taken {
    let mut t = Taken::default();
    for name in FILES {
        let Some(text) = read(name) else { continue };
        let Ok(v) = serde_json::from_str::<Value>(&text) else {
            t.unreadable.push(name.to_string());
            continue;
        };
        if !v.is_array() {
            t.unreadable.push(name.to_string());
            continue;
        }
        let b = &mut t.book;
        let n = &mut t.left_out;
        match name {
            "accounts.json" => take(&v, &mut b.accounts, n),
            "categories.json" => take(&v, &mut b.categories, n),
            "transactions.json" => take(&v, &mut b.txns, n),
            "plans.json" => take(&v, &mut b.plans, n),
            "recurring.json" => take(&v, &mut b.recurring, n),
            "goals.json" => take(&v, &mut b.goals, n),
            "receipts.json" => take(&v, &mut b.receipts, n),
            _ => {
                for o in v
                    .as_array()
                    .map(Vec::as_slice)
                    .unwrap_or_default()
                    .iter()
                    .filter_map(Value::as_object)
                {
                    match Tomb::read(o) {
                        Ok(tomb) => b.tombs.push(tomb),
                        Err(_) => *n += 1,
                    }
                }
            }
        }
    }
    t
}

/// Something 0.2.1 put in the bin, read back.
#[derive(Debug, Clone, PartialEq)]
pub enum Binned {
    /// An entry.
    Txn(record::Txn),
    /// A bill.
    Bill(record::Recurring),
    /// A goal.
    Goal(record::Goal),
}

/// A bin entry of Budget's kinds, from the record's JSON it holds.
pub fn from_bin(kind: &str, json: &str) -> Option<Binned> {
    let v: Value = serde_json::from_str(json).ok()?;
    let o = v.as_object()?;
    match kind {
        BIN_TXN => record::Txn::read(o).ok().map(Binned::Txn),
        BIN_BILL => record::Recurring::read(o).ok().map(Binned::Bill),
        BIN_GOAL => record::Goal::read(o).ok().map(Binned::Goal),
        _ => None,
    }
}

/// The bin entry for a record (kind, JSON), as 0.2.1 kept them (with its `meta`).
pub fn to_bin(item: &Binned) -> (&'static str, String) {
    let (k, o) = match item {
        Binned::Txn(t) => (BIN_TXN, t.stored()),
        Binned::Bill(r) => (BIN_BILL, r.stored()),
        Binned::Goal(g) => (BIN_GOAL, g.stored()),
    };
    (k, Value::Object(o).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 0.2.1's files as its `Table` writes them (kotlinx with defaults, `meta` last).
    fn files(name: &str) -> Option<String> {
        Some(match name {
            "accounts.json" => r#"[{"id":"a_bills","name":"Bills","colour":-12624983,"icon":"receipt","startCents":0,"purpose":"Automatic payments and bigger costs","saving":false,"daily":false,"archived":false,"order":0,"updated":1765000000000,"meta":{"remote":"account.a_bills","rev":2,"dirty":false,"ownerId":"","share":"private","viewOnly":false,"phoneOnly":false}},{"id":"a_lexi","name":"Lexi","colour":-2992789,"icon":"wallet","startCents":20000,"purpose":"","saving":false,"daily":false,"archived":false,"order":3,"updated":1765000000001,"meta":{"remote":"","rev":0,"dirty":true,"ownerId":"","share":"private","viewOnly":false,"phoneOnly":false}}]"#.into(),
            "transactions.json" => r#"[{"id":"t_1","type":"expense","cents":2580,"account":"a_bills","toAccount":"","category":"c_groceries","date":"2026-12-03","note":"Bananas","receipt":"x_1","group":"x_1","goal":"","recurring":"","updated":1,"meta":{"remote":"txn.t_1","rev":9,"dirty":false,"ownerId":"","share":"private","viewOnly":false,"phoneOnly":false}},{"id":"t_bad","type":"expense","cents":0,"account":"a","date":"2026-12-03"}]"#.into(),
            "plans.json" => r#"[{"id":"p_1","period":"2026-12-01","account":"a_bills","category":"c_gas","cents":8000,"typedSpent":4000,"updated":1,"meta":{"remote":"","rev":0,"dirty":true,"ownerId":"","share":"private","viewOnly":false,"phoneOnly":false}}]"#.into(),
            "receipts.json" => r#"[{"id":"x_1","shop":"IGA","date":"2026-12-03","totalCents":2580,"items":[{"name":"Bananas","cents":2580,"category":"c_groceries","account":"a_bills"}],"image":"","hash":"","text":"IGA\nBANANAS 25.80","files":[{"hash":"ungWv48Bz-pBQUDeXa4iI7ADYaOWF3qctBD_YfIAFa0","type":"image/jpeg","size":120000}],"updated":1,"meta":{"remote":"receipt.x_1","rev":3,"dirty":false,"ownerId":"","share":"private","viewOnly":false,"phoneOnly":false}}]"#.into(),
            "deleted.json" => r#"[{"id":"g_1","kind":"goal","rev":4,"updated":5,"meta":{"remote":"","rev":0,"dirty":true,"ownerId":"","share":"private","viewOnly":false,"phoneOnly":false}}]"#.into(),
            "goals.json" => "{ not json".into(),
            _ => return None,
        })
    }

    #[test]
    fn the_takeover_keeps_everything_and_sends_nothing_twice() {
        let t = read(files);
        assert_eq!(t.book.accounts.len(), 2);
        assert_eq!(t.book.accounts[0].meta.rev, 2);
        assert!(!t.book.accounts[0].meta.dirty);
        assert!(t.book.accounts[1].meta.dirty);
        assert_eq!(t.book.txns.len(), 1);
        assert_eq!(t.left_out, 1);
        assert_eq!(t.book.plans[0].typed_spent, Some(4000));
        assert_eq!(t.book.receipts[0].text, "IGA\nBANANAS 25.80");
        assert_eq!(t.book.receipts[0].files.len(), 1);
        assert_eq!(t.book.tombs[0].kind, "goal");
        assert_eq!(t.unreadable, vec!["goals.json".to_string()]);
        assert!(!t.book.has_unsent() || t.book.accounts[1].meta.dirty);
        // byte for byte: an account written back is exactly what 0.2.1 wrote
        let back = Value::Object(t.book.accounts[0].stored()).to_string();
        let first: Value = serde_json::from_str(&files("accounts.json").unwrap()).unwrap();
        assert_eq!(back, first[0].to_string());
    }

    #[test]
    fn bin_entries_come_back() {
        let json = r#"{"id":"t_1","type":"income","cents":5,"account":"a","date":"2026-12-01"}"#;
        let Some(Binned::Txn(t)) = from_bin(BIN_TXN, json) else {
            panic!()
        };
        assert_eq!(t.cents, 5);
        assert_eq!(from_bin("notes_note", json), None);
        let (k, j) = to_bin(&Binned::Txn(t.clone()));
        assert_eq!(k, BIN_TXN);
        assert_eq!(from_bin(k, &j), Some(Binned::Txn(t)));
    }
}
