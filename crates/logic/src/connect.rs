//! One round with Plenty Connect (protocol v1, collection `budget`, 0.2.1's `BudgetSync`): whether the server keeps
//! receipt photos (`hello.features`); on a first sync, everyone else's changes come down before anything goes up;
//! then the photos of receipts waiting to go (by hash: a receipt whose photo couldn't go waits too), every change
//! and delete in batches of 200 (`lastWins`), then the server's changes down, then the photos the receipts here name
//! (30 at most a round, none when Keep receipt photos is off). A server without the `budget` collection: Budget
//! stops quietly and tries again an hour later. The network is reached only through [`Server`].

use std::collections::HashSet;

use budget::record::{Account, Category, Goal, Plan, Receipt, Record, Recurring, Txn};
use budget::store::{self, Book};
use budget::sync::{self as rules, Source, BATCH, COLLECTION, UNKNOWN, WAIT};
use serde_json::{json, Value};

use crate::keep::Kept;
use crate::phone::Phone;
use crate::{fill, w};

/// The server, as a round needs it (plenty-sync's `Client` on the phone, a fake in tests).
pub trait Server {
    /// A signed call. An error's text starts with its code when the server gave one (`unknown-collection: …`).
    fn call(&self, method: &str, path: &str, body: Option<&Value>) -> Result<Value, String>;
    /// Sends a file (`/api/v1/files`): its hash as the server names it.
    fn upload(&self, bytes: &[u8], mime: &str) -> Result<String, String>;
    /// Fetches a file.
    fn download(&self, path: &str) -> Result<Vec<u8>, String>;
    /// Your person id.
    fn person(&self) -> Option<String>;
    /// What the server says about itself (`hello`).
    fn hello(&self) -> Option<Value> {
        None
    }
}

/// The most pages one pull takes.
pub const MAX_PAGES: usize = 50;

struct Out {
    kind: String,
    id: String,
    rev: i64,
    deleted: bool,
    data: Option<budget::json::Obj>,
}

fn collect<R: Record>(list: &[R], photos_on: bool, held: &HashSet<String>, out: &mut Vec<Out>) {
    for r in store::dirty(list) {
        if R::KIND == Receipt::KIND && held.contains(r.id()) {
            continue;
        }
        out.push(Out {
            kind: R::KIND.into(),
            id: r.id().into(),
            rev: r.meta().rev,
            deleted: false,
            data: Some(rules::data(r, photos_on)),
        });
    }
}

fn is_unknown(e: &str) -> bool {
    UNKNOWN.iter().any(|c| e.starts_with(c))
}

/// Sends photos of receipts waiting to go up. Gives the receipts to hold back this time.
fn photos_up(
    k: &mut Kept,
    server: &dyn Server,
    problems: &mut Vec<String>,
) -> Result<HashSet<String>, String> {
    let mut held = HashSet::new();
    if !k.state.own.photos_on {
        return Ok(held);
    }
    let waiting: Vec<Receipt> = store::dirty(&k.book.receipts)
        .into_iter()
        .cloned()
        .collect();
    for r in waiting {
        for f in &r.files {
            if k.state.own.photos_up.contains(&f.hash) {
                continue;
            }
            let Some(bytes) = k.photo(&f.hash) else {
                continue;
            };
            match server.upload(&bytes, &f.kind) {
                Ok(h) if h == f.hash => {
                    k.state.own.photos_up.insert(f.hash.clone());
                }
                Ok(_) => {
                    held.insert(r.id.clone());
                    break;
                }
                Err(e) if is_unknown(&e) => return Err(e),
                Err(e) => {
                    problems.push(e);
                    held.insert(r.id.clone());
                    break;
                }
            }
        }
    }
    Ok(held)
}

