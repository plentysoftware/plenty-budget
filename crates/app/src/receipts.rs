//! Receipts and files (handover §5.4, §5.9, §7.5): Take a photo and Choose a photo into Plenty Core's scanner with
//! Budget's preset (up to 4 pages, a grey JPEG each, 2,000 px), then Plenty Core's text reader (`plenty-ocr`, its
//! models from the APK's assets) and the engine's receipt reader into Check receipt (C4: each item its own category
//! and account; S5: Add a photo, up to four); the photo viewer; and Your data's files (Budget's backup file in and
//! out, Bring in a statement with "Which account is it for?", Export activity as CSV, Transfer between devices).

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Mutex, OnceLock};

use budget::money;
use budget::receipt::Draft;
use budget_logic::receipt::{self as checks, Saved};
use budget_logic::{fill, w};
use plenty_ui::picture::{self, Picture, Read};
use plenty_ui::scan::{self, Quad, Reader, Settings};
use slint::{ComponentHandle, Image, ModelRc, SharedString, VecModel};

use crate::screens::{account_items, amount_of, category_items, pick};
use crate::{confirm, hand_in, on, say, strings, taken_in, AppPhone, BudgetWindow, Picked, Ui};

/// A receipt being checked.
#[derive(Debug, Clone)]
pub(crate) struct Checking {
    pub(crate) draft: Draft,
    /// Each photo's bytes, by the draft's hashes (kept only on Save, when Keep receipt photos is on).
    pub(crate) photos: Vec<Vec<u8>>,
    /// The amounts as typed, one per item.
    pub(crate) amounts: Vec<String>,
    /// Paid from's chips: the accounts' ids.
    pub(crate) accounts: Vec<String>,
}

/// The photos in the viewer.
#[derive(Debug, Clone)]
pub(crate) struct Viewing {
    pub(crate) shop: String,
    pub(crate) photos: Vec<Option<Vec<u8>>>,
    pub(crate) at: usize,
    pub(crate) back: i32,
}

/// The scan in hand.
struct Scanning {
    photo: Picture,
    quad: Quad,
    found: bool,
    pages: Vec<Picture>,
    /// Another photo for the receipt being checked (S5), not a new receipt.
    more: bool,
}

static SCAN: Mutex<Option<Scanning>> = Mutex::new(None);

fn scan_lock() -> std::sync::MutexGuard<'static, Option<Scanning>> {
    SCAN.lock().unwrap_or_else(|e| e.into_inner())
}

/// The text reader, made once from the models in the APK (checked against their pins).
static READER: OnceLock<Option<plenty_ocr::ScanReader>> = OnceLock::new();

/// What the reader read for each page, and the pages as kept JPEGs: (text, jpeg) each.
type ReadPages = Vec<(String, Vec<u8>)>;

thread_local! {
    static READ: RefCell<Option<Result<ReadPages, String>>> = const { RefCell::new(None) };
}

// ---------------------------------------------------------------- the scanner

/// Take a photo (`more`: another photo of the receipt being checked).
pub(crate) fn take(win: &BudgetWindow, st: &mut Ui, phone: &dyn AppPhone, more: bool) {
    *scan_lock() = None;
    win.set_s_failed(SharedString::new());
    take_for_scan(win, phone, false, more);
    let _ = st;
}

fn take_for_scan(win: &BudgetWindow, phone: &dyn AppPhone, keep_pages: bool, more: bool) {
    let weak = win.as_weak();
    crate::with_camera(
        phone,
        Box::new(move |phone: &dyn AppPhone| {
            phone.take_photo(Box::new(move |got| {
                let Some(bytes) = got else { return };
                start_scan(weak, bytes, keep_pages, more);
            }));
        }),
    );
}

/// Choose a photo from the phone's photos, into the scanner.
fn choose_photo(win: &BudgetWindow, phone: &dyn AppPhone, more: bool) {
    let weak = win.as_weak();
    phone.pick_file(
        "image/*",
        Box::new(move |got| {
            if let Some(p) = got {
                *scan_lock() = None;
                start_scan(weak, p.bytes, false, more);
            }
        }),
    );
}

