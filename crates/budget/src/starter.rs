//! First open's accounts and the starting categories (handover §5.1 C1, §9.6, §5.12): the tick-box list (Bills,
//! Spending and Savings ticked, Investments not, then any written in), the accounts it makes with their fixed ids so
//! two phones never make two of each, and the categories added once after them, ids and names exactly as 0.2.1.

use crate::ids::Ids;
use crate::record::{Account, Category, MONEY_IN};

/// The colours new accounts take, in order (ARGB).
pub const PALETTE: [i64; 8] = [
    0xFF6E_1F33,
    0xFF3F_5BA9,
    0xFF2E_7D5B,
    0xFFD2_566B,
    0xFF8A_6D3B,
    0xFF5E_8C9A,
    0xFF7A_5CA8,
    0xFFB5_651D,
];

/// One row of the "Which accounts?" list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice {
    /// The account's id (fixed for the four, `a_` and random for one written in).
    pub id: String,
    /// Its name.
    pub name: String,
    /// The line under it ("" for none).
    pub line: String,
    /// Ticked.
    pub ticked: bool,
    /// Written in (an ✕ removes it).
    pub own: bool,
}

/// The list as it starts.
pub fn choices() -> Vec<Choice> {
    let c = |id: &str, name: &str, line: &str, ticked: bool| Choice {
        id: id.into(),
        name: crate::words::w(name),
        line: if line.is_empty() {
            String::new()
        } else {
            crate::words::w(line)
        },
        ticked,
        own: false,
    };
    vec![
        c("a_bills", "fo_bills", "", true),
        c("a_spending", "fo_spending", "fo_counts", true),
        c("a_savings", "fo_savings", "fo_saving", true),
        c("a_investments", "fo_investments", "fo_saving", false),
    ]
}

/// Write your own: adds `name` ticked, or says why not ("You've already got one called Lexi.").
pub fn add_own(list: &mut Vec<Choice>, name: &str, ids: &mut Ids) -> Result<(), String> {
    let n = name.trim();
    if n.is_empty() {
        return Err(crate::words::w("fo_type_name"));
    }
    if list
        .iter()
        .any(|c| c.name.to_lowercase() == n.to_lowercase())
    {
        return Err(crate::words::fill("fo_already", &[n]));
    }
    list.push(Choice {
        id: ids.next("a"),
        name: crate::json::take(n, 100),
        line: crate::words::w("fo_your_own"),
        ticked: true,
        own: true,
    });
    Ok(())
}

/// The colour for an account made now: the palette's next one not yet in use (else round again).
pub fn next_colour(accounts: &[Account]) -> i64 {
    let used: Vec<i64> = accounts.iter().map(|a| a.colour).collect();
    PALETTE
        .iter()
        .map(|c| i64::from(*c as u32 as i32))
        .find(|c| !used.contains(c))
        .unwrap_or_else(|| {
            let i = accounts.len() % PALETTE.len();
            PALETTE
                .get(i)
                .map(|c| i64::from(*c as u32 as i32))
                .unwrap_or(0)
        })
}

/// Done: the accounts made from what's ticked, in the list's order. `Err` with "Tick at least one account."
pub fn accounts(list: &[Choice], now_ms: i64) -> Result<Vec<Account>, String> {
    let ticked: Vec<&Choice> = list.iter().filter(|c| c.ticked).collect();
    if ticked.is_empty() {
        return Err(crate::words::w("fo_tick_one"));
    }
    let fixed = |id: &str| -> Option<(i64, &'static str)> {
        match id {
            "a_bills" => Some((0xFF3F_5BA9, "receipt")),
            "a_spending" => Some((0xFF6E_1F33, "wallet")),
            "a_savings" => Some((0xFF2E_7D5B, "piggy")),
            "a_investments" => Some((0xFF7A_5CA8, "piggy")),
            _ => None,
        }
    };
    // the fixed accounts' colours are theirs; one written in takes the next colour nobody has
    let mut taken: Vec<Account> = ticked
        .iter()
        .filter_map(|c| fixed(&c.id).map(|(colour, _)| Account::new("", "", colour, 0)))
        .collect();
    let mut out: Vec<Account> = Vec::new();
    for (i, c) in ticked.iter().enumerate() {
        let (colour, icon) = match fixed(&c.id) {
            Some(f) => f,
            None => {
                let colour = next_colour(&taken);
                taken.push(Account::new("", "", colour, 0));
                (colour, "wallet")
            }
        };
        let mut a = Account::new(&c.id, &c.name, colour, now_ms);
        a.icon = icon.into();
        a.order = i64::try_from(i).unwrap_or(0);
        match c.id.as_str() {
            "a_bills" => a.purpose = crate::words::w("fo_bills_purpose"),
            "a_spending" => a.daily = true,
            "a_savings" | "a_investments" => a.saving = true,
            _ => {}
        }
        out.push(a);
    }
    Ok(out)
}