fn send(k: &mut Kept, server: &dyn Server, problems: &mut Vec<String>) -> Result<(), String> {
    let photos_on = k.state.own.photos_on;
    let held = photos_up(k, server, problems)?;
    let b = &k.book;
    let mut out = Vec::new();
    collect(&b.accounts, photos_on, &held, &mut out);
    collect(&b.categories, photos_on, &held, &mut out);
    collect(&b.goals, photos_on, &held, &mut out);
    collect(&b.recurring, photos_on, &held, &mut out);
    collect(&b.plans, photos_on, &held, &mut out);
    collect(&b.receipts, photos_on, &held, &mut out);
    collect(&b.txns, photos_on, &held, &mut out);
    for t in &b.tombs {
        out.push(Out {
            kind: t.kind.clone(),
            id: t.id.clone(),
            rev: t.rev,
            deleted: true,
            data: None,
        });
    }
    for batch in out.chunks(BATCH) {
        let changes: Vec<Value> = batch
            .iter()
            .map(|o| {
                let mut c = json!({
                    "c": COLLECTION,
                    "id": rules::server_id(&o.kind, &o.id),
                    "base": o.rev,
                    "share": "private",
                    "deleted": o.deleted,
                });
                if let (Some(d), Some(m)) = (&o.data, c.as_object_mut()) {
                    m.insert("data".into(), Value::Object(d.clone()));
                }
                c
            })
            .collect();
        let answer = server.call(
            "POST",
            "/api/v1/sync",
            Some(&json!({"lastWins": true, "changes": changes})),
        )?;
        let results = answer
            .get("results")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        for (o, r) in batch.iter().zip(results.iter()) {
            let code = r.get("error").and_then(Value::as_str).unwrap_or("");
            let message = r.get("message").and_then(Value::as_str).map(str::to_string);
            if r.get("ok").and_then(Value::as_bool) == Some(true) {
                let rev = r.get("rev").and_then(Value::as_i64).unwrap_or(0);
                if o.deleted {
                    rules::tomb_sent(&mut k.book, &o.id);
                } else if let Some(d) = &o.data {
                    rules::sent(&mut k.book, &o.kind, &o.id, rev, d, photos_on);
                }
            } else if r.get("conflict").and_then(Value::as_bool) == Some(true) {
                conflict(&mut k.book, o, r.get("current"));
            } else if UNKNOWN.contains(&code) {
                return Err(code.to_string());
            } else if WAIT.contains(&code) {
                problems.push(message.unwrap_or_else(|| w("bd_sync_wait")));
            } else {
                problems.push(message.unwrap_or_else(|| w("bd_sync_refused")));
                if o.deleted {
                    rules::tomb_sent(&mut k.book, &o.id);
                }
            }
        }
    }
    Ok(())
}

/// The server already had a newer one: it's taken here as the server has it (gone, if gone there).
fn conflict(book: &mut Book, o: &Out, current: Option<&Value>) {
    if o.deleted {
        rules::tomb_sent(book, &o.id);
        return;
    }
    let data = current
        .filter(|c| c.get("deleted").and_then(Value::as_bool) != Some(true))
        .and_then(|c| c.get("data"))
        .and_then(Value::as_object);
    match data {
        None => {
            forget(book, &o.kind, &o.id);
        }
        Some(d) => {
            let rev = current
                .and_then(|c| c.get("rev"))
                .and_then(Value::as_i64)
                .unwrap_or(0);
            mark_clean(book, &o.kind, &o.id);
            rules::take(
                book,
                &o.kind,
                &o.id,
                d,
                &Source {
                    rev,
                    owner: String::new(),
                    share: "private".into(),
                    server: true,
                },
            );
        }
    }
}

fn mark_clean(book: &mut Book, kind: &str, id: &str) {
    fn m<R: Record>(l: &mut [R], id: &str) {
        if let Some(r) = l.iter_mut().find(|r| r.id() == id) {
            r.meta_mut().dirty = false;
        }
    }
    match kind {
        Account::KIND => m(&mut book.accounts, id),
        Category::KIND => m(&mut book.categories, id),
        Txn::KIND => m(&mut book.txns, id),
        Recurring::KIND => m(&mut book.recurring, id),
        Goal::KIND => m(&mut book.goals, id),
        Plan::KIND => m(&mut book.plans, id),
        Receipt::KIND => m(&mut book.receipts, id),
        _ => {}
    }
}

fn forget(book: &mut Book, kind: &str, id: &str) {
    mark_clean(book, kind, id);
    rules::deleted(book, kind, id);
}

