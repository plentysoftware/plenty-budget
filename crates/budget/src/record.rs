//! The records (handover §9.2), the same on the phone, in backups, between devices and on Plenty Connect: field
//! names and meanings exactly as 0.2.1 (`Model.kt`), money in whole cents, days as `yyyy-MM-dd`. Each is read from
//! JSON (a missing or `null` field takes its default, a field of the wrong kind makes the record unreadable, as
//! 0.2.1 refused it) and written in 0.2.1's field order. Fields this version doesn't know are kept and written back.
//! The `meta` (how a record lives on Plenty Connect) is the phone's own and never exported.

use serde_json::{json, Value};

use crate::dates;
use crate::json::{self as j, Bad, Obj};
use crate::repeat;

/// The most an amount in a file brought in may be (0.2.1's `MAX_CENTS` for imports).
pub const MAX_IMPORT: i64 = 9_999_999_999_999;

/// Expense (an entry's or bill's `type`).
pub const EXPENSE: &str = "expense";
/// Money in.
pub const INCOME: &str = "income";
/// Between two accounts.
pub const TRANSFER: &str = "transfer";
/// The three types.
pub const TYPES: [&str; 3] = [EXPENSE, INCOME, TRANSFER];

/// A spending category's `kind`.
pub const SPEND: &str = "spend";
/// A money-in category's `kind`.
pub const MONEY_IN: &str = "income";
/// The fixed category of the "Put aside" line (transfers into a saving account).
pub const PUT_ASIDE: &str = "c_putaside";

/// How a record lives on Plenty Connect (phone only, never exported).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Meta {
    /// The server's id for it (`<kind>.<id>`), or "" before it was sent.
    pub remote: String,
    /// Its revision on the server.
    pub rev: i64,
    /// Changed here since it was sent.
    pub dirty: bool,
    /// Whose it is: "" for yours.
    pub owner_id: String,
    /// Always "private" in Budget.
    pub share: String,
    /// Can't be changed here.
    pub view_only: bool,
    /// Kept on this phone only.
    pub phone_only: bool,
}

impl Default for Meta {
    fn default() -> Meta {
        Meta {
            remote: String::new(),
            rev: 0,
            dirty: true,
            owner_id: String::new(),
            share: "private".into(),
            view_only: false,
            phone_only: false,
        }
    }
}

impl Meta {
    /// Read leniently: a field that's wrong takes its default.
    pub fn read(o: Option<&Obj>) -> Meta {
        let d = Meta::default();
        let Some(o) = o else { return d };
        Meta {
            remote: j::text(o, "remote", "").unwrap_or_default(),
            rev: j::int(o, "rev", 0).unwrap_or(0),
            dirty: j::flag(o, "dirty", true).unwrap_or(true),
            owner_id: j::text(o, "ownerId", "").unwrap_or_default(),
            share: j::text(o, "share", "private").unwrap_or_else(|_| "private".into()),
            view_only: j::flag(o, "viewOnly", false).unwrap_or(false),
            phone_only: j::flag(o, "phoneOnly", false).unwrap_or(false),
        }
    }

    /// As 0.2.1 writes it.
    pub fn json(&self) -> Value {
        json!({
            "remote": self.remote, "rev": self.rev, "dirty": self.dirty, "ownerId": self.owner_id,
            "share": self.share, "viewOnly": self.view_only, "phoneOnly": self.phone_only,
        })
    }

    /// Yours (made here or on your other phone).
    pub fn is_mine(&self) -> bool {
        self.owner_id.is_empty()
    }
}

/// What every kind of record can do.
pub trait Record: Sized + Clone {
    /// Its kind on Plenty Connect (`data._kind`) and in the server id: account, category, txn, plan, bill, goal,
    /// receipt.
    const KIND: &'static str;
    /// The letter its new ids start with.
    const PREFIX: &'static str;
    /// Its id.
    fn id(&self) -> &str;
    /// When it last changed, in milliseconds.
    fn updated(&self) -> i64;
    /// Its sync details.
    fn meta(&self) -> &Meta;
    /// Its sync details, to change.
    fn meta_mut(&mut self) -> &mut Meta;
    /// Its fields in 0.2.1's order with `id` first, then the fields kept from newer apps; no `meta`.
    fn fields(&self) -> Obj;
    /// Reads one (with or without `meta`).
    fn read(o: &Obj) -> Result<Self, Bad>;
    /// 0.2.1's checks before bringing one in from a file or another device (handover §9.5).
    fn sound(&self) -> bool;

