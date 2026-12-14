//! Every sum in Plenty Budget (handover §8.4), as plain functions over plain lists so each is tested on its own:
//! balances, spent, put aside, money in, the budget sheet with rollover, Left to spend and its day's share, Activity's
//! rows and day totals, Insights' totals, percents that make 100, goals, bills still to come. Whole cents only.

use std::collections::{HashMap, HashSet};

use jiff::civil::Date;

use crate::period::{Period, Rules};
use crate::record::{Account, Goal, Plan, Recurring, Txn, EXPENSE, INCOME, PUT_ASIDE, TRANSFER};
use crate::repeat;

/// Every dollar: log each expense and income; the budget fills in from them.
pub const DOLLAR: &str = "dollar";
/// Budget sheet: plan amounts and type spending into the sheet.
pub const SHEET: &str = "sheet";
/// Both: a sheet that fills itself in from what's logged.
pub const BOTH: &str = "both";
/// The three ways of keeping track.
pub const TRACKING: [&str; 3] = [DOLLAR, SHEET, BOTH];

/// The "Not planned" row's category id.
pub const NOT_PLANNED: &str = "c_notplanned";
/// Plan lines for money in are filed under this account.
pub const INCOME_ACCOUNT: &str = "";
/// Activity shows the newest this many rows.
pub const MAX_ROWS: usize = 400;

fn in_range(t: &Txn, from: Date, to: Date) -> bool {
    t.day().is_some_and(|d| d >= from && d <= to)
}

/// An account's balance on `up_to` (nothing dated later; `None`: everything): start + money in − money out ±
/// transfers.
pub fn balance(account: &Account, txns: &[Txn], up_to: Option<Date>) -> i64 {
    let mut sum = account.start_cents;
    for t in txns {
        if let (Some(limit), Some(d)) = (up_to, t.day()) {
            if d > limit {
                continue;
            }
        }
        match t.kind.as_str() {
            INCOME if t.account == account.id => sum += t.cents,
            EXPENSE if t.account == account.id => sum -= t.cents,
            TRANSFER => {
                if t.account == account.id {
                    sum -= t.cents;
                }
                if t.to_account == account.id {
                    sum += t.cents;
                }
            }
            _ => {}
        }
    }
    sum
}

/// What went out of `account` in `category` from `from` to `to`: expenses only (a transfer isn't spending).
pub fn spent(txns: &[Txn], account: &str, category: &str, from: Date, to: Date) -> i64 {
    txns.iter()
        .filter(|t| {
            t.kind == EXPENSE
                && t.account == account
                && t.category == category
                && in_range(t, from, to)
        })
        .map(|t| t.cents)
        .sum()
}

/// Every expense out of `account` from `from` to `to`.
pub fn spent_all(txns: &[Txn], account: &str, from: Date, to: Date) -> i64 {
    txns.iter()
        .filter(|t| t.kind == EXPENSE && t.account == account && in_range(t, from, to))
        .map(|t| t.cents)
        .sum()
}

/// Money put aside into `account`: transfers in minus transfers out, from `from` to `to`.
pub fn put_aside(txns: &[Txn], account: &str, from: Date, to: Date) -> i64 {
    txns.iter()
        .filter(|t| t.kind == TRANSFER && in_range(t, from, to))
        .map(|t| {
            (if t.to_account == account { t.cents } else { 0 })
                - (if t.account == account { t.cents } else { 0 })
        })
        .sum()
}

/// Money in from `from` to `to`.
pub fn income(txns: &[Txn], from: Date, to: Date) -> i64 {
    txns.iter()
        .filter(|t| t.kind == INCOME && in_range(t, from, to))
        .map(|t| t.cents)
        .sum()
}

/// One row of the sheet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// The account.
    pub account: String,
    /// The category ([`NOT_PLANNED`] for spending nobody planned).
    pub category: String,
    /// What's planned.
    pub plan: i64,
    /// What's spent.
    pub spent: i64,
    /// Surplus carried in from earlier periods.
    pub carry: i64,
    /// Spent was typed into the sheet.
    pub typed: bool,
    /// The plan line behind it (`None` for Not planned).
    pub plan_id: Option<String>,
}

impl Row {
    /// Plan + carried − spent.
    pub fn left(&self) -> i64 {
        self.plan + self.carry - self.spent
    }
}

/// One account's card on the sheet.
#[derive(Debug, Clone, PartialEq)]
pub struct Group {
    /// The account.
    pub account: Account,
    /// Its rows.
    pub rows: Vec<Row>,
}