/// A photo in hand: made a phone-screen size to fit the corners on, edges looked for.
fn start_scan(weak: slint::Weak<BudgetWindow>, bytes: Vec<u8>, keep_pages: bool, more: bool) {
    std::thread::spawn(move || {
        let photo = match picture::decode(
            &bytes,
            &Read {
                max_side: 2400,
                upright: true,
            },
        ) {
            Ok(p) => p,
            Err(e) => {
                let words = e.words().to_string();
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(win) = weak.upgrade() {
                        win.set_message(words.into());
                    }
                });
                return;
            }
        };
        let found = scan::find_edges(&photo);
        let quad = found.unwrap_or_else(|| Quad::whole(photo.width, photo.height));
        {
            let mut guard = scan_lock();
            let (pages, more) = if keep_pages {
                guard
                    .take()
                    .map(|s| (s.pages, s.more))
                    .unwrap_or((Vec::new(), more))
            } else {
                (Vec::new(), more)
            };
            *guard = Some(Scanning {
                photo,
                quad,
                found: found.is_some(),
                pages,
                more,
            });
        }
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(win) = weak.upgrade() {
                show_scan(&win);
            }
        });
    });
}

fn image_of(p: &Picture) -> Image {
    let px = p.to_rgba();
    Image::from_rgba8(
        slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(&px, p.width, p.height),
    )
}

fn show_scan(win: &BudgetWindow) {
    let guard = scan_lock();
    let Some(s) = guard.as_ref() else { return };
    win.set_sc_photo(image_of(&s.photo));
    win.set_sc_width(s.photo.width as f32);
    win.set_sc_height(s.photo.height as f32);
    let c: Vec<f32> = s.quad.corners.iter().flat_map(|(x, y)| [*x, *y]).collect();
    win.set_sc_corners(ModelRc::new(VecModel::from(c)));
    let n = s.pages.len() + 1;
    win.set_sc_line(scan::title_line(n, n, s.found).into());
    win.set_sc_can_add(Settings::budget().may_add(n));
    win.set_sc_busy(false);
    win.set_screen(11);
}

/// The reader, loading the models from the APK the first time (on the screen's thread: the assets are Android's).
fn reader_ready(phone: &dyn AppPhone) -> bool {
    if READER.get().is_some() {
        return READER.get().is_some_and(Option::is_some);
    }
    let d = phone.asset(plenty_ocr::DETECTION.name);
    let r = phone.asset(plenty_ocr::RECOGNITION.name);
    let made = match (d, r) {
        (Some(d), Some(r)) => plenty_ocr::TextReader::new(d, r)
            .ok()
            .map(plenty_ocr::ScanReader),
        _ => None,
    };
    let ok = made.is_some();
    let _ = READER.set(made);
    ok
}

/// Keep this receipt: the pages straightened, cleaned and grey, made Budget's JPEGs, then read, away from the
/// screen.
fn scan_keep(win: &BudgetWindow, phone: &dyn AppPhone) {
    win.set_sc_busy(true);
    win.set_sc_busy_line(w("sc_reading").into());
    let ready = reader_ready(phone);
    let weak = win.as_weak();
    std::thread::spawn(move || {
        let taken = scan_lock().take();
        let Some(s) = taken else { return };
        let mut pages = s.pages;
        pages.push(scan::clean(&scan::straighten(&s.photo, &s.quad, 0), true));
        let result = if !ready {
            Err(w("sc_no_reader"))
        } else {
            scan::finish(&pages, &Settings::budget(), "Receipt").map(|made| {
                let reader = READER.get().and_then(Option::as_ref);
                pages
                    .iter()
                    .zip(made)
                    .map(|(p, m)| {
                        let text = reader
                            .and_then(|r| r.read(std::slice::from_ref(p)))
                            .unwrap_or_default();
                        (text, m.bytes)
                    })
                    .collect::<Vec<_>>()
            })
        };
        let more = s.more;
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(win) = weak.upgrade() {
                READ.with(|r| *r.borrow_mut() = Some(result));
                win.set_sc_busy(false);
                win.invoke_file_in(if more { "read_more:" } else { "read:" }.into());
            }
        });
    });
}

