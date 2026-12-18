//! The five tabs (handover §5.2 to §5.6): Home, Activity (search, the account chips in the top bar, hold to select,
//! S7's Change category and Move to another account), Scan, Budget (the period switcher, the plan and spent
//! dialogs, Add a line, ⋮ for the lists), Insights (Week, Month, Year; S3's line; the donut and bars); the lists
//! (Accounts, Categories, Bills and pay, Savings goals); the Plenty picker; Back for every screen.

use std::cell::RefCell;
use std::rc::Rc;

use budget::money;
use budget::period::Range;
use budget::record::{Txn, PUT_ASIDE};
use budget::store;
use budget_logic::{act, fill, pages, views, w};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::{
    colour, confirm, menu, on, say, say_undo, strings, AppPhone, BudgetWindow, Picking, Ui, Undo,
};

/// The tab a saved name opens (`tab` in 0.2.1's settings).
pub(crate) fn tab_of(name: &str) -> i32 {
    match name {
        "activity" => 1,
        "scan" => 2,
        "budget" => 3,
        "insights" => 4,
        _ => 0,
    }
}

fn tab_name(i: i32) -> &'static str {
    ["home", "activity", "scan", "budget", "insights"]
        .get(usize::try_from(i).unwrap_or(0))
        .copied()
        .unwrap_or("home")
}

/// Goes to a tab (remembered for next time, as 0.2.1).
pub(crate) fn go_tab(win: &BudgetWindow, st: &mut Ui, phone: &dyn AppPhone, tab: i32) {
    win.set_tab(tab);
    {
        let mut t = st.t();
        if t.state.settings.tab != tab_name(tab) {
            t.state.settings.tab = tab_name(tab).into();
            let _ = t.save_state();
        }
    }
    st.selected.clear();
    show_main(win, st, phone);
    win.set_screen(0);
}

fn set_empty(win: &BudgetWindow, title: &str, line: &str, button: &str) {
    win.set_empty_title(title.into());
    win.set_empty_line(line.into());
    win.set_empty_button(button.into());
}

/// Shows the tab on screen.
pub(crate) fn show_main(win: &BudgetWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let tab = win.get_tab();
    let style = st.style(phone);
    let today = crate::today_date();
    let has_accounts = !st.t().book.active_accounts().is_empty();
    win.set_selecting(!st.selected.is_empty());
    win.set_searchable(tab == 1);
    win.set_has_more(tab == 3);
    win.set_has_add(has_accounts && tab != 2);
    win.set_add_label(w("bd_add").into());
    win.set_has_period(has_accounts && (tab == 0 || tab == 3 || tab == 4));
    win.set_chips(strings(Vec::new()));
    set_empty(win, "", "", "");
    win.set_main_title(
        w([
            "bd_home",
            "bd_activity",
            "bd_scan",
            "bd_budget",
            "bd_insights",
        ]
        .get(usize::try_from(tab).unwrap_or(0))
        .copied()
        .unwrap_or("bd_home"))
        .into(),
    );
    match tab {
        0 => show_home(win, st, &style, today, has_accounts),
        1 => show_activity(win, st, &style, today, has_accounts),
        2 => show_scan(win, st, phone, &style, today),
        3 => show_budget(win, st, &style, today, has_accounts),
        _ => show_insights(win, st, phone, &style, today),
    }
}

fn show_home(
    win: &BudgetWindow,
    st: &Ui,
    style: &money::Style,
    today: jiff::civil::Date,
    has: bool,
) {
    if !has {
        set_empty(
            win,
            &w("bd_no_accounts"),
            &w("bd_no_accounts_body"),
            &w("bm_add_account"),
        );
        return;
    }
    // nothing planned and nothing in or out yet: one line and one button (Standard §6.2), not a page of $0.00
    let nothing = {
        let t = st.t();
        t.book.txns.is_empty() && t.book.plans.iter().all(|p| p.cents == 0)
    };
    if nothing {
        set_empty(
            win,
            &w("bd_home_empty"),
            &w("bd_home_empty_body"),
            &w("bd_home_empty_button"),
        );
        return;
    }
    let h = views::home(&st.t(), today, st.step[0], style);
    win.set_period(h.period.into());
    win.set_h_left_label(
        w(if h.nothing_planned {
            "bd_spent_so_far"
        } else {
            "bd_left_to_spend"
        })
        .into(),
    );
    win.set_h_left(h.left.into());
    win.set_h_over(h.over);
    win.set_h_line(h.line.into());
    win.set_h_used(h.used);
    win.set_h_used_spoken(h.used_spoken.into());
    let card = |a: &views::AccountCard| BAccount {
        id: a.id.clone().into(),
        name: a.name.clone().into(),
        colour: colour(a.colour),
        balance: a.balance.clone().into(),
        line: a.line.clone().into(),
        over: a.over,
        spoken: format!("{}, {}. {}", a.name, a.balance, a.line).into(),
    };
    let pairs: Vec<BAccountPair> = h
        .accounts
        .chunks(2)
        .map(|c| BAccountPair {
            left: c.first().map(card).unwrap_or_default(),
            right: c.get(1).map(card).unwrap_or_default(),
            two: c.len() == 2,
        })
        .collect();
    win.set_h_accounts(ModelRc::new(VecModel::from(pairs)));
    let coming: Vec<BComing> = h
        .coming
        .iter()
        .map(|c| BComing {
            title: c.title.clone().into(),
            line: c.line.clone().into(),
            amount: c.amount.clone().into(),
        })
        .collect();
    win.set_h_coming(ModelRc::new(VecModel::from(coming)));
}