impl Group {
    /// The account's plan.
    pub fn plan(&self) -> i64 {
        self.rows.iter().map(|r| r.plan).sum()
    }
    /// What it spent.
    pub fn spent(&self) -> i64 {
        self.rows.iter().map(|r| r.spent).sum()
    }
    /// What carried in.
    pub fn carry(&self) -> i64 {
        self.rows.iter().map(|r| r.carry).sum()
    }
    /// What's left.
    pub fn left(&self) -> i64 {
        self.plan() + self.carry() - self.spent()
    }
}

/// The budget sheet for one period.
#[derive(Debug, Clone, PartialEq)]
pub struct Sheet {
    /// The period.
    pub period: Period,
    /// A card per account.
    pub groups: Vec<Group>,
    /// Money in (planned, or what came in).
    pub money_in: i64,
}

impl Sheet {
    /// Everything planned.
    pub fn planned(&self) -> i64 {
        self.groups.iter().map(Group::plan).sum()
    }
    /// Everything spent.
    pub fn spent(&self) -> i64 {
        self.groups.iter().map(Group::spent).sum()
    }
    /// Everything left.
    pub fn left(&self) -> i64 {
        self.groups.iter().map(Group::left).sum()
    }
    /// Money in less what's planned ("Over planned" when below zero).
    pub fn still_to_plan(&self) -> i64 {
        self.money_in - self.planned()
    }
}

/// What's spent on one plan line, and whether it was typed: a typed Spent wins unless keeping track is Every dollar;
/// a saving account's Put aside is the transfers into it (never below nothing).
pub fn spent_on(
    plan: Option<&Plan>,
    account: &Account,
    category: &str,
    txns: &[Txn],
    period: &Period,
    tracking: &str,
) -> (i64, bool) {
    if let Some(typed) = plan.and_then(|p| p.typed_spent) {
        if tracking != DOLLAR {
            return (typed, true);
        }
    }
    let logged = if category == PUT_ASIDE && account.saving {
        put_aside(txns, &account.id, period.start, period.end).max(0)
    } else {
        spent(txns, &account.id, category, period.start, period.end)
    };
    (logged, false)
}

/// Surplus carried into `period` on one line: each earlier period (oldest first, up to `back`) with the line passes
/// on what was left, never below nothing.
#[allow(clippy::too_many_arguments)]
pub fn carry_into(
    period: &Period,
    rules: &Rules,
    account: &Account,
    category: &str,
    plans: &[Plan],
    txns: &[Txn],
    tracking: &str,
    back: usize,
) -> i64 {
    let mine: HashMap<String, &Plan> = plans
        .iter()
        .filter(|p| p.account == account.id && p.category == category)
        .map(|p| {
            (
                rules
                    .by_key(&p.period)
                    .map(|q| q.key())
                    .unwrap_or_else(|| p.period.clone()),
                p,
            )
        })
        .collect();
    if mine.is_empty() {
        return 0;
    }
    let mut earlier = Vec::with_capacity(back);
    let mut p = rules.previous(period);
    for _ in 0..back {
        earlier.push(p);
        p = rules.previous(&p);
    }
    earlier.reverse();
    let mut carry = 0;
    for q in &earlier {
        if let Some(line) = mine.get(&q.key()) {
            let (s, _) = spent_on(Some(line), account, category, txns, q, tracking);
            carry = (line.cents + carry - s).max(0);
        }
    }
    carry
}

/// The sheet for `period`: a card per account in order (one with nothing in it isn't shown), a row per plan line
/// in category order, and a Not planned row for spending nobody planned (not with Budget sheet). Rollover brings
/// surplus in from up to 36 earlier periods.
#[allow(clippy::too_many_arguments)]
pub fn sheet(
    period: &Period,
    rules: &Rules,
    accounts: &[Account],
    plans: &[Plan],
    txns: &[Txn],
    tracking: &str,
    rollover: bool,
    category_order: &HashMap<String, i64>,
) -> Sheet {
    let key = period.key();
    let in_period: Vec<&Plan> = plans.iter().filter(|p| p.period == key).collect();
    let mut sorted: Vec<&Account> = accounts.iter().collect();
    sorted.sort_by_key(|a| a.order);
    let mut groups = Vec::new();
    for a in sorted {
        let mut lines: Vec<&Plan> = in_period
            .iter()
            .copied()
            .filter(|p| p.account == a.id)
            .collect();
        lines.sort_by_key(|p| category_order.get(&p.category).copied().unwrap_or(i64::MAX));
        let mut rows = Vec::new();
        for l in &lines {
            let (s, typed) = spent_on(Some(l), a, &l.category, txns, period, tracking);
            let carry = if rollover {
                carry_into(period, rules, a, &l.category, plans, txns, tracking, 36)
            } else {
                0
            };
            rows.push(Row {
                account: a.id.clone(),
                category: l.category.clone(),
                plan: l.cents,
                spent: s,
                carry,
                typed,
                plan_id: Some(l.id.clone()),
            });
        }
        if tracking != SHEET {
            let planned: HashSet<&str> = lines.iter().map(|l| l.category.as_str()).collect();
            let unplanned: i64 = txns
                .iter()
                .filter(|t| {
                    t.kind == EXPENSE
                        && t.account == a.id
                        && !planned.contains(t.category.as_str())
                        && in_range(t, period.start, period.end)
                })
                .map(|t| t.cents)
                .sum();
            if unplanned > 0 {
                rows.push(Row {
                    account: a.id.clone(),
                    category: NOT_PLANNED.into(),
                    plan: 0,
                    spent: unplanned,
                    carry: 0,
                    typed: false,
                    plan_id: None,
                });
            }
        }
        if !rows.is_empty() {
            groups.push(Group {
                account: a.clone(),
                rows,
            });
        }
    }
    Sheet {
        period: *period,
        groups,
        money_in: money_in(period, plans, txns),
    }
}

