//! Budget's own backup file (handover §9.5), readable both ways with 0.2.1: `plenty-budget-backup.json` when there
//! are no photos, `plenty-budget-backup.zip` (`budget.json` and `photos/<hash>.jpg`) when there are. Bringing one in
//! only adds what's missing (same id: kept as it is here; a plan line by its period, account and category), never
//! removes or replaces, checks every record first, and takes a photo only when it's what its name says.

use std::io::{Cursor, Read, Write};

use serde_json::{json, Value};

use crate::photos;
use crate::record::{
    Account, Category, Goal, Meta, PhotoRef, Plan, Receipt, Record, Recurring, Txn,
};
use crate::store::Book;

/// The file's `kind`.
pub const KIND: &str = "plenty-budget";
/// The file's `version`.
pub const VERSION: i64 = 1;
/// The JSON's name inside the zip.
pub const JSON_ENTRY: &str = "budget.json";
/// The plain file's name.
pub const JSON_NAME: &str = "plenty-budget-backup.json";
/// The zip's name.
pub const ZIP_NAME: &str = "plenty-budget-backup.zip";
/// The most records of one kind read from a file.
pub const MAX_RECORDS: usize = 200_000;
/// The biggest `budget.json` read (50 MB).
pub const MAX_JSON: u64 = 50 * 1024 * 1024;
/// The recycle bin's key (17 Dec): entries, bills and goals waiting there, each `{"id": its server id, "at": when
/// it went in, "data": its fields}`. 0.2.1 and the first Rust builds read only the lists, so they leave it.
pub const BIN_KEY: &str = "bin";

/// Something that stopped a file coming in, in plain words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotBudget;

impl std::fmt::Display for NotBudget {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&crate::words::w("bd_not_backup"))
    }
}

fn list<R: Record>(rs: &[R], f: impl Fn(&R) -> crate::json::Obj) -> Value {
    Value::Array(rs.iter().map(|r| Value::Object(f(r))).collect())
}

/// The backup's JSON: every record without its `meta`; receipts with `image`, `hash` and `text` left empty.
pub fn json(book: &Book) -> Value {
    json!({
        "kind": KIND,
        "version": VERSION,
        "accounts": list(&book.accounts, Record::fields),
        "categories": list(&book.categories, Record::fields),
        "transactions": list(&book.txns, Record::fields),
        "plans": list(&book.plans, Record::fields),
        "recurring": list(&book.recurring, Record::fields),
        "goals": list(&book.goals, Record::fields),
        "receipts": list(&book.receipts, |r: &Receipt| {
            let mut o = r.fields();
            for k in crate::record::RECEIPT_PRIVATE {
                o.insert(k.into(), Value::String(String::new()));
            }
            o
        }),
    })
}

/// The backup file: its name and bytes. A zip with the photos this phone has, else the plain JSON.
pub fn export(
    book: &Book,
    photo: impl Fn(&str) -> Option<Vec<u8>>,
) -> Result<(String, Vec<u8>), std::io::Error> {
    export_with_bin(book, &[], photo)
}

/// [`export`], with the recycle bin under [`BIN_KEY`].
pub fn export_with_bin(
    book: &Book,
    bin: &[Value],
    photo: impl Fn(&str) -> Option<Vec<u8>>,
) -> Result<(String, Vec<u8>), std::io::Error> {
    let mut v = json(book);
    if let (false, Some(o)) = (bin.is_empty(), v.as_object_mut()) {
        o.insert(BIN_KEY.into(), Value::Array(bin.to_vec()));
    }
    let text = serde_json::to_vec(&v).map_err(std::io::Error::other)?;
    let mut seen = std::collections::HashSet::new();
    let mut found = Vec::new();
    for r in &book.receipts {
        for f in &r.files {
            if photos::is_hash(&f.hash) && seen.insert(f.hash.clone()) {
                if let Some(bytes) = photo(&f.hash) {
                    found.push((f.hash.clone(), bytes));
                }
            }
        }
    }
    if found.is_empty() {
        return Ok((JSON_NAME.into(), text));
    }
    let mut z = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let opts = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    z.start_file(JSON_ENTRY, opts)
        .map_err(std::io::Error::other)?;
    z.write_all(&text)?;
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for (h, bytes) in found {
        z.start_file(format!("photos/{h}.jpg"), stored)
            .map_err(std::io::Error::other)?;
        z.write_all(&bytes)?;
    }
    Ok((
        ZIP_NAME.into(),
        z.finish().map_err(std::io::Error::other)?.into_inner(),
    ))
}

/// What came in.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Brought {
    /// New accounts.
    pub accounts: usize,
    /// New categories.
    pub categories: usize,
    /// New entries.
    pub txns: usize,
    /// New plan lines, bills, goals and receipts together.
    pub others: usize,
    /// Photos to keep (name, bytes), each already checked.
    pub photos: Vec<(String, Vec<u8>)>,
    /// What waited in the recycle bin ([`BIN_KEY`]), as written, for the app to put back in its bin.
    pub bin: Vec<Value>,
}