fn show_activity(
    win: &BudgetWindow,
    st: &mut Ui,
    style: &money::Style,
    today: jiff::civil::Date,
    has: bool,
) {
    let (chips, chip) = {
        let t = st.t();
        let active = t.book.active_accounts();
        let mut chips = vec![w("bd_all")];
        chips.extend(active.iter().map(|a| a.name.clone()));
        let chip = st
            .account
            .as_ref()
            .and_then(|id| active.iter().position(|a| &a.id == id))
            .map(|i| i as i32 + 1)
            .unwrap_or(0);
        (chips, chip)
    };
    win.set_chips(strings(chips));
    win.set_chip(chip);
    win.set_search_hint(w("bd_search_activity").into());
    let (days, more) = views::activity(
        &st.t(),
        today,
        st.account.as_deref(),
        &st.query,
        &st.selected,
        style,
    );
    st.shown_rows = days
        .iter()
        .map(|d| d.rows.iter().map(|r| r.ids.clone()).collect())
        .collect();
    let empty = days.is_empty();
    let model: Vec<BDay> = days
        .into_iter()
        .map(|d| BDay {
            heading: d.heading.clone().into(),
            total: d.total.into(),
            rows: ModelRc::new(VecModel::from(
                d.rows
                    .into_iter()
                    .map(|r| BRow {
                        spoken: format!("{}, {}, {}", r.title, r.line, r.amount).into(),
                        title: r.title.into(),
                        line: r.line.into(),
                        amount: r.amount.into(),
                        money_in: r.money_in,
                        selected: r.selected,
                    })
                    .collect::<Vec<_>>(),
            )),
        })
        .collect();
    win.set_days(ModelRc::new(VecModel::from(model)));
    win.set_a_more(if more {
        fill("bd_older_hidden", &[&budget::ledger::MAX_ROWS.to_string()]).into()
    } else {
        SharedString::new()
    });
    win.set_nothing(SharedString::new());
    if empty {
        if !st.query.trim().is_empty() || st.account.is_some() {
            win.set_nothing(w("bd_nothing_matches").into());
        } else if has {
            set_empty(
                win,
                &w("bd_empty_activity_title"),
                &w("bd_empty_activity_body"),
                &w("bd_add_first"),
            );
        } else {
            set_empty(
                win,
                &w("bd_no_accounts"),
                &w("bd_no_accounts_body"),
                &w("bm_add_account"),
            );
        }
    }
    let n = st.selected.len();
    win.set_select_count(format!("{n} {}", w("bd_selected")).into());
}

fn show_scan(
    win: &BudgetWindow,
    st: &Ui,
    phone: &dyn AppPhone,
    style: &money::Style,
    today: jiff::civil::Date,
) {
    let keep = st.t().state.settings.keep_photos;
    win.set_s_kept(
        w(if keep {
            "sc_photo_kept_line"
        } else {
            "sc_photo_not_kept_line"
        })
        .into(),
    );
    let recent = views::recent(&st.t(), today, style);
    let model: Vec<BRecent> = recent
        .iter()
        .map(|r| {
            let thumb = r
                .photo
                .as_ref()
                .and_then(|h| st.t().photo(h))
                .and_then(|b| crate::picture_image(&b, 160));
            BRecent {
                shop: r.shop.clone().into(),
                line: r.line.clone().into(),
                total: r.total.clone().into(),
                has_thumb: thumb.is_some(),
                thumb: thumb.unwrap_or_default(),
            }
        })
        .collect();
    win.set_s_recent(ModelRc::new(VecModel::from(model)));
    let _ = phone;
}