    /// As kept on the phone: the fields, then `meta`.
    fn stored(&self) -> Obj {
        let mut o = self.fields();
        o.insert("meta".into(), self.meta().json());
        o
    }
}

fn need_id(o: &Obj) -> Result<String, Bad> {
    let id = j::need_text(o, "id")?;
    if id.is_empty() {
        Err(Bad("id".into()))
    } else {
        Ok(id)
    }
}

fn put_extra(o: &mut Obj, extra: &Obj) {
    for (k, v) in extra {
        if !o.contains_key(k) {
            o.insert(k.clone(), v.clone());
        }
    }
}

fn short(s: &str, max: usize) -> bool {
    s.chars().count() <= max
}

fn colour_int(v: i64) -> i64 {
    // ARGB in a Java int, as 0.2.1 wrote it (0xFF6E1F33 is -9560269)
    i64::from(v as u32 as i32)
}

/// An account.
#[derive(Debug, Clone, PartialEq)]
pub struct Account {
    /// Its id (`a_bills`, `a_spending`… or `a_` and 20 hex digits).
    pub id: String,
    /// Its name.
    pub name: String,
    /// Its colour, ARGB as a Java int.
    pub colour: i64,
    /// 0.2.1's icon key ("wallet", "receipt", "piggy").
    pub icon: String,
    /// The balance when it started.
    pub start_cents: i64,
    /// What it's for.
    pub purpose: String,
    /// A saving account: transfers in count as Put aside.
    pub saving: bool,
    /// Counts towards Left to spend.
    pub daily: bool,
    /// Removed (past entries keep its name).
    pub archived: bool,
    /// Its place in lists.
    pub order: i64,
    /// Last changed, milliseconds.
    pub updated: i64,
    /// Fields from newer apps.
    pub extra: Obj,
    /// Sync details.
    pub meta: Meta,
}

const ACCOUNT_FIELDS: [&str; 12] = [
    "id",
    "name",
    "colour",
    "icon",
    "startCents",
    "purpose",
    "saving",
    "daily",
    "archived",
    "order",
    "updated",
    "meta",
];

impl Account {
    /// A new plain account.
    pub fn new(id: &str, name: &str, colour: i64, updated: i64) -> Account {
        Account {
            id: id.into(),
            name: name.into(),
            colour: colour_int(colour),
            icon: "wallet".into(),
            start_cents: 0,
            purpose: String::new(),
            saving: false,
            daily: false,
            archived: false,
            order: 0,
            updated,
            extra: Obj::new(),
            meta: Meta::default(),
        }
    }
}

impl Record for Account {
    const KIND: &'static str = "account";
    const PREFIX: &'static str = "a";
    fn id(&self) -> &str {
        &self.id
    }
    fn updated(&self) -> i64 {
        self.updated
    }
    fn meta(&self) -> &Meta {
        &self.meta
    }
    fn meta_mut(&mut self) -> &mut Meta {
        &mut self.meta
    }
    fn fields(&self) -> Obj {
        let mut o = json!({
            "id": self.id, "name": self.name, "colour": colour_int(self.colour), "icon": self.icon,
            "startCents": self.start_cents, "purpose": self.purpose, "saving": self.saving, "daily": self.daily,
            "archived": self.archived, "order": self.order, "updated": self.updated,
        })
        .as_object()
        .cloned()
        .unwrap_or_default();
        put_extra(&mut o, &self.extra);
        o
    }
    fn read(o: &Obj) -> Result<Account, Bad> {
        Ok(Account {
            id: need_id(o)?,
            name: j::need_text(o, "name")?,
            colour: colour_int(j::need_int(o, "colour")?),
            icon: j::text(o, "icon", "wallet")?,
            start_cents: j::int(o, "startCents", 0)?,
            purpose: j::text(o, "purpose", "")?,
            saving: j::flag(o, "saving", false)?,
            daily: j::flag(o, "daily", false)?,
            archived: j::flag(o, "archived", false)?,
            order: j::int(o, "order", 0)?,
            updated: j::int(o, "updated", 0)?,
            extra: j::others(o, &ACCOUNT_FIELDS),
            meta: Meta::read(o.get("meta").and_then(Value::as_object)),
        })
    }
    fn sound(&self) -> bool {
        short(&self.id, 100) && short(&self.name, 100)
    }
}

