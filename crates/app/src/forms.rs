//! The forms (handover §5.1, §5.7, §5.8): first open's two steps (the way of keeping track; which accounts, C1);
//! Add or change an entry (Expense, Income, Transfer in the top bar, the pinned Save, Delete in red to the bin);
//! Add or change an account (the colour swatches, the switches, Remove), a category, a bill or pay (S9's kinds,
//! Repeats, Next one on, Put it down by itself) and a savings goal.

use std::cell::RefCell;
use std::rc::Rc;

use budget::money;
use budget::record::{
    Account, Category, Goal, Recurring, Txn, EXPENSE, INCOME, MONEY_IN, PUT_ASIDE, SPEND, TRANSFER,
};
use budget::store;
use budget_logic::phone::ids;
use budget_logic::{act, pages, w};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::screens::{amount_of, category_items, pick};
use crate::{choose, on, say, strings, AppPhone, BudgetWindow, Ui};

const KINDS: [&str; 3] = [EXPENSE, INCOME, TRANSFER];
/// The most category chips before More….
const CHIPS: usize = 8;

/// The entry being added or changed.
#[derive(Debug, Clone)]
pub(crate) struct Entry {
    pub(crate) t: Txn,
    pub(crate) new: bool,
    /// The account chips' ids, in order.
    pub(crate) accounts: Vec<String>,
    /// The category chips' ids ("" for More…).
    pub(crate) categories: Vec<String>,
}

/// An account, category, bill or goal being added or changed.
#[derive(Debug, Clone)]
pub(crate) enum Edit {
    Account(Account),
    Category(Category, Vec<String>),
    Bill(Recurring, Vec<String>),
    Goal(Goal, Vec<String>),
}

/// First open's steps in hand.
#[derive(Debug, Clone)]
pub(crate) struct Setup {
    pub(crate) list: plenty_ui::setup::TickList,
}

// ---------------------------------------------------------------- first open

/// Start fresh: step 1, the way of keeping track.
pub(crate) fn start_steps(win: &BudgetWindow, st: &mut Ui, _phone: &dyn AppPhone) {
    let list = plenty_ui::setup::TickList::new(
        budget::starter::choices()
            .iter()
            .map(|c| (c.id.as_str(), c.name.as_str(), c.line.as_str(), c.ticked))
            .collect(),
    );
    st.setup = Some(Setup { list });
    win.set_st_way(2);
    back_to_step_one(win, st);
}

/// Step 1 (back from step 2 too).
pub(crate) fn back_to_step_one(win: &BudgetWindow, _st: &mut Ui) {
    win.set_st_step(plenty_ui::setup::step_label(1, 2).into());
    win.set_st_title(w("fo_track_title").into());
    win.set_st_line(w("fo_track_line").into());
    win.set_st_next(w("plenty_core_next").into());
    win.set_st_problem(SharedString::new());
    win.set_screen(3);
}

fn show_ticks(win: &BudgetWindow, st: &Ui) {
    let Some(s) = st.setup.as_ref() else { return };
    let rows: Vec<TickRowData> = s
        .list
        .rows
        .iter()
        .enumerate()
        .map(|(i, r)| TickRowData {
            title: r.title.clone().into(),
            line: if r.own {
                w("fo_your_own")
            } else {
                r.line.clone()
            }
            .into(),
            ticked: r.ticked,
            own: r.own,
            remove_spoken: s.list.remove_spoken(i).into(),
        })
        .collect();
    win.set_st_ticks(ModelRc::new(VecModel::from(rows)));
}

fn step_two(win: &BudgetWindow, st: &Ui) {
    win.set_st_step(plenty_ui::setup::step_label(2, 2).into());
    win.set_st_title(w("fo_accounts_title").into());
    win.set_st_line(w("fo_accounts_line").into());
    win.set_st_next(w("plenty_done").into());
    win.set_st_problem(SharedString::new());
    win.set_st_own_problem(SharedString::new());
    win.set_st_own(SharedString::new());
    show_ticks(win, st);
    win.set_screen(4);
}

fn finish_setup(win: &BudgetWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(s) = st.setup.clone() else { return };
    let ticked = match s.list.done(&w("fo_tick_one")) {
        Ok(t) => t,
        Err(e) => {
            win.set_st_problem(e.into());
            return;
        }
    };
    let choices: Vec<budget::starter::Choice> = ticked
        .iter()
        .map(|t| budget::starter::Choice {
            id: t.id.clone(),
            name: t.title.clone(),
            line: t.line.clone(),
            ticked: true,
            own: t.own,
        })
        .collect();
    let accounts = match budget::starter::accounts(&choices, phone.now()) {
        Ok(a) => a,
        Err(e) => {
            win.set_st_problem(e.into());
            return;
        }
    };
    let tracking = budget::ledger::TRACKING
        .get(usize::try_from(win.get_st_way()).unwrap_or(2))
        .copied()
        .unwrap_or(budget::ledger::BOTH);
    let r = {
        let mut t = st.t();
        act::set_up(&mut t, accounts, tracking, phone)
    };
    st.setup = None;
    if let Err(p) = r {
        say(win, Some(p.0));
    }
    crate::screens::go_tab(win, st, phone, 0);
}

