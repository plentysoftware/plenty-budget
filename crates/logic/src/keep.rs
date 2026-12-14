//! What's kept (handover §9.1, §9.2): every record in Plenty Core's store, collection `budget`, under its server id
//! (`txn.t_…`), its data the record as 0.2.1 kept it (its fields, then its `meta`); entries, bills and goals deleted
//! wait in the store's bin for 30 days; receipt photos are the store's files, by hash. Beside the store,
//! `budget-app.json` keeps the settings, the deletes still to tell Plenty Connect, the reminders already given and
//! whether the takeover ran.
//!
//! Records go to Plenty Connect through the engine's `sync` shapes (0.2.1's), never straight from the store.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use budget::record::{Account, Category, Goal, Plan, Receipt, Record, Recurring, Tomb, Txn};
use budget::settings::Settings;
use budget::store::Book;
use budget::sync::{server_id, split_id, COLLECTION};
use plenty_model::source::FileHash;
use plenty_store::{Store, StoreError};
use serde_json::{json, Value};

/// The app's state file, beside the store.
pub const STATE_FILE: &str = "budget-app.json";

/// Something that stopped keeping, in plain words.
#[derive(Debug)]
pub struct Problem(pub String);

impl std::fmt::Display for Problem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<StoreError> for Problem {
    fn from(e: StoreError) -> Problem {
        Problem(e.to_string())
    }
}

impl From<std::io::Error> for Problem {
    fn from(_: std::io::Error) -> Problem {
        Problem(budget::words::w("bd_phone_full"))
    }
}

/// The app's own state beside the store.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct State {
    /// Budget's settings (0.2.1's keys, the new Notifications ones).
    pub settings: Settings,
    /// Deletes Plenty Connect hasn't heard about yet.
    pub tombs: Vec<Tomb>,
    /// Bill reminders already given (`<bill id>:<due day>`).
    pub told: BTreeSet<String>,
    /// Whether 0.2.1's files were taken over (or there were none).
    pub took_over: bool,
    /// The first time the bin was used was explained (§4 #9).
    pub bin_explained: bool,
    /// 0.2.1's files that couldn't be read (left where they are; What's stored names them).
    pub unreadable: Vec<String>,
}

impl State {
    fn to_json(&self) -> Value {
        json!({
            "settings": Value::Object(self.settings.json()),
            "deleted": self.tombs.iter().map(Tomb::json).collect::<Vec<_>>(),
            "told": self.told.iter().collect::<Vec<_>>(),
            "tookOver": self.took_over,
            "binExplained": self.bin_explained,
            "unreadable": self.unreadable,
        })
    }

    fn from_json(v: &Value) -> State {
        let texts = |k: &str| -> Vec<String> {
            v.get(k)
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_str().map(String::from))
                        .collect()
                })
                .unwrap_or_default()
        };
        State {
            settings: Settings::read(
                v.get("settings")
                    .and_then(Value::as_object)
                    .unwrap_or(&serde_json::Map::new()),
            ),
            tombs: v
                .get("deleted")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_object().and_then(|o| Tomb::read(o).ok()))
                        .collect()
                })
                .unwrap_or_default(),
            told: texts("told").into_iter().collect(),
            took_over: v.get("tookOver").and_then(Value::as_bool).unwrap_or(false),
            bin_explained: v
                .get("binExplained")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            unreadable: texts("unreadable"),
        }
    }
}

/// What's kept: the store, the state beside it, and everything in it as the engine's `Book`.
pub struct Kept {
    /// Plenty Core's store.
    pub store: Store,
    /// The state beside it.
    pub state: State,
    /// Every record not in the bin.
    pub book: Book,
    dir: PathBuf,
}

fn load<R: Record>(store: &Store, kind: &str) -> Vec<R> {
    let mut out: Vec<R> = store
        .list(COLLECTION)
        .unwrap_or_default()
        .into_iter()
        .filter(|s| !s.deleted && split_id(&s.id).is_some_and(|(k, _)| k == kind))
        .filter_map(|s| s.data.as_object().and_then(|o| R::read(o).ok()))
        .collect();
    // in the order they were made, as 0.2.1's lists were
    out.sort_by(|a, b| {
        a.updated()
            .cmp(&b.updated())
            .then_with(|| a.id().cmp(b.id()))
    });
    out
}