fn show_budget(
    win: &BudgetWindow,
    st: &mut Ui,
    style: &money::Style,
    today: jiff::civil::Date,
    has: bool,
) {
    let b = views::budget_view(&st.t(), today, st.step[1], style);
    win.set_period(b.period.clone().into());
    win.set_b_in(b.money_in.clone().into());
    win.set_b_planned(b.planned.clone().into());
    win.set_b_still_label(b.still_label.clone().into());
    win.set_b_still(b.still.clone().into());
    win.set_b_still_over(b.still_over);
    win.set_b_has_accounts(has);
    win.set_b_total_plan(b.total.0.clone().into());
    win.set_b_total_spent(b.total.1.clone().into());
    win.set_b_total_left(b.total.2.clone().into());
    win.set_b_total_over(b.total_over);
    st.sheet_key = b.key.clone();
    st.sheet = b
        .cards
        .iter()
        .map(|c| {
            (
                c.account.clone(),
                c.lines.iter().map(|l| l.category.clone()).collect(),
            )
        })
        .collect();
    let cards: Vec<BCard> = b
        .cards
        .into_iter()
        .map(|c| BCard {
            name: c.name.into(),
            colour: colour(c.colour),
            plan: c.plan.into(),
            spent: c.spent.into(),
            left: c.left.into(),
            over: c.over,
            lines: ModelRc::new(VecModel::from(
                c.lines
                    .into_iter()
                    .map(|l| BLine {
                        name: l.name.into(),
                        plan: l.plan.into(),
                        spent: l.spent.into(),
                        left: l.left.into(),
                        over: l.over,
                        carried: l.carried.into(),
                        plan_taps: l.plan_taps,
                        spent_taps: l.spent_taps,
                    })
                    .collect::<Vec<_>>(),
            )),
        })
        .collect();
    let none = cards.is_empty();
    win.set_b_cards(ModelRc::new(VecModel::from(cards)));
    if !has {
        set_empty(
            win,
            &w("bd_empty_budget_title"),
            &w("bd_empty_budget_body"),
            &w("bm_add_account"),
        );
    } else if none {
        win.set_empty_title(w("bd_empty_budget_title").into());
        win.set_empty_line(w("bd_empty_budget_body").into());
    }
}

fn show_insights(
    win: &BudgetWindow,
    st: &Ui,
    phone: &dyn AppPhone,
    style: &money::Style,
    today: jiff::civil::Date,
) {
    win.set_chips(strings(vec![w("bd_week"), w("bd_month"), w("bd_year")]));
    win.set_chip(match st.range {
        Range::Week => 0,
        Range::Month => 1,
        Range::Year => 2,
    });
    let first = st.week_start(phone);
    let i = views::insights(&st.t(), today, st.range, st.step[2], first, style);
    let dark = crate::dark(st);
    win.set_period(i.name.into());
    win.set_i_in(i.money_in.into());
    win.set_i_out(i.out.into());
    win.set_i_aside(i.put_aside.into());
    win.set_i_summary(i.summary.into());
    win.set_i_centre(i.centre.into());
    win.set_i_spoken(i.spoken.into());
    let values: Vec<i64> = i.slices.iter().map(|s| s.cents).collect();
    let paths = plenty_ui::chart::donut(&values);
    let slices: Vec<DonutSlice> = i
        .slices
        .iter()
        .zip(paths)
        .map(|(s, p)| DonutSlice {
            path: p.into(),
            colour: colour(plenty_ui::chart::colour(dark, s.colour)),
            name: s.name.clone().into(),
            value: s.value.clone().into(),
        })
        .collect();
    win.set_i_slices(ModelRc::new(VecModel::from(slices)));
    let bars: Vec<BarRowData> = i
        .bars
        .iter()
        .map(|b| BarRowData {
            name: b.name.clone().into(),
            value: b.value.clone().into(),
            colour: colour(b.colour),
            fraction: b.fraction,
            spoken: b.spoken.clone().into(),
        })
        .collect();
    win.set_i_bars(ModelRc::new(VecModel::from(bars)));
}

pub(crate) fn words(win: &BudgetWindow) {
    win.set_h_left_label(w("bd_left_to_spend").into());
    win.set_h_accounts_label(w("bd_accounts").into());
    win.set_h_coming_label(w("bd_coming_up").into());
    win.set_h_no_coming(w("bd_nothing_coming").into());
    win.set_s_title(w("sc_title").into());
    win.set_s_intro(w("sc_intro").into());
    win.set_s_take(w("sc_take").into());
    win.set_s_choose(w("sc_pick").into());
    win.set_s_tips(w("sc_tips").into());
    win.set_s_recent_label(w("sc_recent").into());
    win.set_s_none(w("sc_no_recent").into());
    win.set_s_reading_line(w("sc_reading").into());
    win.set_b_in_label(w("bd_money_in").into());
    win.set_b_planned_label(w("bd_planned").into());
    win.set_b_tap_line(w("bd_tap_to_change").into());
    win.set_b_plan_word(w("bd_plan").into());
    win.set_b_spent_word(w("bd_spent").into());
    win.set_b_left_word(w("bd_left").into());
    win.set_b_total_label(w("bd_total").into());
    win.set_b_add_line(w("bd_add_line").into());
    win.set_i_in_label(w("bd_in").into());
    win.set_i_out_label(w("bd_out").into());
    win.set_i_aside_label(w("bd_put_aside").into());
    win.set_i_where_label(w("bd_where_it_went").into());
    win.set_i_by_label(w("bd_by_account").into());
    win.set_i_nothing(w("bd_nothing_spent").into());
}