/// After joining at first open: the server's budget came down (accounts here): straight to Home; else the two
/// choices.
pub(crate) fn after_join(win: &BudgetWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let has = !st.t().book.accounts.is_empty();
    if has {
        {
            let mut t = st.t();
            t.state.settings.welcomed = true;
            let _ = t.save_state();
        }
        crate::screens::go_tab(win, st, phone, 0);
    } else {
        start_steps(win, st, phone);
    }
}

// ---------------------------------------------------------------- an entry

/// Opens Add (None) or Change (an entry).
pub(crate) fn open_entry(win: &BudgetWindow, st: &mut Ui, phone: &dyn AppPhone, t: Option<Txn>) {
    let new = t.is_none();
    let t = t.unwrap_or_else(|| {
        let account = budget_logic::receipt::paid_from(&st.t());
        let mut ids = ids(phone);
        Txn::new(
            &ids.next("t"),
            EXPENSE,
            0,
            &account,
            &budget::dates::key(crate::today_date()),
            phone.now(),
        )
    });
    win.set_e_amount(money::for_box(t.cents, '.').into());
    win.set_e_note(t.note.clone().into());
    win.set_e_amount_problem(SharedString::new());
    win.set_e_account_problem(SharedString::new());
    st.entry = Some(Entry {
        t,
        new,
        accounts: Vec::new(),
        categories: Vec::new(),
    });
    show_entry(win, st, phone);
    win.set_screen(6);
    st.form_print = form_print(win, st);
}

fn show_entry(win: &BudgetWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let (accounts, names, cats, cat_names) = {
        let t = st.t();
        let Some(e) = st.entry.as_ref() else { return };
        let mut list: Vec<&Account> = t.book.active_accounts();
        for id in [&e.t.account, &e.t.to_account] {
            if let Some(a) = store::get(&t.book.accounts, id).filter(|a| a.archived) {
                list.push(a);
            }
        }
        let accounts: Vec<String> = list.iter().map(|a| a.id.clone()).collect();
        let names: Vec<String> = list.iter().map(|a| a.name.clone()).collect();
        let saving = store::get(&t.book.accounts, &e.t.account).is_some_and(|a| a.saving);
        let kind = if e.t.kind == INCOME { MONEY_IN } else { SPEND };
        let mut cats: Vec<(String, String)> = Vec::new();
        if e.t.kind == EXPENSE && saving {
            cats.push((PUT_ASIDE.into(), w("bd_put_aside")));
        }
        cats.extend(
            t.book
                .active_categories(kind)
                .iter()
                .map(|c| (c.id.clone(), c.name.clone())),
        );
        if cats.len() > CHIPS {
            let chosen = cats.iter().position(|(id, _)| *id == e.t.category);
            let mut shown: Vec<(String, String)> = cats.iter().take(CHIPS - 1).cloned().collect();
            if let Some(c) = chosen.filter(|i| *i >= CHIPS - 1).and_then(|i| cats.get(i)) {
                shown.insert(0, c.clone());
                shown.truncate(CHIPS - 1);
            }
            shown.push((String::new(), w("bd_more")));
            cats = shown;
        }
        let (ids, names2): (Vec<String>, Vec<String>) = cats.into_iter().unzip();
        (accounts, names, ids, names2)
    };
    let Some(e) = st.entry.as_mut() else { return };
    e.accounts = accounts.clone();
    e.categories = cats.clone();
    let kind = KINDS.iter().position(|k| *k == e.t.kind).unwrap_or(0);
    win.set_e_title(w(if e.new { "bd_add" } else { "bd_edit" }).into());
    win.set_e_kinds(strings(vec![
        w("bd_expense"),
        w("bd_income"),
        w("bd_transfer"),
    ]));
    win.set_e_kind(kind as i32);
    win.set_e_accounts(strings(names));
    let at = |id: &str| {
        accounts
            .iter()
            .position(|a| a == id)
            .map_or(-1, |i| i as i32)
    };
    win.set_e_from(at(&e.t.account));
    win.set_e_to(at(&e.t.to_account));
    win.set_e_from_label(
        w(match e.t.kind.as_str() {
            INCOME => "bd_into_account",
            _ => "bd_from_account",
        })
        .into(),
    );
    win.set_e_to_label(if e.t.kind == TRANSFER {
        w("bd_to_account").into()
    } else {
        SharedString::new()
    });
    win.set_e_category_label(if e.t.kind == TRANSFER {
        SharedString::new()
    } else {
        w("bd_category").into()
    });
    win.set_e_categories(strings(cat_names));
    // More… (its id is "") is never the chosen one, even with no category yet
    win.set_e_category(
        cats.iter()
            .position(|c| !c.is_empty() && *c == e.t.category)
            .map_or(-1, |i| i as i32),
    );
    win.set_e_date(
        crate::show_day(
            st,
            phone,
            &st.entry
                .as_ref()
                .map(|e| e.t.date.clone())
                .unwrap_or_default(),
        )
        .into(),
    );
    let e = st.entry.as_ref();
    win.set_e_new(e.is_some_and(|e| e.new));
    win.set_w_sign(st.style(phone).symbol.clone().into());
    win.set_e_save(
        w(
            match (e.is_some_and(|e| e.new), e.map(|e| e.t.kind.as_str())) {
                (false, _) => "bd_save_changes",
                (true, Some(INCOME)) => "bd_save_income",
                (true, Some(TRANSFER)) => "bd_save_transfer",
                _ => "bd_save_expense",
            },
        )
        .into(),
    );
    win.set_e_delete(if e.is_some_and(|e| !e.new) {
        w("bd_delete").into()
    } else {
        SharedString::new()
    });
}

