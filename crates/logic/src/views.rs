//! What each screen shows, in words (handover §5): Home with Left to spend, S2's bar, the account cards and Coming
//! up; Activity's days and rows (a receipt's items as one row, 400 at most, search, an account chip); the Budget
//! sheet; Insights (totals, S3's line, the donut's slices and By account's bars); Accounts, Categories, Bills and pay
//! (S9) and Savings goals; Scan's recent receipts. Everything is worked out by the engine; this only puts it in
//! words, so the screens hold no sums.

use budget::dates;
use budget::ledger::{self, Sheet};
use budget::money::{self, Style};
use budget::period::{self, Period, Range, Rules};
use budget::record::{Account, Recurring, Txn, EXPENSE, INCOME, PUT_ASIDE, TRANSFER};
use budget::store::Book;
use jiff::civil::{Date, Weekday};

use crate::keep::Kept;
use crate::{count, fill, w};

/// An account's colour (0xRRGGBB) from its ARGB int.
pub fn rgb(colour: i64) -> u32 {
    (colour as u32) & 0x00FF_FFFF
}

/// The period `step` periods from the one holding `today`.
pub fn period_at(rules: &Rules, today: Date, step: i64) -> Period {
    rules.step(&rules.of(today), step)
}

/// A category's name ("No category" for none, "Put aside", "Not planned").
pub fn category_name(book: &Book, id: &str) -> String {
    match id {
        "" => w("bd_uncategorised"),
        PUT_ASIDE => w("bd_put_aside"),
        ledger::NOT_PLANNED => w("bd_not_planned"),
        _ => budget::store::get(&book.categories, id)
            .map(|c| c.name.clone())
            .unwrap_or_else(|| w("bd_uncategorised")),
    }
}

/// "⚠ 14.20 over" for a sheet column.
pub fn over_sheet(cents: i64, style: &Style) -> String {
    fill("bd_over_word", &[&money::sheet(cents.abs(), style)])
}

// ---------------------------------------------------------------- Home

/// An account card on Home.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountCard {
    /// Its id (a tap opens Activity on it).
    pub id: String,
    /// Its name.
    pub name: String,
    /// Its colour.
    pub colour: u32,
    /// The balance now.
    pub balance: String,
    /// "$210.00 left in budget", "⚠ $14.20 over budget", "$300.00 put aside", or "".
    pub line: String,
    /// The line is an over one.
    pub over: bool,
}

/// One bill under Coming up.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Coming {
    /// Its title.
    pub title: String,
    /// "Thu 18 Dec · Bills".
    pub line: String,
    /// "$65.00".
    pub amount: String,
}

/// Home (§5.2).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Home {
    /// There's an account (else the empty screen).
    pub has_accounts: bool,
    /// The period's name.
    pub period: String,
    /// Left to spend's amount (what's spent so far, when nothing is planned).
    pub left: String,
    /// Nothing is planned for the period: the card says Spent so far, not Left to spend.
    pub nothing_planned: bool,
    /// It's below zero.
    pub over: bool,
    /// "$887.60 of $1,500.00 spent · $34.02 a day", or "⚠ $42.10 over · $1,500.00 planned".
    pub line: String,
    /// S2's bar, 0 to 1.
    pub used: f32,
    /// "59 percent of the spending plan used".
    pub used_spoken: String,
    /// The account cards.
    pub accounts: Vec<AccountCard>,
    /// Coming up.
    pub coming: Vec<Coming>,
}

/// The sheet for a period, as the settings say.
pub fn sheet_of(k: &Kept, p: &Period) -> Sheet {
    let s = &k.state.settings;
    ledger::sheet(
        p,
        &s.rules(),
        &k.book.accounts,
        &k.book.plans,
        &k.book.txns,
        &s.tracking,
        s.rollover,
        &k.book.category_order(),
    )
}