/// A category.
#[derive(Debug, Clone, PartialEq)]
pub struct Category {
    /// Its id (`c_groceries`…).
    pub id: String,
    /// Its name.
    pub name: String,
    /// 0.2.1's icon key.
    pub icon: String,
    /// Its colour (0: none).
    pub colour: i64,
    /// [`SPEND`] or [`MONEY_IN`].
    pub kind: String,
    /// The account it's usually paid from, or "".
    pub account: String,
    /// Its place in lists.
    pub order: i64,
    /// Removed (past entries keep its name).
    pub archived: bool,
    /// Last changed, milliseconds.
    pub updated: i64,
    /// Fields from newer apps.
    pub extra: Obj,
    /// Sync details.
    pub meta: Meta,
}

const CATEGORY_FIELDS: [&str; 10] = [
    "id", "name", "icon", "colour", "kind", "account", "order", "archived", "updated", "meta",
];

impl Category {
    /// A new spending category.
    pub fn new(id: &str, name: &str, updated: i64) -> Category {
        Category {
            id: id.into(),
            name: name.into(),
            icon: "tag".into(),
            colour: 0,
            kind: SPEND.into(),
            account: String::new(),
            order: 0,
            archived: false,
            updated,
            extra: Obj::new(),
            meta: Meta::default(),
        }
    }

    /// A money-in category.
    pub fn is_income(&self) -> bool {
        self.kind == MONEY_IN
    }
}

impl Record for Category {
    const KIND: &'static str = "category";
    const PREFIX: &'static str = "c";
    fn id(&self) -> &str {
        &self.id
    }
    fn updated(&self) -> i64 {
        self.updated
    }
    fn meta(&self) -> &Meta {
        &self.meta
    }
    fn meta_mut(&mut self) -> &mut Meta {
        &mut self.meta
    }
    fn fields(&self) -> Obj {
        let mut o = json!({
            "id": self.id, "name": self.name, "icon": self.icon, "colour": colour_int(self.colour),
            "kind": self.kind, "account": self.account, "order": self.order, "archived": self.archived,
            "updated": self.updated,
        })
        .as_object()
        .cloned()
        .unwrap_or_default();
        put_extra(&mut o, &self.extra);
        o
    }
    fn read(o: &Obj) -> Result<Category, Bad> {
        Ok(Category {
            id: need_id(o)?,
            name: j::need_text(o, "name")?,
            icon: j::text(o, "icon", "tag")?,
            colour: colour_int(j::int(o, "colour", 0)?),
            kind: j::text(o, "kind", SPEND)?,
            account: j::text(o, "account", "")?,
            order: j::int(o, "order", 0)?,
            archived: j::flag(o, "archived", false)?,
            updated: j::int(o, "updated", 0)?,
            extra: j::others(o, &CATEGORY_FIELDS),
            meta: Meta::read(o.get("meta").and_then(Value::as_object)),
        })
    }
    fn sound(&self) -> bool {
        short(&self.id, 100) && short(&self.name, 100)
    }
}

/// An entry: an expense, money in, or a transfer.
#[derive(Debug, Clone, PartialEq)]
pub struct Txn {
    /// Its id.
    pub id: String,
    /// [`EXPENSE`], [`INCOME`] or [`TRANSFER`].
    pub kind: String,
    /// Always above zero: the type says which way it goes.
    pub cents: i64,
    /// Out of (expense, transfer) or into (income).
    pub account: String,
    /// A transfer's other account.
    pub to_account: String,
    /// Its category, or "".
    pub category: String,
    /// `yyyy-MM-dd`.
    pub date: String,
    /// The note.
    pub note: String,
    /// The receipt it came from, or "".
    pub receipt: String,
    /// Entries made together from one receipt share a group.
    pub group: String,
    /// A transfer towards a savings goal.
    pub goal: String,
    /// The bill or pay it was made from.
    pub recurring: String,
    /// Last changed, milliseconds.
    pub updated: i64,
    /// Fields from newer apps.
    pub extra: Obj,
    /// Sync details.
    pub meta: Meta,
}

const TXN_FIELDS: [&str; 14] = [
    "id",
    "type",
    "cents",
    "account",
    "toAccount",
    "category",
    "date",
    "note",
    "receipt",
    "group",
    "goal",
    "recurring",
    "updated",
    "meta",
];

impl Txn {
    /// A new entry.
    pub fn new(id: &str, kind: &str, cents: i64, account: &str, date: &str, updated: i64) -> Txn {
        Txn {
            id: id.into(),
            kind: kind.into(),
            cents,
            account: account.into(),
            to_account: String::new(),
            category: String::new(),
            date: date.into(),
            note: String::new(),
            receipt: String::new(),
            group: String::new(),
            goal: String::new(),
            recurring: String::new(),
            updated,
            extra: Obj::new(),
            meta: Meta::default(),
        }
    }