fn pull(k: &mut Kept, server: &dyn Server, me: &str) -> Result<(), String> {
    for _ in 0..MAX_PAGES {
        let since = k.state.own.since;
        let answer = server.call(
            "GET",
            &format!("/api/v1/sync?c={COLLECTION}&since={since}&limit=500"),
            None,
        )?;
        for ch in answer
            .get("changes")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
        {
            let Some(sid) = ch.get("id").and_then(Value::as_str) else {
                continue;
            };
            let Some((kind, id)) = rules::split_id(sid) else {
                continue;
            };
            let data = ch.get("data").and_then(Value::as_object);
            let deleted = ch.get("deleted").and_then(Value::as_bool) == Some(true);
            match (deleted, data) {
                (false, Some(d)) => {
                    let owner = ch
                        .get("owner")
                        .and_then(Value::as_str)
                        .filter(|o| *o != me)
                        .unwrap_or("")
                        .to_string();
                    rules::take(
                        &mut k.book,
                        kind,
                        id,
                        d,
                        &Source {
                            rev: ch.get("rev").and_then(Value::as_i64).unwrap_or(0),
                            owner,
                            share: ch
                                .get("share")
                                .and_then(Value::as_str)
                                .unwrap_or("private")
                                .to_string(),
                            server: true,
                        },
                    );
                }
                _ => {
                    rules::deleted(&mut k.book, kind, id);
                }
            }
        }
        let until = answer.get("until").and_then(Value::as_i64).unwrap_or(since);
        k.state.own.since = until;
        let more = answer.get("more").and_then(Value::as_bool) == Some(true) && until > since;
        if !more {
            return Ok(());
        }
    }
    Ok(())
}

/// Fetches photos the receipts here name but don't have (30 at most), when Keep receipt photos is on.
fn photos_down(k: &Kept, server: &dyn Server) {
    if !k.state.own.photos_on || !k.state.settings.keep_photos {
        return;
    }
    let mut left = budget::photos::MAX_DOWNLOADS;
    let mut asked = HashSet::new();
    for r in &k.book.receipts {
        for f in &r.files {
            if left == 0 {
                return;
            }
            if k.has_photo(&f.hash) || !asked.insert(f.hash.clone()) {
                continue;
            }
            left -= 1;
            if let Ok(bytes) = server.download(&format!("/api/v1/files/{}", f.hash)) {
                let _ = k.keep_photo(&f.hash, &bytes);
            }
        }
    }
}

fn round_inner(k: &mut Kept, server: &dyn Server, me: &str) -> Result<Option<String>, String> {
    k.state.own.photos_on = server
        .hello()
        .and_then(|h| h.get("features").and_then(Value::as_array).cloned())
        .is_some_and(|f| f.iter().any(|x| x.as_str() == Some(rules::PHOTO_FEATURE)));
    if k.state.own.since == 0 {
        pull(k, server, me)?;
    }
    let mut problems = Vec::new();
    if k.state.own.send_budget {
        send(k, server, &mut problems)?;
    }
    pull(k, server, me)?;
    photos_down(k, server);
    Ok(match problems.len() {
        0 => None,
        1 => problems.pop(),
        n => problems
            .first()
            .map(|p| format!("{p} {}", fill("bd_sync_more", &[&(n - 1).to_string()]))),
    })
}

/// One whole round. Returns a problem the server gave, in words (the rest still went); an error when the round
/// couldn't run. A server without Budget's collection is left alone for an hour, quietly.
pub fn round(
    k: &mut Kept,
    phone: &dyn Phone,
    server: &dyn Server,
    forced: bool,
) -> Result<Option<String>, String> {
    let Some(me) = server.person() else {
        return Ok(None);
    };
    let now = phone.now();
    if !forced && now - k.state.own.old_server_at < rules::RETRY_OLD_SERVER_MS {
        return Ok(None);
    }
    let r = round_inner(k, server, &me);
    let r = match r {
        Err(e) if is_unknown(&e) => {
            k.state.own.old_server_at = now;
            Ok(None)
        }
        other => other,
    };
    k.commit(now).map_err(|p| p.0)?;
    if r.is_ok() {
        k.state.own.last_sync = now;
    }
    phone.log(&format!(
        "sync: {}",
        if r.is_ok() { "done" } else { "stopped" }
    ));
    r
}

/// The words Plenty Connect's page shows when the server can't keep photos yet.
pub fn photo_note(k: &Kept, joined: bool) -> Option<String> {
    (joined && k.state.own.last_sync > 0 && !k.state.own.photos_on)
        .then(|| w("st_server_needs_update"))
}