/// Left to spend's words: (amount, over, line, used 0..1, spoken).
pub fn left_words(
    sheet: &Sheet,
    today: Date,
    style: &Style,
) -> (String, bool, String, f32, String) {
    let l = ledger::left_to_spend(sheet, today);
    // with nothing planned there's nothing to be over: the first expense isn't an overspend (the click-through)
    if l.plan == 0 {
        return (
            money::format(l.spent, style, false),
            false,
            fill(
                "bd_spent_nothing_planned",
                &[&money::format(l.spent, style, false)],
            ),
            0.0,
            w("bd_nothing_planned_spoken"),
        );
    }
    let over = l.left < 0;
    let amount = if over {
        format!("⚠ {}", money::format(l.left, style, false))
    } else {
        money::format(l.left, style, false)
    };
    let line = if over {
        format!(
            "⚠ {}",
            fill(
                "bd_overspent_by",
                &[
                    &money::format(-l.left, style, false),
                    &money::format(l.plan, style, false)
                ]
            )
        )
    } else {
        fill(
            "bd_spent_of",
            &[
                &money::format(l.spent, style, false),
                &money::format(l.plan, style, false),
                &money::format(l.per_day, style, false),
            ],
        )
    };
    let permille = l.used_permille();
    (
        amount,
        over,
        line,
        permille as f32 / 1000.0,
        fill("bd_used_spoken", &[&(permille / 10).to_string()]),
    )
}

/// Home for the period `step` from today's.
pub fn home(k: &Kept, today: Date, step: i64, style: &Style) -> Home {
    let book = &k.book;
    let active = book.active_accounts();
    if active.is_empty() {
        return Home::default();
    }
    let rules = k.state.settings.rules();
    let p = period_at(&rules, today, step);
    let sheet = sheet_of(k, &p);
    let (left, over, line, used, used_spoken) = left_words(&sheet, today, style);
    let nothing_planned = ledger::left_to_spend(&sheet, today).plan == 0;
    let accounts = active
        .iter()
        .map(|a| {
            let group = sheet.groups.iter().find(|g| g.account.id == a.id);
            let (line, over) = match group {
                Some(g) if a.saving && g.rows.iter().any(|r| r.category == PUT_ASIDE) => {
                    let aside = ledger::put_aside(&book.txns, &a.id, p.start, p.end).max(0);
                    (
                        fill("bd_put_aside_line", &[&money::format(aside, style, false)]),
                        false,
                    )
                }
                Some(g) if g.plan() > 0 => {
                    let left = g.left();
                    if left < 0 {
                        (
                            fill(
                                "bd_over_budget_mark",
                                &[&money::format(-left, style, false)],
                            ),
                            true,
                        )
                    } else {
                        (
                            fill("bd_left_in_budget", &[&money::format(left, style, false)]),
                            false,
                        )
                    }
                }
                _ => (String::new(), false),
            };
            AccountCard {
                id: a.id.clone(),
                name: a.name.clone(),
                colour: rgb(a.colour),
                balance: money::format(ledger::balance(a, &book.txns, Some(today)), style, false),
                line,
                over,
            }
        })
        .collect();
    let coming = ledger::coming_up(&book.recurring, today)
        .into_iter()
        .map(|(r, d)| Coming {
            title: r.title.clone(),
            line: format!(
                "{} · {}",
                dates::short_day(d),
                book.account_name(&r.account)
            ),
            amount: money::format(r.cents, style, false),
        })
        .collect();
    Home {
        nothing_planned,
        has_accounts: true,
        period: period::name(&p),
        left,
        over,
        line,
        used,
        used_spoken,
        accounts,
        coming,
    }
}

// ---------------------------------------------------------------- Activity

/// One row in Activity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// Its entries' ids (a receipt's items together).
    pub ids: Vec<String>,
    /// The note, the category, the shop.
    pub title: String,
    /// "Groceries · Spending", "Bills → Savings", "3 categories · Spending and Lexi".
    pub line: String,
    /// "−$12.50", "+$2,310.00", "$300.00".
    pub amount: String,
    /// Money in (green).
    pub money_in: bool,
    /// Selected.
    pub selected: bool,
}