/// Money in for a period: what's planned as coming in when something is, otherwise what came in.
pub fn money_in(period: &Period, plans: &[Plan], txns: &[Txn]) -> i64 {
    let key = period.key();
    let planned: i64 = plans
        .iter()
        .filter(|p| p.period == key && p.account == INCOME_ACCOUNT)
        .map(|p| p.cents)
        .sum();
    if planned > 0 {
        planned
    } else {
        income(txns, period.start, period.end)
    }
}

/// Left to spend.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Left {
    /// What's left (below zero when overspent).
    pub left: i64,
    /// The plan (with what carried in).
    pub plan: i64,
    /// What's spent.
    pub spent: i64,
    /// A day's share for the days after today, never rounded up; nothing when overspent.
    pub per_day: i64,
}

impl Left {
    /// S2's bar: the share of the plan spent, 0 to 1000 (tenths of a percent); full when overspent.
    pub fn used_permille(&self) -> i64 {
        if self.left < 0 {
            return 1000;
        }
        if self.plan <= 0 {
            return 0;
        }
        (i128::from(self.spent.max(0)) * 1000 / i128::from(self.plan))
            .clamp(0, 1000)
            .try_into()
            .unwrap_or(1000)
    }
}

/// Left to spend: the accounts marked "Counts towards Left to spend" (with none marked, every account that isn't a
/// saving one).
pub fn left_to_spend(sheet: &Sheet, today: Date) -> Left {
    let marked: Vec<&Group> = sheet.groups.iter().filter(|g| g.account.daily).collect();
    let counted = if marked.is_empty() {
        sheet.groups.iter().filter(|g| !g.account.saving).collect()
    } else {
        marked
    };
    let plan: i64 = counted.iter().map(|g| g.plan() + g.carry()).sum();
    let spent: i64 = counted.iter().map(|g| g.spent()).sum();
    let left = plan - spent;
    let days = if sheet.period.contains(today) {
        sheet.period.days_after(today)
    } else {
        sheet.period.days()
    };
    Left {
        left,
        plan,
        spent,
        per_day: if left > 0 { left / days.max(1) } else { 0 },
    }
}

/// One row in Activity: an entry, or a receipt's entries together.
#[derive(Debug, Clone, PartialEq)]
pub struct DayRow<'a> {
    /// Its entries (one, or a receipt's group).
    pub txns: Vec<&'a Txn>,
}

impl DayRow<'_> {
    /// Money in minus money out (transfers count as nothing).
    pub fn signed(&self) -> i64 {
        self.txns.iter().map(|t| t.signed()).sum()
    }
    /// A receipt's items together.
    pub fn is_group(&self) -> bool {
        self.txns.len() > 1
    }
}

/// Entries made together (one receipt) as one row each, in the order given.
pub fn rows<'a>(txns: &[&'a Txn]) -> Vec<DayRow<'a>> {
    let mut by_group: HashMap<&str, Vec<&'a Txn>> = HashMap::new();
    for t in txns {
        if !t.group.is_empty() {
            by_group.entry(t.group.as_str()).or_default().push(t);
        }
    }
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for t in txns {
        if t.group.is_empty() {
            out.push(DayRow { txns: vec![t] });
        } else if seen.insert(t.group.as_str()) {
            out.push(DayRow {
                txns: by_group.remove(t.group.as_str()).unwrap_or_default(),
            });
        }
    }
    out
}

/// What a day's rows add up to.
pub fn day_total(rows: &[DayRow<'_>]) -> i64 {
    rows.iter().map(DayRow::signed).sum()
}

/// Insights' totals.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Totals {
    /// Money in.
    pub money_in: i64,
    /// Money out.
    pub out: i64,
    /// Put aside (never below nothing).
    pub put_aside: i64,
    /// Money out by category, most first.
    pub by_category: Vec<(String, i64)>,
    /// Money out by account, most first.
    pub by_account: Vec<(String, i64)>,
}