fn save_entry(win: &BudgetWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(mut e) = st.entry.clone() else {
        return;
    };
    win.set_e_amount_problem(SharedString::new());
    win.set_e_account_problem(SharedString::new());
    let cents = match amount_of(&win.get_e_amount(), false) {
        Ok(c) => c,
        Err(p) => {
            win.set_e_amount_problem(p.into());
            return;
        }
    };
    if e.t.account.is_empty() {
        win.set_e_account_problem(w("bd_need_account").into());
        return;
    }
    if e.t.kind == TRANSFER {
        if e.t.to_account.is_empty() || e.t.to_account == e.t.account {
            win.set_e_account_problem(w("bd_need_two_accounts").into());
            return;
        }
        e.t.category.clear();
    } else {
        e.t.to_account.clear();
    }
    e.t.cents = cents;
    e.t.note = win.get_e_note().trim().to_string();
    let r = {
        let mut t = st.t();
        act::save_txn(&mut t, e.t, phone)
    };
    st.entry = None;
    crate::screens::show_main(win, st, phone);
    win.set_screen(0);
    say(win, Some(r.map(|_| w("bd_saved")).unwrap_or_else(|p| p.0)));
}

// ---------------------------------------------------------------- accounts, categories, bills, goals

/// Opens the list's item to change (or a new one).
pub(crate) fn open_list_item(
    win: &BudgetWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    id: Option<String>,
) {
    match st.list.as_str() {
        pages::CATEGORIES => open_category(win, st, phone, id),
        pages::BILLS => open_bill(win, st, phone, id),
        pages::GOALS => open_goal(win, st, phone, id),
        _ => {
            let a = id.and_then(|i| store::get(&st.t().book.accounts, &i).cloned());
            open_account(win, st, phone, a, 13);
        }
    }
}

fn swatches(win: &BudgetWindow, colour: i64) {
    let palette = budget::starter::PALETTE;
    let rgb = budget_logic::views::rgb(colour);
    let chosen = palette
        .iter()
        .position(|c| budget_logic::views::rgb(*c) == rgb);
    win.set_ac_colours(ModelRc::new(VecModel::from(
        palette
            .iter()
            .map(|c| crate::colour(budget_logic::views::rgb(*c)))
            .collect::<Vec<_>>(),
    )));
    win.set_ac_colours_spoken(strings(
        (0..palette.len())
            .map(|i| plenty_ui::setup::swatch_spoken(i, palette.len(), chosen == Some(i)))
            .collect(),
    ));
    win.set_ac_colour(chosen.map_or(-1, |i| i as i32));
}

/// Add an account (None) or change one; `back` is where Back goes (0 the tabs, 13 the list).
pub(crate) fn open_account(
    win: &BudgetWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    a: Option<Account>,
    back: i32,
) {
    if back == 0 {
        st.list = pages::ACCOUNTS.into();
        st.list_back = -1;
    }
    let new = a.is_none();
    let a = a.unwrap_or_else(|| {
        let colour = budget::starter::next_colour(&st.t().book.accounts);
        Account::new(&ids(phone).next("a"), "", colour, phone.now())
    });
    win.set_f_title(
        w(if new {
            "bm_add_account"
        } else {
            "bm_change_account"
        })
        .into(),
    );
    win.set_f_red(if new {
        SharedString::new()
    } else if a.archived {
        w("bm_use_again").into()
    } else {
        w("bm_archive").into()
    });
    win.set_ac_name(a.name.clone().into());
    win.set_ac_name_problem(SharedString::new());
    win.set_ac_start(money::for_box(a.start_cents, '.').into());
    win.set_ac_start_problem(SharedString::new());
    win.set_ac_purpose(a.purpose.clone().into());
    win.set_ac_daily(a.daily);
    win.set_ac_saving(a.saving);
    swatches(win, a.colour);
    st.edit = Some(Edit::Account(a));
    win.set_screen(14);
    st.form_print = form_print(win, st);
}

fn open_category(win: &BudgetWindow, st: &mut Ui, phone: &dyn AppPhone, id: Option<String>) {
    let found = id.and_then(|i| store::get(&st.t().book.categories, &i).cloned());
    let new = found.is_none();
    let c = found.unwrap_or_else(|| {
        let mut c = Category::new(&ids(phone).next("c"), "", phone.now());
        c.account = budget_logic::receipt::paid_from(&st.t());
        c
    });
    let accounts: Vec<(String, String)> = st
        .t()
        .book
        .active_accounts()
        .iter()
        .map(|a| (a.id.clone(), a.name.clone()))
        .collect();
    let mut ids_: Vec<String> = accounts.iter().map(|(i, _)| i.clone()).collect();
    let mut names: Vec<String> = accounts.into_iter().map(|(_, n)| n).collect();
    ids_.push(String::new());
    names.push(w("bm_none"));
    win.set_f_title(
        w(if new {
            "bm_add_category"
        } else {
            "bm_change_category"
        })
        .into(),
    );
    win.set_f_red(if new {
        SharedString::new()
    } else {
        w("bm_archive").into()
    });
    win.set_ca_name(c.name.clone().into());
    win.set_ca_name_problem(SharedString::new());
    win.set_ca_kinds(strings(vec![w("bm_kind_spend"), w("bm_kind_income")]));
    win.set_ca_kind(i32::from(c.kind == MONEY_IN));
    win.set_ca_accounts(strings(names));
    win.set_ca_account(
        ids_.iter()
            .position(|i| *i == c.account)
            .map_or(-1, |i| i as i32),
    );
    st.edit = Some(Edit::Category(c, ids_));
    win.set_screen(15);
    st.form_print = form_print(win, st);
}

