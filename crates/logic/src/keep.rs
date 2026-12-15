//! What's kept (handover §9.1, §9.2): every record in Plenty Core's store, collection `budget`, under its server id
//! (`txn.t_…`), its data the record as 0.2.1 kept it (its fields, then its `meta`); entries, bills and goals deleted
//! wait in the store's bin for 30 days; receipt photos are the store's files, by hash. Beside the store,
//! `budget-app.json` keeps the settings, the shared settings and App lock, this phone's own (Plenty Connect's place,
//! Backups), the deletes still to tell Plenty Connect, the reminders already given and whether the takeover ran.
//!
//! Every change is made to the engine's `Book` and then [`Kept::commit`]ted: only the records that changed are
//! written. Records go to Plenty Connect through the engine's `sync` shapes (0.2.1's), never straight from the store.

use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

use budget::record::{Account, Category, Goal, Plan, Receipt, Record, Recurring, Tomb, Txn};
use budget::settings::Settings;
use budget::store::Book;
use budget::sync::{server_id, split_id, COLLECTION};
use plenty_model::source::FileHash;
use plenty_store::{Store, StoreError};
use plenty_ui::lock::Lock;
use plenty_ui::shared::Shared;
use serde_json::{json, Map, Value};

/// The app's state file, beside the store.
pub const STATE_FILE: &str = "budget-app.json";

/// Something that stopped keeping, in plain words.
#[derive(Debug, Clone, PartialEq, Eq)]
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

/// This phone's own: never exported, never sent.
#[derive(Debug, Clone, PartialEq)]
pub struct Own {
    /// Where the last pull from Plenty Connect got to.
    pub since: i64,
    /// When the last sync finished (ms), or 0.
    pub last_sync: i64,
    /// The last sync's problem, in plain words.
    pub last_problem: Option<String>,
    /// How often to sync in the background (minutes).
    pub sync_minutes: i64,
    /// What this app sends: the budget (records and photos).
    pub send_budget: bool,
    /// What this app sends: Budget's settings (Plenty Core's settings copy).
    pub send_settings: bool,
    /// The server keeps receipt photos (`hello.features`, noted at each sync).
    pub photos_on: bool,
    /// When a server last answered that it has no Budget collection (tried again an hour later).
    pub old_server_at: i64,
    /// Photos already on the server.
    pub photos_up: BTreeSet<String>,
    /// Backups: OFF, DAILY or WEEKLY (Plenty Core's page).
    pub backup_every: String,
    /// The folder backups go to (a tree address), if picked.
    pub backup_folder: Option<String>,
    /// A locked copy on Plenty Connect too.
    pub backup_to_connect: bool,
    /// When the last backup was made (ms).
    pub backup_last: i64,
    /// The last backup's problem.
    pub backup_problem: Option<String>,
    /// How many backups stay in the folder (the person's choice), else Plenty Core's.
    pub backup_keep: Option<usize>,
}

impl Default for Own {
    fn default() -> Self {
        Own {
            since: 0,
            last_sync: 0,
            last_problem: None,
            sync_minutes: 15,
            send_budget: true,
            send_settings: true,
            photos_on: false,
            old_server_at: 0,
            photos_up: BTreeSet::new(),
            // once a day, keeping 7 (family answer 20)
            backup_every: "OFF".into(),
            backup_folder: None,
            backup_to_connect: false,
            backup_last: 0,
            backup_problem: None,
            backup_keep: None,
        }
    }
}

impl Own {
    fn to_json(&self) -> Value {
        json!({
            "since": self.since,
            "last_sync": self.last_sync,
            "last_problem": self.last_problem,
            "sync_minutes": self.sync_minutes,
            "send_budget": self.send_budget,
            "send_settings": self.send_settings,
            "photos_on": self.photos_on,
            "old_server_at": self.old_server_at,
            "photos_up": self.photos_up.iter().collect::<Vec<_>>(),
            "backup_every": self.backup_every,
            "backup_folder": self.backup_folder,
            "backup_to_connect": self.backup_to_connect,
            "backup_last": self.backup_last,
            "backup_problem": self.backup_problem,
            "backup_keep": self.backup_keep,
        })
    }

