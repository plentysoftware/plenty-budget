//! The takeover of 0.2.1 (handover §9.1), run once on the first start of the Rust app: its records from
//! `files/budget/` with their sync details (nobody rejoins, nothing is sent twice), the deletes still to send, its
//! receipt photos moved into the store by hash (each checked against its name), and its settings from
//! `shared_prefs/plenty_budget.xml` (`welcomed` true means first open is skipped). The old files are only read,
//! never changed or deleted; a file 0.2.1 couldn't read is left and named in What's stored. Plenty Core's shared
//! takeover (Plenty Connect, pairing, folder sync, backups, App lock, the bin's `budget_*` entries) runs beside this.

use std::fs;
use std::path::Path;

use budget::record::Record;
use budget::settings::{Settings, FILE};
use budget::sync::{server_id, COLLECTION};
use budget::takeover as old;
use plenty_store::takeover::{read_bin, read_prefs, BIN_FILE, MAIN_PREFS};
use serde_json::{Map, Value};

use crate::keep::{Kept, Problem};
use crate::phone::Phone;

/// What the takeover found (counts only: nothing personal).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Report {
    /// Records taken over.
    pub records: usize,
    /// Photos moved into the store.
    pub photos: usize,
    /// Photos named but not here, or not what their name says (fetched by the next sync).
    pub missing: usize,
    /// Records left out by the checks.
    pub left_out: usize,
    /// Whether 0.2.1's settings were there.
    pub settings: bool,
    /// Entries, bills and goals 0.2.1 had in the bin.
    pub bin: usize,
}

fn prefs(dir: &Path) -> Option<Map<String, Value>> {
    named_prefs(dir, FILE)
}

fn named_prefs(dir: &Path, name: &str) -> Option<Map<String, Value>> {
    fs::read_to_string(dir.join("shared_prefs").join(format!("{name}.xml")))
        .ok()
        .and_then(|x| read_prefs(&x).ok())
        .map(|m| m.into_iter().map(|(k, v)| (k, v.plain())).collect())
}

