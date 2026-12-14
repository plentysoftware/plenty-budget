//! Plenty Connect's record shapes for Budget (handover §9.3), unchanged from 0.2.1 (protocol v1): one private
//! collection `budget`; a record's server id is `<kind>.<local id>` and its `data._kind` says what it is; a receipt's
//! `image`, `hash` and `text` never leave the phone, and its `files` go only once the server keeps receipt photos.
//! The same shapes travel phone to phone and through a folder (with `_id`). The round itself (sending, fetching,
//! photos by hash) is the app logic's, on Plenty Core's sync.

use serde_json::Value;

use crate::json::Obj;
use crate::photos;
use crate::record::{self, Account, Category, Goal, Meta, Plan, Receipt, Record, Recurring, Txn};
use crate::store::{self, Book};

/// The collection.
pub const COLLECTION: &str = "budget";
/// The feature a server lists when it keeps receipt photos.
pub const PHOTO_FEATURE: &str = "budget-receipt-photos";
/// Answers meaning "this server has no Budget collection yet": stop quietly, try again in an hour.
pub const UNKNOWN: [&str; 4] = [
    "unknown-collection",
    "bad-collection",
    "not-found",
    "unknown-kind",
];
/// Answers meaning "not yet": the change stays here and goes next time.
pub const WAIT: [&str; 3] = ["full", "too-big", "slow"];
/// How long to wait before trying an older server again (an hour).
pub const RETRY_OLD_SERVER_MS: i64 = 60 * 60 * 1000;
/// Records sent in one request.
pub const BATCH: usize = 200;
/// The seven kinds, in the order they're sent (so a receipt's entries arrive after their accounts).
pub const KINDS: [&str; 7] = [
    "account", "category", "goal", "bill", "plan", "receipt", "txn",
];

/// A record's server id.
pub fn server_id(kind: &str, id: &str) -> String {
    format!("{kind}.{id}")
}

/// A server id's kind and local id.
pub fn split_id(sid: &str) -> Option<(&str, &str)> {
    let (k, id) = sid.split_once('.')?;
    (KINDS.contains(&k) && !id.is_empty()).then_some((k, id))
}

/// What goes to the server as `data`: the fields without `id` and `meta`, with `_kind`; a receipt without its
/// phone-only fields, and without `files` unless the server keeps photos.
pub fn data<R: Record>(r: &R, photos_on: bool) -> Obj {
    let mut o = r.fields();
    o.remove("id");
    if R::KIND == Receipt::KIND {
        for k in record::RECEIPT_PRIVATE {
            o.remove(k);
        }
        if !photos_on {
            o.remove("files");
        }
    }
    o.insert("_kind".into(), Value::String(R::KIND.into()));
    o
}

/// The same for Other ways to sync (photos always named, and `_id`).
pub fn phone_data<R: Record>(r: &R) -> Obj {
    let mut o = data(r, true);
    o.insert("_id".into(), Value::String(r.id().to_string()));
    o
}

/// Every record here for Other ways to sync: server id → its data.
pub fn phone_records(book: &Book) -> Vec<(String, Obj)> {
    fn add<R: Record>(out: &mut Vec<(String, Obj)>, l: &[R]) {
        for r in l {
            out.push((server_id(R::KIND, r.id()), phone_data(r)));
        }
    }
    let mut out = Vec::new();
    add(&mut out, &book.accounts);
    add(&mut out, &book.categories);
    add(&mut out, &book.goals);
    add(&mut out, &book.recurring);
    add(&mut out, &book.plans);
    add(&mut out, &book.receipts);
    add(&mut out, &book.txns);
    out
}

/// A receipt from elsewhere keeps only photos with a proper name and size, and no more than four.
pub fn checked_receipt(mut r: Receipt) -> Receipt {
    r.files.retain(|f| {
        photos::is_hash(&f.hash) && u64::try_from(f.size).unwrap_or(u64::MAX) <= photos::MAX_BYTES
    });
    r.files.truncate(photos::MAX_PER_RECEIPT);
    r
}

/// Where a change from the server or another device came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    /// Its revision on the server (0 from a device).
    pub rev: i64,
    /// Whose: "" for yours.
    pub owner: String,
    /// Its share (always "private").
    pub share: String,
    /// From the server (else from your other device, which is a change here to send on).
    pub server: bool,
}