/// The pages read: Check receipt opens (or, for another photo, its items go under the others).
fn read_done(win: &BudgetWindow, st: &mut Ui, phone: &dyn AppPhone, more: bool) {
    let Some(result) = READ.with(|r| r.borrow_mut().take()) else {
        return;
    };
    let pages = match result {
        Ok(p) => p,
        Err(e) => {
            crate::screens::go_tab(win, st, phone, 2);
            win.set_s_failed(e.into());
            return;
        }
    };
    let all_text: String = pages
        .iter()
        .map(|(t, _)| t.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    if all_text.trim().is_empty() && !more {
        crate::screens::go_tab(win, st, phone, 2);
        win.set_s_failed(w("sc_failed").into());
        return;
    }
    phone.log(&format!("receipt: {} pages read", pages.len()));
    if more {
        if let Some(c) = st.checking.as_mut() {
            let k = st.k.clone();
            let t = crate::kept::lock(&k);
            for (text, bytes) in pages {
                let hash = budget::photos::hash(&bytes);
                if checks::add_photo(&t, phone, &mut c.draft, &text, &hash) {
                    c.photos.push(bytes);
                }
            }
            c.amounts = c
                .draft
                .items
                .iter()
                .map(|i| money::for_box(i.1, '.'))
                .collect();
        }
    } else {
        let mut it = pages.into_iter();
        let Some((text, bytes)) = it.next() else {
            return;
        };
        let hash = budget::photos::hash(&bytes);
        let mut c = {
            let t = st.t();
            let draft = checks::start(&t, phone, &text, &hash);
            Checking {
                draft,
                photos: vec![bytes],
                amounts: Vec::new(),
                accounts: Vec::new(),
            }
        };
        {
            let t = st.t();
            for (text, bytes) in it {
                let hash = budget::photos::hash(&bytes);
                if checks::add_photo(&t, phone, &mut c.draft, &text, &hash) {
                    c.photos.push(bytes);
                }
            }
        }
        c.amounts = c
            .draft
            .items
            .iter()
            .map(|i| money::for_box(i.1, '.'))
            .collect();
        st.checking = Some(c);
    }
    show_check(win, st, phone);
    win.set_screen(12);
}

// ---------------------------------------------------------------- Check receipt

pub(crate) fn show_check(win: &BudgetWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let style = st.style(phone);
    let accounts: Vec<(String, String)> = st
        .t()
        .book
        .active_accounts()
        .iter()
        .map(|a| (a.id.clone(), a.name.clone()))
        .collect();
    let keep = st.t().state.settings.keep_photos;
    let (items, check, total, date) = {
        let t = st.t();
        let Some(c) = st.checking.as_ref() else {
            return;
        };
        let d = &c.draft;
        let items: Vec<BReceiptItem> = d
            .items
            .iter()
            .enumerate()
            .map(|(i, it)| BReceiptItem {
                name: it.0.clone().into(),
                amount: c
                    .amounts
                    .get(i)
                    .cloned()
                    .unwrap_or_else(|| money::for_box(it.1, '.'))
                    .into(),
                category: if it.2.is_empty() {
                    w("sc_no_category")
                } else {
                    budget_logic::views::category_name(&t.book, &it.2)
                }
                .into(),
                account: t.book.account_name(&it.3).into(),
                other: it.3 != d.paid_from,
            })
            .collect();
        (
            items,
            checks::check_line(d, &style),
            money::format(d.items_total(), &style, false),
            d.date,
        )
    };
    let Some(c) = st.checking.as_mut() else {
        return;
    };
    c.accounts = accounts.iter().map(|(i, _)| i.clone()).collect();
    win.set_cr_photos(ModelRc::new(VecModel::from(
        c.photos
            .iter()
            .filter_map(|b| crate::picture_image(b, 200))
            .collect::<Vec<_>>(),
    )));
    win.set_cr_photo_line(
        if keep {
            format!("{} · {}", w("sc_photo_kept"), w("sc_photo_tap"))
        } else {
            w("sc_photo_not_kept")
        }
        .into(),
    );
    win.set_cr_can_add_photo(checks::may_add_photo(&c.draft));
    win.set_cr_shop(c.draft.shop.clone().into());
    win.set_cr_accounts(strings(accounts.iter().map(|(_, n)| n.clone()).collect()));
    win.set_cr_paid(
        accounts
            .iter()
            .position(|(i, _)| *i == c.draft.paid_from)
            .map_or(-1, |i| i as i32),
    );
    win.set_cr_items(ModelRc::new(VecModel::from(items)));
    win.set_cr_check(check.into());
    win.set_cr_save(fill("sc_save", &[&total]).into());
    let shown = crate::show_date_of(st, phone, date);
    win.set_cr_date(shown.into());
}

/// Reads the boxes into the draft (the shop, each amount typed).
fn take_boxes(win: &BudgetWindow, st: &mut Ui) {
    let shop = win.get_cr_shop().trim().to_string();
    if let Some(c) = st.checking.as_mut() {
        c.draft.shop = shop;
        for (i, it) in c.draft.items.iter_mut().enumerate() {
            if let Some(t) = c.amounts.get(i) {
                it.1 = amount_of(t, true).unwrap_or(0);
            }
        }
    }
}

fn save_receipt(win: &BudgetWindow, st: &mut Ui, phone: &dyn AppPhone, anyway: bool) {
    take_boxes(win, st);
    let Some(c) = st.checking.clone() else { return };
    let keep = st.t().state.settings.keep_photos;
    if keep {
        let t = st.t();
        for (h, b) in c.draft.photos.iter().zip(c.photos.iter()) {
            let _ = t.keep_photo(h, b);
        }
    }
    let r = {
        let mut t = st.t();
        checks::save(&mut t, phone, &c.draft, anyway)
    };
    match r {
        Ok(Saved::LooksSaved) => confirm(
            win,
            st,
            "receipt_anyway",
            &w("sc_check_title"),
            &w("sc_duplicate"),
            &w("sc_save_anyway"),
            &w("cancel"),
            false,
        ),
        Ok(Saved::Nothing) => say(win, Some(w("sc_save_none"))),
        Ok(s) => {
            st.checking = None;
            crate::screens::go_tab(win, st, phone, 1);
            say(win, Some(checks::words(&s)));
        }
        Err(p) => say(win, Some(p.0)),
    }
}

/// A date picked for the receipt.
pub(crate) fn date_picked(win: &BudgetWindow, st: &mut Ui, phone: &dyn AppPhone, iso: &str) {
    take_boxes(win, st);
    if let (Some(c), Some(d)) = (st.checking.as_mut(), budget::dates::parse(iso)) {
        c.draft.date = d;
    }
    show_check(win, st, phone);
}

/// A category or account picked for an item (`category:3`, `account:3`).
pub(crate) fn picked(win: &BudgetWindow, st: &mut Ui, phone: &dyn AppPhone, what: &str, id: &str) {
    let (kind, at) = what.split_once(':').unwrap_or((what, ""));
    let i: usize = at.parse().unwrap_or(usize::MAX);
    if let Some(it) = st.checking.as_mut().and_then(|c| c.draft.items.get_mut(i)) {
        if kind == "category" {
            it.2 = if id == "none" {
                String::new()
            } else {
                id.into()
            };
        } else {
            it.3 = id.into();
        }
    }
    show_check(win, st, phone);
}

/// The photo viewer for a saved receipt (Scan's Recent receipts).
pub(crate) fn view_receipt(win: &BudgetWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    let found = {
        let t = st.t();
        budget::store::get(&t.book.receipts, id).map(|r| {
            (
                r.shop.clone(),
                r.files.iter().map(|f| t.photo(&f.hash)).collect::<Vec<_>>(),
            )
        })
    };
    let Some((shop, photos)) = found else { return };
    if photos.is_empty() {
        say(win, Some(w("sc_photo_not_kept")));
        return;
    }
    st.viewer = Some(Viewing {
        shop,
        photos,
        at: 0,
        back: win.get_screen(),
    });
    show_viewer(win, st);
    let _ = phone;
}

fn show_viewer(win: &BudgetWindow, st: &Ui) {
    let Some(v) = st.viewer.as_ref() else { return };
    let n = v.photos.len();
    win.set_pv_title(
        format!(
            "{}, {} {} {}",
            fill("sc_photo_desc", &[&v.shop]),
            v.at + 1,
            w("pv_of"),
            n
        )
        .into(),
    );
    let img = v
        .photos
        .get(v.at)
        .and_then(Option::as_ref)
        .and_then(|b| crate::picture_image(b, 2400));
    win.set_pv_has_photo(img.is_some());
    win.set_pv_photo(img.unwrap_or_default());
    win.set_pv_missing(w("sc_photo_missing").into());
    win.set_pv_many(n > 1);
    win.set_screen(10);
}

// ---------------------------------------------------------------- Your data's files

/// Settings rows of Budget's own in Your data; false when it isn't one.
pub(crate) fn settings_action(
    win: &BudgetWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    id: &str,
) -> bool {
    match id {
        "choose_import" | "move_from_file" => {
            let weak = win.as_weak();
            phone.pick_file(
                "*/*",
                Box::new(move |got| {
                    if let Some(got) = got {
                        hand_in(&weak, "import:", vec![got]);
                    }
                }),
            );
        }
        "choose_export" if plenty_shell::privacy_round::lock_exports() => {
            // Lock exports and backups is on: a password first, then the file in the age format
            st.pass_for = "choose_export".into();
            crate::ask_password(
                win,
                &w("plenty_protect_title"),
                &w("plenty_protect_body"),
                &w("ok"),
            );
        }
        "choose_export" => {
            let made = budget_logic::data::export_everything(&st.t());
            match made {
                Some((name, mime, bytes)) => {
                    crate::save_then_say(win, phone, &name, &mime, bytes, &w("bd_saved"))
                }
                None => say(win, Some(w("im_export_failed"))),
            }
        }
        "statement" => {
            let weak = win.as_weak();
            phone.pick_file(
                "*/*",
                Box::new(move |got| {
                    if let Some(got) = got {
                        hand_in(&weak, "statement:", vec![got]);
                    }
                }),
            );
        }
        "activity_csv" => {
            let (name, bytes) = budget_logic::data::activity_csv(&st.t());
            crate::save_then_say(win, phone, &name, "text/csv", bytes, &w("im_exported"));
        }
        _ => return false,
    }
    true
}

fn bring_in(win: &BudgetWindow, st: &mut Ui, phone: &dyn AppPhone, bytes: &[u8]) -> bool {
    let r = {
        let mut t = st.t();
        budget_logic::data::bring_in(&mut t, phone, bytes)
    };
    let ok = r.is_ok();
    say(win, Some(r.unwrap_or_else(|e| e)));
    ok
}

/// Files handed back from a picker or the reader.
pub(crate) fn file_in(win: &BudgetWindow, st: &mut Ui, phone: &dyn AppPhone, tag: &str) {
    match tag {
        "read:" => return read_done(win, st, phone, false),
        "read_more:" => return read_done(win, st, phone, true),
        _ => {}
    }
    let files = taken_in();
    match tag {
        "first:" => {
            for f in files {
                bring_in(win, st, phone, &f.bytes);
            }
            crate::forms::after_join(win, st, phone);
        }
        "import:" => {
            for f in files {
                bring_in(win, st, phone, &f.bytes);
            }
            crate::show_settings(win, st, phone);
        }
        "statement:" => {
            let Some(f) = files.into_iter().next() else {
                return;
            };
            let words = |d: jiff::civil::Date| crate::show_date_of(st, phone, d);
            match budget_logic::data::read_statement(&f.name, &f.bytes, words) {
                Ok((rows, ask)) => {
                    st.statement = Some(rows);
                    let items = account_items(st);
                    pick(win, st, "receipt_statement", &w("im_pick_account"), items);
                    // the question as the title, "Found 7 lines from … to …." above the accounts (it made the title three
                    // lines long; the Pixel check)
                    win.set_pk_label(ask.into());
                }
                Err(e) => say(win, Some(e)),
            }
        }
        _ => {}
    }
}

/// A code scanned in Transfer between devices: a whole copy over the Wi-Fi.
pub(crate) fn received_code(win: &BudgetWindow, _st: &mut Ui, _phone: &dyn AppPhone, code: &str) {
    let Some(offer) = plenty_backup::lan::Offer::parse(code) else {
        say(win, Some(w("plenty_move_not_understood")));
        return;
    };
    let weak = win.as_weak();
    std::thread::spawn(move || {
        let mut got = Vec::new();
        match plenty_backup::lan::receive(&offer, &mut got) {
            Ok(()) => hand_in(
                &weak,
                "import:",
                vec![Picked {
                    bytes: got,
                    ..Picked::default()
                }],
            ),
            Err(e) => {
                let words = e.to_string();
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(win) = weak.upgrade() {
                        win.set_message(words.into());
                    }
                });
            }
        }
    });
}