/// Left the server: every record counts as new for the next one and the deletions are forgotten (0.2.1's
/// `forgetServer`).
pub fn left(k: &mut Kept, phone: &dyn Phone) {
    k.book.forget_server();
    k.state.own.since = 0;
    k.state.own.last_sync = 0;
    k.state.own.last_problem = None;
    k.state.own.photos_up.clear();
    k.state.own.old_server_at = 0;
    let _ = k.commit(phone.now());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;
    use std::cell::RefCell;

    struct FakeServer {
        posted: RefCell<Vec<Value>>,
        uploads: RefCell<usize>,
    }

    impl Server for FakeServer {
        fn call(&self, method: &str, _path: &str, body: Option<&Value>) -> Result<Value, String> {
            if method == "POST" {
                let b = body.cloned().unwrap_or_default();
                let n = b["changes"].as_array().map_or(0, Vec::len);
                self.posted.borrow_mut().push(b);
                return Ok(json!({"results": vec![json!({"ok": true, "rev": 3}); n]}));
            }
            Ok(json!({"changes": [
                {"id": "txn.t_other", "rev": 5, "owner": "p1", "share": "private",
                 "data": {"_kind": "txn", "type": "expense", "cents": 990, "account": "a_spending", "date": "2026-12-04"}},
                {"id": "goal.g_gone", "rev": 6, "deleted": true}
            ], "until": 7, "more": false}))
        }
        fn upload(&self, bytes: &[u8], _m: &str) -> Result<String, String> {
            *self.uploads.borrow_mut() += 1;
            Ok(budget::photos::hash(bytes))
        }
        fn download(&self, _p: &str) -> Result<Vec<u8>, String> {
            Err("none".into())
        }
        fn person(&self) -> Option<String> {
            Some("p1".into())
        }
        fn hello(&self) -> Option<Value> {
            Some(json!({"features": [rules::PHOTO_FEATURE]}))
        }
    }

    #[test]
    fn yours_go_up_with_photos_and_others_come_down() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::open(dir.path()).unwrap();
        let f = Fake::new(1_796_511_600_000, None);
        let t = Txn::new("t1", "expense", 1250, "a_spending", "2026-12-05", 1);
        crate::act::save_txn(&mut k, t, &f).unwrap();
        let mut jpeg = vec![0xFF, 0xD8, 0xFF, 0xE0];
        jpeg.extend_from_slice(&[7; 40]);
        let h = k.keep_new_photo(&jpeg).unwrap();
        let mut r = Receipt::new("x1", "IGA", "2026-12-05", 1);
        r.files.push(budget::record::PhotoRef {
            hash: h.clone(),
            kind: "image/jpeg".into(),
            size: 44,
        });
        r.meta.dirty = true;
        k.book.receipts.push(r);
        k.book.goals.push(Goal {
            id: "g_gone".into(),
            name: "Bike".into(),
            target_cents: 1,
            account: String::new(),
            saved_cents: 0,
            by: String::new(),
            done: false,
            updated: 1,
            extra: Default::default(),
            meta: Default::default(),
        });
        k.commit(1).unwrap();
        let s = FakeServer {
            posted: RefCell::new(Vec::new()),
            uploads: RefCell::new(0),
        };
        assert_eq!(round(&mut k, &f, &s, true).unwrap(), None);
        assert_eq!(*s.uploads.borrow(), 1);
        let posted = s.posted.borrow();
        let ids: Vec<&str> = posted[0]["changes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["id"].as_str().unwrap())
            .collect();
        assert!(ids.contains(&"txn.t1") && ids.contains(&"receipt.x1"));
        let sent_receipt = posted[0]["changes"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["id"] == "receipt.x1")
            .unwrap();
        assert!(sent_receipt["data"].get("text").is_none());
        let again = Kept::open(dir.path()).unwrap();
        let t1 = store::get(&again.book.txns, "t1").unwrap();
        assert_eq!((t1.meta.rev, t1.meta.dirty), (3, false));
        assert!(store::get(&again.book.txns, "t_other").is_some());
        assert!(again.book.goals.is_empty(), "deleted on the server");
        assert_eq!(again.state.own.since, 7);
        assert!(again.state.own.photos_on);
        drop(posted);
        let mut k = again;
        left(&mut k, &f);
        assert!(k
            .book
            .txns
            .iter()
            .all(|t| t.meta.dirty && t.meta.remote.is_empty()));
    }
}
