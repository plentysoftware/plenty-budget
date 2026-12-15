//! Receipts (handover §8.6, §5.9): the text read off a till receipt turned into a shop, a day, a total and items
//! (what it can't be sure of it leaves out, so Check receipt asks), the category suggested by the shop, up to four
//! photos a receipt with their items added in turn (S5), items each on their own account (C4), the check line, the
//! duplicate question, and the entries a saved receipt makes. Pure: no camera, no phone, nothing logged.

use std::sync::OnceLock;

use jiff::civil::Date;
use regex::Regex;

use crate::dates;
use crate::ids::Ids;
use crate::money::{self, Style};
use crate::record::{Item, Receipt, Txn, EXPENSE};
use crate::words::fill;

/// The most photos one receipt keeps (S5).
pub const MAX_PHOTOS: usize = 4;

/// One line read as an item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    /// Its name, tidied.
    pub name: String,
    /// Its price.
    pub cents: i64,
}

/// What the reader found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parsed {
    /// The shop ("" when unsure).
    pub shop: String,
    /// The day, when sure.
    pub date: Option<Date>,
    /// The total, when found.
    pub total: Option<i64>,
    /// The items.
    pub items: Vec<Line>,
}

impl Parsed {
    /// What the items add up to.
    pub fn items_total(&self) -> i64 {
        self.items.iter().map(|i| i.cents).sum()
    }
}

struct Patterns {
    price: Regex,
    skip: Regex,
    total_word: Regex,
    not_total: Regex,
    discount: Regex,
    header_skip: Regex,
    numeric: Regex,
    iso: Regex,
    named: Regex,
    code: Regex,
    times: Regex,
    stuck: Regex,
    spaced: Regex,
    lost_point: Regex,
}

// every pattern here is fixed and built by the tests, so it can't fail on a phone
#[allow(clippy::expect_used)]
fn re(s: &str) -> Regex {
    Regex::new(s).expect("a fixed pattern")
}

fn p() -> &'static Patterns {
    static P: OnceLock<Patterns> = OnceLock::new();
    P.get_or_init(|| Patterns {
        price: re(r"(-)?\s*\$?\s*(\d{1,5})[.,](\d{2})\s*(-)?\s*[A-Za-z]{0,2}\s*$"),
        skip: re(r"(?i)\b(sub\s*-?\s*total|total|gst|tax|change|cash|visa|master\s*card|mastercard|eftpos|card|tender|rounding|round|balance|amount|due|paid|savings|saved|points|rewards|member|payment|surcharge|tip)\b"),
        total_word: re(r"(?i)\b(grand\s+total|total\s+due|total|amount\s+due|balance\s+due|total\s+payable|amount\s+payable)\b"),
        not_total: re(r"(?i)\b(sub\s*-?\s*total|gst|tax|savings|saved|items|points|discount)\b"),
        discount: re(r"(?i)\b(discount|special|saving|savings|off|coupon|promo|redeem)\b"),
        header_skip: re(r"(?i)(tax\s*invoice|invoice|receipt|abn|a\.b\.n|store\s*(no|number)|phone|tel|www\.|http|thank|welcome|open|trading|\bpos\b|till|cashier|operator)"),
        numeric: re(r"\b(\d{1,2})[/\-.](\d{1,2})[/\-.](\d{4}|\d{2})\b"),
        iso: re(r"\b(\d{4})-(\d{2})-(\d{2})\b"),
        named: re(r"(?i)\b(\d{1,2})\s*(jan|feb|mar|apr|may|jun|jul|aug|sep|oct|nov|dec)[a-z]*\.?,?\s*(\d{4}|\d{2})\b"),
        code: re(r"^\s*\d{4,}\s+"),
        times: re(r"^\s*\d+\s*[xX@]\s*\$?[\d.,]*\s*"),
        stuck: re(r"([A-Za-z])(-?\$?\d{1,5}[.,]\d{2}\s*-?\s*[A-Za-z]{0,2})$"),
        spaced: re(r"^(.*[A-Za-z].*\s\$?\d{1,5}) (\d{2}\s*-?\s*[A-Za-z]{0,2})$"),
        lost_point: re(r"^(.*[A-Za-z].*\s\$?)(\d{1,3})(\d{2})$"),
    })
}