    fn from_json(p: &Value) -> Own {
        let d = Own::default();
        let b = |k: &str, v: bool| p.get(k).and_then(Value::as_bool).unwrap_or(v);
        let i = |k: &str, v: i64| p.get(k).and_then(Value::as_i64).unwrap_or(v);
        let s = |k: &str| {
            p.get(k)
                .and_then(Value::as_str)
                .filter(|v| !v.is_empty())
                .map(str::to_string)
        };
        Own {
            since: i("since", 0),
            last_sync: i("last_sync", 0),
            last_problem: s("last_problem"),
            sync_minutes: i("sync_minutes", 15),
            send_budget: b("send_budget", true),
            send_settings: b("send_settings", true),
            photos_on: b("photos_on", false),
            old_server_at: i("old_server_at", 0),
            photos_up: p
                .get("photos_up")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_str().map(String::from))
                        .collect()
                })
                .unwrap_or_default(),
            backup_every: s("backup_every").unwrap_or(d.backup_every),
            backup_folder: s("backup_folder"),
            backup_to_connect: b("backup_to_connect", false),
            backup_last: i("backup_last", 0),
            backup_problem: s("backup_problem"),
            backup_keep: p
                .get("backup_keep")
                .and_then(Value::as_u64)
                .and_then(|n| usize::try_from(n).ok()),
        }
    }
}

/// The app's own state beside the store.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct State {
    /// Budget's settings (0.2.1's keys, the new Notifications ones).
    pub settings: Settings,
    /// The shared settings (look, accessibility, region, screenshots, the bin): Plenty Core's.
    pub shared: Shared,
    /// App lock.
    pub lock: Lock,
    /// This phone's own.
    pub own: Own,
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
            "Prefs": Value::Object(self.shared.to_prefs()),
            "lock": Value::Object(self.lock.to_prefs()),
            "phone": self.own.to_json(),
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
        let obj = |k: &str| {
            v.get(k)
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default()
        };
        State {
            settings: Settings::read(&obj("settings")),
            shared: if v.get("Prefs").is_some() {
                Shared::from_prefs(&obj("Prefs"))
            } else {
                Shared::default()
            },
            lock: Lock::from_prefs(&obj("lock")),
            own: Own::from_json(&v.get("phone").cloned().unwrap_or_default()),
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

/// One row of the Recycle bin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BinRow {
    /// Its server id (`txn.t_…`), for Bring it back.
    pub id: String,
    /// What it was ("Groceries, $12.50").
    pub title: String,
    /// Its kind ("Entry", "Bill", "Goal").
    pub detail: String,
    /// When it went in (ms).
    pub at: i64,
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

    /// Keeps one record as it now is (in the store).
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
        self.commit(now).map(|_| ())
    }

    /// Makes the store match the book: each record that changed is written, each one the book no longer has
    /// (deleted on the server or another device) is let go without going to the bin; the state is written too.
    /// Returns how many records were written or let go.
    pub fn commit(&mut self, now: i64) -> Result<usize, Problem> {
        let mut there: HashMap<String, Value> = self
            .store
            .list(COLLECTION)
            .unwrap_or_default()
            .into_iter()
            .filter(|s| !s.deleted)
            .map(|s| (s.id, s.data))
            .collect();
        let mut n = 0;
        fn each<R: Record>(
            k: &Kept,
            l: &[R],
            there: &mut HashMap<String, Value>,
            now: i64,
            n: &mut usize,
        ) -> Result<(), Problem> {
            for r in l {
                let sid = server_id(R::KIND, r.id());
                let v = Value::Object(r.stored());
                if there.remove(&sid).as_ref() != Some(&v) {
                    k.store.put(COLLECTION, &sid, v, now)?;
                    *n += 1;
                }
            }
            Ok(())
        }
        let b = &self.book;
        each(self, &b.accounts, &mut there, now, &mut n)?;
        each(self, &b.categories, &mut there, now, &mut n)?;
        each(self, &b.txns, &mut there, now, &mut n)?;
        each(self, &b.plans, &mut there, now, &mut n)?;
        each(self, &b.recurring, &mut there, now, &mut n)?;
        each(self, &b.goals, &mut there, now, &mut n)?;
        each(self, &b.receipts, &mut there, now, &mut n)?;
        for sid in there.keys() {
            if split_id(sid).is_some() {
                self.store.forget(COLLECTION, sid)?;
                n += 1;
            }
        }
        self.save_state()?;
        Ok(n)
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

    /// A new photo (from the scanner) kept: its hash, as the store names it.
    pub fn keep_new_photo(&self, bytes: &[u8]) -> Result<String, Problem> {
        let (hash, _) = self
            .store
            .keep_file(&mut &bytes[..], budget::photos::MAX_BYTES)?;
        Ok(hash.as_str().to_string())
    }

    /// Whether this phone has a photo.
    pub fn has_photo(&self, name: &str) -> bool {
        FileHash::parse(name).is_some_and(|h| self.store.has_file(&h))
    }

    /// A kept photo's bytes.
    pub fn photo(&self, name: &str) -> Option<Vec<u8>> {
        let h = FileHash::parse(name)?;
        let mut f = self.store.open_kept(&h).ok()?;
        let mut out = Vec::new();
        std::io::Read::read_to_end(&mut f, &mut out).ok()?;
        Some(out)
    }

    /// Lets go of photos no receipt names any more (nor one in the bin). Gives how many.
    pub fn tidy_photos(&self, now: i64) -> usize {
        let mut named = self.book.named_photos();
        for s in self.store.bin(COLLECTION).unwrap_or_default() {
            if let Some(files) = s.data.get("files").and_then(Value::as_array) {
                for f in files {
                    if let Some(h) = f.get("hash").and_then(Value::as_str) {
                        named.insert(h.to_string());
                    }
                }
            }
        }
        self.store.tidy_files(&named, now).unwrap_or(0)
    }

    /// The recycle bin, newest first: entries, bills and goals.
    pub fn bin_rows(&self) -> Vec<BinRow> {
        let w = budget::words::w;
        let mut rows: Vec<BinRow> = self
            .store
            .bin(COLLECTION)
            .unwrap_or_default()
            .into_iter()
            .filter_map(|s| {
                let (kind, _) = split_id(&s.id)?;
                let o = s.data.as_object().cloned().unwrap_or_default();
                let text = |k: &str| {
                    o.get(k)
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .trim()
                        .to_string()
                };
                let cents = |k: &str| o.get(k).and_then(Value::as_i64).unwrap_or(0);
                let style = budget::money::Style::default();
                let (title, detail) = match kind {
                    Txn::KIND => {
                        let what = [text("note"), self.category_name(&text("category"))]
                            .into_iter()
                            .find(|x| !x.is_empty())
                            .unwrap_or_else(|| w("bd_transfer"));
                        (
                            format!(
                                "{what}, {}",
                                budget::money::format(cents("cents"), &style, false)
                            ),
                            // "3 December 2026", not the kept "2026-12-03" (the Pixel check)
                            budget::dates::parse(&text("date"))
                                .map(budget::dates::day_month_year)
                                .unwrap_or_else(|| text("date")),
                        )
                    }
                    Recurring::KIND => (
                        format!(
                            "{}, {}",
                            text("title"),
                            budget::money::format(cents("cents"), &style, false)
                        ),
                        w("bm_bills"),
                    ),
                    Goal::KIND => (text("name"), w("bm_goals")),
                    _ => (text("name"), String::new()),
                };
                Some(BinRow {
                    id: s.id,
                    title,
                    detail,
                    at: s.deleted_at.unwrap_or(0),
                })
            })
            .collect();
        rows.sort_by_key(|r| std::cmp::Reverse(r.at));
        rows
    }

    /// A category's name, or "".
    pub fn category_name(&self, id: &str) -> String {
        budget::store::get(&self.book.categories, id)
            .map(|c| c.name.clone())
            .unwrap_or_default()
    }

    /// Lets go of what's been in the bin 30 days.
    pub fn tidy_bin(&self, now: i64) {
        let _ = self.store.empty_bin(now, false);
    }

    /// Empty bin: everything in it, now (photos only a binned receipt named go next tidy).
    pub fn empty_bin(&self, now: i64) {
        let _ = self.store.empty_bin(now, true);
    }

    /// The folder.
    pub fn dir(&self) -> &Path {
        &self.dir
    }
}