fn open_bill(win: &BudgetWindow, st: &mut Ui, phone: &dyn AppPhone, id: Option<String>) {
    let found = id.and_then(|i| store::get(&st.t().book.recurring, &i).cloned());
    let new = found.is_none();
    let r = found.unwrap_or_else(|| {
        let today = crate::today_date();
        Recurring {
            id: ids(phone).next("r"),
            title: String::new(),
            kind: EXPENSE.into(),
            cents: 0,
            account: budget_logic::receipt::paid_from(&st.t()),
            to_account: String::new(),
            category: String::new(),
            repeat: budget::repeat::MONTHLY.into(),
            next: budget::dates::key(today),
            day_of_month: i64::from(today.day()),
            auto: false,
            note: String::new(),
            updated: phone.now(),
            extra: Default::default(),
            meta: Default::default(),
        }
    });
    win.set_f_title(w(if new { "bm_add_bill" } else { "bm_change_bill" }).into());
    win.set_f_red(if new {
        SharedString::new()
    } else {
        w("bd_delete").into()
    });
    win.set_bi_title(r.title.clone().into());
    win.set_bi_amount(money::for_box(r.cents, '.').into());
    win.set_bi_note(r.note.clone().into());
    win.set_bi_auto(r.auto);
    win.set_bi_title_problem(SharedString::new());
    win.set_bi_amount_problem(SharedString::new());
    win.set_bi_account_problem(SharedString::new());
    st.edit = Some(Edit::Bill(r, Vec::new()));
    show_bill(win, st, phone);
    win.set_screen(16);
    st.form_print = form_print(win, st);
}

fn show_bill(win: &BudgetWindow, st: &mut Ui, phone: &dyn AppPhone) {
    // the account chips and the switch live on the screen until Save: carry them into the bill before it's drawn
    // again (picking a category, a repeat or a day put the account back as it was; the Pixel check)
    if let Some(Edit::Bill(r, ids_)) = st.edit.as_mut() {
        if !ids_.is_empty() {
            let chip = |i: i32| usize::try_from(i).ok().and_then(|i| ids_.get(i)).cloned();
            if let Some(a) = chip(win.get_bi_from()) {
                r.account = a;
            }
            if let Some(a) = chip(win.get_bi_to()) {
                r.to_account = a;
            }
            r.auto = win.get_bi_auto();
        }
    }
    let accounts: Vec<(String, String)> = st
        .t()
        .book
        .active_accounts()
        .iter()
        .map(|a| (a.id.clone(), a.name.clone()))
        .collect();
    let cat_name = {
        let t = st.t();
        match st.edit.as_ref() {
            Some(Edit::Bill(r, ..)) if !r.category.is_empty() => {
                budget_logic::views::category_name(&t.book, &r.category)
            }
            _ => w("bm_none"),
        }
    };
    let Some(Edit::Bill(r, ids_)) = st.edit.as_mut() else {
        return;
    };
    *ids_ = accounts.iter().map(|(i, _)| i.clone()).collect();
    let at = |id: &str| ids_.iter().position(|a| a == id).map_or(-1, |i| i as i32);
    win.set_bi_kinds(strings(vec![
        w("bd_expense"),
        w("bd_income"),
        w("bd_transfer"),
    ]));
    win.set_bi_kind(KINDS.iter().position(|k| *k == r.kind).unwrap_or(0) as i32);
    win.set_bi_accounts(strings(accounts.into_iter().map(|(_, n)| n).collect()));
    win.set_bi_from(at(&r.account));
    win.set_bi_to(at(&r.to_account));
    win.set_bi_from_label(
        w(if r.kind == INCOME {
            "bd_into_account"
        } else {
            "bd_from_account"
        })
        .into(),
    );
    win.set_bi_to_label(if r.kind == TRANSFER {
        w("bd_to_account").into()
    } else {
        SharedString::new()
    });
    win.set_bi_has_category(r.kind != TRANSFER);
    win.set_bi_category(cat_name.into());
    win.set_bi_repeat(budget::repeat::words(&r.repeat).into());
    let next = r.next.clone();
    win.set_bi_next(crate::show_day(st, phone, &next).into());
}