fn grouped<'a>(items: impl Iterator<Item = (&'a str, i64)>) -> Vec<(String, i64)> {
    let mut out: Vec<(String, i64)> = Vec::new();
    for (k, v) in items {
        match out.iter_mut().find(|(x, _)| x == k) {
            Some(slot) => slot.1 += v,
            None => out.push((k.to_string(), v)),
        }
    }
    out.sort_by_key(|x| std::cmp::Reverse(x.1));
    out
}

/// In, out and put aside from `from` to `to`, and where the money went.
pub fn totals(txns: &[Txn], accounts: &[Account], from: Date, to: Date) -> Totals {
    let range: Vec<&Txn> = txns.iter().filter(|t| in_range(t, from, to)).collect();
    let expenses: Vec<&&Txn> = range.iter().filter(|t| t.kind == EXPENSE).collect();
    let put: i64 = accounts
        .iter()
        .filter(|a| a.saving)
        .map(|a| put_aside(txns, &a.id, from, to))
        .sum();
    Totals {
        money_in: range
            .iter()
            .filter(|t| t.kind == INCOME)
            .map(|t| t.cents)
            .sum(),
        out: expenses.iter().map(|t| t.cents).sum(),
        put_aside: put.max(0),
        by_category: grouped(expenses.iter().map(|t| (t.category.as_str(), t.cents))),
        by_account: grouped(expenses.iter().map(|t| (t.account.as_str(), t.cents))),
    }
}

/// Whole percents that add to 100 (largest remainder; ties to the earlier one), so labels never say 99 or 101.
pub fn percents(values: &[i64]) -> Vec<i64> {
    let total: i128 = values.iter().map(|v| i128::from(*v)).sum();
    if total <= 0 {
        return vec![0; values.len()];
    }
    let mut floors: Vec<i128> = values
        .iter()
        .map(|v| i128::from(*v) * 100 / total)
        .collect();
    let rems: Vec<i128> = values
        .iter()
        .map(|v| i128::from(*v) * 100 % total)
        .collect();
    let mut order: Vec<usize> = (0..values.len()).collect();
    order.sort_by(|a, b| rems.get(*b).cmp(&rems.get(*a)));
    let mut short = 100 - floors.iter().sum::<i128>();
    for i in order {
        if short <= 0 {
            break;
        }
        if let Some(f) = floors.get_mut(i) {
            *f += 1;
            short -= 1;
        }
    }
    floors
        .into_iter()
        .map(|f| i64::try_from(f).unwrap_or(0))
        .collect()
}

/// A goal's progress: saved so far plus every transfer whose `goal` names it.
pub fn saved(goal: &Goal, txns: &[Txn]) -> i64 {
    goal.saved_cents
        + txns
            .iter()
            .filter(|t| t.goal == goal.id && t.kind == TRANSFER)
            .map(|t| t.cents)
            .sum::<i64>()
}

/// A goal's progress in whole percents, held to 0 to 100.
pub fn goal_percent(goal: &Goal, txns: &[Txn]) -> i64 {
    if goal.target_cents <= 0 {
        return 0;
    }
    (i128::from(saved(goal, txns)) * 100 / i128::from(goal.target_cents))
        .clamp(0, 100)
        .try_into()
        .unwrap_or(0)
}

/// The bills out of `account` still to come from `from` to `to`, by day.
pub fn bills_left<'a>(
    recs: &'a [Recurring],
    account: &str,
    from: Date,
    to: Date,
) -> Vec<(&'a Recurring, Date)> {
    let mut out: Vec<(&Recurring, Date)> = recs
        .iter()
        .filter(|r| r.kind == EXPENSE && r.account == account)
        .flat_map(|r| {
            r.next_day()
                .map(|s| repeat::between(s, &r.repeat, r.day_of_month, from, to, 60))
                .unwrap_or_default()
                .into_iter()
                .map(move |d| (r, d))
        })
        .collect();
    out.sort_by_key(|(_, d)| *d);
    out
}

