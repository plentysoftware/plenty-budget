//! Sync with another device and Sync through a folder for Budget (0.2.1's `BudgetPhoneSync`), through Plenty Core's
//! runner (`plenty_sync::phone::runner`): every account, entry, category, plan, bill, goal and receipt, the same
//! records as go to Plenty Connect, each under its server id (`txn.t_…`) on every device, with receipt photos named
//! by their SHA-256. A Kotlin 0.2.1 phone and this one pair both ways.

use std::io::Read;
use std::sync::{Mutex, MutexGuard};

use budget::record::{Account, Category, Goal, Plan, Receipt, Record, Recurring, Txn};
use budget::sync::{self as rules, Source, COLLECTION};
use plenty_sync::phone::core::{FileRef, Records, Store as SyncStore};
use serde_json::{Map, Value};

use crate::keep::Kept;
use crate::phone::Phone;

/// The app's key, as other phones know it.
pub const APP: &str = "budget";
/// The background job that syncs with your other devices and the folder.
pub const JOB: &str = crate::phone::jobs::OTHER;

/// Budget's records for the runner.
pub struct BudgetRecords<'a> {
    kept: &'a Mutex<Kept>,
    now: i64,
    changed: Mutex<bool>,
}

impl<'a> BudgetRecords<'a> {
    /// Budget's records now.
    pub fn new(kept: &'a Mutex<Kept>, phone: &dyn Phone) -> BudgetRecords<'a> {
        BudgetRecords {
            kept,
            now: phone.now(),
            changed: Mutex::new(false),
        }
    }

    fn t(&self) -> MutexGuard<'_, Kept> {
        self.kept.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn mark(&self) {
        *self.changed.lock().unwrap_or_else(|e| e.into_inner()) = true;
    }

    /// Whether anything changed here.
    pub fn did_change(&self) -> bool {
        *self.changed.lock().unwrap_or_else(|e| e.into_inner())
    }
}

impl SyncStore for BudgetRecords<'_> {
    fn records(&self, collection: &str) -> Result<Records, String> {
        if collection != COLLECTION {
            return Ok(Vec::new());
        }
        Ok(rules::phone_records(&self.t().book))
    }

    fn changed_of(&self, _collection: &str, data: &Map<String, Value>) -> Option<i64> {
        data.get("updated").and_then(Value::as_i64)
    }

    fn shared_id_of(&self, _c: &str, local: &str, _data: &Map<String, Value>) -> Option<String> {
        Some(local.to_string())
    }

    fn write(
        &self,
        collection: &str,
        local: Option<&str>,
        data: &Map<String, Value>,
    ) -> Result<Option<String>, String> {
        if collection != COLLECTION {
            return Ok(None);
        }
        let Some(kind) = data.get("_kind").and_then(Value::as_str) else {
            return Ok(None);
        };
        let id = local
            .and_then(rules::split_id)
            .map(|(_, id)| id.to_string())
            .or_else(|| data.get("_id").and_then(Value::as_str).map(str::to_string))
            .filter(|i| !i.is_empty());
        let Some(id) = id else { return Ok(None) };
        let mut t = self.t();
        let from = Source {
            rev: 0,
            owner: String::new(),
            share: "private".into(),
            server: false,
        };
        if !rules::take(&mut t.book, kind, &id, data, &from) {
            return Ok(None);
        }
        t.commit(self.now).map_err(|p| p.0)?;
        self.mark();
        Ok(Some(rules::server_id(kind, &id)))
    }

    fn delete(&self, collection: &str, local: &str) -> Result<(), String> {
        if collection != COLLECTION {
            return Ok(());
        }
        let Some((kind, id)) = rules::split_id(local) else {
            return Ok(());
        };
        let mut t = self.t();
        let now = self.now;
        let b = &mut t.book;
        let gone = match kind {
            Account::KIND => b.remove_account(id, now).is_some(),
            Category::KIND => b.remove_category(id, now).is_some(),
            Txn::KIND => b.remove_txn(id, now).is_some(),
            Plan::KIND => b.remove_plan(id, now).is_some(),
            Recurring::KIND => b.remove_recurring(id, now).is_some(),
            Goal::KIND => b.remove_goal(id, now).is_some(),
            Receipt::KIND => b.remove_receipt(id, now).0.is_some(),
            _ => false,
        };
        if gone {
            t.commit(now).map_err(|p| p.0)?;
            self.mark();
        }
        Ok(())
    }