fn open_goal(win: &BudgetWindow, st: &mut Ui, phone: &dyn AppPhone, id: Option<String>) {
    let found = id.and_then(|i| store::get(&st.t().book.goals, &i).cloned());
    let new = found.is_none();
    let g = found.unwrap_or_else(|| Goal {
        id: ids(phone).next("g"),
        name: String::new(),
        target_cents: 0,
        account: String::new(),
        saved_cents: 0,
        by: String::new(),
        done: false,
        updated: phone.now(),
        extra: Default::default(),
        meta: Default::default(),
    });
    let accounts: Vec<(String, String)> = st
        .t()
        .book
        .active_accounts()
        .iter()
        .map(|a| (a.id.clone(), a.name.clone()))
        .collect();
    let mut ids_: Vec<String> = accounts.iter().map(|(i, _)| i.clone()).collect();
    let mut names: Vec<String> = accounts.into_iter().map(|(_, n)| n).collect();
    ids_.push(String::new());
    names.push(w("bm_none"));
    win.set_f_title(w(if new { "bm_add_goal" } else { "bm_change_goal" }).into());
    win.set_f_red(if new {
        SharedString::new()
    } else {
        w("bd_delete").into()
    });
    win.set_go_name(g.name.clone().into());
    win.set_go_target(money::for_box(g.target_cents, '.').into());
    win.set_go_saved(money::for_box(g.saved_cents, '.').into());
    win.set_go_done(g.done);
    win.set_go_name_problem(SharedString::new());
    win.set_go_target_problem(SharedString::new());
    win.set_go_accounts(strings(names));
    win.set_go_account(
        ids_.iter()
            .position(|i| *i == g.account)
            .map_or(-1, |i| i as i32),
    );
    let by = g.by.clone();
    win.set_go_by(if by.is_empty() {
        w("bm_no_date").into()
    } else {
        crate::show_day(st, phone, &by).into()
    });
    st.edit = Some(Edit::Goal(g, ids_));
    win.set_screen(17);
    st.form_print = form_print(win, st);
}

/// What the open form holds now: its record as chosen so far and every box's words. Back compares it with what it
/// held when it opened and asks "Save your changes?" when they differ (Standard §6.4).
pub(crate) fn form_print(win: &BudgetWindow, st: &Ui) -> String {
    match win.get_screen() {
        6 => {
            let Some(e) = st.entry.as_ref() else {
                return String::new();
            };
            format!(
                "{}|{}|{}|{}|{}|{}|{}",
                e.t.kind,
                e.t.account,
                e.t.to_account,
                e.t.category,
                e.t.date,
                win.get_e_amount().trim(),
                win.get_e_note().trim()
            )
        }
        14..=17 => {
            format!(
                "{:?}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
                st.edit,
                win.get_ac_name().trim(),
                win.get_ac_start().trim(),
                win.get_ac_purpose().trim(),
                win.get_ac_daily(),
                win.get_ac_saving(),
                win.get_ac_colour(),
                win.get_ca_name().trim(),
                win.get_ca_kind(),
                win.get_ca_account(),
                win.get_bi_title().trim(),
                win.get_bi_amount().trim(),
                win.get_bi_from(),
                win.get_bi_to(),
                win.get_bi_auto(),
                win.get_bi_note().trim(),
                win.get_go_name().trim(),
                win.get_go_target().trim(),
                win.get_go_saved().trim(),
                win.get_go_done(),
            ) + &format!("|{}", win.get_go_account())
        }
        _ => String::new(),
    }
}

fn leave_entry(win: &BudgetWindow, st: &mut Ui, phone: &dyn AppPhone) {
    st.entry = None;
    crate::screens::show_main(win, st, phone);
    win.set_screen(0);
}

fn back_to_list(win: &BudgetWindow, st: &mut Ui, phone: &dyn AppPhone) {
    st.edit = None;
    if st.list.is_empty() || st.list_back == -1 {
        st.list.clear();
        st.list_back = 0;
        crate::screens::show_main(win, st, phone);
        win.set_screen(0);
    } else {
        crate::screens::show_list(win, st, phone);
        win.set_screen(13);
    }
}

fn name_of(text: &str) -> Option<String> {
    let n = text.trim();
    (!n.is_empty()).then(|| n.chars().take(100).collect())
}