    /// Its day, when it's a real one.
    pub fn day(&self) -> Option<jiff::civil::Date> {
        dates::parse(&self.date)
    }

    /// Money in minus money out (a transfer is neither).
    pub fn signed(&self) -> i64 {
        match self.kind.as_str() {
            INCOME => self.cents,
            EXPENSE => -self.cents,
            _ => 0,
        }
    }
}

impl Record for Txn {
    const KIND: &'static str = "txn";
    const PREFIX: &'static str = "t";
    fn id(&self) -> &str {
        &self.id
    }
    fn updated(&self) -> i64 {
        self.updated
    }
    fn meta(&self) -> &Meta {
        &self.meta
    }
    fn meta_mut(&mut self) -> &mut Meta {
        &mut self.meta
    }
    fn fields(&self) -> Obj {
        let mut o = json!({
            "id": self.id, "type": self.kind, "cents": self.cents, "account": self.account,
            "toAccount": self.to_account, "category": self.category, "date": self.date, "note": self.note,
            "receipt": self.receipt, "group": self.group, "goal": self.goal, "recurring": self.recurring,
            "updated": self.updated,
        })
        .as_object()
        .cloned()
        .unwrap_or_default();
        put_extra(&mut o, &self.extra);
        o
    }
    fn read(o: &Obj) -> Result<Txn, Bad> {
        Ok(Txn {
            id: need_id(o)?,
            kind: j::need_text(o, "type")?,
            cents: j::need_int(o, "cents")?,
            account: j::need_text(o, "account")?,
            to_account: j::text(o, "toAccount", "")?,
            category: j::text(o, "category", "")?,
            date: j::need_text(o, "date")?,
            note: j::text(o, "note", "")?,
            receipt: j::text(o, "receipt", "")?,
            group: j::text(o, "group", "")?,
            goal: j::text(o, "goal", "")?,
            recurring: j::text(o, "recurring", "")?,
            updated: j::int(o, "updated", 0)?,
            extra: j::others(o, &TXN_FIELDS),
            meta: Meta::read(o.get("meta").and_then(Value::as_object)),
        })
    }
    fn sound(&self) -> bool {
        short(&self.id, 100)
            && TYPES.contains(&self.kind.as_str())
            && (1..=MAX_IMPORT).contains(&self.cents)
            && self.day().is_some()
            && short(&self.note, 500)
    }
}

/// A plan line: what's planned for one category of one account in one period.
#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    /// Its id.
    pub id: String,
    /// The period's first day, `yyyy-MM-dd`.
    pub period: String,
    /// The account ("" for money in).
    pub account: String,
    /// The category.
    pub category: String,
    /// What's planned.
    pub cents: i64,
    /// Budget sheet only: what was typed into Spent (it wins over what's logged).
    pub typed_spent: Option<i64>,
    /// Last changed, milliseconds.
    pub updated: i64,
    /// Fields from newer apps.
    pub extra: Obj,
    /// Sync details.
    pub meta: Meta,
}

const PLAN_FIELDS: [&str; 8] = [
    "id",
    "period",
    "account",
    "category",
    "cents",
    "typedSpent",
    "updated",
    "meta",
];

impl Plan {
    /// A new plan line.
    pub fn new(
        id: &str,
        period: &str,
        account: &str,
        category: &str,
        cents: i64,
        updated: i64,
    ) -> Plan {
        Plan {
            id: id.into(),
            period: period.into(),
            account: account.into(),
            category: category.into(),
            cents,
            typed_spent: None,
            updated,
            extra: Obj::new(),
            meta: Meta::default(),
        }
    }

    /// `period|account|category`: two lines with the same key are the same line.
    pub fn key(&self) -> String {
        format!("{}|{}|{}", self.period, self.account, self.category)
    }
}