fn read_into<R: Record>(list: &mut Vec<R>, id: &str, d: &Obj, from: &Source) -> bool {
    let mut body: Obj = d
        .iter()
        .filter(|(k, _)| *k != "_kind" && *k != "_id")
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    body.insert("id".into(), Value::String(id.into()));
    let existing = store::get(list, id).cloned();
    if from.server && existing.as_ref().is_some_and(|e| e.meta().dirty) {
        // a change of ours still waiting to go up was made after what the server heard
        return false;
    }
    let r = match &existing {
        Some(e) => record::changed(e, &body),
        None => R::read(&body),
    };
    let Ok(mut r) = r else { return false };
    *r.meta_mut() = if from.server {
        Meta {
            remote: server_id(R::KIND, id),
            rev: from.rev,
            dirty: false,
            owner_id: from.owner.clone(),
            share: from.share.clone(),
            ..Meta::default()
        }
    } else {
        existing.map(|e| e.meta().clone()).unwrap_or_default()
    };
    store::put(list, r, !from.server);
    true
}

/// A record from the server (or another device) put in: kept under the same id, laid over the one here (fields
/// it lacks are left alone). A plan line drops an older line for the same period, account and category. Gives
/// whether it went in.
pub fn take(book: &mut Book, kind: &str, id: &str, d: &Obj, from: &Source) -> bool {
    let ok = match kind {
        Account::KIND => read_into(&mut book.accounts, id, d, from),
        Category::KIND => read_into(&mut book.categories, id, d, from),
        Txn::KIND => read_into(&mut book.txns, id, d, from),
        Recurring::KIND => read_into(&mut book.recurring, id, d, from),
        Goal::KIND => read_into(&mut book.goals, id, d, from),
        Plan::KIND => read_into(&mut book.plans, id, d, from),
        Receipt::KIND => {
            let ok = read_into(&mut book.receipts, id, d, from);
            if let Some(r) = book.receipts.iter_mut().find(|r| r.id == id) {
                *r = checked_receipt(r.clone());
            }
            ok
        }
        _ => false,
    };
    if ok && kind == Plan::KIND {
        drop_duplicate_plans(book, id, from.server);
    }
    ok
}

fn drop_duplicate_plans(book: &mut Book, id: &str, quiet: bool) {
    let Some(p) = store::get(&book.plans, id).cloned() else {
        return;
    };
    let key = p.key();
    let older: Vec<String> = book
        .plans
        .iter()
        .filter(|o| o.id != p.id && o.key() == key && o.updated <= p.updated)
        .map(|o| o.id.clone())
        .collect();
    for o in older {
        if quiet {
            store::remove_quiet(&mut book.plans, &o);
        } else {
            book.remove_plan(&o, p.updated);
        }
    }
}

/// Deleted on the server: deleted here too, unless a change of ours is still waiting to go up. Gives the photos to
/// throw away when it was a receipt.
pub fn deleted(book: &mut Book, kind: &str, id: &str) -> Vec<String> {
    fn gone<R: Record>(l: &mut Vec<R>, id: &str) {
        if store::get(l, id).is_some_and(|r| !r.meta().dirty) {
            store::remove_quiet(l, id);
        }
    }
    match kind {
        Account::KIND => gone(&mut book.accounts, id),
        Category::KIND => gone(&mut book.categories, id),
        Txn::KIND => gone(&mut book.txns, id),
        Recurring::KIND => gone(&mut book.recurring, id),
        Goal::KIND => gone(&mut book.goals, id),
        Plan::KIND => gone(&mut book.plans, id),
        Receipt::KIND if store::get(&book.receipts, id).is_some_and(|r| !r.meta.dirty) => {
            let named_before = book.named_photos();
            store::remove_quiet(&mut book.receipts, id);
            let now = book.named_photos();
            return named_before.difference(&now).cloned().collect();
        }
        _ => {}
    }
    Vec::new()
}

/// Sent and kept by the server at `rev`: still marked to send if it changed again while going up.
pub fn sent(book: &mut Book, kind: &str, id: &str, rev: i64, what_went: &Obj, photos_on: bool) {
    fn mark<R: Record>(l: &mut [R], id: &str, rev: i64, went: &Obj, photos_on: bool) {
        if let Some(r) = l.iter_mut().find(|r| r.id() == id) {
            let same = data(r, photos_on) == *went;
            let m = r.meta_mut();
            m.remote = server_id(R::KIND, id);
            m.rev = rev;
            m.dirty = !same;
        }
    }
    match kind {
        Account::KIND => mark(&mut book.accounts, id, rev, what_went, photos_on),
        Category::KIND => mark(&mut book.categories, id, rev, what_went, photos_on),
        Txn::KIND => mark(&mut book.txns, id, rev, what_went, photos_on),
        Recurring::KIND => mark(&mut book.recurring, id, rev, what_went, photos_on),
        Goal::KIND => mark(&mut book.goals, id, rev, what_went, photos_on),
        Plan::KIND => mark(&mut book.plans, id, rev, what_went, photos_on),
        Receipt::KIND => mark(&mut book.receipts, id, rev, what_went, photos_on),
        _ => {}
    }
}

