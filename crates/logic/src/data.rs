//! Your data (handover §7.5, §9.5): Budget's own backup file both ways (`plenty-budget-backup.json`, or `.zip` with
//! the photos; bringing one in only adds what's missing), Bring in a statement (CSV, QIF or OFX, then "Which account
//! is it for?", adding only what isn't here), Export activity as CSV, Transfer between devices (the backup file),
//! Backups (Plenty Core's schedule), the settings file and Plenty Connect's settings copy, and What's stored.
//! Everything is read and written through the engine, so 0.2.1 reads what this writes and the other way.

use budget::statement::{self, Row};
use plenty_backup::schedule::{self, Every};
use serde_json::{json, Map, Value};

use crate::keep::{Kept, Problem};
use crate::phone::{ids, Phone};
use crate::{count, fill, w};

/// Settings as a settings file (`plenty_settings`) and the settings copy: the shared ones and Budget's (this
/// phone's own keys left out).
pub fn settings_json(k: &Kept) -> Value {
    let mut budget_keys = k.state.settings.json();
    for key in budget::settings::PHONE_ONLY {
        budget_keys.remove(key);
    }
    let mut o = Map::new();
    o.insert("plenty_settings".into(), json!(1));
    o.insert("app".into(), json!(crate::APP_ID));
    o.insert("Prefs".into(), Value::Object(k.state.shared.to_prefs()));
    o.insert(budget::settings::FILE.into(), Value::Object(budget_keys));
    Value::Object(o)
}

/// Takes settings from a settings file or another device's copy: every shared one but this phone's screenshots, and
/// Budget's own (read by 0.2.1's rules; this phone's own keys stay). Returns how many.
pub fn take_settings(k: &mut Kept, v: &Value) -> usize {
    let Some(o) = v.as_object() else { return 0 };
    let mut n = 0;
    if let Some(p) = o.get("Prefs").and_then(Value::as_object) {
        for (key, val) in p {
            let value = match val {
                Value::Bool(b) => plenty_ui::settings::Value::Bool(*b),
                Value::Number(x) => plenty_ui::settings::Value::Int(x.as_i64().unwrap_or(0)),
                Value::String(s) => plenty_ui::settings::Value::Text(s.clone()),
                _ => continue,
            };
            if key == "plenty_secure_screen" || key == "plenty_screenshots_asked" {
                continue;
            }
            if k.state.shared.set(key, &value) {
                n += 1;
            }
        }
    }
    if let Some(m) = o.get(budget::settings::FILE).and_then(Value::as_object) {
        let mut merged = k.state.settings.json();
        for (key, val) in m {
            if !budget::settings::PHONE_ONLY.contains(&key.as_str()) {
                merged.insert(key.clone(), val.clone());
                n += 1;
            }
        }
        k.state.settings = budget::settings::Settings::read(&merged);
    }
    let _ = k.save_state();
    n
}

/// Budget's backup file (Choose what to export, Transfer between devices, Backups): its name and bytes.
pub fn backup(k: &Kept) -> Option<(String, Vec<u8>)> {
    budget::backup::export(&k.book, |h| k.photo(h)).ok()
}

/// Export everything and Transfer between devices: (name, type, bytes).
pub fn export_everything(k: &Kept) -> Option<(String, String, Vec<u8>)> {
    backup(k).map(|(n, b)| {
        let mime = if n.ends_with(".zip") {
            "application/zip"
        } else {
            "application/json"
        };
        (n, mime.into(), b)
    })
}

/// Brings in Budget's backup file (only what's missing; photos checked against their names). Returns what to say.
pub fn bring_in(k: &mut Kept, phone: &dyn Phone, bytes: &[u8]) -> Result<String, String> {
    let has = |h: &str| k.has_photo(h);
    let mut book = k.book.clone();
    let got = budget::backup::bring_in(&mut book, bytes, has).map_err(|_| w("bd_not_backup"))?;
    for (name, b) in &got.photos {
        let _ = k.keep_photo(name, b);
    }
    k.book = book;
    k.commit(phone.now()).map_err(|p| p.0)?;
    crate::act::changed(phone);
    Ok(got.words())
}

/// A statement read: its lines and the words for "Which account is it for?". An error in words when the file is
/// too big or has nothing readable.
pub fn read_statement(
    name: &str,
    bytes: &[u8],
    date_words: impl Fn(jiff::civil::Date) -> String,
) -> Result<(Vec<Row>, String), String> {
    if bytes.len() > statement::MAX_BYTES {
        return Err(w("im_too_big"));
    }
    let text = String::from_utf8_lossy(bytes);
    let rows = statement::parse(name, &text);
    let Some((from, to)) = statement::span(&rows) else {
        return Err(w("im_nothing"));
    };
    let ask = fill(
        "im_ask",
        &[&rows.len().to_string(), &date_words(from), &date_words(to)],
    );
    Ok((rows, ask))
}

/// The statement's lines added to `account`, only what isn't here yet: "Added 40. Skipped 2 already here."
pub fn add_statement(
    k: &mut Kept,
    phone: &dyn Phone,
    rows: &[Row],
    account: &str,
) -> Result<String, Problem> {
    let mut ids = ids(phone);
    let (add, skipped) = statement::new_entries(rows, account, &k.book.txns, &mut ids, phone.now());
    let n = add.len();
    crate::act::add_txns(k, add, phone)?;
    Ok(statement::done_words(n, skipped))
}

/// Export activity as CSV: (name, bytes).
pub fn activity_csv(k: &Kept) -> (String, Vec<u8>) {
    (
        budget::export::FILE_NAME.into(),
        budget::export::activity_csv(&k.book).into_bytes(),
    )
}