impl Kept {
    /// Opens what's kept in `dir` (the app's folder for Budget: `files/budget-rs` on the phone).
    pub fn open(dir: &Path) -> Result<Kept, Problem> {
        fs::create_dir_all(dir)?;
        let store = Store::open(&dir.join("store"))?;
        let state = fs::read_to_string(dir.join(STATE_FILE))
            .ok()
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
            .map(|v| State::from_json(&v))
            .unwrap_or_default();
        let mut k = Kept {
            store,
            state,
            book: Book::default(),
            dir: dir.to_path_buf(),
        };
        k.reload();
        Ok(k)
    }

    /// Reads every record from the store again.
    pub fn reload(&mut self) {
        self.book = Book {
            accounts: load(&self.store, Account::KIND),
            categories: load(&self.store, Category::KIND),
            txns: load(&self.store, Txn::KIND),
            plans: load(&self.store, Plan::KIND),
            recurring: load(&self.store, Recurring::KIND),
            goals: load(&self.store, Goal::KIND),
            receipts: load(&self.store, Receipt::KIND),
            tombs: self.state.tombs.clone(),
        };
    }

    /// Writes the state file (written whole, then moved over the old one).
    pub fn save_state(&mut self) -> Result<(), Problem> {
        self.state.tombs = self.book.tombs.clone();
        let tmp = self.dir.join(format!("{STATE_FILE}.tmp"));
        fs::write(
            &tmp,
            serde_json::to_vec(&self.state.to_json()).map_err(|_| Problem("state".into()))?,
        )?;
        fs::rename(&tmp, self.dir.join(STATE_FILE))?;
        Ok(())
    }

    /// Keeps one record as it now is (in the book and the store).
    pub fn save<R: Record>(&self, r: &R, now: i64) -> Result<(), Problem> {
        self.store.put(
            COLLECTION,
            &server_id(R::KIND, r.id()),
            Value::Object(r.stored()),
            now,
        )?;
        Ok(())
    }

    /// Keeps every record of the book (the takeover, a backup brought in).
    pub fn save_all(&mut self, now: i64) -> Result<(), Problem> {
        fn all<R: Record>(k: &Kept, l: &[R], now: i64) -> Result<(), Problem> {
            for r in l {
                k.save(r, now)?;
            }
            Ok(())
        }
        all(self, &self.book.accounts, now)?;
        all(self, &self.book.categories, now)?;
        all(self, &self.book.txns, now)?;
        all(self, &self.book.plans, now)?;
        all(self, &self.book.recurring, now)?;
        all(self, &self.book.goals, now)?;
        all(self, &self.book.receipts, now)?;
        self.save_state()
    }

    /// A photo kept by its hash, when it's what its name says (refused otherwise).
    pub fn keep_photo(&self, name: &str, bytes: &[u8]) -> Result<bool, Problem> {
        if !budget::photos::acceptable(name, bytes) {
            return Ok(false);
        }
        let (hash, _) = self
            .store
            .keep_file(&mut &bytes[..], budget::photos::MAX_BYTES)?;
        Ok(hash.as_str() == name)
    }

    /// Whether this phone has a photo.
    pub fn has_photo(&self, name: &str) -> bool {
        FileHash::parse(name).is_some_and(|h| self.store.has_file(&h))
    }

    /// The folder.
    pub fn dir(&self) -> &Path {
        &self.dir
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use budget::record::EXPENSE;

    #[test]
    fn kept_records_come_back_and_the_state_too() {
        let d = tempfile::tempdir().unwrap();
        let mut k = Kept::open(d.path()).unwrap();
        let t = Txn::new("t1", EXPENSE, 1250, "a", "2026-12-01", 5);
        k.save(&t, 5).unwrap();
        k.state.settings.rollover = false;
        k.state.told.insert("r1:2026-12-22".into());
        k.book.tombs.push(Tomb {
            id: "g1".into(),
            kind: "goal".into(),
            rev: 3,
            updated: 4,
        });
        k.save_state().unwrap();
        let again = Kept::open(d.path()).unwrap();
        assert_eq!(again.book.txns, vec![t]);
        assert!(!again.state.settings.rollover);
        assert!(again.state.told.contains("r1:2026-12-22"));
        assert_eq!(again.book.tombs.len(), 1);
    }

    #[test]
    fn photos_are_kept_by_their_names() {
        let d = tempfile::tempdir().unwrap();
        let k = Kept::open(d.path()).unwrap();
        let mut jpeg = vec![0xFF, 0xD8, 0xFF, 0xE0];
        jpeg.extend_from_slice(&[3; 64]);
        let name = budget::photos::hash(&jpeg);
        assert!(!k.keep_photo(&"A".repeat(43), &jpeg).unwrap());
        assert!(k.keep_photo(&name, &jpeg).unwrap());
        assert!(k.has_photo(&name));
    }
}