/// A deletion the server now has: its note goes.
pub fn tomb_sent(book: &mut Book, id: &str) {
    book.tombs.retain(|t| t.id != id);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::{PhotoRef, EXPENSE};
    use serde_json::json;

    fn server() -> Source {
        Source {
            rev: 5,
            owner: String::new(),
            share: "private".into(),
            server: true,
        }
    }

    #[test]
    fn data_is_0_2_1s() {
        let mut r = Receipt::new("x1", "IGA", "2026-12-01", 3);
        r.text = "card 1234".into();
        r.files.push(PhotoRef {
            hash: "A".repeat(43),
            kind: "image/jpeg".into(),
            size: 9,
        });
        let d = data(&r, false);
        assert!(!d.contains_key("text") && !d.contains_key("files") && !d.contains_key("id"));
        assert_eq!(d["_kind"], "receipt");
        assert!(data(&r, true).contains_key("files"));
        assert_eq!(server_id("bill", "r_1"), "bill.r_1");
        assert_eq!(split_id("bill.r_1"), Some(("bill", "r_1")));
        assert_eq!(split_id("thing.1"), None);
        assert_eq!(phone_data(&r)["_id"], "x1");
    }

    #[test]
    fn a_change_from_the_server_lays_over_and_ours_waits() {
        let mut b = Book::default();
        let d = json!({"_kind": "txn", "type": "expense", "cents": 500, "account": "a", "date": "2026-12-01", "note": "Milk", "newField": 1});
        assert!(take(&mut b, "txn", "t1", d.as_object().unwrap(), &server()));
        assert_eq!(b.txns[0].meta.remote, "txn.t1");
        assert!(!b.txns[0].meta.dirty);
        // a newer app sends only what changed: the note stays
        let d2 = json!({"cents": 600});
        assert!(take(
            &mut b,
            "txn",
            "t1",
            d2.as_object().unwrap(),
            &server()
        ));
        assert_eq!((b.txns[0].cents, b.txns[0].note.as_str()), (600, "Milk"));
        assert_eq!(b.txns[0].fields()["newField"], 1);
        // ours changed: the server's waits
        b.txns[0].meta.dirty = true;
        assert!(!take(
            &mut b,
            "txn",
            "t1",
            json!({"cents": 700}).as_object().unwrap(),
            &server()
        ));
        assert!(deleted(&mut b, "txn", "t1").is_empty());
        assert_eq!(b.txns.len(), 1);
        b.txns[0].meta.dirty = false;
        deleted(&mut b, "txn", "t1");
        assert!(b.txns.is_empty());
    }

    #[test]
    fn sent_and_changed_again() {
        let mut b = Book::default();
        b.txns
            .push(Txn::new("t1", EXPENSE, 1, "a", "2026-12-01", 0));
        let went = data(&b.txns[0], true);
        sent(&mut b, "txn", "t1", 3, &went, true);
        assert!(!b.txns[0].meta.dirty);
        assert_eq!(b.txns[0].meta.rev, 3);
        b.txns[0].cents = 2;
        sent(&mut b, "txn", "t1", 4, &went, true);
        assert!(b.txns[0].meta.dirty);
    }

    #[test]
    fn two_phones_plan_the_same_line() {
        let mut b = Book::default();
        b.plans
            .push(Plan::new("p_old", "2026-12-01", "a", "c", 100, 1));
        let d = json!({"_kind": "plan", "period": "2026-12-01", "account": "a", "category": "c", "cents": 200, "updated": 2});
        take(&mut b, "plan", "p_new", d.as_object().unwrap(), &server());
        assert_eq!(b.plans.len(), 1);
        assert_eq!(b.plans[0].id, "p_new");
    }

    #[test]
    fn receipts_from_elsewhere_keep_proper_photos_only() {
        let mut b = Book::default();
        let files: Vec<Value> = (0..6)
            .map(|i| json!({"hash": format!("{i}").repeat(43), "size": 9}))
            .chain([json!({"hash": "../x", "size": 1})])
            .collect();
        let d = json!({"_kind": "receipt", "shop": "IGA", "date": "2026-12-01", "files": files});
        take(
            &mut b,
            "receipt",
            "x1",
            d.as_object().unwrap(),
            &Source {
                server: false,
                rev: 0,
                owner: String::new(),
                share: "private".into(),
            },
        );
        assert_eq!(b.receipts[0].files.len(), 4);
        // from a device: a change here, to send on
        assert!(b.receipts[0].meta.dirty);
        let gone = deleted(&mut b, "receipt", "x1");
        assert!(gone.is_empty(), "a dirty receipt waits");
        b.receipts[0].meta.dirty = false;
        assert_eq!(deleted(&mut b, "receipt", "x1").len(), 4);
        assert_eq!(phone_records(&b).len(), 0);
    }
}