fn save_edit(win: &BudgetWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(edit) = st.edit.clone() else { return };
    let r = match edit {
        Edit::Account(mut a) => {
            let Some(name) = name_of(&win.get_ac_name()) else {
                win.set_ac_name_problem(w("bm_need_name").into());
                return;
            };
            let start = win.get_ac_start();
            let cents = if start.trim().is_empty() {
                0
            } else {
                match money::parse(start.trim(), '.', ',', true) {
                    Some(c) if c.abs() <= money::MAX => c,
                    Some(_) => {
                        win.set_ac_start_problem(w("bd_amount_too_big").into());
                        return;
                    }
                    None => {
                        win.set_ac_start_problem(w("bd_amount_first").into());
                        return;
                    }
                }
            };
            a.name = name;
            a.start_cents = cents;
            a.purpose = win.get_ac_purpose().trim().to_string();
            a.daily = win.get_ac_daily();
            a.saving = win.get_ac_saving();
            if let Some(c) = usize::try_from(win.get_ac_colour())
                .ok()
                .and_then(|i| budget::starter::PALETTE.get(i))
            {
                a.colour = i64::from(*c as u32 as i32);
            }
            let mut t = st.t();
            act::save_account(&mut t, a, phone)
        }
        Edit::Category(mut c, ids_) => {
            let Some(name) = name_of(&win.get_ca_name()) else {
                win.set_ca_name_problem(w("bm_need_name").into());
                return;
            };
            c.name = name;
            c.kind = if win.get_ca_kind() == 1 {
                MONEY_IN
            } else {
                SPEND
            }
            .into();
            c.account = if c.kind == MONEY_IN {
                String::new()
            } else {
                usize::try_from(win.get_ca_account())
                    .ok()
                    .and_then(|i| ids_.get(i))
                    .cloned()
                    .unwrap_or_default()
            };
            let mut t = st.t();
            act::save_category(&mut t, c, phone)
        }
        Edit::Bill(mut r, ids_) => {
            let Some(title) = name_of(&win.get_bi_title()) else {
                win.set_bi_title_problem(w("bm_need_name").into());
                return;
            };
            let cents = match amount_of(&win.get_bi_amount(), false) {
                Ok(c) => c,
                Err(p) => {
                    win.set_bi_amount_problem(p.into());
                    return;
                }
            };
            let pick_id = |i: i32| {
                usize::try_from(i)
                    .ok()
                    .and_then(|i| ids_.get(i))
                    .cloned()
                    .unwrap_or_default()
            };
            r.account = pick_id(win.get_bi_from());
            r.to_account = if r.kind == TRANSFER {
                pick_id(win.get_bi_to())
            } else {
                String::new()
            };
            if r.account.is_empty() {
                win.set_bi_account_problem(w("bd_need_account").into());
                return;
            }
            if r.kind == TRANSFER && (r.to_account.is_empty() || r.to_account == r.account) {
                win.set_bi_account_problem(w("bd_need_two_accounts").into());
                return;
            }
            r.title = title;
            r.cents = cents;
            r.auto = win.get_bi_auto();
            r.note = win.get_bi_note().trim().to_string();
            let mut t = st.t();
            act::save_bill(&mut t, r, phone)
        }
        Edit::Goal(mut g, ids_) => {
            let Some(name) = name_of(&win.get_go_name()) else {
                win.set_go_name_problem(w("bm_need_name").into());
                return;
            };
            let target = match amount_of(&win.get_go_target(), false) {
                Ok(c) => c,
                Err(p) => {
                    win.set_go_target_problem(p.into());
                    return;
                }
            };
            g.name = name;
            g.target_cents = target;
            g.saved_cents = amount_of(&win.get_go_saved(), true).unwrap_or(g.saved_cents);
            g.done = win.get_go_done();
            g.account = usize::try_from(win.get_go_account())
                .ok()
                .and_then(|i| ids_.get(i))
                .cloned()
                .unwrap_or_default();
            let mut t = st.t();
            act::save_goal(&mut t, g, phone)
        }
    };
    back_to_list(win, st, phone);
    say(win, Some(r.map(|_| w("bd_saved")).unwrap_or_else(|p| p.0)));
}

fn red_tapped(win: &BudgetWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(edit) = st.edit.clone() else { return };
    match edit {
        Edit::Account(a) => {
            let back = a.archived;
            let r = {
                let mut t = st.t();
                act::remove_account(&mut t, &a.id, back, phone)
            };
            back_to_list(win, st, phone);
            say(
                win,
                Some(match r {
                    Ok(()) if back => w("bd_saved"),
                    Ok(()) => w("bm_archived_note"),
                    Err(p) => p.0,
                }),
            );
        }
        Edit::Category(c, ..) => {
            let r = {
                let mut t = st.t();
                act::remove_category(&mut t, &c.id, phone)
            };
            back_to_list(win, st, phone);
            say(
                win,
                Some(r.map(|_| w("bm_archived_note")).unwrap_or_else(|p| p.0)),
            );
        }
        Edit::Bill(r, ..) => to_bin(win, st, phone, "bill", &r.id),
        Edit::Goal(g, ..) => to_bin(win, st, phone, "goal", &g.id),
    }
}

fn to_bin(win: &BudgetWindow, st: &mut Ui, phone: &dyn AppPhone, kind: &str, id: &str) {
    let r = {
        let mut t = st.t();
        act::to_bin(&mut t, kind, &[id.to_string()], phone)
    };
    back_to_list(win, st, phone);
    match r {
        Ok(m) => crate::screens::binned(win, st, m),
        Err(p) => say(win, Some(p.0)),
    }
}

/// A date picked for a form.
pub(crate) fn date_picked(
    win: &BudgetWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    iso: &str,
) {
    match (what, st.edit.as_mut()) {
        ("entry", _) => {
            if let Some(e) = st.entry.as_mut() {
                e.t.date = iso.into();
            }
            show_entry(win, st, phone);
        }
        ("bill_next", Some(Edit::Bill(r, ..))) => {
            r.next = iso.into();
            if let Some(d) = budget::dates::parse(iso) {
                r.day_of_month = i64::from(d.day());
            }
            show_bill(win, st, phone);
        }
        ("goal_by", Some(Edit::Goal(g, ..))) => {
            g.by = iso.into();
            let shown = crate::show_day(st, phone, iso);
            win.set_go_by(shown.into());
        }
        _ => {}
    }
}

/// A choice for a form.
pub(crate) fn chose(win: &BudgetWindow, st: &mut Ui, phone: &dyn AppPhone, what: &str, v: &str) {
    match (what, st.edit.as_mut()) {
        ("repeat", Some(Edit::Bill(r, ..))) => {
            r.repeat = v.into();
            show_bill(win, st, phone);
        }
        ("goal_by", Some(Edit::Goal(g, ..))) => {
            if v == "none" {
                g.by.clear();
                win.set_go_by(w("bm_no_date").into());
            } else {
                let by = g.by.clone();
                crate::ask_date(win, st, phone, "goal_by", &by);
            }
        }
        _ => {}
    }
}

