//! Bring in a statement (handover §8.5): CSV, QIF and OFX (version 1's SGML and version 2's XML alike), chosen by
//! the file's name and then by its text. Money in is positive, money out negative, in whole cents. A line that
//! can't be read is left out, never guessed. Then only what isn't here yet is added.

use std::collections::HashMap;

use jiff::civil::Date;

use crate::dates;
use crate::ids::Ids;
use crate::record::{Txn, EXPENSE, INCOME};

/// The biggest file read (5 MB).
pub const MAX_BYTES: usize = 5 * 1024 * 1024;

/// One line of a statement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// The day.
    pub date: Date,
    /// Signed cents: money in above zero.
    pub cents: i64,
    /// What the bank called it (up to 120 characters).
    pub note: String,
}

/// Reads a statement: QIF by name or a leading `!Type`, OFX or QFX by name or a `<STMTTRN>`, else CSV.
pub fn parse(name: &str, text: &str) -> Vec<Row> {
    let body = text.strip_prefix('\u{feff}').unwrap_or(text);
    let lower = name.to_lowercase();
    if lower.ends_with(".qif") || body.trim_start().starts_with("!Type") {
        qif(body)
    } else if lower.ends_with(".ofx")
        || lower.ends_with(".qfx")
        || body.to_uppercase().contains("<STMTTRN>")
    {
        ofx(body)
    } else {
        csv(body)
    }
}

const MONTHS: [&str; 12] = [
    "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
];

fn make(y: i64, m: i64, d: i64) -> Option<Date> {
    let year = if y < 100 { 2000 + y } else { y };
    Date::new(
        i16::try_from(year).ok()?,
        i8::try_from(m).ok()?,
        i8::try_from(d).ok()?,
    )
    .ok()
}

/// Leading digits of `s` (up to `max`), and what follows.
fn digits(s: &str, min: usize, max: usize) -> Option<(i64, &str)> {
    let n = s.chars().take_while(char::is_ascii_digit).count().min(max);
    if n < min {
        return None;
    }
    Some((s.get(..n)?.parse().ok()?, s.get(n..)?))
}

fn sep<'a>(s: &'a str, marks: &[char]) -> Option<&'a str> {
    let c = s.chars().next()?;
    if marks.contains(&c) {
        s.get(c.len_utf8()..)
    } else {
        None
    }
}

/// A statement's day: year first ("2026-03-05", "20260305…"), else day first (Australian: "5/3/26", "05-03-2026"),
/// else "5 Mar 2026". Two-digit years are 20xx. `None` when it isn't a real day.
pub fn date(raw: &str) -> Option<Date> {
    let t = raw.trim().replace('\'', "/");
    let t = t.as_str();
    // year first, with marks
    if let Some((y, r)) = digits(t, 4, 4) {
        if let Some(r) = sep(r, &['-', '/', '.']) {
            if let Some((m, r)) = digits(r, 1, 2) {
                if let Some(r) = sep(r, &['-', '/', '.']) {
                    if let Some((d, _)) = digits(r, 1, 2) {
                        return make(y, m, d);
                    }
                }
            }
        }
    }
    // yyyyMMdd (OFX)
    if t.len() >= 8
        && t.get(..8)
            .is_some_and(|x| x.chars().all(|c| c.is_ascii_digit()))
    {
        let n = |a, b| t.get(a..b).and_then(|x: &str| x.parse::<i64>().ok());
        return make(n(0, 4)?, n(4, 6)?, n(6, 8)?);
    }
    // day first
    if let Some((d, r)) = digits(t, 1, 2) {
        if let Some(r2) = sep(r, &['-', '/', '.', ' ']) {
            if let Some((m, r3)) = digits(r2, 1, 2) {
                if let Some(r4) = sep(r3, &['-', '/', '.', ' ']) {
                    let n = r4.chars().take_while(char::is_ascii_digit).count();
                    if n >= 4 {
                        return make(r4.get(..4)?.parse().ok()?, m, d);
                    }
                    if n >= 2 {
                        return make(r4.get(..2)?.parse().ok()?, m, d);
                    }
                }
            }
        }
        // 5 Mar 2026, 05-Mar-26, 5Mar2026
        let r = r.strip_prefix(['-', ' ']).unwrap_or(r);
        let letters: String = r.chars().take_while(char::is_ascii_alphabetic).collect();
        if letters.len() >= 3 {
            let m = MONTHS
                .iter()
                .position(|x| letters.get(..3).is_some_and(|l| l.eq_ignore_ascii_case(x)))?;
            let rest = r.get(letters.len()..)?.trim_start_matches(['-', ' ', ',']);
            let n = rest.chars().take_while(char::is_ascii_digit).count();
            let year: i64 = if n >= 4 {
                rest.get(..4)?.parse().ok()?
            } else if n >= 2 {
                rest.get(..2)?.parse().ok()?
            } else {
                return None;
            };
            return make(year, i64::try_from(m).ok()? + 1, d);
        }
    }
    None
}