// ---------------------------------------------------------------- the lists

/// Opens Accounts, Categories, Bills and pay or Savings goals.
pub(crate) fn open_list(win: &BudgetWindow, st: &mut Ui, phone: &dyn AppPhone, which: &str) {
    st.list = which.into();
    st.list_back = if win.get_screen() == 1 { 1 } else { 0 };
    st.list_query.clear();
    win.set_l_search(SharedString::new());
    show_list(win, st, phone);
    win.set_screen(13);
}

/// Shows the list open.
pub(crate) fn show_list(win: &BudgetWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let style = st.style(phone);
    let today = crate::today_date();
    let (title, intro, empty, add, items) = {
        let t = st.t();
        match st.list.as_str() {
            pages::CATEGORIES => (
                "bm_categories",
                "bm_categories_intro",
                "bm_empty_categories",
                "bm_add_category",
                views::categories(&t, &st.list_query),
            ),
            pages::BILLS => (
                "bm_bills",
                "",
                "bm_empty_bills",
                "bm_add_bill",
                views::bills(&t, &style),
            ),
            pages::GOALS => (
                "bm_goals",
                "bm_goals_intro",
                "bm_empty_goals",
                "bm_add_goal",
                views::goals(&t, &style),
            ),
            _ => (
                "bm_accounts",
                "bm_accounts_intro",
                "bm_empty_accounts",
                "bm_add_account",
                views::accounts(&t, today, &style),
            ),
        }
    };
    win.set_l_title(w(title).into());
    win.set_l_intro(if intro.is_empty() {
        SharedString::new()
    } else {
        w(intro).into()
    });
    win.set_l_empty(w(empty).into());
    win.set_l_add(w(add).into());
    win.set_l_searchable(st.list == pages::CATEGORIES);
    win.set_l_search_hint(w("bd_search_categories").into());
    st.list_ids = items.iter().map(|i| i.id.clone()).collect();
    let model: Vec<BItem> = items
        .into_iter()
        .map(|i| BItem {
            spoken: [
                i.title.clone(),
                i.line.clone(),
                i.pills.join(", "),
                i.value.clone(),
            ]
            .into_iter()
            .filter(|x| !x.is_empty())
            .collect::<Vec<_>>()
            .join(", ")
            .into(),
            heading: i.heading.into(),
            title: i.title.into(),
            line: i.line.into(),
            pills: strings(i.pills),
            value: i.value.into(),
            money_in: i.money_in,
            colour: colour(i.colour),
            has_colour: i.colour != 0,
            muted: i.muted,
            bar: i.bar,
            bar_spoken: i.bar_spoken.into(),
        })
        .collect();
    win.set_l_items(ModelRc::new(VecModel::from(model)));
}

// ---------------------------------------------------------------- the picker

/// Opens the Plenty picker for `what` over (id, name, line).
pub(crate) fn pick(
    win: &BudgetWindow,
    st: &mut Ui,
    what: &str,
    title: &str,
    items: Vec<(String, String, String)>,
) {
    st.picking = Some(Picking {
        what: what.into(),
        items,
        back: win.get_screen(),
    });
    win.set_pk_title(title.into());
    win.set_pk_label(SharedString::new());
    win.set_pk_hint(w("bd_search").into());
    win.set_pk_search(SharedString::new());
    show_picker(win, st, "");
    win.set_screen(19);
}

fn show_picker(win: &BudgetWindow, st: &Ui, query: &str) {
    let q = query.trim().to_lowercase();
    let items: Vec<ListPickItem> = st
        .picking
        .as_ref()
        .map(|p| {
            p.items
                .iter()
                .filter(|(_, n, _)| q.is_empty() || n.to_lowercase().contains(&q))
                .map(|(id, n, l)| ListPickItem {
                    id: id.clone().into(),
                    name: n.clone().into(),
                    line: l.clone().into(),
                    spoken: if l.is_empty() {
                        n.clone()
                    } else {
                        format!("{n}, {l}")
                    }
                    .into(),
                    ..ListPickItem::default()
                })
                .collect()
        })
        .unwrap_or_default();
    win.set_pk_items(ModelRc::new(VecModel::from(items)));
}