/// A category picked from the Plenty picker for a form.
pub(crate) fn picked(win: &BudgetWindow, st: &mut Ui, phone: &dyn AppPhone, what: &str, id: &str) {
    match what {
        "entry_category" => {
            if let Some(e) = st.entry.as_mut() {
                e.t.category = if id == "none" {
                    String::new()
                } else {
                    id.into()
                };
            }
            show_entry(win, st, phone);
        }
        "bill_category" => {
            if let Some(Edit::Bill(r, ..)) = st.edit.as_mut() {
                r.category = if id == "none" {
                    String::new()
                } else {
                    id.into()
                };
            }
            show_bill(win, st, phone);
        }
        _ => {}
    }
}

fn entry_kind(win: &BudgetWindow, st: &mut Ui, phone: &dyn AppPhone, i: i32) {
    let kind = KINDS
        .get(usize::try_from(i).unwrap_or(0))
        .copied()
        .unwrap_or(EXPENSE);
    let fits = {
        let t = st.t();
        let e = st.entry.as_ref();
        e.and_then(|e| store::get(&t.book.categories, &e.t.category))
            .is_some_and(|c| (c.kind == MONEY_IN) == (kind == INCOME))
    };
    if let Some(e) = st.entry.as_mut() {
        e.t.kind = kind.into();
        if !fits {
            e.t.category.clear();
        }
    }
    show_entry(win, st, phone);
}

pub(crate) fn words(win: &BudgetWindow) {
    win.set_e_amount_label(w("bd_amount").into());
    win.set_e_date_label(w("bd_date").into());
    win.set_e_note_label(w("bd_note").into());
    win.set_ac_name_label(w("bm_name").into());
    win.set_ac_colour_label(w("bm_colour").into());
    win.set_ac_start_label(w("bm_start_balance").into());
    win.set_ac_purpose_label(w("bm_purpose").into());
    win.set_ac_daily_label(w("bm_daily").into());
    win.set_ac_saving_label(w("bm_saving").into());
    win.set_ca_name_label(w("bm_name").into());
    win.set_ca_kind_label(w("bm_kind").into());
    win.set_ca_account_label(w("bm_usual_account").into());
    win.set_bi_title_label(w("bm_title").into());
    win.set_bi_amount_label(w("bd_amount").into());
    win.set_bi_category_label(w("bd_category").into());
    win.set_bi_repeat_label(w("bm_repeat").into());
    win.set_bi_next_label(w("bm_next").into());
    win.set_bi_auto_label(w("bm_auto").into());
    win.set_bi_auto_line(w("bp_put_down_line").into());
    win.set_bi_note_label(w("bd_note").into());
    win.set_go_name_label(w("bm_name").into());
    win.set_go_target_label(w("bm_target").into());
    win.set_go_account_label(w("bm_saving").into());
    win.set_go_by_label(w("bm_by").into());
    win.set_go_saved_label(w("bm_saved_so_far").into());
    win.set_go_done_label(w("go_done").into());
    win.set_st_ways(strings(vec![
        w("bd_tracking_dollar"),
        w("bd_tracking_sheet"),
        w("bd_tracking_both"),
    ]));
    win.set_st_way_lines(strings(vec![
        w("fo_track_dollar_line"),
        w("fo_track_sheet_line"),
        w("fo_track_both_line"),
    ]));
    win.set_st_own_label(w("fo_write_own").into());
    win.set_st_own_hint(w("fo_type_account").into());
    win.set_st_own_line(w("fo_write_own_line").into());
}