impl Record for Plan {
    const KIND: &'static str = "plan";
    const PREFIX: &'static str = "p";
    fn id(&self) -> &str {
        &self.id
    }
    fn updated(&self) -> i64 {
        self.updated
    }
    fn meta(&self) -> &Meta {
        &self.meta
    }
    fn meta_mut(&mut self) -> &mut Meta {
        &mut self.meta
    }
    fn fields(&self) -> Obj {
        let mut o = json!({
            "id": self.id, "period": self.period, "account": self.account, "category": self.category,
            "cents": self.cents, "typedSpent": self.typed_spent, "updated": self.updated,
        })
        .as_object()
        .cloned()
        .unwrap_or_default();
        put_extra(&mut o, &self.extra);
        o
    }
    fn read(o: &Obj) -> Result<Plan, Bad> {
        Ok(Plan {
            id: need_id(o)?,
            period: j::need_text(o, "period")?,
            account: j::need_text(o, "account")?,
            category: j::need_text(o, "category")?,
            cents: j::need_int(o, "cents")?,
            typed_spent: j::maybe_int(o, "typedSpent")?,
            updated: j::int(o, "updated", 0)?,
            extra: j::others(o, &PLAN_FIELDS),
            meta: Meta::read(o.get("meta").and_then(Value::as_object)),
        })
    }
    fn sound(&self) -> bool {
        (0..=MAX_IMPORT).contains(&self.cents)
    }
}

/// A bill, pay or regular transfer (the file and server call it `recurring` and `bill`).
#[derive(Debug, Clone, PartialEq)]
pub struct Recurring {
    /// Its id.
    pub id: String,
    /// What it's called.
    pub title: String,
    /// [`EXPENSE`], [`INCOME`] or [`TRANSFER`].
    pub kind: String,
    /// How much.
    pub cents: i64,
    /// From (or into, for pay).
    pub account: String,
    /// A transfer's other account.
    pub to_account: String,
    /// Its category.
    pub category: String,
    /// One of [`repeat::ALL`].
    pub repeat: String,
    /// The next day it's due, `yyyy-MM-dd`.
    pub next: String,
    /// The day of the month it keeps (0: the next day's own).
    pub day_of_month: i64,
    /// Puts itself down on the day (else it reminds and waits to be marked paid).
    pub auto: bool,
    /// The note.
    pub note: String,
    /// Last changed, milliseconds.
    pub updated: i64,
    /// Fields from newer apps.
    pub extra: Obj,
    /// Sync details.
    pub meta: Meta,
}

const RECURRING_FIELDS: [&str; 14] = [
    "id",
    "title",
    "type",
    "cents",
    "account",
    "toAccount",
    "category",
    "repeat",
    "next",
    "dayOfMonth",
    "auto",
    "note",
    "updated",
    "meta",
];

impl Recurring {
    /// Its next day, when it's a real one.
    pub fn next_day(&self) -> Option<jiff::civil::Date> {
        dates::parse(&self.next)
    }
}

impl Record for Recurring {
    const KIND: &'static str = "bill";
    const PREFIX: &'static str = "r";
    fn id(&self) -> &str {
        &self.id
    }
    fn updated(&self) -> i64 {
        self.updated
    }
    fn meta(&self) -> &Meta {
        &self.meta
    }
    fn meta_mut(&mut self) -> &mut Meta {
        &mut self.meta
    }
    fn fields(&self) -> Obj {
        let mut o = json!({
            "id": self.id, "title": self.title, "type": self.kind, "cents": self.cents, "account": self.account,
            "toAccount": self.to_account, "category": self.category, "repeat": self.repeat, "next": self.next,
            "dayOfMonth": self.day_of_month, "auto": self.auto, "note": self.note, "updated": self.updated,
        })
        .as_object()
        .cloned()
        .unwrap_or_default();
        put_extra(&mut o, &self.extra);
        o
    }
    fn read(o: &Obj) -> Result<Recurring, Bad> {
        Ok(Recurring {
            id: need_id(o)?,
            title: j::need_text(o, "title")?,
            kind: j::text(o, "type", EXPENSE)?,
            cents: j::need_int(o, "cents")?,
            account: j::need_text(o, "account")?,
            to_account: j::text(o, "toAccount", "")?,
            category: j::text(o, "category", "")?,
            repeat: j::text(o, "repeat", repeat::MONTHLY)?,
            next: j::need_text(o, "next")?,
            day_of_month: j::int(o, "dayOfMonth", 0)?,
            auto: j::flag(o, "auto", false)?,
            note: j::text(o, "note", "")?,
            updated: j::int(o, "updated", 0)?,
            extra: j::others(o, &RECURRING_FIELDS),
            meta: Meta::read(o.get("meta").and_then(Value::as_object)),
        })
    }
    fn sound(&self) -> bool {
        (1..=MAX_IMPORT).contains(&self.cents)
            && repeat::is_valid(&self.repeat)
            && self.next_day().is_some()
    }
}