/// Runs the takeover once, if 0.2.1 left anything. Safe to call on every start.
pub fn run(k: &mut Kept, phone: &dyn Phone) -> Result<Report, Problem> {
    let mut report = Report::default();
    if k.state.took_over {
        return Ok(report);
    }
    let Some(dir) = phone.app_dir() else {
        k.state.took_over = true;
        k.save_state()?;
        return Ok(report);
    };
    let folder = dir.join("files").join(old::FOLDER);
    let taken = old::read(|name| fs::read_to_string(folder.join(name)).ok());
    report.left_out = taken.left_out;
    report.records = taken.book.count();
    // photos: each moved in by its hash; a receipt keeps naming one that isn't here (it comes down later)
    let mut seen = std::collections::HashSet::new();
    for r in &taken.book.receipts {
        for f in &r.files {
            if !seen.insert(f.hash.clone()) || k.has_photo(&f.hash) {
                continue;
            }
            let Some(name) = budget::photos::file_name(&f.hash) else {
                continue;
            };
            match fs::read(folder.join("photos").join(name)) {
                Ok(bytes) if k.keep_photo(&f.hash, &bytes)? => report.photos += 1,
                _ => report.missing += 1,
            }
        }
    }
    k.book = taken.book;
    k.state.unreadable = taken.unreadable;
    if let Some(p) = prefs(&dir) {
        k.state.settings = Settings::read(&p);
        report.settings = true;
    }
    // the shared settings (look, region, screenshots, the bin) and App lock, as Plenty Core reads them for every app
    if let Some(main) = named_prefs(&dir, MAIN_PREFS).filter(|m| !m.is_empty()) {
        k.state.shared = plenty_ui::shared::Shared::from_prefs(&main);
        k.state.lock = plenty_ui::lock::Lock::from_prefs(&main);
    }
    k.state.took_over = true;
    k.save_all(phone.now())?;
    // 0.2.1's bin entries of Budget's kinds, back in the bin with their dates
    if let Ok(text) = fs::read_to_string(dir.join("files").join(BIN_FILE)) {
        for e in read_bin(&text).unwrap_or_default() {
            let (sid, data) = match old::from_bin(&e.kind, &e.data) {
                Some(old::Binned::Txn(t)) => {
                    (server_id(budget::record::Txn::KIND, &t.id), t.stored())
                }
                Some(old::Binned::Bill(r)) => (
                    server_id(budget::record::Recurring::KIND, &r.id),
                    r.stored(),
                ),
                Some(old::Binned::Goal(g)) => {
                    (server_id(budget::record::Goal::KIND, &g.id), g.stored())
                }
                None => continue,
            };
            if k.store.get(COLLECTION, &sid)?.is_some() {
                continue;
            }
            k.store.put(COLLECTION, &sid, Value::Object(data), e.at)?;
            k.store.delete(COLLECTION, &sid, e.at)?;
            report.bin += 1;
        }
    }
    phone.log(&format!(
        "takeover: {} records, {} photos, {} missing, {} left out, {} in the bin",
        report.records, report.photos, report.missing, report.left_out, report.bin
    ));
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;

    const PREFS: &str = r#"<?xml version='1.0' encoding='utf-8' standalone='yes' ?>
<map>
    <string name="tracking">sheet</string>
    <string name="period">fortnight</string>
    <int name="start_day" value="15" />
    <string name="anchor">2026-12-04</string>
    <boolean name="rollover" value="false" />
    <boolean name="keep_photos" value="true" />
    <boolean name="welcomed" value="true" />
    <string name="tab">insights</string>
</map>
"#;

    #[test]
    fn everything_0_2_1_kept_comes_across_once() {
        let app = tempfile::tempdir().unwrap();
        let old_dir = app.path().join("files/budget");
        fs::create_dir_all(old_dir.join("photos")).unwrap();
        fs::create_dir_all(app.path().join("shared_prefs")).unwrap();
        fs::write(app.path().join("shared_prefs/plenty_budget.xml"), PREFS).unwrap();
        let mut jpeg = vec![0xFF, 0xD8, 0xFF, 0xE0];
        jpeg.extend_from_slice(&[9; 80]);
        let h = budget::photos::hash(&jpeg);
        fs::write(old_dir.join("photos").join(format!("{h}.jpg")), &jpeg).unwrap();
        fs::write(old_dir.join("accounts.json"), r#"[{"id":"a_bills","name":"Bills","colour":-12624983,"icon":"receipt","startCents":0,"purpose":"","saving":false,"daily":false,"archived":false,"order":0,"updated":1,"meta":{"remote":"account.a_bills","rev":2,"dirty":false,"ownerId":"","share":"private","viewOnly":false,"phoneOnly":false}}]"#).unwrap();
        fs::write(old_dir.join("receipts.json"), format!(r#"[{{"id":"x_1","shop":"IGA","date":"2026-12-03","totalCents":2580,"items":[],"image":"","hash":"","text":"","files":[{{"hash":"{h}","type":"image/jpeg","size":84}},{{"hash":"{}","type":"image/jpeg","size":84}}],"updated":1}}]"#, "B".repeat(43))).unwrap();
        fs::write(old_dir.join("plans.json"), "{ not json").unwrap();
        fs::write(
            old_dir.join("deleted.json"),
            r#"[{"id":"t_9","kind":"txn","rev":4,"updated":5}]"#,
        )
        .unwrap();
        let store = tempfile::tempdir().unwrap();
        let phone = Fake::new(1_765_000_000_000, Some(app.path().to_path_buf()));
        let mut k = Kept::open(store.path()).unwrap();
        let r = run(&mut k, &phone).unwrap();
        assert_eq!((r.records, r.photos, r.missing), (2, 1, 1));
        assert!(r.settings);
        assert_eq!(k.state.settings.tracking, "sheet");
        assert_eq!(k.state.settings.period, "fortnight");
        assert!(k.state.settings.welcomed);
        assert_eq!(k.state.unreadable, vec!["plans.json".to_string()]);
        assert!(k.has_photo(&h));
        // kept, and nothing is sent twice
        let again = Kept::open(store.path()).unwrap();
        assert_eq!(again.book.accounts[0].meta.rev, 2);
        assert!(!again.book.accounts[0].meta.dirty);
        assert_eq!(again.book.tombs[0].id, "t_9");
        assert!(again.state.took_over);
        // the old files are untouched, and a second start does nothing
        assert!(old_dir.join("accounts.json").exists());
        let mut again = again;
        assert_eq!(run(&mut again, &phone).unwrap(), Report::default());
        // the log has counts only
        assert!(phone
            .logged
            .borrow()
            .iter()
            .all(|l| !l.contains("IGA") && !l.contains("Bills")));
    }

    #[test]
    fn a_new_install_has_nothing_to_take() {
        let app = tempfile::tempdir().unwrap();
        let store = tempfile::tempdir().unwrap();
        let phone = Fake::new(0, Some(app.path().to_path_buf()));
        let mut k = Kept::open(store.path()).unwrap();
        let r = run(&mut k, &phone).unwrap();
        assert_eq!(r.records, 0);
        assert!(!k.state.settings.welcomed);
        assert!(k.state.took_over);
    }
}