/// Reads the text off a receipt. `today` keeps days in the future out.
pub fn parse(text: &str, today: Date) -> Parsed {
    let lines: Vec<String> = text
        .lines()
        .map(|l| mend(&l.split_whitespace().collect::<Vec<_>>().join(" ")))
        .filter(|l| !l.is_empty())
        .collect();
    let total = total(&lines);
    Parsed {
        shop: shop(&lines),
        date: date(&lines, today),
        total,
        items: with_lost_points(&lines, total),
    }
}

/// The items, and those whose price lost its point to the text reader ("DOG BISCUITS 3KG 1800" for 18.00, the Pixel
/// check on thermal-style print) taken in only when they make the items add up exactly to the receipt's total, so a
/// bare number on a line ("TEA BAGS 100") is never guessed into a price.
fn with_lost_points(lines: &[String], total: Option<i64>) -> Vec<Line> {
    let found = items(lines);
    let Some(total) = total else { return found };
    let sum: i64 = found.iter().map(|l| l.cents).sum();
    if sum >= total {
        return found;
    }
    let mended: Vec<String> = lines
        .iter()
        .map(|l| {
            if price_of(l).is_some() || p().skip.is_match(l) || p().header_skip.is_match(l) {
                return l.clone();
            }
            match p().lost_point.captures(l) {
                Some(c) => format!(
                    "{}{}.{}",
                    c.get(1).map_or("", |m| m.as_str()),
                    c.get(2).map_or("", |m| m.as_str()),
                    c.get(3).map_or("", |m| m.as_str())
                ),
                None => l.clone(),
            }
        })
        .collect();
    let again = items(&mended);
    if again.iter().map(|l| l.cents).sum::<i64>() == total {
        again
    } else {
        found
    }
}

/// Two slips a phone's text reader makes at a price, mended before reading: a price stuck to the word before it
/// ("TOTAL51.47") and a point read as a space ("GARDEN HOSE 24 00"), the second only on a line with letters and no
/// other price.
pub fn mend(line: &str) -> String {
    let a = p().stuck.replace(line, "$1 $2").to_string();
    if p().price.is_match(&a) {
        return a;
    }
    p().spaced.replace(&a, "$1.$2").to_string()
}

fn shop(lines: &[String]) -> String {
    for l in lines.iter().take(6) {
        let letters = l.chars().filter(|c| c.is_alphabetic()).count();
        if letters < 3 || p().header_skip.is_match(l) || p().price.is_match(l) {
            continue;
        }
        if l.chars().filter(char::is_ascii_digit).count() > letters {
            continue;
        }
        return tidy(&l.chars().take(40).collect::<String>());
    }
    String::new()
}

/// Trims odd marks off a name and, when it's all capitals, makes it "Like This".
pub fn tidy(s: &str) -> String {
    let t = s.trim_matches(|c| matches!(c, ' ' | '-' | '*' | '.' | ':' | '#'));
    let letters: Vec<char> = t.chars().filter(|c| c.is_alphabetic()).collect();
    if !letters.is_empty() && letters.iter().all(|c| c.is_uppercase()) {
        return t
            .to_lowercase()
            .split(' ')
            .map(|w| {
                let mut c = w.chars();
                match c.next() {
                    Some(f) => f.to_uppercase().chain(c).collect(),
                    None => String::new(),
                }
            })
            .collect::<Vec<_>>()
            .join(" ");
    }
    t.to_string()
}

fn ok(y: &str, m: i64, d: &str, today: Date) -> Option<Date> {
    let y: i64 = y.parse().ok()?;
    let d: i64 = d.parse().ok()?;
    let year = if y < 100 { 2000 + y } else { y };
    let day = Date::new(
        i16::try_from(year).ok()?,
        i8::try_from(m).ok()?,
        i8::try_from(d).ok()?,
    )
    .ok()?;
    (day <= dates::add_days(today, 1) && day.year() >= 2000).then_some(day)
}