/// A savings goal.
#[derive(Debug, Clone, PartialEq)]
pub struct Goal {
    /// Its id.
    pub id: String,
    /// What it's for.
    pub name: String,
    /// How much.
    pub target_cents: i64,
    /// The saving account the money is in, or "".
    pub account: String,
    /// Saved before it was added here.
    pub saved_cents: i64,
    /// Want it by, `yyyy-MM-dd` or "".
    pub by: String,
    /// Done.
    pub done: bool,
    /// Last changed, milliseconds.
    pub updated: i64,
    /// Fields from newer apps.
    pub extra: Obj,
    /// Sync details.
    pub meta: Meta,
}

const GOAL_FIELDS: [&str; 9] = [
    "id",
    "name",
    "targetCents",
    "account",
    "savedCents",
    "by",
    "done",
    "updated",
    "meta",
];

impl Record for Goal {
    const KIND: &'static str = "goal";
    const PREFIX: &'static str = "g";
    fn id(&self) -> &str {
        &self.id
    }
    fn updated(&self) -> i64 {
        self.updated
    }
    fn meta(&self) -> &Meta {
        &self.meta
    }
    fn meta_mut(&mut self) -> &mut Meta {
        &mut self.meta
    }
    fn fields(&self) -> Obj {
        let mut o = json!({
            "id": self.id, "name": self.name, "targetCents": self.target_cents, "account": self.account,
            "savedCents": self.saved_cents, "by": self.by, "done": self.done, "updated": self.updated,
        })
        .as_object()
        .cloned()
        .unwrap_or_default();
        put_extra(&mut o, &self.extra);
        o
    }
    fn read(o: &Obj) -> Result<Goal, Bad> {
        Ok(Goal {
            id: need_id(o)?,
            name: j::need_text(o, "name")?,
            target_cents: j::need_int(o, "targetCents")?,
            account: j::text(o, "account", "")?,
            saved_cents: j::int(o, "savedCents", 0)?,
            by: j::text(o, "by", "")?,
            done: j::flag(o, "done", false)?,
            updated: j::int(o, "updated", 0)?,
            extra: j::others(o, &GOAL_FIELDS),
            meta: Meta::read(o.get("meta").and_then(Value::as_object)),
        })
    }
    fn sound(&self) -> bool {
        (1..=MAX_IMPORT).contains(&self.target_cents)
    }
}

/// One item on a receipt: C4 gives each its own account.
#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    /// Its name.
    pub name: String,
    /// What it cost.
    pub cents: i64,
    /// Its category, or "".
    pub category: String,
    /// Its account (0.2.1 set every item's to the receipt's one).
    pub account: String,
    /// Fields from newer apps.
    pub extra: Obj,
}

impl Item {
    /// An item.
    pub fn new(name: &str, cents: i64, category: &str, account: &str) -> Item {
        Item {
            name: name.into(),
            cents,
            category: category.into(),
            account: account.into(),
            extra: Obj::new(),
        }
    }

    fn read(o: &Obj) -> Result<Item, Bad> {
        Ok(Item {
            name: j::need_text(o, "name")?,
            cents: j::need_int(o, "cents")?,
            category: j::text(o, "category", "")?,
            account: j::text(o, "account", "")?,
            extra: j::others(o, &["name", "cents", "category", "account"]),
        })
    }

    fn json(&self) -> Value {
        let mut o = json!({"name": self.name, "cents": self.cents, "category": self.category, "account": self.account})
            .as_object()
            .cloned()
            .unwrap_or_default();
        put_extra(&mut o, &self.extra);
        Value::Object(o)
    }
}

/// A receipt's photo: its SHA-256 (base64url, 43 characters), type and size.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhotoRef {
    /// SHA-256, base64url without padding.
    pub hash: String,
    /// "image/jpeg".
    pub kind: String,
    /// Bytes.
    pub size: i64,
}

impl PhotoRef {
    fn read(o: &Obj) -> Result<PhotoRef, Bad> {
        Ok(PhotoRef {
            hash: j::need_text(o, "hash")?,
            kind: j::text(o, "type", "image/jpeg")?,
            size: j::int(o, "size", 0)?,
        })
    }

    fn json(&self) -> Value {
        json!({"hash": self.hash, "type": self.kind, "size": self.size})
    }
}