pub(crate) fn wire(win: &BudgetWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    on!(win, st, phone, on_st_carry_on, || {
        let mut s = st.borrow_mut();
        if win.get_screen() == 3 {
            step_two(&win, &s);
        } else {
            finish_setup(&win, &mut s, phone.as_ref());
        }
    });
    on!(win, st, phone, on_st_ticked, |i| {
        let mut s = st.borrow_mut();
        if let Some(x) = s.setup.as_mut() {
            x.list.toggle(usize::try_from(i).unwrap_or(usize::MAX));
        }
        win.set_st_problem(SharedString::new());
        show_ticks(&win, &s);
    });
    on!(win, st, phone, on_st_removed, |i| {
        let mut s = st.borrow_mut();
        if let Some(x) = s.setup.as_mut() {
            x.list.remove(usize::try_from(i).unwrap_or(usize::MAX));
        }
        show_ticks(&win, &s);
    });
    on!(win, st, phone, on_st_added, |text| {
        let mut s = st.borrow_mut();
        let id = ids(phone.as_ref()).next("a");
        let r = s
            .setup
            .as_mut()
            .map(|x| x.list.add(&id, &text, &w("fo_your_own")))
            .unwrap_or(Ok(()));
        match r {
            Ok(()) => {
                win.set_st_own(SharedString::new());
                win.set_st_own_problem(SharedString::new());
                win.set_st_problem(SharedString::new());
            }
            Err(e) => win.set_st_own_problem(e.into()),
        }
        show_ticks(&win, &s);
    });
    on!(win, st, phone, on_e_back, || {
        let mut s = st.borrow_mut();
        if form_print(&win, &s) != s.form_print {
            win.set_f_asking(true);
            return;
        }
        leave_entry(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_form_thrown, || {
        let mut s = st.borrow_mut();
        match win.get_screen() {
            6 => leave_entry(&win, &mut s, phone.as_ref()),
            12 => crate::receipts::leave_check(&win, &mut s, phone.as_ref()),
            _ => back_to_list(&win, &mut s, phone.as_ref()),
        }
    });
    on!(win, st, phone, on_e_kind_chosen, |i| {
        let mut s = st.borrow_mut();
        entry_kind(&win, &mut s, phone.as_ref(), i);
    });
    on!(win, st, phone, on_e_from_picked, |i| {
        let mut s = st.borrow_mut();
        if let Some(e) = s.entry.as_mut() {
            if let Some(id) = e.accounts.get(usize::try_from(i).unwrap_or(usize::MAX)) {
                e.t.account = id.clone();
            }
        }
        show_entry(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_e_to_picked, |i| {
        let mut s = st.borrow_mut();
        if let Some(e) = s.entry.as_mut() {
            if let Some(id) = e.accounts.get(usize::try_from(i).unwrap_or(usize::MAX)) {
                e.t.to_account = id.clone();
            }
        }
        show_entry(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_e_category_picked, |i| {
        let mut s = st.borrow_mut();
        let Some(id) = s.entry.as_ref().and_then(|e| {
            e.categories
                .get(usize::try_from(i).unwrap_or(usize::MAX))
                .cloned()
        }) else {
            return;
        };
        if id.is_empty() {
            let (kind, saving) = {
                let t = s.t();
                let e = s.entry.as_ref();
                let kind = if e.is_some_and(|e| e.t.kind == INCOME) {
                    MONEY_IN
                } else {
                    SPEND
                };
                let saving = e
                    .and_then(|e| store::get(&t.book.accounts, &e.t.account))
                    .is_some_and(|a| a.saving);
                (kind, saving)
            };
            let mut items = category_items(&s, kind, saving && kind == SPEND);
            items.insert(0, ("none".into(), w("bd_no_category"), String::new()));
            pick(
                &win,
                &mut s,
                "entry_category",
                &w("bd_pick_category"),
                items,
            );
            return;
        }
        if let Some(e) = s.entry.as_mut() {
            e.t.category = id;
        }
        show_entry(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_e_date_tapped, || {
        let mut s = st.borrow_mut();
        let d = s
            .entry
            .as_ref()
            .map(|e| e.t.date.clone())
            .unwrap_or_default();
        crate::ask_date(&win, &mut s, phone.as_ref(), "entry", &d);
    });
    on!(win, st, phone, on_e_save_tapped, || {
        let mut s = st.borrow_mut();
        save_entry(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_e_delete_tapped, || {
        let mut s = st.borrow_mut();
        let Some(e) = s.entry.take() else { return };
        let r = {
            let mut t = s.t();
            act::to_bin(&mut t, "txn", std::slice::from_ref(&e.t.id), phone.as_ref())
        };
        crate::screens::show_main(&win, &mut s, phone.as_ref());
        win.set_screen(0);
        match r {
            Ok(m) => crate::screens::binned(&win, &mut s, m),
            Err(p) => say(&win, Some(p.0)),
        }
    });
    on!(win, st, phone, on_f_back, || {
        let mut s = st.borrow_mut();
        if form_print(&win, &s) != s.form_print {
            win.set_f_asking(true);
            return;
        }
        back_to_list(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_f_save, || {
        let mut s = st.borrow_mut();
        save_edit(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_f_red_tapped, || {
        let mut s = st.borrow_mut();
        red_tapped(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_ac_colour_picked, |i| {
        let n = budget::starter::PALETTE.len();
        win.set_ac_colours_spoken(strings(
            (0..n)
                .map(|x| plenty_ui::setup::swatch_spoken(x, n, x as i32 == i))
                .collect(),
        ));
        let _ = (&st, &phone);
    });
    on!(win, st, phone, on_ca_kind_picked, |_i| {
        let _ = (&st, &phone);
    });
    on!(win, st, phone, on_bi_kind_chosen, |i| {
        let mut s = st.borrow_mut();
        if let Some(Edit::Bill(r, ..)) = s.edit.as_mut() {
            r.kind = KINDS
                .get(usize::try_from(i).unwrap_or(0))
                .copied()
                .unwrap_or(EXPENSE)
                .into();
            r.category.clear();
        }
        show_bill(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_bi_row, |which| {
        let mut s = st.borrow_mut();
        let Some(Edit::Bill(r, ..)) = s.edit.clone() else {
            return;
        };
        match which.as_str() {
            "category" => {
                let kind = if r.kind == INCOME { MONEY_IN } else { SPEND };
                let mut items = category_items(&s, kind, false);
                items.insert(0, ("none".into(), w("bm_none"), String::new()));
                pick(&win, &mut s, "bill_category", &w("bd_pick_category"), items);
            }
            "repeat" => choose(
                &win,
                &mut s,
                "repeat",
                &w("bm_repeat"),
                budget::repeat::ALL
                    .iter()
                    .map(|k| ((*k).to_string(), budget::repeat::words(k)))
                    .collect(),
                &r.repeat,
            ),
            _ => crate::ask_date(&win, &mut s, phone.as_ref(), "bill_next", &r.next),
        }
    });
    on!(win, st, phone, on_go_by_tapped, || {
        let mut s = st.borrow_mut();
        choose(
            &win,
            &mut s,
            "goal_by",
            &w("bm_by"),
            vec![
                ("date".into(), w("bd_pick_date")),
                ("none".into(), w("bm_no_date")),
            ],
            "date",
        );
    });
}

use crate::ui::TickRowData;