    fn files(&self, _collection: &str, data: &Map<String, Value>) -> Vec<FileRef> {
        data.get("files")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|f| {
                        let hash = f.get("hash")?.as_str()?;
                        budget::photos::is_hash(hash).then(|| FileRef {
                            hash: hash.to_string(),
                            size: f.get("size").and_then(Value::as_i64).unwrap_or(-1),
                            name: f
                                .get("type")
                                .and_then(Value::as_str)
                                .unwrap_or(budget::photos::TYPE)
                                .to_string(),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    fn open_file(&self, _collection: &str, file: &FileRef) -> Option<Box<dyn Read>> {
        let t = self.t();
        if !t.book.named_photos().contains(&file.hash) {
            return None;
        }
        let h = plenty_model::source::FileHash::parse(&file.hash)?;
        let f = t.store.open_kept(&h).ok()?;
        Some(Box::new(f))
    }

    fn save_file(&self, _collection: &str, file: &FileRef, path: &std::path::Path) -> bool {
        let t = self.t();
        if !t.state.settings.keep_photos {
            return false;
        }
        let Ok(bytes) = std::fs::read(path) else {
            return false;
        };
        let ok = t.keep_photo(&file.hash, &bytes).unwrap_or(false);
        if ok {
            self.mark();
        }
        ok
    }
}

/// Budget's side of one sync with your other devices and the folder (Plenty Core's runner), away from the screen.
/// Afterwards, if anything changed here: the widget, and Plenty Connect told.
#[allow(clippy::too_many_arguments)]
pub fn run<'f>(
    phone: &dyn Phone,
    kept: &Mutex<Kept>,
    keep: &plenty_sync::phone::keep::Keep,
    nearby: &dyn plenty_sync::phone::runner::Nearby,
    open_folder: &dyn Fn(&str) -> Option<Box<dyn plenty_sync::phone::folder::Folder + 'f>>,
    backup_password: &dyn Fn() -> Option<String>,
    name: &str,
    joined: bool,
    listen_ms: i64,
    manual: bool,
) -> plenty_sync::phone::runner::Ran {
    use plenty_sync::phone::runner::{self, App};
    let now = phone.now();
    let store = BudgetRecords::new(kept, phone);
    let app = App {
        app: APP,
        name,
        collections: vec![COLLECTION.to_string()],
        store: &store,
        phone: true,
        folder: true,
        files: true,
    };
    let clock = || {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| i64::try_from(d.as_millis()).unwrap_or(now))
            .unwrap_or(now)
    };
    let ran = runner::run(
        keep,
        &app,
        nearby,
        open_folder,
        backup_password,
        listen_ms,
        manual,
        &clock,
    );
    if ran.changed > 0 || store.did_change() {
        crate::widgets::changed(phone);
        if joined {
            phone.run_job(crate::phone::jobs::SYNC, true);
        }
    }
    phone.log(&format!("other sync: {} changed", ran.changed));
    ran
}

/// The next background round, at the next whole interval on the clock (so paired devices meet), if anything is
/// set up.
pub fn schedule(phone: &dyn Phone, keep: &plenty_sync::phone::keep::Keep, minutes: i64) {
    if keep.is_set_up(phone.now()) {
        let ms = plenty_sync::phone::runner::delay_to_slot(phone.now(), minutes.max(15));
        phone.run_later(JOB, ms / 1000);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;

    #[test]
    fn records_and_photos_go_to_the_other_device() {
        let a_dir = tempfile::tempdir().unwrap();
        let b_dir = tempfile::tempdir().unwrap();
        let f = Fake::new(1_796_511_600_000, None);
        let mut a = Kept::open(a_dir.path()).unwrap();
        let mut jpeg = vec![0xFF, 0xD8, 0xFF, 0xE0];
        jpeg.extend_from_slice(&[5; 30]);
        let h = a.keep_new_photo(&jpeg).unwrap();
        let mut r = Receipt::new("x1", "IGA", "2026-12-05", 1);
        r.files.push(budget::record::PhotoRef {
            hash: h.clone(),
            kind: "image/jpeg".into(),
            size: 34,
        });
        a.book.receipts.push(r);
        a.book
            .txns
            .push(Txn::new("t1", "expense", 100, "a", "2026-12-05", 1));
        a.commit(1).unwrap();
        let a = Mutex::new(a);
        let b = Mutex::new(Kept::open(b_dir.path()).unwrap());
        let ra = BudgetRecords::new(&a, &f);
        let rb = BudgetRecords::new(&b, &f);
        let recs = ra.records(COLLECTION).unwrap();
        assert_eq!(recs.len(), 2);
        for (sid, data) in &recs {
            assert_eq!(
                rb.write(COLLECTION, Some(sid), data).unwrap().as_deref(),
                Some(sid.as_str())
            );
        }
        let (_, rdata) = recs.iter().find(|(s, _)| s == "receipt.x1").unwrap();
        let files = ra.files(COLLECTION, rdata);
        assert_eq!(files.len(), 1);
        let mut bytes = Vec::new();
        ra.open_file(COLLECTION, &files[0])
            .unwrap()
            .read_to_end(&mut bytes)
            .unwrap();
        let tmp = b_dir.path().join("part");
        std::fs::write(&tmp, &bytes).unwrap();
        assert!(rb.save_file(COLLECTION, &files[0], &tmp));
        assert!(b.lock().unwrap().has_photo(&h));
        rb.delete(COLLECTION, "txn.t1").unwrap();
        assert!(b.lock().unwrap().book.txns.is_empty());
    }
}
