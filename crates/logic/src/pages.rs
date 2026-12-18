//! Budget's own Settings pages (handover §7) and what Plenty Core's shared pages need from Budget: the main page in
//! the family order (Plenty Connect, Other ways to sync; Your data, Backups, Recycle bin; **Budget**: Accounts,
//! Categories, Bills and pay, Savings goals, Keeping track; Notifications; Permissions; Look and feel with Make it
//! yours's Widgets first; Privacy and security with What leaves this phone; Help, Send feedback and About), Keeping
//! track (S8), Notifications (S1), Permissions, Your data's own formats and the credits.

use budget::ledger::{BOTH, DOLLAR, SHEET};
use budget::period::{FORTNIGHT, MONTH};
use plenty_ui::settings::{make, App, Need, NeedGroup, Page, Row, Section, Value};

use crate::keep::Kept;
use crate::w;

/// Accounts: a screen of the app's, opened from Settings through a page row (so it has its ›); the app shows the
/// screen when this "page" opens.
pub const ACCOUNTS: &str = "bd_accounts_screen";
/// Categories.
pub const CATEGORIES: &str = "bd_categories_screen";
/// Bills and pay.
pub const BILLS: &str = "bd_bills_screen";
/// Savings goals.
pub const GOALS: &str = "bd_goals_screen";
/// Keeping track: 0.2.1's page id, so links and the search keep working.
pub const KEEPING_TRACK: &str = "budget";

/// What Settings' main page holds (Plenty Core builds it in the fixed order).
pub fn app() -> App {
    App {
        name: w("app_launcher_name"),
        description: w("st_header_line"),
        connect: true,
        other_sync: true,
        backups: true,
        bin: true,
        own: vec![make::section(
            Some(&w("bd_settings_budget")),
            vec![
                make::opens(&w("bm_accounts"), "account", ACCOUNTS),
                make::opens(&w("bm_categories"), "filter", CATEGORIES),
                make::opens(&w("bm_bills"), "clock", BILLS),
                make::opens(&w("bm_goals"), "goal", GOALS),
                make::opens(&w("kt_keeping_track"), "checklist", KEEPING_TRACK),
            ],
        )],
        notifications: true,
        permissions: true,
        advanced: false,
        help_page: Some("https://github.com/plentysoftware/plenty-budget#help".into()),
        version: crate::VERSION.into(),
        home_assistant: false,
        widgets: vec![
            make::action(&w("bd_add_widget"), None, "bd_add_widget", None, false),
            make::note(&w("bd_shortcuts_note")),
        ],
        bottom_bar: true,
        // Budget's copy can take a password; it carries no Plenty Connect details (settings travel through the
        // settings copy)
        export: plenty_ui::settings::Export {
            password: true,
            connect: false,
        },
    }
}

/// The crates About thanks (handover §7.7, §11), with the text reader's models: CC BY-SA 4.0 (they inherit the
/// HierText dataset's licence), credited in the words their author asks for.
pub fn credits() -> Vec<String> {
    [
        "Slint (GPL-3.0)",
        "jiff (MIT or Unlicense)",
        "serde_json (MIT or Apache-2.0)",
        "regex (MIT or Apache-2.0)",
        "zip (MIT)",
        "flate2 (MIT or Apache-2.0)",
        "sha2 (MIT or Apache-2.0)",
        "base64 (MIT or Apache-2.0)",
        "image (MIT or Apache-2.0)",
        "ocrs and rten, by Robert Knight (MIT or Apache-2.0)",
        "Ocrs models (https://github.com/robertknight/ocrs-models), trained on the HierText dataset by Google Research. Licensed under CC BY-SA 4.0.",
        "ureq and rustls (MIT or Apache-2.0)",
        "zxing-android-embedded (Apache-2.0)",
    ]
    .iter()
    .map(|s| (*s).to_string())
    .collect()
}

/// What the phone allows, for Notifications and Permissions.
#[derive(Debug, Clone, Copy, Default)]
pub struct Allowed {
    /// Notifications.
    pub notifications: bool,
    /// The camera.
    pub camera: bool,
}