/// A confirm dialog's yes; false when it isn't one of these.
pub(crate) fn confirmed(win: &BudgetWindow, st: &mut Ui, phone: &dyn AppPhone, what: &str) -> bool {
    if what == "receipt_anyway" {
        save_receipt(win, st, phone, true);
        return true;
    }
    false
}

/// A menu's item picked (a receipt item's ⋮).
pub(crate) fn menu_picked(
    win: &BudgetWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    v: &str,
) {
    if what == "receipt_add_photo" {
        if v == "take" {
            take(win, st, phone, true);
        } else {
            *scan_lock() = None;
            win.set_s_failed(SharedString::new());
            choose_photo(win, phone, true);
        }
    }
}

/// The statement's account picked: only what isn't here yet goes in.
fn statement_account(win: &BudgetWindow, st: &mut Ui, phone: &dyn AppPhone, account: &str) {
    let Some(rows) = st.statement.take() else {
        return;
    };
    let r = {
        let mut t = st.t();
        budget_logic::data::add_statement(&mut t, phone, &rows, account)
    };
    say(win, Some(r.unwrap_or_else(|p| p.0)));
    crate::show_settings(win, st, phone);
}

/// The picker's answers for receipts and statements (`what` without its `receipt_`).
pub(crate) fn picked_any(
    win: &BudgetWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    id: &str,
) {
    if what == "statement" {
        statement_account(win, st, phone, id);
    } else {
        picked(win, st, phone, what, id);
    }
}