/// The receipt's day: the first line with one (year first, then "5 Mar 2026", then day first), never after
/// tomorrow.
pub fn date(lines: &[String], today: Date) -> Option<Date> {
    const MONTHS: [&str; 12] = [
        "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
    ];
    for l in lines {
        if let Some(c) = p().iso.captures(l) {
            if let Some(d) = ok(&c[1], c[2].parse().unwrap_or(0), &c[3], today) {
                return Some(d);
            }
        }
        if let Some(c) = p().named.captures(l) {
            let m = MONTHS
                .iter()
                .position(|x| c[2].eq_ignore_ascii_case(x))
                .map(|i| i64::try_from(i).unwrap_or(0) + 1)
                .unwrap_or(0);
            if let Some(d) = ok(&c[3], m, &c[1], today) {
                return Some(d);
            }
        }
        if let Some(c) = p().numeric.captures(l) {
            if let Some(d) = ok(&c[3], c[2].parse().unwrap_or(0), &c[1], today) {
                return Some(d);
            }
        }
    }
    None
}

/// The cents at a line's end, negative with a minus before or after it; `None` when the line has no price.
pub fn price_of(line: &str) -> Option<i64> {
    let c = p().price.captures(line)?;
    let v = c[2].parse::<i64>().ok()? * 100 + c[3].parse::<i64>().ok()?;
    Some(if c.get(1).is_some() || c.get(4).is_some() {
        -v
    } else {
        v
    })
}

fn name_of(line: &str) -> &str {
    match p().price.find(line) {
        Some(m) => line.get(..m.start()).unwrap_or(line),
        None => line,
    }
}

fn total(lines: &[String]) -> Option<i64> {
    lines
        .iter()
        .filter(|l| p().total_word.is_match(l) && !p().not_total.is_match(l))
        .filter_map(|l| price_of(l))
        .filter(|c| *c > 0)
        .max()
}

fn items(lines: &[String]) -> Vec<Line> {
    let mut out: Vec<Line> = Vec::new();
    // a line with a name and no price, for a priced line under it that has no name of its own: a petrol receipt's
    // "PUMP 3 UNLEADED 91" over "38.52L @ 189.9  73.15" (the Pixel check, 15 Dec 2026)
    let mut above: Option<String> = None;
    for l in lines {
        let Some(cents) = price_of(l) else {
            let letters = l.chars().filter(|c| c.is_alphabetic()).count();
            above = (letters >= 3 && !p().skip.is_match(l) && !p().header_skip.is_match(l))
                .then(|| l.clone());
            continue;
        };
        let named_above = above.take();
        if p().skip.is_match(l) && !p().discount.is_match(l) {
            continue;
        }
        let raw = name_of(l);
        let a = p().code.replace(raw, "");
        let b = p().times.replace(&a, "");
        let own = b.trim_matches(|c| matches!(c, ' ' | '-' | '*' | '.' | ':' | '$'));
        let name: &str = if own.chars().filter(|c| c.is_alphabetic()).count() < 2 {
            match named_above.as_deref() {
                Some(n) if cents > 0 => n.trim(),
                _ => continue,
            }
        } else {
            own
        };
        if cents < 0 {
            // a discount takes money off the item above it
            if let Some(last) = out.last_mut() {
                if last.cents + cents > 0 {
                    last.cents += cents;
                }
            }
            continue;
        }
        if cents == 0 || (p().discount.is_match(name) && !out.is_empty()) {
            continue;
        }
        out.push(Line {
            name: tidy(&name.chars().take(60).collect::<String>()),
            cents,
        });
    }
    out
}