/// A day in Activity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Day {
    /// "Today", "Yesterday", "Fri 12 Dec".
    pub heading: String,
    /// "−$96.85", "+$1,861.00".
    pub total: String,
    /// Its rows.
    pub rows: Vec<Row>,
}

/// Activity (§5.3): the days, and whether some were left out (the newest 400 rows only).
pub fn activity(
    k: &Kept,
    today: Date,
    account: Option<&str>,
    query: &str,
    selected: &[String],
    style: &Style,
) -> (Vec<Day>, bool) {
    let book = &k.book;
    let q = query.trim().to_lowercase();
    let shop_of = |t: &Txn| -> String {
        budget::store::get(&book.receipts, &t.receipt)
            .map(|r| r.shop.clone())
            .unwrap_or_default()
    };
    let mut list: Vec<&Txn> = book
        .txns
        .iter()
        .filter(|t| {
            account.is_none_or(|a| t.account == a || t.to_account == a)
                && (q.is_empty()
                    || [
                        t.note.clone(),
                        category_name(book, &t.category),
                        book.account_name(&t.account),
                        book.account_name(&t.to_account),
                        shop_of(t),
                    ]
                    .iter()
                    .any(|x| x.to_lowercase().contains(&q)))
        })
        .collect();
    list.sort_by(|a, b| b.date.cmp(&a.date).then(b.updated.cmp(&a.updated)));
    let rows = ledger::rows(&list);
    let more = rows.len() > ledger::MAX_ROWS;
    let mut days: Vec<(String, Vec<ledger::DayRow<'_>>)> = Vec::new();
    for r in rows.into_iter().take(ledger::MAX_ROWS) {
        let d = r.txns.first().map(|t| t.date.clone()).unwrap_or_default();
        match days.last_mut() {
            Some((day, l)) if *day == d => l.push(r),
            _ => days.push((d, vec![r])),
        }
    }
    let out = days
        .into_iter()
        .map(|(d, rows)| {
            let total = ledger::day_total(&rows);
            Day {
                heading: dates::parse(&d)
                    .map(|x| dates::day_heading(x, today))
                    .unwrap_or(d),
                total: money::format(total, style, true),
                rows: rows
                    .iter()
                    .map(|r| row_of(book, r, selected, style))
                    .collect(),
            }
        })
        .collect();
    (out, more)
}

fn row_of(book: &Book, r: &ledger::DayRow<'_>, selected: &[String], style: &Style) -> Row {
    let ids: Vec<String> = r.txns.iter().map(|t| t.id.clone()).collect();
    let is_selected = ids.iter().any(|i| selected.contains(i));
    let Some(t) = r.txns.first() else {
        return Row {
            ids,
            title: String::new(),
            line: String::new(),
            amount: String::new(),
            money_in: false,
            selected: is_selected,
        };
    };
    if r.is_group() {
        let shop = budget::store::get(&book.receipts, &t.group)
            .map(|x| x.shop.clone())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| t.note.clone());
        let total: i64 = r.txns.iter().map(|x| x.cents).sum();
        return Row {
            ids,
            title: shop,
            line: budget::receipt::row_line(&r.txns, |a| book.account_name(a)),
            amount: money::format(-total, style, false),
            money_in: false,
            selected: is_selected,
        };
    }
    let (title, line, amount) = match t.kind.as_str() {
        INCOME => (
            if t.note.is_empty() {
                w("bd_income_word")
            } else {
                t.note.clone()
            },
            format!(
                "{} · {}",
                category_name(book, &t.category),
                book.account_name(&t.account)
            ),
            money::format(t.cents, style, true),
        ),
        TRANSFER => (
            if t.note.is_empty() {
                w("bd_transfer")
            } else {
                t.note.clone()
            },
            fill(
                "bd_transfer_to",
                &[
                    &book.account_name(&t.account),
                    &book.account_name(&t.to_account),
                ],
            ),
            money::format(t.cents, style, false),
        ),
        _ => (
            // no note and no category: "Expense" over "No category · Spending" (it said "No category" twice)
            if t.note.is_empty() && t.category.is_empty() {
                w("bd_expense")
            } else if t.note.is_empty() {
                category_name(book, &t.category)
            } else {
                t.note.clone()
            },
            // the category isn't said twice when it's already the title ("Eating out" over "Spending", not over
            // "Eating out · Spending": the click-through)
            if t.note.is_empty() && !t.category.is_empty() {
                book.account_name(&t.account)
            } else {
                format!(
                    "{} · {}",
                    category_name(book, &t.category),
                    book.account_name(&t.account)
                )
            },
            money::format(-t.cents, style, false),
        ),
    };
    Row {
        ids,
        title,
        line,
        amount,
        money_in: t.kind == INCOME,
        selected: is_selected,
    }
}