/// An amount as signed cents: "-1,234.50", "$12", "(12.50)", "12.50-", "12,50", "−12.50"; `None` when it isn't
/// one.
pub fn cents(raw: &str) -> Option<i64> {
    let mut t: String = raw
        .trim()
        .chars()
        .filter(|c| !matches!(c, '$' | ' ' | '\u{a0}'))
        .collect::<String>()
        .replace('−', "-");
    if t.is_empty() {
        return None;
    }
    let mut neg = false;
    if t.starts_with('(') && t.ends_with(')') && t.len() >= 2 {
        neg = true;
        t = t.get(1..t.len() - 1)?.to_string();
    }
    if let Some(r) = t.strip_suffix('-') {
        neg = true;
        t = r.to_string();
    }
    if let Some(r) = t.strip_prefix('-') {
        neg = !neg;
        t = r.to_string();
    }
    if let Some(r) = t.strip_prefix('+') {
        t = r.to_string();
    }
    if let Some(r) = t.strip_suffix("CR") {
        t = r.to_string();
    }
    if let Some(r) = t.strip_suffix("DR") {
        t = r.to_string();
    }
    let last = t.rfind(['.', ',']);
    let (whole, frac) = match last {
        Some(at) if (1..=2).contains(&(t.len() - at - 1)) => {
            (t.get(..at)?.to_string(), t.get(at + 1..)?.to_string())
        }
        _ => (t.clone(), String::new()),
    };
    let ds: String = whole.chars().filter(|c| *c != '.' && *c != ',').collect();
    if ds.is_empty()
        || !ds.chars().all(|c| c.is_ascii_digit())
        || !frac.chars().all(|c| c.is_ascii_digit())
        || ds.len() > 12
    {
        return None;
    }
    let f = format!("{frac}00");
    let v = ds.parse::<i64>().ok()? * 100 + f.get(..2)?.parse::<i64>().ok()?;
    Some(if neg { -v } else { v })
}

/// One CSV line split at `sep`, with quotes ("" inside quotes is one "), each cell trimmed.
pub fn split_csv(line: &str, sep: char) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quoted = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if quoted && c == '"' && chars.peek() == Some(&'"') {
            cur.push('"');
            chars.next();
        } else if c == '"' {
            quoted = !quoted;
        } else if c == sep && !quoted {
            out.push(cur.trim().to_string());
            cur.clear();
        } else {
            cur.push(c);
        }
    }
    out.push(cur.trim().to_string());
    out
}

fn note(s: &str) -> String {
    s.chars().take(120).collect()
}

/// A CSV statement: the separator is whichever of `,` `;` tab the first line has most of; a header with "date" names
/// the columns (one amount, or debit and credit), else date, amount, note.
pub fn csv(text: &str) -> Vec<Row> {
    let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    let Some(first) = lines.first() else {
        return Vec::new();
    };
    let sep = [',', ';', '\t']
        .into_iter()
        .rev()
        .max_by_key(|s| first.chars().filter(|c| c == s).count())
        .unwrap_or(',');
    let head: Vec<String> = split_csv(first, sep)
        .iter()
        .map(|h| h.to_lowercase())
        .collect();
    let col = |words: &[&str]| {
        head.iter()
            .position(|h| words.iter().any(|w| h.contains(w)))
    };
    let has_header = col(&["date"]).is_some();
    let date_col = if has_header { col(&["date"]) } else { Some(0) };
    let debit = if has_header {
        col(&["debit", "withdrawal", "paid out", "money out"])
    } else {
        None
    };
    let credit = if has_header {
        col(&["credit", "deposit", "paid in", "money in"])
    } else {
        None
    };
    let amount_col = if has_header {
        col(&["amount", "value"])
    } else {
        Some(1)
    };
    let note_col = if has_header {
        col(&[
            "description",
            "payee",
            "details",
            "memo",
            "narrative",
            "note",
            "name",
        ])
    } else {
        Some(2)
    };
    let mut out = Vec::new();
    for l in lines.iter().skip(usize::from(has_header)) {
        let f = split_csv(l, sep);
        let cell = |i: Option<usize>| i.and_then(|i| f.get(i)).map(String::as_str);
        let Some(d) = cell(date_col).and_then(date) else {
            continue;
        };
        let mut c = cell(amount_col).and_then(cents);
        if c.is_none() && (debit.is_some() || credit.is_some()) {
            let dr = cell(debit).and_then(cents).map(i64::abs).unwrap_or(0);
            let cr = cell(credit).and_then(cents).map(i64::abs).unwrap_or(0);
            if dr != 0 || cr != 0 {
                c = Some(cr - dr);
            }
        }
        match c {
            Some(v) if v != 0 => out.push(Row {
                date: d,
                cents: v,
                note: note(cell(note_col).unwrap_or("")),
            }),
            _ => {}
        }
    }
    out
}