/// The category suggested by a shop's name (0.2.1's list, in its order), or "".
pub fn category_for(shop: &str) -> &'static str {
    let s = shop.to_lowercase();
    let has = |w: &[&str]| w.iter().any(|x| s.contains(x));
    if has(&[
        "woolworths",
        "coles",
        "aldi",
        "iga",
        "foodworks",
        "costco",
        "harris farm",
        "fruit",
        "butcher",
        "bakery",
    ]) {
        "c_groceries"
    } else if has(&[
        "bp ", "shell", "ampol", "caltex", "7-eleven", "7 eleven", "united", "liberty", "puma",
        "petrol", "fuel", "servo",
    ]) {
        "c_petrol"
    } else if has(&[
        "chemist",
        "pharmacy",
        "priceline",
        "medical",
        "doctor",
        "dental",
    ]) {
        "c_health"
    } else if has(&[
        "mcdonald",
        "kfc",
        "hungry jack",
        "domino",
        "subway",
        "cafe",
        "coffee",
        "bar ",
        "pub",
        "restaurant",
        "pizza",
        "sushi",
        "thai",
    ]) {
        "c_eating"
    } else if has(&[
        "bunnings",
        "kmart",
        "big w",
        "target",
        "officeworks",
        "jb hi",
        "k-mart",
    ]) {
        "c_daytoday"
    } else {
        ""
    }
}

/// Check receipt while it's being checked: the shop, day, total and items (each with its category and account).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Draft {
    /// The shop.
    pub shop: String,
    /// The day.
    pub date: Date,
    /// The receipt's own total, when one was read.
    pub total: Option<i64>,
    /// Paid from: every item's account to start.
    pub paid_from: String,
    /// The items: name, cents, category, account.
    pub items: Vec<(String, i64, String, String)>,
    /// Photos added (hashes), up to [`MAX_PHOTOS`].
    pub photos: Vec<String>,
}

impl Draft {
    /// A draft from the first photo's reading: `category` is the suggestion for the shop when that category is in
    /// use (else ""), every item on `paid_from`.
    pub fn new(parsed: &Parsed, today: Date, paid_from: &str, category: &str) -> Draft {
        let mut d = Draft {
            shop: parsed.shop.clone(),
            date: parsed.date.unwrap_or(today),
            total: parsed.total,
            paid_from: paid_from.into(),
            items: Vec::new(),
            photos: Vec::new(),
        };
        d.add_items(parsed, category);
        d
    }

    fn add_items(&mut self, parsed: &Parsed, category: &str) {
        for l in &parsed.items {
            self.items.push((
                l.name.clone(),
                l.cents,
                category.into(),
                self.paid_from.clone(),
            ));
        }
    }

    /// Another photo of a long receipt (S5): its items go under the others, and its total, when it has one,
    /// replaces the receipt's (the last photo's total wins). False at [`MAX_PHOTOS`].
    pub fn add_photo(&mut self, hash: &str, parsed: &Parsed, category: &str) -> bool {
        if self.photos.len() >= MAX_PHOTOS {
            return false;
        }
        if !hash.is_empty() && !self.photos.iter().any(|h| h == hash) {
            self.photos.push(hash.into());
        }
        self.add_items(parsed, category);
        if parsed.total.is_some() {
            self.total = parsed.total;
        }
        if self.shop.is_empty() {
            self.shop = parsed.shop.clone();
        }
        true
    }

    /// Paid from changed: every item still on the old account moves to the new one.
    pub fn set_paid_from(&mut self, account: &str) {
        let old = std::mem::replace(&mut self.paid_from, account.to_string());
        for i in &mut self.items {
            if i.3 == old {
                i.3 = account.to_string();
            }
        }
    }

    /// What the items with an amount add up to.
    pub fn items_total(&self) -> i64 {
        self.items.iter().map(|i| i.1.max(0)).sum()
    }

    /// The check line beside Add an item.
    pub fn check_line(&self, style: &Style) -> String {
        let sum = money::format(self.items_total(), style, false);
        match self.total {
            None => fill("sc_items_only", &[&sum]),
            Some(t) if t == self.items_total() => format!("✓ {}", fill("sc_adds_up_ok", &[&sum])),
            Some(t) => fill("sc_adds_up", &[&sum, &money::format(t, style, false)]),
        }
    }
}

