//! Check receipt (handover §5.9, C4 and S5): what the text reader read becomes a draft (the shop, day, total and
//! items, each on the suggested category and the Paid from account); up to four photos a receipt, each read the
//! same way with its items added under the others; saved as one receipt and one expense per item, each on its own
//! account and category, all in the receipt's group. The same shop, day and total as a saved receipt asks first.
//! The text read is never logged and never kept beyond this phone.

use budget::money::Style;
use budget::receipt::{self, Draft};
use budget::record::PhotoRef;
use budget::store;

use crate::keep::{Kept, Problem};
use crate::phone::{ids, today, Phone};
use crate::{fill, w};

/// The account a receipt starts on: the first that counts towards Left to spend, else the first in use.
pub fn paid_from(k: &Kept) -> String {
    let active = k.book.active_accounts();
    active
        .iter()
        .find(|a| a.daily)
        .or_else(|| active.first())
        .map(|a| a.id.clone())
        .unwrap_or_default()
}

/// The suggested category for a shop, when that category is in use here.
pub fn suggested(k: &Kept, shop: &str) -> String {
    let c = receipt::category_for(shop);
    if !c.is_empty() && store::get(&k.book.categories, c).is_some_and(|x| !x.archived) {
        c.to_string()
    } else {
        String::new()
    }
}

/// A draft from the first photo's text (`photo`: its hash when it's kept, else "").
pub fn start(k: &Kept, phone: &dyn Phone, text: &str, photo: &str) -> Draft {
    let t = today(phone);
    let parsed = receipt::parse(text, t);
    let cat = suggested(k, &parsed.shop);
    let mut d = Draft::new(&parsed, t, &paid_from(k), &cat);
    if !photo.is_empty() {
        d.photos.push(photo.to_string());
    }
    d
}

/// Another photo of a long receipt (S5). False at four.
pub fn add_photo(k: &Kept, phone: &dyn Phone, d: &mut Draft, text: &str, photo: &str) -> bool {
    let parsed = receipt::parse(text, today(phone));
    let shop = if d.shop.is_empty() {
        parsed.shop.clone()
    } else {
        d.shop.clone()
    };
    let cat = suggested(k, &shop);
    d.add_photo(photo, &parsed, &cat)
}

/// Whether more photos may be added.
pub fn may_add_photo(d: &Draft) -> bool {
    d.photos.len() < receipt::MAX_PHOTOS
}

/// What saving gave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Saved {
    /// Saved: "Saved 9 items".
    Done(String),
    /// The same shop, day and total as one already saved: ask first.
    LooksSaved,
    /// Nothing with an amount: "Add at least one item with an amount."
    Nothing,
}

/// Saves the draft (`anyway`: past the "already saved" question).
pub fn save(k: &mut Kept, phone: &dyn Phone, d: &Draft, anyway: bool) -> Result<Saved, Problem> {
    let total = d.items_total();
    if !anyway && receipt::looks_saved(&k.book.receipts, &d.shop, d.date, total) {
        return Ok(Saved::LooksSaved);
    }
    let files: Vec<PhotoRef> = if k.state.settings.keep_photos {
        d.photos
            .iter()
            .filter(|h| k.has_photo(h))
            .map(|h| PhotoRef {
                hash: h.clone(),
                kind: budget::photos::TYPE.into(),
                size: k
                    .photo(h)
                    .map(|b| i64::try_from(b.len()).unwrap_or(0))
                    .unwrap_or(0),
            })
            .collect()
    } else {
        Vec::new()
    };
    let mut ids = ids(phone);
    let Some((r, txns)) = receipt::save(d, files, &mut ids, phone.now()) else {
        return Ok(Saved::Nothing);
    };
    let n = txns.len();
    store::put(&mut k.book.receipts, r, true);
    for t in txns {
        store::put(&mut k.book.txns, t, true);
    }
    k.commit(phone.now())?;
    crate::act::changed(phone);
    phone.log(&format!("receipt: {n} items saved"));
    Ok(Saved::Done(fill("sc_saved", &[&n.to_string()])))
}

/// The words for each problem.
pub fn words(s: &Saved) -> String {
    match s {
        Saved::Done(t) => t.clone(),
        Saved::LooksSaved => w("sc_duplicate"),
        Saved::Nothing => w("sc_save_none"),
    }
}

/// The check line beside Add an item.
pub fn check_line(d: &Draft, style: &Style) -> String {
    if d.items.is_empty() {
        w("sc_nothing_found")
    } else {
        d.check_line(style)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;

    const TEXT: &str = "WOOLWORTHS\n05/12/2026\nBANANAS 3.50\nMILK 2L 3.10\nTOTAL 6.60\n";

    #[test]
    fn a_receipt_split_by_account_saved_once() {
        let d = tempfile::tempdir().unwrap();
        let mut k = Kept::open(d.path()).unwrap();
        let f = Fake::new(1_796_511_600_000, None);
        let accounts = budget::starter::accounts(&budget::starter::choices(), 1).unwrap();
        crate::act::set_up(&mut k, accounts, "both", &f).unwrap();
        let mut jpeg = vec![0xFF, 0xD8, 0xFF, 0xE0];
        jpeg.extend_from_slice(&[1; 20]);
        let h = k.keep_new_photo(&jpeg).unwrap();
        let mut draft = start(&k, &f, TEXT, &h);
        assert_eq!(draft.paid_from, "a_spending");
        assert_eq!(draft.items.len(), 2);
        assert_eq!(draft.items[0].2, "c_groceries");
        assert!(check_line(&draft, &Style::default()).starts_with('✓'));
        // C4: one item on another account
        draft.items[1].3 = "a_bills".into();
        match save(&mut k, &f, &draft, false).unwrap() {
            Saved::Done(t) => assert_eq!(t, "Saved 2 items"),
            other => panic!("{other:?}"),
        }
        assert_eq!(k.book.receipts.len(), 1);
        assert_eq!(k.book.receipts[0].files.len(), 1);
        let accounts: Vec<&str> = k.book.txns.iter().map(|t| t.account.as_str()).collect();
        assert!(accounts.contains(&"a_spending") && accounts.contains(&"a_bills"));
        assert_eq!(save(&mut k, &f, &draft, false).unwrap(), Saved::LooksSaved);
        let mut empty = draft.clone();
        empty.items.clear();
        assert_eq!(save(&mut k, &f, &empty, true).unwrap(), Saved::Nothing);
        assert!(add_photo(
            &k,
            &f,
            &mut draft,
            "MORE\nBREAD 4.00\nTOTAL 10.60",
            ""
        ));
        assert_eq!(draft.total, Some(1060));
    }
}