/// A QIF statement: `D` day, `T` (or `U`) amount, `P` payee, `M` memo, `^` ends each.
pub fn qif(text: &str) -> Vec<Row> {
    let mut out = Vec::new();
    let (mut d, mut c, mut payee, mut memo): (Option<Date>, Option<i64>, String, String) =
        (None, None, String::new(), String::new());
    let mut flush =
        |d: &mut Option<Date>, c: &mut Option<i64>, payee: &mut String, memo: &mut String| {
            if let (Some(dd), Some(cc)) = (*d, *c) {
                if cc != 0 {
                    out.push(Row {
                        date: dd,
                        cents: cc,
                        note: note(if payee.is_empty() { memo } else { payee }),
                    });
                }
            }
            *d = None;
            *c = None;
            payee.clear();
            memo.clear();
        };
    for raw in text.lines() {
        let l = raw.trim_end();
        let Some(first) = l.chars().next() else {
            continue;
        };
        if first == '!' {
            continue;
        }
        let rest = l.get(first.len_utf8()..).unwrap_or("");
        match first {
            'D' => d = date(rest),
            'T' | 'U' => {
                if c.is_none() {
                    c = cents(rest);
                }
            }
            'P' => payee = rest.trim().to_string(),
            'M' => memo = rest.trim().to_string(),
            '^' => flush(&mut d, &mut c, &mut payee, &mut memo),
            _ => {}
        }
    }
    flush(&mut d, &mut c, &mut payee, &mut memo);
    out
}

/// A tag's text in an OFX block: SGML (`<TRNAMT>-12.50`, no closing tag) and XML (`<TRNAMT>-12.50</TRNAMT>`)
/// alike, entities undone.
fn tag(block: &str, name: &str) -> Option<String> {
    let upper = block.to_uppercase();
    let at = upper.find(&format!("<{name}>"))? + name.len() + 2;
    let rest = block.get(at..)?;
    let end = rest.find(['<', '\r', '\n']).unwrap_or(rest.len());
    let raw = rest.get(..end)?.trim();
    Some(unescape(raw))
}

fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(at) = rest.find('&') {
        out.push_str(rest.get(..at).unwrap_or(""));
        let tail = rest.get(at..).unwrap_or("");
        let end = tail.find(';').filter(|e| *e <= 10);
        let ent = end.and_then(|e| tail.get(1..e));
        let ch = match ent {
            Some("amp") => Some('&'),
            Some("lt") => Some('<'),
            Some("gt") => Some('>'),
            Some("quot") => Some('"'),
            Some("apos") => Some('\''),
            Some(n) if n.starts_with("#x") || n.starts_with("#X") => n
                .get(2..)
                .and_then(|h| u32::from_str_radix(h, 16).ok())
                .and_then(char::from_u32),
            Some(n) if n.starts_with('#') => n
                .get(1..)
                .and_then(|h| h.parse().ok())
                .and_then(char::from_u32),
            _ => None,
        };
        match (ch, end) {
            (Some(c), Some(e)) => {
                out.push(c);
                rest = tail.get(e + 1..).unwrap_or("");
            }
            _ => {
                out.push('&');
                rest = tail.get(1..).unwrap_or("");
            }
        }
    }
    out.push_str(rest);
    out
}

/// An OFX or QFX statement, version 1 or 2: each `<STMTTRN>` with `DTPOSTED`, `TRNAMT` and `NAME` (else `MEMO`).
pub fn ofx(text: &str) -> Vec<Row> {
    let upper = text.to_uppercase();
    let mut starts: Vec<usize> = upper
        .match_indices("<STMTTRN>")
        .map(|(i, _)| i + 9)
        .collect();
    starts.push(text.len());
    let mut out = Vec::new();
    for pair in starts.windows(2) {
        let (Some(&a), Some(&b)) = (pair.first(), pair.get(1)) else {
            continue;
        };
        let Some(mut block) = text.get(a..b) else {
            continue;
        };
        if let Some(close) = block.to_uppercase().find("</STMTTRN>") {
            block = block.get(..close).unwrap_or(block);
        }
        let Some(d) = tag(block, "DTPOSTED").and_then(|s| date(&s)) else {
            continue;
        };
        let Some(c) = tag(block, "TRNAMT").and_then(|s| cents(&s)) else {
            continue;
        };
        if c == 0 {
            continue;
        }
        let n = tag(block, "NAME")
            .or_else(|| tag(block, "MEMO"))
            .unwrap_or_default();
        out.push(Row {
            date: d,
            cents: c,
            note: note(&n),
        });
    }
    out
}