/// The same shop (any letter case), day and total as a receipt already saved: ask before saving again.
pub fn looks_saved(receipts: &[Receipt], shop: &str, date: Date, total: i64) -> bool {
    let key = dates::key(date);
    receipts.iter().any(|r| {
        r.shop.trim().to_lowercase() == shop.trim().to_lowercase()
            && r.date == key
            && r.total_cents == total
    })
}

/// Saving: one receipt and one expense per item with an amount, each on its own account and category, all sharing
/// the receipt's group. `None` when nothing has an amount ("Add at least one item with an amount.").
pub fn save(
    draft: &Draft,
    files: Vec<crate::record::PhotoRef>,
    ids: &mut Ids,
    now_ms: i64,
) -> Option<(Receipt, Vec<Txn>)> {
    let lines: Vec<&(String, i64, String, String)> = draft
        .items
        .iter()
        .filter(|i| i.1 > 0 && i.1 <= crate::record::MAX_IMPORT && !i.3.is_empty())
        .collect();
    if lines.is_empty() {
        return None;
    }
    let mut r = Receipt::new(
        &ids.next("x"),
        draft.shop.trim(),
        &dates::key(draft.date),
        now_ms,
    );
    r.total_cents = lines.iter().map(|l| l.1).sum();
    r.items = lines
        .iter()
        .map(|l| Item::new(l.0.trim(), l.1, &l.2, &l.3))
        .collect();
    r.files = files.into_iter().take(MAX_PHOTOS).collect();
    let txns = lines
        .iter()
        .map(|l| {
            let mut t = Txn::new(&ids.next("t"), EXPENSE, l.1, &l.3, &r.date, now_ms);
            t.category = l.2.clone();
            t.note = if l.0.trim().is_empty() {
                r.shop.clone()
            } else {
                l.0.trim().to_string()
            };
            t.receipt = r.id.clone();
            t.group = r.id.clone();
            t
        })
        .collect();
    Some((r, txns))
}