/// A scanned receipt.
#[derive(Debug, Clone, PartialEq)]
pub struct Receipt {
    /// Its id (its entries' `receipt` and `group`).
    pub id: String,
    /// The shop.
    pub shop: String,
    /// `yyyy-MM-dd`.
    pub date: String,
    /// What the items add up to when saved.
    pub total_cents: i64,
    /// The items.
    pub items: Vec<Item>,
    /// 0.2.1's old picture name (this phone only).
    pub image: String,
    /// 0.2.1's old picture hash (this phone only).
    pub hash: String,
    /// The text read off it (this phone only: it can hold shop numbers and card digits).
    pub text: String,
    /// Its photos, up to 4.
    pub files: Vec<PhotoRef>,
    /// Last changed, milliseconds.
    pub updated: i64,
    /// Fields from newer apps.
    pub extra: Obj,
    /// Sync details.
    pub meta: Meta,
}

const RECEIPT_FIELDS: [&str; 11] = [
    "id",
    "shop",
    "date",
    "totalCents",
    "items",
    "image",
    "hash",
    "text",
    "files",
    "updated",
    "meta",
];

/// What a receipt keeps on this phone only: never sent or exported.
pub const RECEIPT_PRIVATE: [&str; 3] = ["image", "hash", "text"];

impl Receipt {
    /// A new receipt.
    pub fn new(id: &str, shop: &str, date: &str, updated: i64) -> Receipt {
        Receipt {
            id: id.into(),
            shop: shop.into(),
            date: date.into(),
            total_cents: 0,
            items: Vec::new(),
            image: String::new(),
            hash: String::new(),
            text: String::new(),
            files: Vec::new(),
            updated,
            extra: Obj::new(),
            meta: Meta::default(),
        }
    }
}

impl Record for Receipt {
    const KIND: &'static str = "receipt";
    const PREFIX: &'static str = "x";
    fn id(&self) -> &str {
        &self.id
    }
    fn updated(&self) -> i64 {
        self.updated
    }
    fn meta(&self) -> &Meta {
        &self.meta
    }
    fn meta_mut(&mut self) -> &mut Meta {
        &mut self.meta
    }
    fn fields(&self) -> Obj {
        let mut o = json!({
            "id": self.id, "shop": self.shop, "date": self.date, "totalCents": self.total_cents,
            "items": self.items.iter().map(Item::json).collect::<Vec<_>>(),
            "image": self.image, "hash": self.hash, "text": self.text,
            "files": self.files.iter().map(PhotoRef::json).collect::<Vec<_>>(),
            "updated": self.updated,
        })
        .as_object()
        .cloned()
        .unwrap_or_default();
        put_extra(&mut o, &self.extra);
        o
    }
    fn read(o: &Obj) -> Result<Receipt, Bad> {
        Ok(Receipt {
            id: need_id(o)?,
            shop: j::text(o, "shop", "")?,
            date: j::text(o, "date", "")?,
            total_cents: j::int(o, "totalCents", 0)?,
            items: j::objects(o, "items")?
                .into_iter()
                .map(Item::read)
                .collect::<Result<_, _>>()?,
            image: j::text(o, "image", "")?,
            hash: j::text(o, "hash", "")?,
            text: j::text(o, "text", "")?,
            files: j::objects(o, "files")?
                .into_iter()
                .map(PhotoRef::read)
                .collect::<Result<_, _>>()?,
            updated: j::int(o, "updated", 0)?,
            extra: j::others(o, &RECEIPT_FIELDS),
            meta: Meta::read(o.get("meta").and_then(Value::as_object)),
        })
    }
    fn sound(&self) -> bool {
        short(&self.id, 100)
            && short(&self.shop, 100)
            && self.items.len() <= 1000
            && (0..=MAX_IMPORT).contains(&self.total_cents)
            && self
                .items
                .iter()
                .all(|i| (0..=MAX_IMPORT).contains(&i.cents) && short(&i.name, 200))
            && dates::parse(&self.date).is_some()
    }
}

/// A deletion Plenty Connect hasn't heard about yet (0.2.1's `deleted.json`).
#[derive(Debug, Clone, PartialEq)]
pub struct Tomb {
    /// The deleted record's id.
    pub id: String,
    /// Its kind ([`Record::KIND`]).
    pub kind: String,
    /// Its revision on the server.
    pub rev: i64,
    /// When it was deleted.
    pub updated: i64,
}

impl Tomb {
    /// Reads one.
    pub fn read(o: &Obj) -> Result<Tomb, Bad> {
        Ok(Tomb {
            id: need_id(o)?,
            kind: j::need_text(o, "kind")?,
            rev: j::int(o, "rev", 0)?,
            updated: j::int(o, "updated", 0)?,
        })
    }