/// What Bring in a statement found: "Found 42 lines from … to …" needs the first and last days.
pub fn span(rows: &[Row]) -> Option<(Date, Date)> {
    Some((
        rows.iter().map(|r| r.date).min()?,
        rows.iter().map(|r| r.date).max()?,
    ))
}

fn key(date: &str, signed: i64, note: &str) -> String {
    format!("{date}|{signed}|{}", note.trim().to_lowercase())
}

/// The entries to add to `account` and how many were skipped: a line matches an entry on that account with the same
/// day, signed amount and note (trimmed, lower case); the same line twice in one file is two entries, and one
/// already here is skipped once.
pub fn new_entries(
    rows: &[Row],
    account: &str,
    have: &[Txn],
    ids: &mut Ids,
    now_ms: i64,
) -> (Vec<Txn>, usize) {
    let mut seen: HashMap<String, usize> = HashMap::new();
    for t in have.iter().filter(|t| t.account == account) {
        let signed = if t.kind == INCOME { t.cents } else { -t.cents };
        *seen.entry(key(&t.date, signed, &t.note)).or_default() += 1;
    }
    let mut add = Vec::new();
    let mut skipped = 0;
    for r in rows {
        let k = key(&dates::key(r.date), r.cents, &r.note);
        match seen.get_mut(&k) {
            Some(n) if *n > 0 => {
                *n -= 1;
                skipped += 1;
            }
            _ => {
                let mut t = Txn::new(
                    &ids.next("t"),
                    if r.cents > 0 { INCOME } else { EXPENSE },
                    r.cents.abs(),
                    account,
                    &dates::key(r.date),
                    now_ms,
                );
                t.note = r.note.clone();
                add.push(t);
            }
        }
    }
    (add, skipped)
}