/// A record's fields as a plain object (for the settings copy and tests).
pub fn obj(v: &Value) -> Map<String, Value> {
    v.as_object().cloned().unwrap_or_default()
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
        k.book.txns.push(t.clone());
        assert_eq!(k.commit(5).unwrap(), 1);
        assert_eq!(k.commit(6).unwrap(), 0, "nothing changed, nothing written");
        k.state.settings.rollover = false;
        k.state.told.insert("r1:2026-12-22".into());
        k.state.own.since = 44;
        k.book.tombs.push(Tomb {
            id: "g1".into(),
            kind: "goal".into(),
            rev: 3,
            updated: 4,
        });
        k.save_state().unwrap();
        let mut again = Kept::open(d.path()).unwrap();
        assert_eq!(again.book.txns, vec![t]);
        assert!(!again.state.settings.rollover);
        assert!(again.state.told.contains("r1:2026-12-22"));
        assert_eq!(again.book.tombs.len(), 1);
        assert_eq!(again.state.own.since, 44);
        assert!(again.state.shared.hide_screens, "S4: on for a new install");
        // gone from the book (deleted elsewhere): let go, not binned
        again.book.txns.clear();
        assert_eq!(again.commit(7).unwrap(), 1);
        assert!(again.store.bin(COLLECTION).unwrap().is_empty());
        assert!(Kept::open(d.path()).unwrap().book.txns.is_empty());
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
        assert_eq!(k.photo(&name).unwrap(), jpeg);
        assert_eq!(k.keep_new_photo(&jpeg).unwrap(), name);
    }
}