// ---------------------------------------------------------------- Budget

/// One line of an account's card on the sheet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SheetLine {
    /// The category's id.
    pub category: String,
    /// Its name.
    pub name: String,
    /// Plan, Spent, Left in the sheet's columns.
    pub plan: String,
    /// Spent.
    pub spent: String,
    /// Left ("⚠ 14.20 over").
    pub left: String,
    /// Left is over.
    pub over: bool,
    /// "Fuel includes $20.00 carried over", or "".
    pub carried: String,
    /// Plan can be tapped (not Not planned).
    pub plan_taps: bool,
    /// Spent can be tapped (Budget sheet or Both).
    pub spent_taps: bool,
}

/// An account's card on the sheet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SheetCard {
    /// The account.
    pub account: String,
    /// Its name.
    pub name: String,
    /// Its colour.
    pub colour: u32,
    /// The account's own total: plan, spent, left.
    pub plan: String,
    /// Spent.
    pub spent: String,
    /// Left.
    pub left: String,
    /// Left is over.
    pub over: bool,
    /// Its lines.
    pub lines: Vec<SheetLine>,
}

/// The Budget tab (§5.5).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BudgetView {
    /// The period's name.
    pub period: String,
    /// The period's key (plan lines are filed under it).
    pub key: String,
    /// Money in.
    pub money_in: String,
    /// Planned.
    pub planned: String,
    /// "Still to plan" or "Over planned".
    pub still_label: String,
    /// Its amount (with ⚠ when over).
    pub still: String,
    /// Over planned.
    pub still_over: bool,
    /// The cards.
    pub cards: Vec<SheetCard>,
    /// The Total card: plan, spent, left.
    pub total: (String, String, String),
    /// The total is over.
    pub total_over: bool,
    /// There's an account.
    pub has_accounts: bool,
}