impl Brought {
    /// "Added 2 accounts, 13 categories and 40 transactions."
    pub fn words(&self) -> String {
        crate::words::fill(
            "bd_imported",
            &[
                &self.accounts.to_string(),
                &self.categories.to_string(),
                &self.txns.to_string(),
            ],
        )
    }
}

fn read_kind<R: Record>(o: &crate::json::Obj, key: &str) -> Vec<R> {
    match o.get(key).and_then(Value::as_array) {
        Some(a) if a.len() <= MAX_RECORDS => crate::record::read_list(a),
        _ => Vec::new(),
    }
}

fn fresh<R: Record>(mut r: R) -> R {
    *r.meta_mut() = Meta::default();
    r
}

/// Brings a backup in (the plain JSON or the zip) to `book`. `has_photo` says whether this phone already keeps a
/// photo.
pub fn bring_in(
    book: &mut Book,
    bytes: &[u8],
    has_photo: impl Fn(&str) -> bool,
) -> Result<Brought, NotBudget> {
    let zipped = bytes.starts_with(b"PK");
    let mut archive = None;
    let text = if zipped {
        let mut z = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|_| NotBudget)?;
        let mut out = Vec::new();
        {
            let e = z.by_name(JSON_ENTRY).map_err(|_| NotBudget)?;
            if e.size() > MAX_JSON {
                return Err(NotBudget);
            }
            e.take(MAX_JSON)
                .read_to_end(&mut out)
                .map_err(|_| NotBudget)?;
        }
        archive = Some(z);
        out
    } else {
        bytes.to_vec()
    };
    let v: Value = serde_json::from_slice(&text).map_err(|_| NotBudget)?;
    let o = v.as_object().ok_or(NotBudget)?;
    if o.get("kind").and_then(Value::as_str) != Some(KIND) {
        return Err(NotBudget);
    }
    let mut got = Brought {
        bin: o
            .get(BIN_KEY)
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter(|e| e.is_object())
                    .take(MAX_RECORDS)
                    .cloned()
                    .collect()
            })
            .unwrap_or_default(),
        ..Brought::default()
    };

    let have: Vec<String> = book.accounts.iter().map(|a| a.id.clone()).collect();
    for a in read_kind::<Account>(o, "accounts") {
        if !a.id.trim().is_empty()
            && a.sound()
            && !have.contains(&a.id)
            && !book.accounts.iter().any(|x| x.id == a.id)
        {
            book.accounts.push(fresh(a));
            got.accounts += 1;
        }
    }
    for c in read_kind::<Category>(o, "categories") {
        if !c.id.trim().is_empty() && c.sound() && !book.categories.iter().any(|x| x.id == c.id) {
            book.categories.push(fresh(c));
            got.categories += 1;
        }
    }
    let have_t: std::collections::HashSet<String> =
        book.txns.iter().map(|t| t.id.clone()).collect();
    for t in read_kind::<Txn>(o, "transactions") {
        if !t.id.trim().is_empty()
            && t.sound()
            && !have_t.contains(&t.id)
            && !book.txns.iter().any(|x| x.id == t.id)
        {
            book.txns.push(fresh(t));
            got.txns += 1;
        }
    }
    for p in read_kind::<Plan>(o, "plans") {
        let k = p.key();
        if p.sound() && !book.plans.iter().any(|x| x.key() == k) {
            book.plans.push(fresh(p));
            got.others += 1;
        }
    }
    for r in read_kind::<Recurring>(o, "recurring") {
        if r.sound() && !book.recurring.iter().any(|x| x.id == r.id) {
            book.recurring.push(fresh(r));
            got.others += 1;
        }
    }
    for g in read_kind::<Goal>(o, "goals") {
        if g.sound() && !book.goals.iter().any(|x| x.id == g.id) {
            book.goals.push(fresh(g));
            got.others += 1;
        }
    }
    for mut r in read_kind::<Receipt>(o, "receipts") {
        if r.id.trim().is_empty() || !r.sound() || book.receipts.iter().any(|x| x.id == r.id) {
            continue;
        }
        r.image.clear();
        r.hash.clear();
        r.text.clear();
        let mut kept: Vec<PhotoRef> = Vec::new();
        if let Some(z) = archive.as_mut() {
            for f in &r.files {
                if kept.len() >= photos::MAX_PER_RECEIPT
                    || !photos::is_hash(&f.hash)
                    || kept.iter().any(|k| k.hash == f.hash)
                {
                    continue;
                }
                if has_photo(&f.hash) || got.photos.iter().any(|(h, _)| *h == f.hash) {
                    kept.push(PhotoRef {
                        hash: f.hash.clone(),
                        kind: photos::TYPE.into(),
                        size: f.size,
                    });
                    continue;
                }
                let Ok(e) = z.by_name(&format!("photos/{}.jpg", f.hash)) else {
                    continue;
                };
                if e.size() == 0 || e.size() > photos::MAX_BYTES {
                    continue;
                }
                let mut b = Vec::new();
                if e.take(photos::MAX_BYTES).read_to_end(&mut b).is_err()
                    || !photos::acceptable(&f.hash, &b)
                {
                    continue;
                }
                kept.push(PhotoRef {
                    hash: f.hash.clone(),
                    kind: photos::TYPE.into(),
                    size: i64::try_from(b.len()).unwrap_or(0),
                });
                got.photos.push((f.hash.clone(), b));
            }
        }
        r.files = kept;
        book.receipts.push(fresh(r));
        got.others += 1;
    }
    Ok(got)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::{Account, EXPENSE};

    fn jpeg(n: u8) -> Vec<u8> {
        let mut b = vec![0xFF, 0xD8, 0xFF, 0xE0];
        b.extend(std::iter::repeat_n(n, 50));
        b
    }

    fn book() -> Book {
        let mut b = Book::default();
        let mut a = Account::new("a_spending", "Spending", 0, 1);
        a.meta.remote = "account.a_spending".into();
        b.accounts.push(a);
        b.txns
            .push(Txn::new("t1", EXPENSE, 1250, "a_spending", "2026-12-01", 1));
        b.plans.push(Plan::new(
            "p1",
            "2026-12-01",
            "a_spending",
            "c_groceries",
            80000,
            1,
        ));
        let mut r = Receipt::new("x1", "IGA", "2026-12-01", 1);
        r.text = "card 1234".into();
        r.files.push(PhotoRef {
            hash: photos::hash(&jpeg(1)),
            kind: photos::TYPE.into(),
            size: 54,
        });
        b.receipts.push(r);
        b
    }

    #[test]
    fn the_json_is_0_2_1s_shape_without_meta_or_private_text() {
        let v = json(&book());
        assert_eq!(v["kind"], "plenty-budget");
        assert_eq!(v["version"], 1);
        assert!(v["accounts"][0].get("meta").is_none());
        assert_eq!(v["receipts"][0]["text"], "");
        let keys: Vec<&String> = v.as_object().unwrap().keys().collect();
        assert_eq!(
            keys,
            vec![
                "kind",
                "version",
                "accounts",
                "categories",
                "transactions",
                "plans",
                "recurring",
                "goals",
                "receipts"
            ]
        );
    }

    #[test]
    fn a_zip_goes_out_and_comes_back_with_its_photo() {
        let b = book();
        let (name, bytes) = export(&b, |_| Some(jpeg(1))).unwrap();
        assert_eq!(name, ZIP_NAME);
        let mut empty = Book::default();
        let got = bring_in(&mut empty, &bytes, |_| false).unwrap();
        assert_eq!((got.accounts, got.txns, got.others), (1, 1, 2));
        assert_eq!(got.photos.len(), 1);
        assert_eq!(empty.receipts[0].files.len(), 1);
        assert!(empty.accounts[0].meta.dirty && empty.accounts[0].meta.remote.is_empty());
        assert_eq!(
            got.words(),
            "Added 1 accounts, 0 categories and 1 transactions."
        );
        // again: nothing new, nothing replaced
        let again = bring_in(&mut empty, &bytes, |_| true).unwrap();
        assert_eq!((again.accounts, again.txns, again.others), (0, 0, 0));
    }

    #[test]
    fn plain_json_without_photos_and_a_photo_that_lies_is_left_out() {
        let (name, bytes) = export(&book(), |_| None).unwrap();
        assert_eq!(name, JSON_NAME);
        let mut b = Book::default();
        bring_in(&mut b, &bytes, |_| false).unwrap();
        assert!(b.receipts[0].files.is_empty());
        // a zip whose photo isn't what it's called
        let (_, z) = export(&book(), |_| Some(jpeg(2))).unwrap();
        let mut c = Book::default();
        let got = bring_in(&mut c, &z, |_| false).unwrap();
        assert!(got.photos.is_empty());
    }

    #[test]
    fn a_0_2_1_file_with_meta_and_bad_records_comes_in() {
        let file = r#"{"kind":"plenty-budget","version":1,"accounts":[{"id":"a_bills","name":"Bills","colour":-12624983,"icon":"receipt","startCents":0,"purpose":"","saving":false,"daily":false,"archived":false,"order":0,"updated":1,"meta":{"remote":"account.a_bills","rev":3,"dirty":false,"ownerId":"","share":"private","viewOnly":false,"phoneOnly":false}}],
          "transactions":[{"id":"t1","type":"expense","cents":0,"account":"a_bills","date":"2026-12-01"},{"id":"t2","type":"gift","cents":5,"account":"a_bills","date":"2026-12-01"},{"id":"t3","type":"income","cents":5,"account":"a_bills","date":"2026-12-01"}]}"#;
        let mut b = Book::default();
        let got = bring_in(&mut b, file.as_bytes(), |_| false).unwrap();
        assert_eq!((got.accounts, got.txns), (1, 1));
        assert_eq!(b.accounts[0].meta.rev, 0);
        assert_eq!(
            bring_in(&mut b, b"{\"kind\":\"plenty-notes\"}", |_| false),
            Err(NotBudget)
        );
        assert_eq!(
            bring_in(&mut b, b"PK\x03\x04junk", |_| false),
            Err(NotBudget)
        );
        assert_eq!(NotBudget.to_string(), "That is not a Plenty Budget file.");
    }
}