/// The starting categories (§9.6), after the accounts: spending ones usually paid from the first "Counts towards
/// Left to spend" account (else the first), bill ones from the account named "Bills" (else the same), then money in.
pub fn categories(accounts: &[Account], now_ms: i64) -> Vec<Category> {
    let spend = accounts
        .iter()
        .find(|a| a.daily)
        .or(accounts.first())
        .map(|a| a.id.clone())
        .unwrap_or_default();
    let bills = accounts
        .iter()
        .find(|a| a.name == "Bills")
        .map(|a| a.id.clone())
        .unwrap_or_else(|| spend.clone());
    let list: [(&str, &str, &str, &str); 11] = [
        ("groceries", "Groceries", "cart", &spend),
        ("eating", "Eating out", "fork", &spend),
        ("petrol", "Petrol", "fuel", &spend),
        ("daytoday", "Day to day", "tag", &spend),
        ("fun", "Fun", "star", &spend),
        ("health", "Health", "heart", &spend),
        ("electricity", "Electricity", "bolt", &bills),
        ("internet", "Internet", "wifi", &bills),
        ("gas", "Gas", "flame", &bills),
        ("rent", "Rent or mortgage", "home", &bills),
        ("car", "Car", "car", &bills),
    ];
    let mut out: Vec<Category> = Vec::new();
    for (id, name, icon, account) in list {
        let mut c = Category::new(&format!("c_{id}"), name, now_ms);
        c.icon = icon.into();
        c.account = account.into();
        c.order = i64::try_from(out.len()).unwrap_or(0);
        out.push(c);
    }
    for (id, name) in [("c_pay", "Pay"), ("c_other_in", "Other money in")] {
        let mut c = Category::new(id, name, now_ms);
        c.icon = "coin".into();
        c.kind = MONEY_IN.into();
        c.order = i64::try_from(out.len()).unwrap_or(0);
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_starts_with_three_ticked() {
        let l = choices();
        assert_eq!(
            l.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(),
            vec!["Bills", "Spending", "Savings", "Investments"]
        );
        assert_eq!(l.iter().filter(|c| c.ticked).count(), 3);
        assert_eq!(l[1].line, "Counts towards Left to spend");
    }

    #[test]
    fn write_your_own_once_each() {
        let mut l = choices();
        let mut ids = Ids::new(b"x");
        assert!(add_own(&mut l, "Lexi", &mut ids).is_ok());
        assert_eq!(
            add_own(&mut l, " lexi ", &mut ids),
            Err("You've already got one called lexi.".into())
        );
        assert!(add_own(&mut l, "  ", &mut ids).is_err());
        assert!(l[4].ticked && l[4].own && l[4].id.starts_with("a_"));
        assert_eq!(l[4].line, "Your own");
    }

    // DataTest.starterBudgetStyle, with C1's list
    #[test]
    fn accounts_and_categories_as_0_2_1() {
        let mut l = choices();
        let mut ids = Ids::new(b"x");
        add_own(&mut l, "Lexi", &mut ids).unwrap();
        let a = accounts(&l, 5).unwrap();
        assert_eq!(
            a.iter().map(|a| a.name.as_str()).collect::<Vec<_>>(),
            vec!["Bills", "Spending", "Savings", "Lexi"]
        );
        assert_eq!(
            a.iter().map(|a| a.order).collect::<Vec<_>>(),
            vec![0, 1, 2, 3]
        );
        assert_eq!(a[0].purpose, "Automatic payments and bigger costs");
        assert_eq!(a[0].colour, i64::from(0xFF3F_5BA9_u32 as i32));
        assert!(a[1].daily && a[2].saving);
        assert_eq!(a.iter().filter(|x| x.daily).count(), 1);
        // Lexi takes a palette colour none of the others has
        assert_eq!(a[3].colour, i64::from(0xFFD2_566B_u32 as i32));
        let c = categories(&a, 5);
        assert_eq!(c.len(), 13);
        assert_eq!(c[0].id, "c_groceries");
        assert_eq!(c[0].account, "a_spending");
        assert_eq!(c[6].account, "a_bills");
        assert_eq!(
            (c[11].id.as_str(), c[11].kind.as_str()),
            ("c_pay", "income")
        );
        assert_eq!(c[12].name, "Other money in");
        l.iter_mut().for_each(|c| c.ticked = false);
        assert_eq!(accounts(&l, 0), Err("Tick at least one account.".into()));
    }

    #[test]
    fn categories_without_bills_or_spending() {
        let mut only = Account::new("a_x", "Everything", 0, 0);
        only.order = 0;
        let c = categories(&[only], 0);
        assert!(c
            .iter()
            .filter(|c| c.kind == "spend")
            .all(|c| c.account == "a_x"));
    }
}