/// The Budget tab for the period `step` from today's.
pub fn budget_view(k: &Kept, today: Date, step: i64, style: &Style) -> BudgetView {
    let book = &k.book;
    let rules = k.state.settings.rules();
    let p = period_at(&rules, today, step);
    let sheet = sheet_of(k, &p);
    let tracking = k.state.settings.tracking.as_str();
    let left_of = |left: i64| {
        if left < 0 {
            (over_sheet(left, style), true)
        } else {
            (money::sheet(left, style), false)
        }
    };
    let cards = sheet
        .groups
        .iter()
        .map(|g| {
            let (left, over) = left_of(g.left());
            SheetCard {
                account: g.account.id.clone(),
                name: g.account.name.clone(),
                colour: rgb(g.account.colour),
                plan: money::sheet(g.plan() + g.carry(), style),
                spent: money::sheet(g.spent(), style),
                left,
                over,
                lines: g
                    .rows
                    .iter()
                    .map(|r| {
                        let (left, over) = left_of(r.left());
                        let name = category_name(book, &r.category);
                        SheetLine {
                            category: r.category.clone(),
                            carried: if r.carry > 0 {
                                fill(
                                    "bd_carried",
                                    &[&name, &money::format(r.carry, style, false)],
                                )
                            } else {
                                String::new()
                            },
                            name,
                            plan: money::sheet(r.plan, style),
                            spent: money::sheet(r.spent, style),
                            left,
                            over,
                            plan_taps: r.category != ledger::NOT_PLANNED,
                            spent_taps: r.category != ledger::NOT_PLANNED
                                && tracking != ledger::DOLLAR,
                        }
                    })
                    .collect(),
            }
        })
        .collect();
    let still = sheet.still_to_plan();
    let (tl, tover) = left_of(sheet.left());
    BudgetView {
        period: period::name(&p),
        key: p.key(),
        money_in: money::sheet(sheet.money_in, style),
        planned: money::sheet(sheet.planned(), style),
        still_label: w(if still < 0 {
            "bd_over_planned"
        } else {
            "bd_still_to_plan"
        }),
        still: if still < 0 {
            format!("⚠ {}", money::sheet(-still, style))
        } else {
            money::sheet(still, style)
        },
        still_over: still < 0,
        cards,
        total: (
            money::sheet(sheet.planned(), style),
            money::sheet(sheet.spent(), style),
            tl,
        ),
        total_over: tover,
        has_accounts: !book.active_accounts().is_empty(),
    }
}

// ---------------------------------------------------------------- Insights

/// A slice of the donut and its line in the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Slice {
    /// The category.
    pub name: String,
    /// "$412 · 34%".
    pub value: String,
    /// Its place in the chart palette.
    pub colour: usize,
    /// Its cents (the donut's sizes).
    pub cents: i64,
}

/// An account's bar.
#[derive(Debug, Clone, PartialEq)]
pub struct Bar {
    /// The account.
    pub name: String,
    /// "$722 · 59%".
    pub value: String,
    /// The account's colour.
    pub colour: u32,
    /// 0 to 1 of the longest.
    pub fraction: f32,
    /// "Spending, $722, 59 percent".
    pub spoken: String,
}

/// Insights (§5.6).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Insights {
    /// The range's name.
    pub name: String,
    /// In ("+$4,620").
    pub money_in: String,
    /// Out.
    pub out: String,
    /// Put aside.
    pub put_aside: String,
    /// S3's line.
    pub summary: String,
    /// The donut's middle (the total out).
    pub centre: String,
    /// What the donut says.
    pub spoken: String,
    /// The slices.
    pub slices: Vec<Slice>,
    /// By account.
    pub bars: Vec<Bar>,
    /// Nothing spent.
    pub nothing: bool,
}

/// Insights for `range`, `step` ranges from today's.
pub fn insights(
    k: &Kept,
    today: Date,
    range: Range,
    step: i64,
    first: Weekday,
    style: &Style,
) -> Insights {
    let book = &k.book;
    let rules = k.state.settings.rules();
    let (f0, t0) = range.of(today, first, &rules);
    let (from, to) = range.step(f0, t0, step, first, &rules);
    let (bf, bt) = range.previous(from, first, &rules);
    let now = ledger::totals(&book.txns, &book.accounts, from, to);
    let before = ledger::totals(&book.txns, &book.accounts, bf, bt);
    let name = |c: &str| category_name(book, c);
    let slices = budget::insights::slices(&now, name);
    let spoken = budget::insights::donut_spoken(now.out, &slices, style);
    let bars = budget::insights::bars(&now, |a| book.account_name(a), style);
    let colours: Vec<u32> = now
        .by_account
        .iter()
        .map(|(a, _)| {
            budget::store::get(&book.accounts, a)
                .map(|x| rgb(x.colour))
                .unwrap_or(0x888888)
        })
        .collect();
    Insights {
        name: range.name(from, to),
        money_in: format!("+{}", money::whole(now.money_in, style)),
        out: money::whole(now.out, style),
        put_aside: money::whole(now.put_aside, style),
        summary: budget::insights::summary(
            &now,
            &before,
            name,
            &budget::insights::before_name(range, bf),
            style,
        ),
        centre: money::whole(now.out, style),
        spoken,
        slices: slices
            .iter()
            .map(|s| Slice {
                name: s.name.clone(),
                value: format!("{} · {}%", money::whole(s.cents, style), s.percent),
                colour: s.colour,
                cents: s.cents,
            })
            .collect(),
        bars: bars
            .into_iter()
            .zip(colours)
            .map(|(b, c)| Bar {
                name: b.name,
                value: b.value,
                colour: c,
                fraction: b.permille as f32 / 1000.0,
                spoken: b.spoken,
            })
            .collect(),
        nothing: now.out == 0,
    }
}