/// The categories of a kind to pick from (id, name, ""), Put aside first for a saving account.
pub(crate) fn category_items(
    st: &Ui,
    kind: &str,
    put_aside: bool,
) -> Vec<(String, String, String)> {
    let t = st.t();
    let mut out = Vec::new();
    if put_aside {
        out.push((PUT_ASIDE.to_string(), w("bd_put_aside"), String::new()));
    }
    out.extend(
        t.book
            .active_categories(kind)
            .iter()
            .map(|c| (c.id.clone(), c.name.clone(), String::new())),
    );
    out
}

/// The accounts in use to pick from (id, name, What it's for).
pub(crate) fn account_items(st: &Ui) -> Vec<(String, String, String)> {
    st.t()
        .book
        .active_accounts()
        .iter()
        .map(|a| (a.id.clone(), a.name.clone(), a.purpose.clone()))
        .collect()
}

fn picked(win: &BudgetWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    let Some(p) = st.picking.take() else { return };
    win.set_screen(p.back);
    let what = p.what.as_str();
    if let Some(rest) = what.strip_prefix("receipt_") {
        crate::receipts::picked_any(win, st, phone, rest, id);
        return;
    }
    match what {
        "select_category" => {
            let r = {
                let mut t = st.t();
                act::change_category(&mut t, &st.selected, id, phone)
            };
            done_changing(win, st, phone, r);
        }
        "select_account" => {
            let r = {
                let mut t = st.t();
                act::move_account(&mut t, &st.selected, id, phone)
            };
            done_changing(win, st, phone, r);
        }
        "line_account" => {
            let saving = store::get(&st.t().book.accounts, id).is_some_and(|a| a.saving);
            let items = category_items(st, budget::record::SPEND, saving);
            pick(
                win,
                st,
                &format!("line_category:{id}"),
                &w("bd_pick_category"),
                items,
            );
        }
        other => {
            if let Some(account) = other.strip_prefix("line_category:") {
                let account = account.to_string();
                ask_plan(win, st, phone, &account, id);
            } else {
                crate::forms::picked(win, st, phone, other, id);
            }
        }
    }
}

fn done_changing(
    win: &BudgetWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    r: Result<budget::select::Done, budget_logic::keep::Problem>,
) {
    st.selected.clear();
    match r {
        Ok(d) => {
            let msg = d.message.clone();
            show_main(win, st, phone);
            say_undo(win, st, &msg, Undo::Changed(d.before));
        }
        Err(p) => {
            show_main(win, st, phone);
            say(win, Some(p.0));
        }
    }
}

// ---------------------------------------------------------------- Budget's plan dialogs

fn period_words(st: &Ui) -> (String, String) {
    let rules = st.t().state.settings.rules();
    let p = rules
        .by_key(&st.sheet_key)
        .unwrap_or_else(|| rules.of(crate::today_date()));
    let next = rules.next(&p);
    (budget::period::name(&p), budget::period::name(&next))
}

/// The plan dialog for a line: "Groceries: plan" · "Spending account, December 2026."
fn ask_plan(win: &BudgetWindow, st: &mut Ui, _phone: &dyn AppPhone, account: &str, category: &str) {
    let (name, now) = {
        let t = st.t();
        let name = views::category_name(&t.book, category);
        let now = act::plan_line(&t, &st.sheet_key, account, category)
            .map(|p| p.cents)
            .unwrap_or(0);
        (name, now)
    };
    let (period, next) = period_words(st);
    let mut body = format!(
        "{} {}, {period}.",
        st.t().book.account_name(account),
        w("bd_account_word")
    );
    if st.t().state.settings.rollover {
        body.push(' ');
        body.push_str(&fill("bd_rolls_over", &[&next]));
    }
    crate::ask_text(
        win,
        st,
        &format!("plan:{account}:{category}"),
        &fill("bd_plan_title", &[&name]),
        &body,
        &w("bd_amount"),
        &money::for_box(now, '.'),
        &w("bm_save"),
        true,
    );
}

fn ask_spent(win: &BudgetWindow, st: &mut Ui, account: &str, category: &str) {
    let (name, now) = {
        let t = st.t();
        let name = views::category_name(&t.book, category);
        let now = act::plan_line(&t, &st.sheet_key, account, category)
            .and_then(|p| p.typed_spent)
            .unwrap_or(0);
        (name, now)
    };
    let (period, _) = period_words(st);
    let body = format!(
        "{} {}, {period}.",
        st.t().book.account_name(account),
        w("bd_account_word")
    );
    crate::ask_text(
        win,
        st,
        &format!("spent:{account}:{category}"),
        &fill("bd_spent_title", &[&name]),
        &body,
        &w("bd_amount"),
        &money::for_box(now, '.'),
        &w("bm_save"),
        true,
    );
}