/// Backups: how often.
pub fn every(k: &Kept) -> Every {
    Every::from_name(&k.state.own.backup_every)
}

/// How many stay in the folder.
pub fn keep(k: &Kept) -> usize {
    schedule::default_keep(every(k), k.state.own.backup_keep)
}

/// Whether a scheduled backup is due now.
pub fn due(k: &Kept, joined: bool, now_ms: i64) -> bool {
    let o = &k.state.own;
    let somewhere = o.backup_folder.is_some() || (joined && o.backup_to_connect);
    somewhere && schedule::due(every(k), o.backup_last, now_ms)
}

/// Notes how a backup went.
pub fn noted(k: &mut Kept, made: &Result<(), String>, now_ms: i64) {
    match made {
        Ok(()) => {
            k.state.own.backup_last = now_ms;
            k.state.own.backup_problem = None;
        }
        Err(e) => k.state.own.backup_problem = Some(e.clone()),
    }
    let _ = k.save_state();
}

/// A picked folder's name from its address.
pub fn folder_name(tree: &str) -> String {
    let id = tree.rsplit('/').next().unwrap_or(tree);
    let id = id
        .replace("%3A", ":")
        .replace("%2F", "/")
        .replace("%20", " ");
    let name = id.rsplit(['/', ':']).find(|s| !s.is_empty()).unwrap_or("");
    if name.is_empty() || name == "primary" {
        "Phone storage".into()
    } else {
        name.to_string()
    }
}

/// The Backups page (Plenty Core's), with the 8 MB note for Plenty Connect's copy.
pub fn backups_page(
    k: &Kept,
    password: bool,
    joined: bool,
    now_ms: i64,
) -> plenty_ui::settings::Page {
    let o = &k.state.own;
    let mut p = plenty_ui::settings::backups(&plenty_ui::settings::Backups {
        folder: o.backup_folder.as_deref().map(folder_name),
        every: o.backup_every.clone(),
        password,
        joined,
        to_connect: o.backup_to_connect,
        last: o.backup_last,
        now: now_ms,
        problem: o.backup_problem.clone(),
        keep: keep(k),
    });
    if joined {
        p.sections.push(plenty_ui::settings::make::section(
            None,
            vec![plenty_ui::settings::make::note(&w("bk_connect_8mb"))],
        ));
    }
    p
}

/// The most a backup on Plenty Connect may be (a backup with photos over this stays in the folder only).
pub const CONNECT_MAX: usize = 8 * 1024 * 1024;

/// What's stored, for its dialog (counts only), naming 0.2.1's files that couldn't be read.
pub fn whats_stored(k: &Kept) -> String {
    let b = &k.book;
    let binned = k
        .store
        .bin(budget::sync::COLLECTION)
        .map(|x| x.len())
        .unwrap_or(0);
    let mut lines = vec![
        count("ws_accounts", b.accounts.len() as i64),
        count("ws_entries", b.txns.len() as i64),
        count("ws_categories", b.categories.len() as i64),
        count("ws_plans", b.plans.len() as i64),
        count("ws_bills", b.recurring.len() as i64),
        count("ws_goals", b.goals.len() as i64),
        count("ws_receipts", b.receipts.len() as i64),
        count(
            "ws_photos",
            b.named_photos().iter().filter(|h| k.has_photo(h)).count() as i64,
        ),
        format!("{} · {binned}", w("plenty_bin_title")),
    ];
    for f in &k.state.unreadable {
        lines.push(fill("ws_unreadable", &[f]));
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;
    use budget::record::Txn;

    #[test]
    fn the_backup_comes_back_once_and_statements_add_only_new() {
        let d = tempfile::tempdir().unwrap();
        let mut k = Kept::open(d.path()).unwrap();
        let f = Fake::new(1_796_511_600_000, None);
        let accounts = budget::starter::accounts(&budget::starter::choices(), 1).unwrap();
        crate::act::set_up(&mut k, accounts, "both", &f).unwrap();
        let t = Txn::new("t1", "expense", 1250, "a_spending", "2026-12-05", 1);
        crate::act::save_txn(&mut k, t, &f).unwrap();
        let (name, bytes) = backup(&k).unwrap();
        assert_eq!(name, "plenty-budget-backup.json");
        let d2 = tempfile::tempdir().unwrap();
        let mut k2 = Kept::open(d2.path()).unwrap();
        assert_eq!(
            bring_in(&mut k2, &f, &bytes).unwrap(),
            "Added 3 accounts, 13 categories and 1 transactions."
        );
        assert_eq!(k2.book.txns.len(), 1);
        assert!(bring_in(&mut k2, &f, b"{}").is_err());
        let csv = "Date,Amount,Description\n05/12/2026,-12.50,\n06/12/2026,-9.95,Bakery\n";
        let (rows, ask) = read_statement("s.csv", csv.as_bytes(), budget::dates::key).unwrap();
        assert_eq!(ask, "Found 2 lines from 2026-12-05 to 2026-12-06.");
        assert_eq!(
            add_statement(&mut k, &f, &rows, "a_spending").unwrap(),
            "Added 1. Skipped 1 already here."
        );
        let (n, csv_out) = activity_csv(&k);
        assert_eq!(n, "plenty-budget-activity.csv");
        assert!(String::from_utf8(csv_out)
            .unwrap()
            .starts_with("Date,Type,Account"));
        let s = settings_json(&k);
        assert!(s["plenty_budget"].get("welcomed").is_none());
        k.state.settings.rollover = false;
        let copy = settings_json(&k);
        assert!(take_settings(&mut k2, &copy) > 0);
        assert!(!k2.state.settings.rollover);
        assert!(whats_stored(&k).contains("2 entries"));
    }
}
