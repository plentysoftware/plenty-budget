//! Scores what two text readers read off the made-up receipts in Plenty Core's `crates/plenty-ocr/tests/receipts`,
//! through Budget's own receipt reader (the OCR comparison in `.github/workflows/ocr-compare.yml`): for each picture
//! and reader, whether the shop, the day and the total came out, how many items came out with the right price, and
//! how close the text is to what's printed. Writes a Markdown table. Usage:
//! `ocr_score <receipts folder> <reader> <reader>...` (a reader's text is `<picture>.<reader>.txt` beside it).

// a tool for CI, reading our own test files: a missing field is just "null"
#![allow(clippy::indexing_slicing)]

use serde_json::Value;

fn distance(a: &[char], b: &[char]) -> usize {
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut cur = vec![i + 1; b.len() + 1];
        for (j, cb) in b.iter().enumerate() {
            let sub = prev.get(j).copied().unwrap_or(0) + usize::from(ca != cb);
            let del = prev.get(j + 1).copied().unwrap_or(0) + 1;
            let ins = cur.get(j).copied().unwrap_or(0) + 1;
            if let Some(c) = cur.get_mut(j + 1) {
                *c = sub.min(del).min(ins);
            }
        }
        prev = cur;
    }
    prev.last().copied().unwrap_or(0)
}

fn norm(s: &str) -> Vec<char> {
    s.lines()
        .map(|l| l.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
        .to_uppercase()
        .chars()
        .collect()
}

#[derive(Default)]
struct Tally {
    pictures: usize,
    shops: usize,
    days: usize,
    totals: usize,
    items: usize,
    of_items: usize,
    extra: usize,
    chars: f64,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let dir = std::path::PathBuf::from(args.next().ok_or("the receipts folder")?);
    let readers: Vec<String> = args.collect();
    let today = jiff::civil::date(2026, 12, 15);
    let mut names: Vec<String> = std::fs::read_dir(&dir)?
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|n| n.ends_with(".json"))
        .collect();
    names.sort();
    let mut tallies: Vec<Tally> = readers.iter().map(|_| Tally::default()).collect();
    println!("| Picture | Reader | Shop | Day | Total | Items right | Extra items | Text match |");
    println!("|---|---|---|---|---|---|---|---|");
    for n in &names {
        let truth: Value = serde_json::from_str(&std::fs::read_to_string(dir.join(n))?)?;
        let base = n.trim_end_matches(".json");
        let printed: String = truth["text"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .collect::<Vec<_>>()
                    .join("\n")
            })
            .unwrap_or_default();
        let want: Vec<(String, i64)> = truth["items"]
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|i| {
                        (
                            i["name"].as_str().unwrap_or("").to_uppercase(),
                            i["cents"].as_i64().unwrap_or(0),
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        for variant in ["clean", "pale", "photo"] {
            for (r, t) in readers.iter().zip(tallies.iter_mut()) {
                let Ok(text) =
                    std::fs::read_to_string(dir.join(format!("{base}-{variant}.jpg.{r}.txt")))
                else {
                    continue;
                };
                let p = budget::receipt::parse(&text, today);
                let shop_word = truth["shop"]
                    .as_str()
                    .unwrap_or("")
                    .split(' ')
                    .next()
                    .unwrap_or("")
                    .to_lowercase();
                let shop = !shop_word.is_empty() && p.shop.to_lowercase().contains(&shop_word);
                let day = p.date.map(budget::dates::key).as_deref() == truth["date"].as_str();
                let total = p.total == truth["total"].as_i64();
                let right = want
                    .iter()
                    .filter(|(name, cents)| {
                        p.items.iter().any(|i| {
                            i.cents == *cents
                                && i.name
                                    .to_uppercase()
                                    .chars()
                                    .take(4)
                                    .eq(name.chars().take(4))
                        })
                    })
                    .count();
                let extra = p
                    .items
                    .iter()
                    .filter(|i| !want.iter().any(|(_, c)| *c == i.cents))
                    .count();
                let (a, b) = (norm(&printed), norm(&text));
                let chars = 1.0 - distance(&a, &b) as f64 / a.len().max(1) as f64;
                t.pictures += 1;
                t.shops += usize::from(shop);
                t.days += usize::from(day);
                t.totals += usize::from(total);
                t.items += right;
                t.of_items += want.len();
                t.extra += extra;
                t.chars += chars;
                let yes = |b: bool| if b { "yes" } else { "**no**" };
                println!(
                    "| {base}-{variant} | {r} | {} | {} | {} | {right} of {} | {extra} | {:.1}% |",
                    yes(shop),
                    yes(day),
                    yes(total),
                    want.len(),
                    chars * 100.0
                );
            }
        }
    }
    println!();
    println!("| Reader | Pictures | Shop | Day | Total | Items right | Extra items | Text match |");
    println!("|---|---|---|---|---|---|---|---|");
    for (r, t) in readers.iter().zip(&tallies) {
        println!(
            "| {r} | {} | {} | {} | {} | {} of {} | {} | {:.1}% |",
            t.pictures,
            t.shops,
            t.days,
            t.totals,
            t.items,
            t.of_items,
            t.extra,
            t.chars * 100.0 / t.pictures.max(1) as f64
        );
    }
    Ok(())
}