fn keeping_track(k: &Kept) -> Page {
    let s = &k.state.settings;
    let mut rows = vec![
        make::choice(
            &w("bd_tracking"),
            Some(&w("bd_tracking_info")),
            "tracking",
            vec![
                (Value::Text(DOLLAR.into()), w("bd_tracking_dollar")),
                (Value::Text(SHEET.into()), w("bd_tracking_sheet")),
                (Value::Text(BOTH.into()), w("bd_tracking_both")),
            ],
            Value::Text(s.tracking.clone()),
        ),
        make::choice(
            &w("bd_period_kind"),
            None,
            "period",
            vec![
                (Value::Text(MONTH.into()), w("bd_period_month")),
                (Value::Text(FORTNIGHT.into()), w("bd_period_fortnight")),
            ],
            Value::Text(s.period.clone()),
        ),
    ];
    if s.period == FORTNIGHT {
        let shown = budget::dates::parse(&s.anchor)
            .map(budget::dates::day_month_year)
            .unwrap_or_else(|| s.anchor.clone());
        rows.push(make::action(
            &w("bd_anchor"),
            Some(&w("bd_anchor_info")),
            "anchor",
            Some(&shown),
            false,
        ));
    } else {
        rows.push(make::choice(
            &w("bd_start_day"),
            Some(&w("bd_start_day_info")),
            "start_day",
            (1..=28).map(|d| (Value::Int(d), d.to_string())).collect(),
            Value::Int(s.start_day),
        ));
    }
    rows.push(make::toggle(
        &w("bd_rollover"),
        Some(&w("bd_rollover_info")),
        "rollover",
        s.rollover,
        None,
    ));
    make::page(
        KEEPING_TRACK,
        &w("kt_keeping_track"),
        &w("kt_header_line"),
        vec![
            make::section(Some(&w("kt_your_budget")), rows),
            make::section(
                Some(&w("kt_receipts")),
                vec![make::toggle(
                    &w("bd_keep_photos"),
                    Some(&w("bd_keep_photos_info")),
                    "keep_photos",
                    s.keep_photos,
                    None,
                )],
            ),
        ],
    )
}

fn notifications(k: &Kept, a: Allowed, h24: bool) -> Page {
    let s = &k.state.settings;
    let mut rows = Vec::new();
    if !a.notifications {
        rows.push(make::action(
            &w("plenty_core_allow_notifications"),
            Some(&w("nt_permission_reason")),
            "notifications",
            None,
            false,
        ));
    }
    rows.push(
        make::toggle(
            &w("nt_bill_reminders"),
            None,
            "bill_reminders",
            s.bill_reminders,
            None,
        )
        .lined(&w("nt_bill_reminders_line")),
    );
    if s.bill_reminders {
        rows.push(make::time(
            &w("nt_remind_at"),
            None,
            "remind_at",
            u32::try_from(s.remind_at).unwrap_or(18 * 60),
            h24,
        ));
    }
    let mut page = plenty_ui::settings::notifications(vec![make::section(None, rows)], true);
    page.description = w("nt_page_line");
    page
}

/// One of Budget's own pages, or one of the shared pages Budget fills (Notifications, Permissions).
pub fn page(k: &Kept, id: &str, a: Allowed, h24: bool) -> Option<Page> {
    match id {
        KEEPING_TRACK => Some(keeping_track(k)),
        ACCOUNTS | CATEGORIES | BILLS | GOALS => Some(make::page(id, "", "", Vec::new())),
        plenty_ui::settings::ids::NOTIFICATIONS => Some(notifications(k, a, h24)),
        plenty_ui::settings::ids::PERMISSIONS => Some(plenty_ui::settings::permissions_grouped(
            &[NeedGroup {
                label: w("app_home_name"),
                needs: vec![
                    Need {
                        id: "camera",
                        title: w("plenty_perm_camera"),
                        why: w("st_camera_reason"),
                        allowed: a.camera,
                    },
                    Need {
                        id: "notifications",
                        title: w("plenty_perm_notifications"),
                        why: w("nt_permission_reason"),
                        allowed: a.notifications,
                    },
                ],
            }],
            None,
        )),
        _ => None,
    }
}

/// Your data's own part (handover §7.5): Budget's own formats.
pub fn your_data() -> Vec<Section> {
    vec![make::section(
        Some(&w("yd_own_formats")),
        vec![
            make::chooser_row(&w("im_import"), &w("im_import_info"), "import", "statement"),
            make::chooser_row(
                &w("im_export"),
                &w("im_export_info"),
                "export",
                "activity_csv",
            ),
        ],
    )]
}