/// Home's Coming up: the next 8 bills (expenses only) due in the next 30 days.
pub fn coming_up(recs: &[Recurring], today: Date) -> Vec<(&Recurring, Date)> {
    let to = crate::dates::add_days(today, 30);
    let mut out: Vec<(&Recurring, Date)> = recs
        .iter()
        .filter(|r| r.kind == EXPENSE)
        .flat_map(|r| {
            r.next_day()
                .map(|s| repeat::between(s, &r.repeat, r.day_of_month, today, to, 6))
                .unwrap_or_default()
                .into_iter()
                .map(move |d| (r, d))
        })
        .collect();
    out.sort_by_key(|(_, d)| *d);
    out.truncate(8);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dates;
    use crate::record::Plan;

    fn d(s: &str) -> Date {
        dates::parse(s).unwrap()
    }

    fn acc(id: &str, order: i64) -> Account {
        let mut a = Account::new(id, id, 0, 0);
        a.order = order;
        a
    }

    fn accounts() -> Vec<Account> {
        let bills = acc("bills", 0);
        let mut spending = acc("spending", 1);
        spending.daily = true;
        let mut savings = acc("savings", 2);
        savings.saving = true;
        let lexi = acc("lexi", 3);
        vec![bills, spending, savings, lexi]
    }

    fn exp_g(account: &str, cat: &str, cents: i64, date: &str, group: &str) -> Txn {
        let mut t = Txn::new(
            &format!("{account}{cat}{cents}{date}{group}"),
            EXPENSE,
            cents,
            account,
            date,
            0,
        );
        t.category = cat.into();
        t.group = group.into();
        t
    }

    fn exp(account: &str, cat: &str, cents: i64, date: &str) -> Txn {
        exp_g(account, cat, cents, date, "")
    }

    fn inc(account: &str, cents: i64, date: &str) -> Txn {
        let mut t = Txn::new(&format!("i{cents}{date}"), INCOME, cents, account, date, 0);
        t.category = "pay".into();
        t
    }

    fn tr(from: &str, to: &str, cents: i64, date: &str) -> Txn {
        let mut t = Txn::new(
            &format!("x{from}{to}{cents}{date}"),
            TRANSFER,
            cents,
            from,
            date,
            0,
        );
        t.to_account = to.into();
        t
    }

    fn txns() -> Vec<Txn> {
        vec![
            exp("bills", "electricity", 28410, "2026-12-02"),
            exp("bills", "internet", 13500, "2026-12-04"),
            exp("spending", "groceries", 51240, "2026-12-03"),
            exp("spending", "petrol", 19630, "2026-12-03"),
            exp("spending", "eating", 17120, "2026-12-03"),
            exp("spending", "daytoday", 8800, "2026-12-03"),
            exp("lexi", "lexifood", 3900, "2026-12-03"),
            inc("spending", 170_000, "2026-11-21"),
            inc("spending", 170_000, "2026-12-05"),
            tr("spending", "savings", 30000, "2026-12-05"),
            tr("spending", "savings", 30000, "2026-12-01"),
        ]
    }

    fn dec() -> Period {
        Rules::default().of(d("2026-12-06"))
    }

    fn plan_at(account: &str, cat: &str, cents: i64, period: &str) -> Plan {
        Plan::new(
            &format!("p{account}{cat}{period}"),
            period,
            account,
            cat,
            cents,
            0,
        )
    }

    fn plan(account: &str, cat: &str, cents: i64) -> Plan {
        plan_at(account, cat, cents, &dec().key())
    }

    fn plans() -> Vec<Plan> {
        vec![
            plan("bills", "electricity", 30000),
            plan("bills", "gas", 8000),
            plan("bills", "internet", 13500),
            plan("bills", "car", 35000),
            plan("spending", "groceries", 80000),
            plan("spending", "petrol", 28000),
            plan("spending", "eating", 15000),
            plan("spending", "daytoday", 20000),
            plan("lexi", "lexifood", 12000),
            plan("lexi", "vet", 10000),
            plan("savings", PUT_ASIDE, 60000),
            plan("", "pay", 340_000),
        ]
    }

    fn sh(plans: &[Plan], txns: &[Txn], tracking: &str, rollover: bool) -> Sheet {
        sheet(
            &dec(),
            &Rules::default(),
            &accounts(),
            plans,
            txns,
            tracking,
            rollover,
            &HashMap::new(),
        )
    }

    fn group<'a>(s: &'a Sheet, id: &str) -> &'a Group {
        s.groups.iter().find(|g| g.account.id == id).unwrap()
    }

    fn row<'a>(s: &'a Sheet, id: &str, cat: &str) -> &'a Row {
        group(s, id)
            .rows
            .iter()
            .find(|r| r.category == cat)
            .unwrap()
    }

    // LedgerTest.balancesFollowMoney
    #[test]
    fn balances_follow_money() {
        let mut a = Account::new("a", "A", 0, 0);
        a.start_cents = 10000;
        let t = vec![
            inc("a", 5000, "2026-12-01"),
            exp("a", "", 1250, "2026-12-02"),
            tr("a", "b", 2000, "2026-12-03"),
            tr("b", "a", 700, "2026-12-04"),
        ];
        assert_eq!(balance(&a, &t, None), 10000 + 5000 - 1250 - 2000 + 700);
        assert_eq!(balance(&a, &t, Some(d("2026-12-02"))), 10000 + 5000 - 1250);
        let b = Account::new("b", "B", 0, 0);
        let only: Vec<Txn> = t.iter().filter(|x| x.kind == TRANSFER).cloned().collect();
        assert_eq!(
            balance(&a, &only, None) + balance(&b, &only, None) - a.start_cents,
            0
        );
    }

    // LedgerTest.spentIsExpensesOnly
    #[test]
    fn spent_is_expenses_only() {
        let p = dec();
        let t = txns();
        assert_eq!(spent_all(&t, "spending", p.start, p.end), 96790);
        assert_eq!(spent_all(&t, "bills", p.start, p.end), 41910);
        assert_eq!(spent(&t, "spending", "groceries", p.start, p.end), 51240);
        assert_eq!(
            spent(
                &t,
                "spending",
                "groceries",
                d("2026-11-01"),
                d("2026-11-30")
            ),
            0
        );
    }

    // LedgerTest.incomeAndPutAside
    #[test]
    fn income_and_put_aside() {
        let p = dec();
        let mut t = txns();
        assert_eq!(income(&t, p.start, p.end), 170_000);
        assert_eq!(put_aside(&t, "savings", p.start, p.end), 60000);
        t.push(tr("savings", "spending", 10000, "2026-12-05"));
        assert_eq!(put_aside(&t, "savings", p.start, p.end), 50000);
    }

    // LedgerTest.sheetMatchesTheDesign
    #[test]
    fn sheet_matches_the_design() {
        let s = sh(&plans(), &txns(), BOTH, false);
        let g = |id| {
            let x = group(&s, id);
            (x.plan(), x.spent(), x.left())
        };
        assert_eq!(g("bills"), (86500, 41910, 44590));
        assert_eq!(g("spending"), (143_000, 96790, 46210));
        assert_eq!(g("lexi"), (22000, 3900, 18100));
        assert_eq!(
            (group(&s, "savings").plan(), group(&s, "savings").spent()),
            (60000, 60000)
        );
        assert_eq!(
            (s.planned(), s.spent(), s.left()),
            (311_500, 202_600, 108_900)
        );
        assert_eq!(s.money_in, 340_000);
        assert_eq!(s.still_to_plan(), 28500);
    }

    // LedgerTest.overspendingIsNegative
    #[test]
    fn overspending_is_negative() {
        let s = sh(&plans(), &txns(), BOTH, false);
        let r = row(&s, "spending", "eating");
        assert_eq!((r.plan, r.spent, r.left()), (15000, 17120, -2120));
    }

    // LedgerTest.leftToSpendMatchesTheDesign
    #[test]
    fn left_to_spend_matches_the_design() {
        let l = left_to_spend(&sh(&plans(), &txns(), BOTH, false), d("2026-12-06"));
        assert_eq!(
            (l.left, l.plan, l.spent, l.per_day),
            (46210, 143_000, 96790, 1848)
        );
        assert_eq!(l.used_permille(), 676);
    }

    // LedgerTest.leftToSpendWhenOverspent
    #[test]
    fn left_to_spend_when_overspent() {
        let mut t = txns();
        t.push(exp("spending", "groceries", 60000, "2026-12-04"));
        let l = left_to_spend(&sh(&plans(), &t, BOTH, false), d("2026-12-06"));
        assert_eq!((l.left, l.per_day), (-13790, 0));
        assert_eq!(l.used_permille(), 1000);
    }

    // LedgerTest.leftToSpendWithNoAccountMarked
    #[test]
    fn left_to_spend_with_no_account_marked() {
        let none: Vec<Account> = accounts()
            .into_iter()
            .map(|mut a| {
                a.daily = false;
                a
            })
            .collect();
        let s = sheet(
            &dec(),
            &Rules::default(),
            &none,
            &plans(),
            &txns(),
            BOTH,
            false,
            &HashMap::new(),
        );
        let l = left_to_spend(&s, d("2026-12-06"));
        assert_eq!(l.plan, 86500 + 143_000 + 22000);
        assert_eq!(l.spent, 41910 + 96790 + 3900);
    }

    // LedgerTest.spendingNobodyPlannedStillShows
    #[test]
    fn spending_nobody_planned_still_shows() {
        let mut t = txns();
        t.push(exp("spending", "fun", 2500, "2026-12-03"));
        let s = sh(&plans(), &t, BOTH, false);
        let last = group(&s, "spending").rows.last().unwrap();
        assert_eq!(
            (last.category.as_str(), last.spent, last.left()),
            (NOT_PLANNED, 2500, -2500)
        );
        assert_eq!(group(&s, "spending").spent(), 99290);
    }

    // LedgerTest.sheetOnlyUsesTypedAmounts
    #[test]
    fn sheet_only_uses_typed_amounts() {
        let typed: Vec<Plan> = plans()
            .into_iter()
            .map(|mut p| {
                if p.account == "spending" && p.category == "groceries" {
                    p.typed_spent = Some(30000);
                }
                p
            })
            .collect();
        let s = sh(&typed, &txns(), SHEET, false);
        let r = row(&s, "spending", "groceries");
        assert_eq!((r.spent, r.typed), (30000, true));
        let s = sh(&typed, &txns(), DOLLAR, false);
        let r = row(&s, "spending", "groceries");
        assert_eq!((r.spent, r.typed), (51240, false));
        let s = sh(&typed, &txns(), BOTH, false);
        assert_eq!(row(&s, "spending", "groceries").spent, 30000);
    }

    // LedgerTest.sheetOnlyHasNoUnplannedRow
    #[test]
    fn sheet_only_has_no_unplanned_row() {
        let mut t = txns();
        t.push(exp("spending", "fun", 2500, "2026-12-03"));
        let s = sh(&plans(), &t, SHEET, false);
        assert!(group(&s, "spending")
            .rows
            .iter()
            .all(|r| r.category != NOT_PLANNED));
    }

    // LedgerTest.rolloverBringsSurplusIn
    #[test]
    fn rollover_brings_surplus_in() {
        let nov = Rules::default().previous(&dec());
        let mut p = plans();
        p.push(plan_at("spending", "groceries", 80000, &nov.key()));
        let mut t = txns();
        t.push(exp("spending", "groceries", 65000, "2026-11-10"));
        let s = sh(&p, &t, BOTH, true);
        let r = row(&s, "spending", "groceries");
        assert_eq!(
            (r.carry, r.plan, r.left()),
            (15000, 80000, 80000 + 15000 - 51240)
        );
        let off = sh(&p, &t, BOTH, false);
        assert_eq!(row(&off, "spending", "groceries").carry, 0);
    }

    // LedgerTest.overspendingDoesNotCarry
    #[test]
    fn overspending_does_not_carry() {
        let nov = Rules::default().previous(&dec());
        let mut p = plans();
        p.push(plan_at("spending", "groceries", 80000, &nov.key()));
        let mut t = txns();
        t.push(exp("spending", "groceries", 95000, "2026-11-10"));
        assert_eq!(
            row(&sh(&p, &t, BOTH, true), "spending", "groceries").carry,
            0
        );
    }

    // LedgerTest.rolloverBuildsUpOverSeveralPeriods
    #[test]
    fn rollover_builds_up() {
        let r = Rules::default();
        let p2 = r.previous(&dec());
        let p1 = r.previous(&p2);
        let earlier = vec![
            plan_at("spending", "groceries", 80000, &p1.key()),
            plan_at("spending", "groceries", 80000, &p2.key()),
        ];
        let spent = vec![
            exp("spending", "groceries", 70000, "2026-10-10"),
            exp("spending", "groceries", 75000, "2026-11-10"),
        ];
        let spending = accounts().remove(1);
        assert_eq!(
            carry_into(
                &dec(),
                &r,
                &spending,
                "groceries",
                &earlier,
                &spent,
                BOTH,
                36
            ),
            15000
        );
    }

    // LedgerTest.rolloverIsPerLine
    #[test]
    fn rollover_is_per_line() {
        let r = Rules::default();
        let nov = r.previous(&dec());
        let p = vec![plan_at("spending", "groceries", 80000, &nov.key())];
        let a = accounts();
        assert_eq!(
            carry_into(&dec(), &r, &a[1], "petrol", &p, &[], BOTH, 36),
            0
        );
        assert_eq!(
            carry_into(&dec(), &r, &a[3], "groceries", &p, &[], BOTH, 36),
            0
        );
    }

    // LedgerTest.moneyInFallsBackToWhatCameIn
    #[test]
    fn money_in_falls_back() {
        let p: Vec<Plan> = plans()
            .into_iter()
            .filter(|p| !p.account.is_empty())
            .collect();
        assert_eq!(money_in(&dec(), &p, &txns()), 170_000);
    }

    // LedgerTest.insightsMatchTheDesign
    #[test]
    fn insights_match_the_design() {
        let p = dec();
        let t = totals(&txns(), &accounts(), p.start, p.end);
        assert_eq!((t.money_in, t.out, t.put_aside), (170_000, 142_600, 60000));
        assert_eq!(t.by_category[0].0, "groceries");
        assert_eq!(t.by_category.iter().map(|x| x.1).sum::<i64>(), 142_600);
        assert_eq!(
            t.by_account,
            vec![
                ("spending".to_string(), 96790),
                ("bills".to_string(), 41910),
                ("lexi".to_string(), 3900)
            ]
        );
    }

    // LedgerTest.percentsAlwaysMakeAHundred
    #[test]
    fn percents_make_a_hundred() {
        let p = percents(&[51240, 28410, 19630, 17120, 13500, 8800, 3900]);
        assert_eq!(p, vec![36, 20, 14, 12, 9, 6, 3]);
        assert_eq!(percents(&[1, 1, 1]).iter().sum::<i64>(), 100);
        assert_eq!(percents(&[1, 1, 1]), vec![34, 33, 33]);
        assert_eq!(percents(&[0, 0]), vec![0, 0]);
        assert!(percents(&[]).is_empty());
    }

    // LedgerTest.receiptsMakeOneRowInActivity
    #[test]
    fn receipts_make_one_row() {
        let a = exp_g("spending", "groceries", 2580, "2026-12-03", "g1");
        let b = exp_g("lexi", "lexifood", 3900, "2026-12-03", "g1");
        let c = exp_g("household", "household", 1980, "2026-12-03", "g1");
        let coffee = exp("spending", "eating", 550, "2026-12-03");
        let r = rows(&[&a, &coffee, &b, &c]);
        assert_eq!(r.len(), 2);
        assert!(r[0].is_group());
        assert_eq!(r[0].txns.len(), 3);
        assert_eq!(
            (r[0].signed(), r[1].signed(), day_total(&r)),
            (-8460, -550, -9010)
        );
    }

    // LedgerTest.transfersAreNotMoneyInOrOutOfADay
    #[test]
    fn transfers_are_not_in_or_out() {
        let a = inc("spending", 170_000, "2026-12-05");
        let b = tr("spending", "bills", 100_000, "2026-12-05");
        let c = exp("spending", "eating", 550, "2026-12-05");
        assert_eq!(day_total(&rows(&[&a, &b, &c])), 169_450);
    }

    // LedgerTest.goalProgress
    #[test]
    fn goal_progress() {
        let g = Goal {
            id: "g".into(),
            name: "Holiday".into(),
            target_cents: 500_000,
            account: String::new(),
            saved_cents: 20000,
            by: String::new(),
            done: false,
            updated: 0,
            extra: Default::default(),
            meta: Default::default(),
        };
        let mut a = tr("spending", "savings", 30000, "2026-12-01");
        a.goal = "g".into();
        let mut b = tr("spending", "savings", 10000, "2026-12-01");
        b.goal = "other".into();
        assert_eq!(saved(&g, &[a.clone(), b]), 50000);
        assert_eq!(goal_percent(&g, &[a]), 10);
    }

    #[allow(clippy::too_many_arguments)]
    fn bill(
        id: &str,
        title: &str,
        kind: &str,
        cents: i64,
        account: &str,
        rep: &str,
        next: &str,
        dom: i64,
    ) -> Recurring {
        Recurring {
            id: id.into(),
            title: title.into(),
            kind: kind.into(),
            cents,
            account: account.into(),
            to_account: String::new(),
            category: String::new(),
            repeat: rep.into(),
            next: next.into(),
            day_of_month: dom,
            auto: false,
            note: String::new(),
            updated: 0,
            extra: Default::default(),
            meta: Default::default(),
        }
    }

    // LedgerTest.billsLeftInThePeriod
    #[test]
    fn bills_left_in_the_period() {
        let recs = vec![
            bill(
                "r1",
                "Gas bottles",
                EXPENSE,
                8000,
                "bills",
                repeat::MONTHLY,
                "2026-12-12",
                12,
            ),
            bill(
                "r2",
                "Car service",
                EXPENSE,
                35000,
                "bills",
                repeat::YEARLY,
                "2026-12-20",
                0,
            ),
            bill(
                "r3",
                "Car rego",
                EXPENSE,
                41230,
                "bills",
                repeat::YEARLY,
                "2027-01-02",
                0,
            ),
            bill(
                "r4",
                "Pay",
                TRANSFER,
                100_000,
                "spending",
                repeat::FORTNIGHTLY,
                "2026-12-10",
                0,
            ),
        ];
        let left = bills_left(&recs, "bills", d("2026-12-06"), dec().end);
        assert_eq!(
            left.iter()
                .map(|(r, _)| r.title.as_str())
                .collect::<Vec<_>>(),
            vec!["Gas bottles", "Car service"]
        );
        assert_eq!(
            128_460 - left.iter().map(|(r, _)| r.cents).sum::<i64>(),
            85460
        );
        let coming = coming_up(&recs, d("2026-12-06"));
        assert_eq!(coming.len(), 3);
        assert_eq!(coming[2].1, d("2027-01-02"));
    }
}