// ---------------------------------------------------------------- the lists

/// A row on one of the lists (Accounts, Categories, Bills and pay, Savings goals).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Item {
    /// Its id.
    pub id: String,
    /// A heading over it ("Removed", "Spending", "Going out"), or "".
    pub heading: String,
    /// Its name.
    pub title: String,
    /// The line under it.
    pub line: String,
    /// Small grey pills.
    pub pills: Vec<String>,
    /// On the right.
    pub value: String,
    /// The value is money in (green).
    pub money_in: bool,
    /// A colour dot (0: none).
    pub colour: u32,
    /// Muted (a removed account).
    pub muted: bool,
    /// A goal's bar, 0 to 1 (below 0: none).
    pub bar: f32,
    /// What the bar says.
    pub bar_spoken: String,
}

/// Accounts (§5.8): in use, then Removed.
pub fn accounts(k: &Kept, today: Date, style: &Style) -> Vec<Item> {
    let book = &k.book;
    let mut sorted: Vec<&Account> = book.accounts.iter().collect();
    sorted.sort_by_key(|a| (a.archived, a.order));
    let mut out = Vec::new();
    let mut said_removed = false;
    for a in sorted {
        let mut pills = Vec::new();
        if a.daily {
            pills.push(w("bm_daily"));
        }
        if a.saving {
            pills.push(w("bm_saving"));
        }
        let heading = if a.archived && !said_removed {
            said_removed = true;
            w("bm_archived_tag")
        } else {
            String::new()
        };
        out.push(Item {
            id: a.id.clone(),
            heading,
            title: a.name.clone(),
            line: a.purpose.clone(),
            pills: if a.purpose.is_empty() {
                pills
            } else {
                Vec::new()
            },
            value: money::format(ledger::balance(a, &book.txns, Some(today)), style, false),
            colour: rgb(a.colour),
            muted: a.archived,
            bar: -1.0,
            ..Item::default()
        });
    }
    out
}

/// Categories (§5.8): Spending, then Money in; those matching `query`.
pub fn categories(k: &Kept, query: &str) -> Vec<Item> {
    let book = &k.book;
    let q = query.trim().to_lowercase();
    let mut out = Vec::new();
    for (kind, head) in [
        (budget::record::SPEND, "bm_kind_spend"),
        (budget::record::MONEY_IN, "bm_kind_income"),
    ] {
        let mut first = true;
        for c in book.active_categories(kind) {
            if !q.is_empty() && !c.name.to_lowercase().contains(&q) {
                continue;
            }
            let line = if kind == budget::record::MONEY_IN {
                w("bm_kind_income")
            } else if c.account.is_empty() {
                w("bm_kind_spend")
            } else {
                format!(
                    "{} {}",
                    w("bm_usual_account"),
                    book.account_name(&c.account)
                )
            };
            out.push(Item {
                id: c.id.clone(),
                heading: if first { w(head) } else { String::new() },
                title: c.name.clone(),
                line,
                bar: -1.0,
                ..Item::default()
            });
            first = false;
        }
    }
    out
}

/// Bills and pay grouped (S9).
pub fn bills(k: &Kept, style: &Style) -> Vec<Item> {
    let book = &k.book;
    let mut out = Vec::new();
    for (head, list) in budget::bills::grouped(book) {
        for (i, r) in list.iter().enumerate() {
            out.push(bill_item(book, r, if i == 0 { &head } else { "" }, style));
        }
    }
    out
}

