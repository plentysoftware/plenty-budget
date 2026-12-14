//! The Left to spend widget (handover §5.13, unchanged in size and words): "Left to spend", the amount, "$34.02 a
//! day" and the period; "Nothing left this period" with "⚠ $42.10 over" under it when overspent; "Open Budget to
//! start" before first open. S2's bar under the amount. It follows Make it yours's Widget style and opens Home. And
//! the icon's two shortcuts (S6): Add an expense (`add`) and Scan a receipt (`scan`).

use budget::money::{self, Style};
use plenty_shell::shortcut::{Shortcut, ShortcutIcon};
use plenty_shell::widget::{Backdrop, WidgetView};

use crate::keep::Kept;
use crate::phone::{today, Phone};
use crate::views;
use crate::{fill, w};

/// The widget's layout (`res/layout/budget_widget.xml`, 0.2.1's name).
pub const LAYOUT: &str = "budget_widget";
/// The widget's class: 0.2.1's provider, kept so placed widgets keep working.
pub const CLASS: &str = "org.plentysoftware.budget.BudgetWidget";
/// Where the shortcuts open the app.
pub const ADD: &str = "add";
/// Scan a receipt.
pub const SCAN: &str = "scan";

/// What the widget shows; `style` is Make it yours's Widget style (0 the app, 1 light, 2 dark).
pub fn widget(k: &Kept, phone: &dyn Phone, widget_style: i32, money: &Style) -> WidgetView {
    let backdrop = match widget_style {
        1 => Backdrop::Light,
        2 => Backdrop::Dark,
        _ => Backdrop::App(crate::BAR),
    };
    let ink = if widget_style == 1 {
        0xFF16_1A1F
    } else {
        0xFFFF_FFFF
    };
    let v = WidgetView::new(LAYOUT)
        .backdrop("widget_root", backdrop)
        .open("widget_root", "")
        .text("widget_title", &w("bd_left_to_spend"))
        .text_colour("widget_title", ink)
        .text_colour("widget_amount", ink)
        .text_colour("widget_line", ink)
        .text_colour("widget_period", ink);
    if !k.state.settings.welcomed || k.book.active_accounts().is_empty() {
        return v
            .text("widget_amount", &w("bd_widget_open"))
            .shown("widget_line", false)
            .shown("widget_period", false)
            .shown("widget_bar", false);
    }
    let t = today(phone);
    let rules = k.state.settings.rules();
    let p = rules.of(t);
    let sheet = views::sheet_of(k, &p);
    let l = budget::ledger::left_to_spend(&sheet, t);
    let (amount, line) = if l.left < 0 {
        (
            w("bd_widget_none_left"),
            fill("bd_over_word", &[&money::format(-l.left, money, false)]),
        )
    } else {
        (
            money::format(l.left, money, false),
            fill(
                "bd_widget_per_day",
                &[&money::format(l.per_day, money, false)],
            ),
        )
    };
    let permille = l.used_permille();
    v.text("widget_amount", &amount)
        .shown("widget_line", true)
        .text("widget_line", &line)
        .shown("widget_period", true)
        .text("widget_period", &budget::period::name(&p))
        .shown("widget_bar", true)
        .progress("widget_bar", i32::try_from(permille).unwrap_or(0))
        .spoken(
            "widget_bar",
            &fill("bd_used_spoken", &[&(permille / 10).to_string()]),
        )
}

/// The icon's shortcuts (S6): Add an expense, Scan a receipt.
pub fn shortcuts() -> Vec<Shortcut> {
    [(ADD, "sc_short_add"), (SCAN, "sc_short_scan")]
        .iter()
        .map(|(id, words)| {
            Shortcut::new(id, &w(words), id).icon(ShortcutIcon::Drawable(format!("bd_sc_{id}")))
        })
        .collect()
}

/// After a change: the widget and shortcuts drawn again.
pub fn changed(phone: &dyn Phone) {
    phone.widgets_changed();
    phone.set_shortcuts(&shortcuts());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;

    #[test]
    fn open_budget_to_start_then_left_to_spend() {
        let d = tempfile::tempdir().unwrap();
        let mut k = Kept::open(d.path()).unwrap();
        let f = Fake::new(1_796_511_600_000, None);
        let style = Style::default();
        let enc = widget(&k, &f, 0, &style).encode().join("\n");
        assert!(enc.contains("Open Budget to start"));
        let accounts = budget::starter::accounts(&budget::starter::choices(), 1).unwrap();
        crate::act::set_up(&mut k, accounts, "both", &f).unwrap();
        crate::act::set_plan(
            &mut k,
            "2026-12-01",
            "a_spending",
            "c_groceries",
            10_000,
            &f,
        )
        .unwrap();
        let enc = widget(&k, &f, 0, &style).encode().join("\n");
        assert!(enc.contains("$100.00"));
        assert!(enc.contains("December 2026"));
        changed(&f);
        assert_eq!(
            *f.shortcuts.borrow(),
            vec!["add".to_string(), "scan".into()]
        );
    }
}