pub(crate) fn words(win: &BudgetWindow) {
    let [hint, turn, whole, add, again, keep] = scan::tool_words();
    win.set_sc_title(w("sc_title").into());
    win.set_sc_hint(hint.into());
    win.set_sc_turn(turn.into());
    win.set_sc_whole(whole.into());
    win.set_sc_add(add.into());
    win.set_sc_again(again.into());
    win.set_sc_keep(keep.into());
    win.set_sc_corner_labels(strings(
        [
            "plenty_core_scan_corner_tl",
            "plenty_core_scan_corner_tr",
            "plenty_core_scan_corner_br",
            "plenty_core_scan_corner_bl",
        ]
        .iter()
        .map(|k| plenty_ui::words::word(k).to_string())
        .collect(),
    ));
    win.set_cr_title(w("sc_check_title").into());
    win.set_cr_category_word(w("bd_category").into());
    win.set_cr_account_word(w("sc_account_word").into());
    win.set_cr_add_photo(w("sc_add_photo").into());
    win.set_cr_most(w("sc_most_photos").into());
    win.set_cr_shop_label(w("sc_shop").into());
    win.set_cr_date_label(w("bd_date").into());
    win.set_cr_paid_label(w("sc_paid_from").into());
    win.set_cr_items_label(w("sc_items_tap").into());
    win.set_cr_item_label(w("sc_item_name").into());
    win.set_cr_amount_label(w("bd_amount").into());
    win.set_cr_remove(w("sc_remove_item").into());
    win.set_cr_add_item(w("sc_add_item").into());
    win.set_pv_earlier(w("pv_earlier").into());
    win.set_pv_later(w("pv_later").into());
}