/// "Added 40. Skipped 2 already here."
pub fn done_words(added: usize, skipped: usize) -> String {
    crate::words::fill("im_done", &[&added.to_string(), &skipped.to_string()])
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date as day;

    // StatementParserTest.amounts
    #[test]
    fn amounts() {
        assert_eq!(cents("1,234.50"), Some(123_450));
        assert_eq!(cents("-12.50"), Some(-1250));
        assert_eq!(cents("(12.50)"), Some(-1250));
        assert_eq!(cents("12.50-"), Some(-1250));
        assert_eq!(cents("12,50"), Some(1250));
        assert_eq!(cents("$12"), Some(1200));
        assert_eq!(cents("abc"), None);
        assert_eq!(cents(""), None);
        // a real minus, as 0.2.1's own CSV writes
        assert_eq!(cents("−12.50"), Some(-1250));
    }

    // StatementParserTest.datesAreDayFirst
    #[test]
    fn dates_are_day_first() {
        for s in [
            "05/03/2026",
            "5/3/26",
            "2026-03-05",
            "20260305120000",
            "5 Mar 2026",
            "5/3'26",
            "05-Mar-26",
        ] {
            assert_eq!(date(s), Some(day(2026, 3, 5)), "{s}");
        }
        assert_eq!(date("31/02/2026"), None);
    }

    // StatementParserTest.csvWithOneAmountColumn
    #[test]
    fn csv_with_one_amount_column() {
        let rows = csv("Date,Description,Amount\n05/03/2026,\"Shop, the\",-12.50\n06/03/2026,Pay,2000.00\nbad,row,1.00\n");
        assert_eq!(rows.len(), 2);
        assert_eq!((rows[0].cents, rows[0].note.as_str()), (-1250, "Shop, the"));
        assert_eq!(rows[1].cents, 200_000);
    }

    // StatementParserTest.csvWithDebitAndCreditColumns
    #[test]
    fn csv_with_debit_and_credit() {
        let rows =
            csv("Date;Details;Debit;Credit\n05/03/2026;Coffee;4.50;\n06/03/2026;Refund;;10.00\n");
        assert_eq!(
            rows.iter().map(|r| r.cents).collect::<Vec<_>>(),
            vec![-450, 1000]
        );
    }

    #[test]
    fn csv_without_a_header() {
        let rows = csv("05/03/2026,-4.50,Coffee\n");
        assert_eq!((rows[0].cents, rows[0].note.as_str()), (-450, "Coffee"));
    }

    // StatementParserTest.qifRecords
    #[test]
    fn qif_records() {
        let rows =
            qif("!Type:Bank\nD05/03/2026\nT-12.50\nPCoffee\n^\nD06/03/2026\nT100.00\nMGift\n^\n");
        assert_eq!(
            rows.iter().map(|r| r.cents).collect::<Vec<_>>(),
            vec![-1250, 10000]
        );
        assert_eq!(
            rows.iter().map(|r| r.note.as_str()).collect::<Vec<_>>(),
            vec!["Coffee", "Gift"]
        );
    }

    // StatementParserTest.ofxTransactions (OFX 1)
    #[test]
    fn ofx_1() {
        let rows = ofx("<STMTTRN><TRNTYPE>DEBIT<DTPOSTED>20260305<TRNAMT>-12.50<NAME>Coffee &amp; cake</STMTTRN><STMTTRN><DTPOSTED>20260306<TRNAMT>50.00<MEMO>Gift</STMTTRN>");
        assert_eq!(
            rows.iter().map(|r| r.cents).collect::<Vec<_>>(),
            vec![-1250, 5000]
        );
        assert_eq!(rows[0].note, "Coffee & cake");
    }

    #[test]
    fn ofx_2_xml() {
        let x = r#"<?xml version="1.0" encoding="UTF-8"?><?OFX OFXHEADER="200" VERSION="220"?>
<OFX><BANKMSGSRSV1><STMTTRNRS><STMTRS><BANKTRANLIST>
  <STMTTRN>
    <TRNTYPE>DEBIT</TRNTYPE>
    <DTPOSTED>20261201120000.000[+10:AEST]</DTPOSTED>
    <TRNAMT>-84.35</TRNAMT>
    <FITID>1</FITID>
    <NAME>WOOLWORTHS &#38; CO &lt;1234&gt;</NAME>
  </STMTTRN>
  <STMTTRN><TRNTYPE>CREDIT</TRNTYPE><DTPOSTED>20261203</DTPOSTED><TRNAMT>2310.00</TRNAMT><MEMO>Pay</MEMO></STMTTRN>
</BANKTRANLIST></STMTRS></STMTTRNRS></BANKMSGSRSV1></OFX>"#;
        let rows = parse("statement.ofx", x);
        assert_eq!(rows.len(), 2);
        assert_eq!((rows[0].date, rows[0].cents), (day(2026, 12, 1), -8435));
        assert_eq!(rows[0].note, "WOOLWORTHS & CO <1234>");
        assert_eq!((rows[1].cents, rows[1].note.as_str()), (231_000, "Pay"));
    }

    // StatementParserTest.parseChoosesByNameOrContent
    #[test]
    fn parse_chooses_by_name_or_content() {
        assert_eq!(
            parse("a.qif", "!Type:Bank\nD05/03/2026\nT-1.00\n^\n").len(),
            1
        );
        assert_eq!(
            parse(
                "a.txt",
                "<STMTTRN><DTPOSTED>20260305<TRNAMT>-1.00</STMTTRN>"
            )
            .len(),
            1
        );
        assert_eq!(
            parse("a.csv", "\u{feff}Date,Amount\n05/03/2026,1.00\n").len(),
            1
        );
    }

    #[test]
    fn only_what_is_new_is_added() {
        let rows = csv("Date,Description,Amount\n05/03/2026,Coffee,-4.50\n05/03/2026,Coffee,-4.50\n06/03/2026,Pay,100.00\n");
        let mut here = Txn::new("t0", EXPENSE, 450, "a", "2026-03-05", 0);
        here.note = " coffee ".into();
        let other = Txn::new("t1", INCOME, 10000, "b", "2026-03-06", 0);
        let mut ids = Ids::new(b"x");
        let (add, skipped) = new_entries(&rows, "a", &[here, other], &mut ids, 9);
        assert_eq!((add.len(), skipped), (2, 1));
        assert_eq!((add[0].kind.as_str(), add[0].cents), (EXPENSE, 450));
        assert_eq!((add[1].kind.as_str(), add[1].cents), (INCOME, 10000));
        assert_eq!(done_words(2, 1), "Added 2. Skipped 1 already here.");
        assert_eq!(span(&rows), Some((day(2026, 3, 5), day(2026, 3, 6))));
    }
}