fn bill_item(book: &Book, r: &Recurring, heading: &str, style: &Style) -> Item {
    Item {
        id: r.id.clone(),
        heading: heading.into(),
        title: r.title.clone(),
        line: budget::bills::line(book, r),
        pills: vec![w(if r.auto {
            "bp_puts_itself"
        } else {
            "bp_reminder"
        })],
        value: money::format(r.cents, style, r.kind == INCOME),
        money_in: r.kind == INCOME,
        bar: -1.0,
        ..Item::default()
    }
}

/// Savings goals (§5.8).
pub fn goals(k: &Kept, style: &Style) -> Vec<Item> {
    let book = &k.book;
    book.goals
        .iter()
        .map(|g| {
            let pc = ledger::goal_percent(g, &book.txns);
            let saved = ledger::saved(g, &book.txns);
            // "want it by 1 Mar 2027", or just "no date" (it said "want it by no date"; handover §5.8)
            let by = dates::parse(&g.by)
                .map(|d| fill("go_want_by", &[&dates::day_month_year(d)]))
                .unwrap_or_else(|| w("bm_no_date").to_lowercase());
            let mut line = format!(
                "{} · {}",
                fill(
                    "bm_of_target",
                    &[
                        &money::whole(saved, style),
                        &money::whole(g.target_cents, style)
                    ]
                ),
                by
            );
            if !g.account.is_empty() {
                line.push_str(&format!(" · {}", book.account_name(&g.account)));
            }
            Item {
                id: g.id.clone(),
                title: g.name.clone(),
                line,
                value: if g.done || pc >= 100 {
                    format!("✓ {}", w("go_done"))
                } else {
                    format!("{pc}%")
                },
                bar: pc as f32 / 100.0,
                bar_spoken: fill("go_saved_spoken", &[&pc.to_string()]),
                ..Item::default()
            }
        })
        .collect()
}

/// A recent receipt on Scan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recent {
    /// The receipt's id.
    pub id: String,
    /// The shop.
    pub shop: String,
    /// "Today · 9 items · tap to see the photo", "4 items · 2 photos".
    pub line: String,
    /// The total.
    pub total: String,
    /// Its first photo, if it's on this phone.
    pub photo: Option<String>,
}

/// Scan's Recent receipts, newest first (12 at most).
pub fn recent(k: &Kept, today: Date, style: &Style) -> Vec<Recent> {
    let mut list: Vec<&budget::record::Receipt> = k.book.receipts.iter().collect();
    list.sort_by(|a, b| b.date.cmp(&a.date).then(b.updated.cmp(&a.updated)));
    list.into_iter()
        .take(12)
        .map(|r| {
            let day = dates::parse(&r.date)
                .map(|d| dates::day_heading(d, today))
                .unwrap_or_default();
            let n = i64::try_from(r.items.len()).unwrap_or(0);
            let mut parts = vec![day, fill("sc_receipt_items", &[&n.to_string()])];
            if r.files.len() > 1 {
                parts.push(count(
                    "sc_photos_n",
                    i64::try_from(r.files.len()).unwrap_or(0),
                ));
            } else if !r.files.is_empty() {
                parts.push(w("sc_photo_tap").to_lowercase());
            }
            Recent {
                id: r.id.clone(),
                shop: r.shop.clone(),
                line: parts
                    .into_iter()
                    .filter(|p| !p.is_empty())
                    .collect::<Vec<_>>()
                    .join(" · "),
                total: money::format(r.total_cents, style, false),
                photo: r
                    .files
                    .first()
                    .map(|f| f.hash.clone())
                    .filter(|h| k.has_photo(h)),
            }
        })
        .collect()
}