/// Reads an amount typed in a box (never negative), or the words for what's wrong.
pub(crate) fn amount_of(text: &str, zero_ok: bool) -> Result<i64, String> {
    let t = text.trim();
    if t.is_empty() {
        return if zero_ok {
            Ok(0)
        } else {
            Err(w("bd_amount_first"))
        };
    }
    match money::parse(t, '.', ',', false) {
        Some(c) if c > money::MAX => Err(w("bd_amount_too_big")),
        Some(c) if c > 0 || zero_ok => Ok(c),
        _ => Err(w("bd_amount_first")),
    }
}

/// A plan dialog's amount given; false when it isn't one of these (the dialog closes then).
pub(crate) fn text_done(
    win: &BudgetWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    text: &str,
) -> bool {
    let (kind, rest) = what.split_once(':').unwrap_or((what, ""));
    if !["plan", "spent", "money_in"].contains(&kind) {
        return false;
    }
    // an empty box asks for an amount (it saved a 0.00 line; handover §5.5); a typed 0 clears a plan
    let cents = match amount_of(text, !text.trim().is_empty()) {
        Ok(c) => c,
        Err(e) => {
            win.set_text_problem(e.into());
            return true;
        }
    };
    win.set_dialog(0);
    let (account, category) = rest.split_once(':').unwrap_or(("", ""));
    let key = st.sheet_key.clone();
    let r = {
        let mut t = st.t();
        match kind {
            "plan" => act::set_plan(&mut t, &key, account, category, cents, phone),
            "spent" => act::set_spent(&mut t, &key, account, category, cents, phone),
            _ => act::set_plan(
                &mut t,
                &key,
                budget::ledger::INCOME_ACCOUNT,
                "",
                cents,
                phone,
            ),
        }
    };
    show_main(win, st, phone);
    if let Err(p) = r {
        say(win, Some(p.0));
    }
    true
}

// ---------------------------------------------------------------- menus, choices, confirms

/// A menu's item picked.
pub(crate) fn menu_picked(
    win: &BudgetWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    v: &str,
) {
    match what {
        "budget_more" => open_list(win, st, phone, v),
        "select_more" => {
            if v == "category" {
                let items = {
                    let mut v = category_items(st, budget::record::SPEND, false);
                    v.extend(category_items(st, budget::record::MONEY_IN, false));
                    v
                };
                pick(win, st, "select_category", &w("sel_change_category"), items);
            } else {
                let items = account_items(st);
                pick(win, st, "select_account", &w("sel_move_account"), items);
            }
        }
        _ => crate::receipts::menu_picked(win, st, phone, what, v),
    }
}

/// A choice for the tabs; false when it isn't one.
pub(crate) fn chose(
    _win: &BudgetWindow,
    _st: &mut Ui,
    _phone: &dyn AppPhone,
    _what: &str,
    _v: &str,
) -> bool {
    false
}

/// A confirm dialog's yes; false when it isn't one of these.
pub(crate) fn confirmed(win: &BudgetWindow, st: &mut Ui, phone: &dyn AppPhone, what: &str) -> bool {
    if what == "bin_explained" {
        // then "2 moved to the bin · Undo", as every later time (the explanation says Undo brings it back)
        if let Some(u) = st.undo.take() {
            let words = std::mem::take(&mut st.undo_words);
            say_undo(win, st, &words, u);
        }
        return true;
    }
    let _ = phone;
    false
}

/// After moving to the bin: the first time, the bin explained in a Plenty dialog; after that, the message with Undo.
pub(crate) fn binned(win: &BudgetWindow, st: &mut Ui, m: act::Moved) {
    if m.ids.is_empty() {
        return;
    }
    if m.explain {
        st.undo = Some(Undo::Deleted(m.ids));
        st.undo_words = m.message.clone();
        confirm(
            win,
            st,
            "bin_explained",
            &w("plenty_bin"),
            &w("bd_bin_explained"),
            &w("plenty_got_it"),
            "",
            false,
        );
        return;
    }
    say_undo(win, st, &m.message, Undo::Deleted(m.ids));
}

fn undo(win: &BudgetWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(u) = st.undo.take() else { return };
    let r = {
        let mut t = st.t();
        match u {
            Undo::Deleted(ids) => act::bring_back(&mut t, &ids, phone),
            Undo::Changed(before) => act::undo_changes(&mut t, before, phone),
        }
    };
    if let Err(p) = r {
        say(win, Some(p.0));
    }
    crate::refresh(win, st, phone);
}