pub(crate) fn wire(win: &BudgetWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    on!(win, st, phone, on_s_take_tapped, || {
        let mut s = st.borrow_mut();
        take(&win, &mut s, phone.as_ref(), false);
    });
    on!(win, st, phone, on_s_choose_tapped, || {
        win.set_s_failed(SharedString::new());
        let _ = &st;
        choose_photo(&win, phone.as_ref(), false);
    });
    on!(win, st, phone, on_s_recent_tapped, |i| {
        let mut s = st.borrow_mut();
        let id = {
            let t = s.t();
            budget_logic::views::recent(&t, crate::today_date(), &money::Style::default())
                .get(usize::try_from(i).unwrap_or(usize::MAX))
                .map(|r| r.id.clone())
        };
        if let Some(id) = id {
            view_receipt(&win, &mut s, phone.as_ref(), &id);
        }
    });
    on!(win, st, phone, on_scan_back, || {
        let mut s = st.borrow_mut();
        let more = scan_lock().take().is_some_and(|x| x.more);
        if more && s.checking.is_some() {
            win.set_screen(12);
        } else {
            crate::screens::go_tab(&win, &mut s, phone.as_ref(), 2);
        }
    });
    on!(win, st, phone, on_scan_corner, |i, x, y| {
        let mut guard = scan_lock();
        let Some(s) = guard.as_mut() else { return };
        s.quad = s
            .quad
            .moved(i.max(0) as usize, (x, y), s.photo.width, s.photo.height);
        let c: Vec<f32> = s.quad.corners.iter().flat_map(|(x, y)| [*x, *y]).collect();
        win.set_sc_corners(ModelRc::new(VecModel::from(c)));
        let _ = (&st, &phone);
    });
    on!(win, st, phone, on_scan_turn, || {
        {
            let mut guard = scan_lock();
            let Some(s) = guard.as_mut() else { return };
            s.quad = s.quad.turned(s.photo.height);
            s.photo = scan::turn(&s.photo);
        }
        let _ = (&st, &phone);
        show_scan(&win);
    });
    on!(win, st, phone, on_scan_whole, || {
        {
            let mut guard = scan_lock();
            let Some(s) = guard.as_mut() else { return };
            s.quad = Quad::whole(s.photo.width, s.photo.height);
        }
        let _ = (&st, &phone);
        show_scan(&win);
    });
    on!(win, st, phone, on_scan_again, || {
        let more = scan_lock().as_ref().is_some_and(|s| s.more);
        let _ = &st;
        take_for_scan(&win, phone.as_ref(), true, more);
    });
    on!(win, st, phone, on_scan_add, || {
        let more = {
            let mut guard = scan_lock();
            match guard.as_mut() {
                Some(s) => {
                    let page = scan::clean(&scan::straighten(&s.photo, &s.quad, 0), true);
                    s.pages.push(page);
                    s.more
                }
                None => false,
            }
        };
        let _ = &st;
        take_for_scan(&win, phone.as_ref(), true, more);
    });
    on!(win, st, phone, on_scan_keep, || {
        let _ = &st;
        scan_keep(&win, phone.as_ref());
    });
    on!(win, st, phone, on_cr_back, || {
        let mut s = st.borrow_mut();
        // a receipt read but not saved yet: "Save your changes?" (Standard §6.4)
        if s.checking.is_some() {
            take_boxes(&win, &mut s);
            win.set_f_asking(true);
            return;
        }
        leave_check(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_cr_photo_tapped, |i| {
        let mut s = st.borrow_mut();
        take_boxes(&win, &mut s);
        let Some(c) = s.checking.clone() else { return };
        s.viewer = Some(Viewing {
            shop: c.draft.shop.clone(),
            photos: c.photos.iter().map(|b| Some(b.clone())).collect(),
            at: usize::try_from(i).unwrap_or(0),
            back: 12,
        });
        show_viewer(&win, &s);
    });
    on!(win, st, phone, on_cr_add_photo_tapped, || {
        let mut s = st.borrow_mut();
        take_boxes(&win, &mut s);
        // a photo from the camera or one already taken (it only opened the camera: a receipt brought in with Choose a
        // photo, or a phone without the camera allowed, couldn't add its next part; the Pixel check)
        crate::menu(
            &win,
            &mut s,
            "receipt_add_photo",
            vec![
                (w("sc_take"), "take".into(), false),
                (w("sc_pick"), "choose".into(), false),
            ],
        );
    });
    on!(win, st, phone, on_cr_date_tapped, || {
        let mut s = st.borrow_mut();
        take_boxes(&win, &mut s);
        let iso = s
            .checking
            .as_ref()
            .map(|c| budget::dates::key(c.draft.date))
            .unwrap_or_default();
        crate::ask_date(&win, &mut s, phone.as_ref(), "receipt", &iso);
    });
    on!(win, st, phone, on_cr_paid_picked, |i| {
        let mut s = st.borrow_mut();
        take_boxes(&win, &mut s);
        if let Some(c) = s.checking.as_mut() {
            if let Some(id) = c
                .accounts
                .get(usize::try_from(i).unwrap_or(usize::MAX))
                .cloned()
            {
                c.draft.set_paid_from(&id);
            }
        }
        show_check(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_cr_name_edited, |i, text| {
        let mut s = st.borrow_mut();
        if let Some(it) = s.checking.as_mut().and_then(|c| {
            c.draft
                .items
                .get_mut(usize::try_from(i).unwrap_or(usize::MAX))
        }) {
            it.0 = text.to_string();
        }
        let _ = (&win, &phone);
    });
    on!(win, st, phone, on_cr_amount_edited, |i, text| {
        let mut s = st.borrow_mut();
        let style = s.style(phone.as_ref());
        if let Some(c) = s.checking.as_mut() {
            let at = usize::try_from(i).unwrap_or(usize::MAX);
            if let Some(slot) = c.amounts.get_mut(at) {
                *slot = text.to_string();
            }
            if let Some(it) = c.draft.items.get_mut(at) {
                it.1 = amount_of(&text, true).unwrap_or(0);
            }
            win.set_cr_check(checks::check_line(&c.draft, &style).into());
            win.set_cr_save(
                fill(
                    "sc_save",
                    &[&money::format(c.draft.items_total(), &style, false)],
                )
                .into(),
            );
        }
    });
    on!(win, st, phone, on_cr_category_tapped, |i| {
        let mut s = st.borrow_mut();
        take_boxes(&win, &mut s);
        let name = s
            .checking
            .as_ref()
            .and_then(|c| c.draft.items.get(usize::try_from(i).unwrap_or(usize::MAX)))
            .map(|it| it.0.clone())
            .unwrap_or_default();
        let mut items = category_items(&s, budget::record::SPEND, false);
        items.insert(0, ("none".into(), w("sc_no_category"), String::new()));
        pick(
            &win,
            &mut s,
            &format!("receipt_category:{i}"),
            &fill("sc_pick_category", &[&name]),
            items,
        );
    });
    on!(win, st, phone, on_cr_account_tapped, |i| {
        let mut s = st.borrow_mut();
        take_boxes(&win, &mut s);
        let name = s
            .checking
            .as_ref()
            .and_then(|c| c.draft.items.get(usize::try_from(i).unwrap_or(usize::MAX)))
            .map(|it| it.0.clone())
            .unwrap_or_default();
        let items = account_items(&s);
        pick(
            &win,
            &mut s,
            &format!("receipt_account:{i}"),
            &fill("sc_account_for", &[&name]),
            items,
        );
    });
    on!(win, st, phone, on_cr_remove_tapped, |i| {
        let mut s = st.borrow_mut();
        take_boxes(&win, &mut s);
        if let Some(c) = s.checking.as_mut() {
            let at = usize::try_from(i).unwrap_or(usize::MAX);
            if at < c.draft.items.len() {
                c.draft.items.remove(at);
            }
            if at < c.amounts.len() {
                c.amounts.remove(at);
            }
        }
        show_check(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_cr_add_item_tapped, || {
        let mut s = st.borrow_mut();
        take_boxes(&win, &mut s);
        if let Some(c) = s.checking.as_mut() {
            let cat = String::new();
            let paid = c.draft.paid_from.clone();
            c.draft.items.push((String::new(), 0, cat, paid));
            c.amounts.push(String::new());
        }
        show_check(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_cr_save_tapped, || {
        let mut s = st.borrow_mut();
        save_receipt(&win, &mut s, phone.as_ref(), false);
    });
    on!(win, st, phone, on_pv_back, || {
        let mut s = st.borrow_mut();
        let back = s.viewer.take().map(|v| v.back).unwrap_or(0);
        if back == 12 {
            win.set_screen(12);
        } else {
            crate::screens::go_tab(&win, &mut s, phone.as_ref(), 2);
        }
    });
    on!(win, st, phone, on_pv_step, |by| {
        let mut s = st.borrow_mut();
        if let Some(v) = s.viewer.as_mut() {
            let n = v.photos.len().max(1) as i64;
            v.at = usize::try_from((v.at as i64 + i64::from(by)).rem_euclid(n)).unwrap_or(0);
        }
        show_viewer(&win, &s);
        let _ = &phone;
    });
}

use crate::ui::BReceiptItem;

/// Leaves Check receipt without saving: back to Scan.
pub(crate) fn leave_check(win: &BudgetWindow, st: &mut Ui, phone: &dyn AppPhone) {
    st.checking = None;
    crate::screens::go_tab(win, st, phone, 2);
}