    /// As 0.2.1 writes it.
    pub fn json(&self) -> Value {
        json!({"id": self.id, "kind": self.kind, "rev": self.rev, "updated": self.updated, "meta": Meta::default().json()})
    }
}

/// A record with a change laid over it (from a newer app or the server): a field in `change` replaces this one's,
/// `null` clears it to its default, and a field `change` lacks is left alone. Unreadable results keep `r` as it was.
pub fn changed<R: Record>(r: &R, change: &Obj) -> Result<R, Bad> {
    let mut merged = j::overlay(&r.fields(), change);
    merged.insert("id".into(), Value::String(r.id().to_string()));
    let mut out = R::read(&merged)?;
    *out.meta_mut() = r.meta().clone();
    Ok(out)
}

/// Reads a whole list, leaving out each record that can't be read (one bad record never stops the rest).
pub fn read_list<R: Record>(items: &[Value]) -> Vec<R> {
    items
        .iter()
        .filter_map(Value::as_object)
        .filter_map(|o| R::read(o).ok())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn o(v: Value) -> Obj {
        v.as_object().cloned().unwrap()
    }

    #[test]
    fn a_0_2_1_entry_reads_and_writes_back_the_same() {
        let line = r#"{"id":"t1","type":"expense","cents":1250,"account":"a_spending","toAccount":"","category":"c_groceries","date":"2026-12-01","note":"Milk","receipt":"","group":"","goal":"","recurring":"","updated":1765000000000,"meta":{"remote":"txn.t1","rev":4,"dirty":false,"ownerId":"","share":"private","viewOnly":false,"phoneOnly":false}}"#;
        let v: Value = serde_json::from_str(line).unwrap();
        let t = Txn::read(v.as_object().unwrap()).unwrap();
        assert_eq!(t.cents, 1250);
        assert_eq!(t.meta.rev, 4);
        assert!(!t.meta.dirty);
        assert_eq!(
            serde_json::to_string(&Value::Object(t.stored())).unwrap(),
            line
        );
    }

    #[test]
    fn unknown_fields_are_kept_and_null_clears() {
        let a = Account::read(&o(
            json!({"id": "a1", "name": "Lexi", "colour": 4_294_967_295_u32, "flavour": "new"}),
        ))
        .unwrap();
        assert_eq!(a.colour, -1);
        assert_eq!(a.fields().get("flavour"), Some(&json!("new")));
        assert!(a.meta.dirty);
        let b = changed(&a, &o(json!({"purpose": "Pets", "flavour": null}))).unwrap();
        assert_eq!(b.purpose, "Pets");
        assert_eq!(b.name, "Lexi");
        assert!(!b.fields().contains_key("flavour"));
    }

    #[test]
    fn wrong_kinds_are_refused_as_0_2_1_refused_them() {
        assert!(Txn::read(&o(json!({"id": "t", "type": "expense", "cents": 12.5, "account": "a", "date": "2026-12-01"}))).is_err());
        assert!(Account::read(&o(json!({"id": "a", "name": "A"}))).is_err());
        assert!(Txn::read(&o(
            json!({"type": "expense", "cents": 1, "account": "a", "date": "2026-12-01"})
        ))
        .is_err());
        let list = vec![
            json!({"id": "g", "name": "Trip", "targetCents": 100}),
            json!(3),
            json!({"id": "h"}),
        ];
        assert_eq!(read_list::<Goal>(&list).len(), 1);
    }

    // DataTest.anOldReceiptWithoutFilesStillLoads
    #[test]
    fn an_old_receipt_without_files_still_loads() {
        let r = Receipt::read(&o(
            json!({"id": "x1", "shop": "IGA", "date": "2026-12-01", "totalCents": 500}),
        ))
        .unwrap();
        assert!(r.files.is_empty());
        assert!(r.sound());
    }

    #[test]
    fn checks_before_bringing_in() {
        let mut t = Txn::new("t1", EXPENSE, 0, "a", "2026-12-01", 0);
        assert!(!t.sound());
        t.cents = 1;
        assert!(t.sound());
        t.date = "1/12/2026".into();
        assert!(!t.sound());
        let p = Plan::new("p", "2026-12-01", "", "c_pay", 340_000, 0);
        assert_eq!(p.key(), "2026-12-01||c_pay");
        assert_eq!(p.fields().get("typedSpent"), Some(&Value::Null));
    }
}