fn row_ids(st: &Ui, d: i32, r: i32) -> Vec<String> {
    st.shown_rows
        .get(usize::try_from(d).unwrap_or(usize::MAX))
        .and_then(|day| day.get(usize::try_from(r).unwrap_or(usize::MAX)))
        .cloned()
        .unwrap_or_default()
}

fn toggle_selected(st: &mut Ui, ids: Vec<String>) {
    if ids.iter().any(|i| st.selected.contains(i)) {
        st.selected.retain(|i| !ids.contains(i));
    } else {
        st.selected.extend(ids);
    }
}

/// Back from whichever screen is open (Android's Back). The screens' own back handlers borrow the app's state
/// themselves, so it isn't held while they run (it was, and Back crashed the app on every screen but the tabs: the
/// Pixel check, 15 Dec 2026).
fn screen_back(win: &BudgetWindow, st: &Rc<RefCell<Ui>>, phone: &dyn AppPhone) {
    match win.get_screen() {
        1 => win.invoke_settings_back(),
        3 => win.set_screen(2),
        4 => crate::forms::back_to_step_one(win, &mut st.borrow_mut()),
        5 => {
            crate::show_settings(win, &st.borrow(), phone);
            win.set_screen(1);
        }
        6 => win.invoke_e_back(),
        7 => win.invoke_join_back(),
        8 => win.set_screen(2),
        10 => win.invoke_pv_back(),
        11 => win.invoke_scan_back(),
        12 => win.invoke_cr_back(),
        13 => win.invoke_l_back(),
        14..=17 => win.invoke_f_back(),
        19 => win.invoke_pk_back(),
        _ => {
            show_main(win, &mut st.borrow_mut(), phone);
            win.set_screen(0);
        }
    }
}