/// Activity's line for a receipt's row: "3 categories · Spending and Lexi" (the accounts it touches).
pub fn row_line(txns: &[&Txn], account_name: impl Fn(&str) -> String) -> String {
    let mut cats: Vec<&str> = txns.iter().map(|t| t.category.as_str()).collect();
    cats.sort_unstable();
    cats.dedup();
    let mut accounts: Vec<String> = Vec::new();
    for t in txns {
        let n = account_name(&t.account);
        if !accounts.contains(&n) {
            accounts.push(n);
        }
    }
    let joined = match accounts.len() {
        0 => String::new(),
        1 => accounts.concat(),
        n => format!(
            "{} {} {}",
            accounts
                .get(..n - 1)
                .map(|a| a.join(", "))
                .unwrap_or_default(),
            crate::words::w("bd_and"),
            accounts.last().cloned().unwrap_or_default()
        ),
    };
    format!(
        "{} · {joined}",
        crate::words::count("sc_categories_n", i64::try_from(cats.len()).unwrap_or(0))
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lost_point_only_when_the_total_says_so() {
        let today = jiff::civil::date(2026, 12, 15);
        let text = "SHOP\nMILK 2L 3.40\nDISHWASH LIQUID 395\nDOG BISCUITS 3KG 1800\nTOTAL 25.35\n";
        let r = parse(text, today);
        assert_eq!(
            r.items.iter().map(|l| l.cents).collect::<Vec<_>>(),
            vec![340, 395, 1800]
        );
        // a bare number that doesn't make the total is left alone
        let r = parse("SHOP\nMILK 2L 3.40\nTEA BAGS 100\nTOTAL 7.90\n", today);
        assert_eq!(
            r.items.iter().map(|l| l.cents).collect::<Vec<_>>(),
            vec![340]
        );
    }

    #[test]
    fn a_line_named_above() {
        let text = "SERVO FUEL\n12/12/2026 07:48\nPUMP 3 UNLEADED 91\n38.52L @ 189.9 73.15\nCOFFEE LARGE 5.50\nTOTAL 78.65\n";
        let r = parse(text, jiff::civil::date(2026, 12, 15));
        assert_eq!(
            r.items
                .iter()
                .map(|l| (l.name.as_str(), l.cents))
                .collect::<Vec<_>>(),
            vec![("Pump 3 Unleaded 91", 7315), ("Coffee Large", 550)]
        );
        // a heading over a priced line that has its own name stays a heading
        let r = parse(
            "MILK 2L 3.40\nFRUIT AND VEG\nBANANAS 1.1KG 4.18\n",
            jiff::civil::date(2026, 12, 15),
        );
        assert_eq!(r.items.len(), 2);
        let r = parse("DOG BISCUITS 3KG 18.00\n", jiff::civil::date(2026, 12, 15));
        assert_eq!(r.items.first().map(|l| l.cents), Some(1800));
    }
    use jiff::civil::date as day;

    const SAMPLE: &str = "WOOLWORTHS TOWNSVILLE
ABN 88 000 014 675
Tax Invoice
07/12/2026 10:41
MILK 2L                 3.40
BREAD WHITE             2.80
1234567 CHEESE BLOCK    7.50
Member Discount        -1.00
APPLES                  4.20 T
SUBTOTAL               16.90
GST                     0.00
TOTAL                  16.90
VISA                   16.90
CHANGE                  0.00";

    fn today() -> Date {
        day(2026, 12, 7)
    }

    fn lines(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    // ReceiptParserTest.readsShopDateAndTotal
    #[test]
    fn reads_shop_date_and_total() {
        let r = parse(SAMPLE, today());
        assert_eq!(r.shop, "Woolworths Townsville");
        assert_eq!(r.date, Some(day(2026, 12, 7)));
        assert_eq!(r.total, Some(1690));
    }

    // ReceiptParserTest.readsItemsAndTakesDiscountOffTheItemAbove
    #[test]
    fn reads_items_and_takes_discounts_off() {
        let r = parse(SAMPLE, today());
        assert_eq!(
            r.items.iter().map(|i| i.name.as_str()).collect::<Vec<_>>(),
            vec!["Milk 2l", "Bread White", "Cheese Block", "Apples"]
        );
        assert_eq!(
            r.items.iter().map(|i| i.cents).collect::<Vec<_>>(),
            vec![340, 280, 650, 420]
        );
        assert_eq!(r.items_total(), 1690);
    }

    // ReceiptParserTest.datesInOtherShapes
    #[test]
    fn dates_in_other_shapes() {
        for s in ["5 Mar 2026", "05-03-26", "2026-03-05 14:00"] {
            assert_eq!(date(&lines(&[s]), today()), Some(day(2026, 3, 5)), "{s}");
        }
    }

    // ReceiptParserTest.futureAndImpossibleDatesAreLeftOut
    #[test]
    fn future_and_impossible_dates_left_out() {
        assert_eq!(date(&lines(&["31/02/2026"]), today()), None);
        assert_eq!(date(&lines(&["01/01/2030"]), today()), None);
    }

    // ReceiptParserTest.pricesAreWholeCents
    #[test]
    fn prices_are_whole_cents() {
        assert_eq!(price_of("COFFEE $12.50"), Some(1250));
        assert_eq!(price_of("DISCOUNT 1.50-"), Some(-150));
        assert_eq!(price_of("DISCOUNT -1.50"), Some(-150));
        assert_eq!(price_of("THANK YOU"), None);
    }

    // ReceiptParserTest.noPriceMeansNoItems
    #[test]
    fn no_price_no_items() {
        let r = parse("Hello\nThank you for shopping", today());
        assert!(r.items.is_empty());
        assert_eq!(r.total, None);
    }

    #[test]
    fn a_text_reader_s_slips_are_mended() {
        assert_eq!(mend("TOTAL51.47"), "TOTAL 51.47");
        assert_eq!(mend("APPLES PINK LADY5.50"), "APPLES PINK LADY 5.50");
        assert_eq!(mend("GARDEN HOSE 20M 24 00"), "GARDEN HOSE 20M 24.00");
        assert_eq!(mend("BANANAS 1 2KG 4 20"), "BANANAS 1 2KG 4.20");
        assert_eq!(mend("ABN 88 000 014 675"), "ABN 88 000 014 675");
        assert_eq!(mend("07/12/2026 10 41"), "07/12/2026 10 41");
        assert_eq!(mend("MILK 2L 3.40"), "MILK 2L 3.40");
        let r = parse(
            "BUNNINGS\nHOSE 24 00\nTOTAL24.00",
            jiff::civil::date(2026, 12, 7),
        );
        assert_eq!((r.items.len(), r.total), (1, Some(2400)));
    }

    #[test]
    fn categories_by_shop() {
        assert_eq!(category_for("Woolworths Townsville"), "c_groceries");
        assert_eq!(category_for("BP Connect"), "c_petrol");
        assert_eq!(category_for("Shell Coles Express"), "c_groceries");
        assert_eq!(category_for("Priceline Pharmacy"), "c_health");
        assert_eq!(category_for("Hungry Jack's"), "c_eating");
        assert_eq!(category_for("Bunnings Warehouse"), "c_daytoday");
        assert_eq!(category_for("Lexi's vet"), "");
    }

    #[test]
    fn two_photos_split_by_account_and_saved() {
        let first = parse("BUNNINGS\nHOSE 24.00\nDOG TREATS 9.95\n", today());
        let mut d = Draft::new(&first, today(), "a_spending", "c_daytoday");
        assert_eq!(d.date, today());
        d.add_photo("h1", &first, "c_daytoday");
        let mut d2 = Draft::new(&first, today(), "a_spending", "c_daytoday");
        let second = parse("NAILS 5.40\nTOTAL 39.35\n", today());
        assert!(d2.add_photo("h2", &second, "c_daytoday"));
        assert_eq!(d2.items.len(), 3);
        assert_eq!(d2.total, Some(3935));
        assert_eq!(
            d2.check_line(&Style::default()),
            "✓ Items add up to $39.35, the same as the receipt."
        );
        // Dog treats on Lexi; then Paid from moves only the items still on Spending
        d2.items[1].3 = "a_lexi".into();
        d2.set_paid_from("a_bills");
        assert_eq!(
            d2.items.iter().map(|i| i.3.as_str()).collect::<Vec<_>>(),
            vec!["a_bills", "a_lexi", "a_bills"]
        );
        let mut ids = Ids::new(b"r");
        let (r, txns) = save(&d2, vec![], &mut ids, 1).unwrap();
        assert_eq!(r.total_cents, 3935);
        assert_eq!(r.items[1].account, "a_lexi");
        assert_eq!(txns.len(), 3);
        assert!(txns.iter().all(|t| t.group == r.id && t.receipt == r.id));
        assert_eq!(txns[1].account, "a_lexi");
        assert_eq!(txns[0].note, "Hose");
        let refs: Vec<&Txn> = txns.iter().collect();
        let line = row_line(&refs, |a| match a {
            "a_lexi" => "Lexi".into(),
            _ => "Bills".into(),
        });
        assert_eq!(line, "1 category · Bills and Lexi");
        assert!(looks_saved(
            std::slice::from_ref(&r),
            " bunnings ",
            today(),
            3935
        ));
        assert!(!looks_saved(&[r], "Bunnings", today(), 3934));
        d.items.clear();
        assert!(save(&d, vec![], &mut ids, 1).is_none());
        // the fifth photo is refused
        let mut many = Draft::new(&first, today(), "a", "");
        for h in ["1", "2", "3", "4"] {
            assert!(many.add_photo(
                h,
                &Parsed {
                    shop: String::new(),
                    date: None,
                    total: None,
                    items: vec![]
                },
                ""
            ));
        }
        assert!(!many.add_photo("5", &first, ""));
    }
}