/// Privacy and security: Plenty Core's page, then **What leaves this phone** and **Our promise** (§7.7).
pub fn privacy(k: &Kept, online: &[Row]) -> Page {
    let mut p = plenty_ui::settings::privacy(
        k.state.lock.on,
        k.state.lock.after_ms,
        k.state.shared.hide_screens,
        online,
    );
    // Budget's own Our promise (handover §7.7) in place of Plenty Core's, after What leaves this phone (the page
    // showed Our promise twice; the Pixel check)
    let promise = w("pv_promise");
    p.sections
        .retain(|s| s.label.as_deref() != Some(promise.as_str()));
    p.sections.push(Section {
        label: Some(w("bd_privacy_leaves")),
        rows: vec![make::note(&w("bd_privacy_leaves_note"))],
    });
    p.sections.push(Section {
        label: Some(promise),
        rows: vec![make::note(&w("pv_promise_note"))],
    });
    p
}

/// Privacy's Going online rows: the one address Budget can reach.
pub fn online() -> Vec<Row> {
    vec![make::note(&w("pv_online_connect"))]
}

/// What this app sends, for Plenty Connect's page: (kind, words, on).
pub fn kinds(k: &Kept) -> Vec<(String, String, bool)> {
    vec![
        (
            "budget".into(),
            w("fo_syncs_records"),
            k.state.own.send_budget,
        ),
        (
            "receipts".into(),
            w("fo_syncs_receipts"),
            k.state.own.send_budget,
        ),
        (
            "settings".into(),
            w("fo_syncs_settings"),
            k.state.own.send_settings,
        ),
    ]
}

/// Sets one of Budget's own settings from a page. False when it isn't Budget's.
pub fn set(k: &mut Kept, key: &str, v: &Value) -> bool {
    let s = &mut k.state.settings;
    match (key, v) {
        ("tracking", Value::Text(t)) if budget::ledger::TRACKING.contains(&t.as_str()) => {
            s.tracking = t.clone()
        }
        ("period", Value::Text(p)) if p == MONTH || p == FORTNIGHT => s.period = p.clone(),
        ("start_day", Value::Int(d)) => s.start_day = (*d).clamp(1, 28),
        ("anchor", Value::Text(a)) if budget::dates::parse(a).is_some() => s.anchor = a.clone(),
        ("rollover", Value::Bool(b)) => s.rollover = *b,
        ("keep_photos", Value::Bool(b)) => s.keep_photos = *b,
        ("bill_reminders", Value::Bool(b)) => s.bill_reminders = *b,
        ("remind_at", Value::Int(m)) => s.remind_at = (*m).clamp(0, 24 * 60 - 1),
        _ => return false,
    }
    let _ = k.save_state();
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn titles(p: &Page) -> Vec<String> {
        p.sections
            .iter()
            .flat_map(|s| &s.rows)
            .map(|r| r.title().to_string())
            .collect()
    }

    #[test]
    fn the_main_page_and_own_pages() {
        let main = plenty_ui::settings::main(&app());
        let t = titles(&main);
        let at = |x: &str| t.iter().position(|y| y == x).unwrap();
        assert!(at("Recycle bin") < at("Accounts"));
        assert!(at("Accounts") < at("Categories"));
        assert!(at("Savings goals") < at("Keeping track"));
        assert!(at("Keeping track") < at("Notifications"));
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::open(dir.path()).unwrap();
        let p = page(&k, KEEPING_TRACK, Allowed::default(), false).unwrap();
        let tt = titles(&p);
        assert!(tt.iter().any(|x| x == "Month starts on day"));
        assert!(!tt.iter().any(|x| x == "A fortnight started on"));
        assert!(set(&mut k, "period", &Value::Text("fortnight".into())));
        let tt = titles(&page(&k, KEEPING_TRACK, Allowed::default(), false).unwrap());
        assert!(tt.iter().any(|x| x == "A fortnight started on"));
        let n = page(
            &k,
            plenty_ui::settings::ids::NOTIFICATIONS,
            Allowed::default(),
            false,
        )
        .unwrap();
        assert!(titles(&n).iter().any(|x| x == "Remind me at"));
        assert!(!set(&mut k, "plenty_bold", &Value::Bool(true)));
    }
}