pub(crate) fn wire(win: &BudgetWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    on!(win, st, phone, on_screen_back, || {
        screen_back(&win, &st, phone.as_ref());
    });
    on!(win, st, phone, on_tab_chosen, |i| {
        let mut s = st.borrow_mut();
        go_tab(&win, &mut s, phone.as_ref(), i);
    });
    on!(win, st, phone, on_main_searched, |q| {
        let mut s = st.borrow_mut();
        s.query = q.to_string();
        show_main(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_chip_chosen, |i| {
        let mut s = st.borrow_mut();
        if win.get_tab() == 4 {
            s.range = match i {
                0 => Range::Week,
                2 => Range::Year,
                _ => Range::Month,
            };
            s.step[2] = 0;
        } else {
            let id = {
                let t = s.t();
                t.book
                    .active_accounts()
                    .get(usize::try_from(i - 1).unwrap_or(usize::MAX))
                    .map(|a| a.id.clone())
            };
            s.account = id;
        }
        show_main(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_period_step, |by| {
        let mut s = st.borrow_mut();
        let slot = match win.get_tab() {
            3 => 1,
            4 => 2,
            _ => 0,
        };
        if let Some(x) = s.step.get_mut(slot) {
            *x += i64::from(by);
        }
        show_main(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_more_tapped, || {
        let mut s = st.borrow_mut();
        let items = vec![
            (w("bm_accounts"), pages::ACCOUNTS.to_string(), false),
            (w("bm_categories"), pages::CATEGORIES.to_string(), false),
            (w("bm_bills"), pages::BILLS.to_string(), false),
            (w("bm_goals"), pages::GOALS.to_string(), false),
        ];
        menu(&win, &mut s, "budget_more", items);
    });
    on!(win, st, phone, on_add_tapped, || {
        let mut s = st.borrow_mut();
        crate::forms::open_entry(&win, &mut s, phone.as_ref(), None);
    });
    on!(win, st, phone, on_empty_tapped, || {
        let mut s = st.borrow_mut();
        let has = !s.t().book.active_accounts().is_empty();
        if has {
            crate::forms::open_entry(&win, &mut s, phone.as_ref(), None);
        } else {
            crate::forms::open_account(&win, &mut s, phone.as_ref(), None, 0);
        }
    });
    on!(win, st, phone, on_account_tapped, |id| {
        let mut s = st.borrow_mut();
        s.account = Some(id.to_string());
        s.query.clear();
        win.set_main_search(SharedString::new());
        go_tab(&win, &mut s, phone.as_ref(), 1);
    });
    on!(win, st, phone, on_row_opened, |d, r| {
        let mut s = st.borrow_mut();
        let ids = row_ids(&s, d, r);
        if !s.selected.is_empty() {
            toggle_selected(&mut s, ids);
            show_main(&win, &mut s, phone.as_ref());
            return;
        }
        // tap opens the entry, as 0.2.1 (a receipt's row: its first item)
        let first = ids.first().cloned().unwrap_or_default();
        let t: Option<Txn> = store::get(&s.t().book.txns, &first).cloned();
        let Some(t) = t else { return };
        crate::forms::open_entry(&win, &mut s, phone.as_ref(), Some(t));
    });
    on!(win, st, phone, on_row_held, |d, r| {
        let mut s = st.borrow_mut();
        let ids = row_ids(&s, d, r);
        toggle_selected(&mut s, ids);
        show_main(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_select_close, || {
        let mut s = st.borrow_mut();
        s.selected.clear();
        show_main(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_select_delete, || {
        let mut s = st.borrow_mut();
        let ids = std::mem::take(&mut s.selected);
        let r = {
            let mut t = s.t();
            act::to_bin(&mut t, "txn", &ids, phone.as_ref())
        };
        show_main(&win, &mut s, phone.as_ref());
        match r {
            Ok(m) => binned(&win, &mut s, m),
            Err(p) => say(&win, Some(p.0)),
        }
    });
    on!(win, st, phone, on_select_more, || {
        let mut s = st.borrow_mut();
        let items = vec![
            (w("sel_change_category"), "category".to_string(), false),
            (w("sel_move_account"), "account".to_string(), false),
        ];
        menu(&win, &mut s, "select_more", items);
    });
    on!(win, st, phone, on_undo, || {
        let mut s = st.borrow_mut();
        undo(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_b_money_in, || {
        let mut s = st.borrow_mut();
        let now = {
            let t = s.t();
            act::plan_line(&t, &s.sheet_key, budget::ledger::INCOME_ACCOUNT, "")
                .map(|p| p.cents)
                .unwrap_or(0)
        };
        let (period, _) = period_words(&s);
        crate::ask_text(
            &win,
            &mut s,
            "money_in",
            &w("bd_money_in_plan"),
            &format!("{period}."),
            &w("bd_amount"),
            &money::for_box(now, '.'),
            &w("bm_save"),
            true,
        );
    });
    on!(win, st, phone, on_b_plan, |c, l| {
        let mut s = st.borrow_mut();
        let Some((account, category)) = sheet_cell(&s, c, l) else {
            return;
        };
        ask_plan(&win, &mut s, phone.as_ref(), &account, &category);
    });
    on!(win, st, phone, on_b_spent, |c, l| {
        let mut s = st.borrow_mut();
        let Some((account, category)) = sheet_cell(&s, c, l) else {
            return;
        };
        ask_spent(&win, &mut s, &account, &category);
    });
    on!(win, st, phone, on_b_add_line_tapped, || {
        let mut s = st.borrow_mut();
        let items = account_items(&s);
        pick(&win, &mut s, "line_account", &w("bd_pick_account"), items);
    });
    on!(win, st, phone, on_l_back, || {
        let mut s = st.borrow_mut();
        s.list.clear();
        if s.list_back == 1 {
            crate::show_settings(&win, &s, phone.as_ref());
            win.set_screen(1);
        } else {
            show_main(&win, &mut s, phone.as_ref());
            win.set_screen(0);
        }
    });
    on!(win, st, phone, on_l_searched, |q| {
        let mut s = st.borrow_mut();
        s.list_query = q.to_string();
        show_list(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_l_tapped, |i| {
        let mut s = st.borrow_mut();
        let Some(id) = s
            .list_ids
            .get(usize::try_from(i).unwrap_or(usize::MAX))
            .cloned()
        else {
            return;
        };
        crate::forms::open_list_item(&win, &mut s, phone.as_ref(), Some(id));
    });
    on!(win, st, phone, on_l_add_tapped, || {
        let mut s = st.borrow_mut();
        crate::forms::open_list_item(&win, &mut s, phone.as_ref(), None);
    });
    on!(win, st, phone, on_pk_back, || {
        let mut s = st.borrow_mut();
        let back = s.picking.take().map(|p| p.back).unwrap_or(0);
        win.set_screen(back);
    });
    on!(win, st, phone, on_pk_searched, |q| {
        let s = st.borrow();
        show_picker(&win, &s, &q);
    });
    on!(win, st, phone, on_pk_picked, |id| {
        let mut s = st.borrow_mut();
        picked(&win, &mut s, phone.as_ref(), &id);
    });
}

fn sheet_cell(st: &Ui, c: i32, l: i32) -> Option<(String, String)> {
    let (account, lines) = st.sheet.get(usize::try_from(c).ok()?)?;
    let category = lines.get(usize::try_from(l).ok()?)?;
    Some((account.clone(), category.clone()))
}

use crate::ui::{
    BAccount, BAccountPair, BCard, BComing, BDay, BItem, BLine, BRecent, BRow, BarRowData,
    DonutSlice, ListPickItem,
};