/// Whether an entry is an expense (for the form's chips).
pub fn is_expense(t: &Txn) -> bool {
    t.kind == EXPENSE
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;
    use budget::record::Txn;

    #[test]
    fn nothing_planned_is_spent_so_far_not_over() {
        let d = tempfile::tempdir().unwrap();
        let mut k = Kept::open(d.path()).unwrap();
        let f = Fake::new(1_796_511_600_000, None);
        let made = budget::starter::accounts(&budget::starter::choices(), 1).unwrap();
        crate::act::set_up(&mut k, made, "both", &f).unwrap();
        let today = jiff::civil::date(2026, 12, 6);
        let style = Style::default();
        let mut t = Txn::new("t1", EXPENSE, 1_250, "a_spending", "2026-12-05", 1);
        t.category = "c_eating".into();
        crate::act::save_txn(&mut k, t, &f).unwrap();
        let h = home(&k, today, 0, &style);
        assert!(h.nothing_planned);
        assert!(!h.over, "the first expense isn't an overspend");
        assert_eq!(h.left, "$12.50");
        assert!(!h.line.contains('⚠'), "{}", h.line);
    }

    #[test]
    fn home_activity_budget_and_insights_in_words() {
        let d = tempfile::tempdir().unwrap();
        let mut k = Kept::open(d.path()).unwrap();
        let f = Fake::new(1_796_511_600_000, None);
        let made = budget::starter::accounts(&budget::starter::choices(), 1).unwrap();
        crate::act::set_up(&mut k, made, "both", &f).unwrap();
        let today = jiff::civil::date(2026, 12, 6);
        let style = Style::default();
        crate::act::set_plan(
            &mut k,
            "2026-12-01",
            "a_spending",
            "c_groceries",
            150_000,
            &f,
        )
        .unwrap();
        let mut t = Txn::new("t1", EXPENSE, 88_760, "a_spending", "2026-12-05", 1);
        t.category = "c_groceries".into();
        crate::act::save_txn(&mut k, t, &f).unwrap();
        let mut pay = Txn::new("t2", INCOME, 231_000, "a_bills", "2026-12-06", 2);
        pay.category = "c_pay".into();
        crate::act::save_txn(&mut k, pay, &f).unwrap();
        let h = home(&k, today, 0, &style);
        assert_eq!(h.period, "December 2026");
        assert_eq!(h.left, "$612.40");
        assert!(h.line.starts_with("$887.60 of $1,500.00 spent · "));
        assert_eq!(h.used_spoken, "59 percent of the spending plan used");
        assert_eq!(h.accounts.len(), 3);
        assert_eq!(h.accounts[1].line, "$612.40 left in budget");
        let (days, more) = activity(&k, today, None, "", &[], &style);
        assert!(!more);
        assert_eq!(days[0].heading, "Today");
        assert_eq!(days[0].total, "+$2,310.00");
        assert_eq!(days[1].rows[0].title, "Groceries");
        // the category is the title already: the line names only the account (the click-through)
        assert_eq!(days[1].rows[0].line, "Spending");
        assert_eq!(days[1].rows[0].amount, "−$887.60");
        let (found, _) = activity(&k, today, None, "groc", &[], &style);
        assert_eq!(found.len(), 1);
        let (none, _) = activity(&k, today, Some("a_savings"), "", &[], &style);
        assert!(none.is_empty());
        let b = budget_view(&k, today, 0, &style);
        assert_eq!(b.money_in, "2,310.00");
        assert_eq!(b.cards[0].lines[0].left, "612.40");
        let i = insights(&k, today, Range::Month, 0, Weekday::Monday, &style);
        assert_eq!(i.out, "$888");
        assert!(i
            .summary
            .starts_with("Most went on Groceries: $888 of $888 (100%)."));
        assert_eq!(i.slices.len(), 1);
        assert_eq!(i.bars[0].name, "Spending");
        assert!(!categories(&k, "").is_empty());
        assert_eq!(categories(&k, "petrol").len(), 1);
        assert_eq!(accounts(&k, today, &style).len(), 3);
    }
}
