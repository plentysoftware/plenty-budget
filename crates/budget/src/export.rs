//! Export activity as CSV (handover §9.5): `plenty-budget-activity.csv`, 0.2.1's header, oldest first, every cell
//! quoted, money out negative with a point for decimals, and Plenty Core's formula guard on every cell.

use plenty_backup::csv::{self, Quote};

use crate::money;
use crate::record::EXPENSE;
use crate::store::{get, Book};

/// The file's name.
pub const FILE_NAME: &str = "plenty-budget-activity.csv";

/// The whole file, as 0.2.1 wrote it (the amount as 0.2.1's box text: "−12.50" with a real minus, so the guard
/// never touches an amount).
pub fn activity_csv(book: &Book) -> String {
    let mut out = crate::words::w("im_csv_head");
    out.push_str("\r\n");
    let mut txns: Vec<&crate::record::Txn> = book.txns.iter().collect();
    txns.sort_by(|a, b| a.date.cmp(&b.date));
    for t in txns {
        let name = |id: &str| {
            get(&book.accounts, id)
                .map(|a| a.name.clone())
                .unwrap_or_default()
        };
        let category = get(&book.categories, &t.category)
            .map(|c| c.name.clone())
            .unwrap_or_default();
        let amount = money::for_box(if t.kind == EXPENSE { -t.cents } else { t.cents }, '.');
        out.push_str(&csv::line(
            &[
                t.date.as_str(),
                t.kind.as_str(),
                &name(&t.account),
                &name(&t.to_account),
                &category,
                &amount,
                &t.note,
            ],
            Quote::Always,
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::{Account, Category, Txn, INCOME};

    #[test]
    fn the_file_is_0_2_1s() {
        let mut b = Book::default();
        b.accounts.push(Account::new("a", "Spending", 0, 0));
        b.categories.push(Category::new("c", "Groceries", 0));
        let mut x = Txn::new("t2", EXPENSE, 1250, "a", "2026-12-02", 0);
        x.category = "c".into();
        x.note = "=HYPERLINK(\"x\")".into();
        b.txns.push(x);
        let mut y = Txn::new("t1", INCOME, 231_000, "a", "2026-12-01", 0);
        y.note = "Pay, \"December\"".into();
        b.txns.push(y);
        assert_eq!(
            activity_csv(&b),
            "Date,Type,Account,To account,Category,Amount,Note\r\n\
             \"2026-12-01\",\"income\",\"Spending\",\"\",\"\",\"2310.00\",\"Pay, \"\"December\"\"\"\r\n\
             \"2026-12-02\",\"expense\",\"Spending\",\"\",\"Groceries\",\"−12.50\",\"'=HYPERLINK(\"\"x\"\")\"\r\n"
        );
        // and it comes back in through Bring in a statement
        let rows = crate::statement::csv(&activity_csv(&b));
        assert_eq!(
            rows.iter().map(|r| r.cents).collect::<Vec<_>>(),
            vec![231_000, -1250]
        );
    }
}
