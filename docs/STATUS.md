# Plenty Budget: status

## Version

Released: **0.2.1 (beta), Kotlin** (`main`). In progress: **0.21.0 (beta), rewritten in Rust** on branch `rust`, VERSION_CODE 4 (APKs 41, 42, 43).

## The Rust rewrite (branch `rust`)

- **15 Dec:** the outline (`docs/20261215 Plenty Budget Rust outline 1.0.0.md`, also in the inbox) was written, and work went straight ahead on the family's earlier answers (Declan asleep, "keep flowing when the answers exist").
- **Part 1 (15 Dec, done):** the engine (`crates/budget`, 116 tests: 0.2.1's 80 as vectors plus the handover's new rules); Plenty Core's pieces on `budget-core` (`plenty-ocr`, setup steps, period switcher, donut and bars, palette and colours, swatches, time row, two icons, CSV guard, `files::asset`; sample screens); `crates/logic` started (what's kept, the takeover, the bin with Undo, bills on open; 6 tests through a fake phone); the OCR comparison (workflow OCR compare).
- **Part 2:** the app (`crates/app`), `android/`, workflows, GitHub's APK. **Part 3:** the Pixel 9a check, then the release.
- `docs/REWRITE.md` is the inventory (handover §10) with ticks.

## Decisions made for Declan

- 15 Dec: version **0.21.0**, not the handover's 0.3.0. Reason: Standard 3.2.0 §15 and family answer 73 ("every rewrite 0.21.0, Budget and Camera too"). VERSION_CODE 4 (0.2.1 is 3).
- 15 Dec: workspace as Warranty's (GPL-3.0-or-later, `crates/budget`, Plenty Core as a submodule). Engine crates: `jiff`, `serde_json`, `regex`, `zip` + `flate2` (pure Rust), `sha2`, `base64`, and Plenty Core's `plenty-backup` for the CSV formula guard.
- 15 Dec: the CSV formula guard is Plenty Core's (`plenty_backup::csv`, new on `budget-core`), as Standard §4.4 asks; Warranty's own copy moves to it with its next Plenty Core update (for the Plenty Core chat).
- 15 Dec: OFX 1 and OFX 2 are read by one small reader of our own (tags with or without closing tags, entities undone), not `quick-xml`. Reason: one less crate; the handover's QIF and OFX 1 were already our own.
- 15 Dec: no `csv` crate either: the statement reader is 0.2.1's rules in our own code (separator from the first line, quotes, header words), so files read exactly as before.
- 15 Dec: the activity CSV keeps 0.2.1's amount text, a real minus ("−12.50"), so the formula guard never puts `'` before an amount; Bring in a statement now reads a real minus too, so the file comes back in (0.2.1 couldn't).
- 15 Dec: a record from Plenty Connect or another device is laid over the one here (a field it lacks is left alone, `null` clears), and fields this version doesn't know are kept and sent on (Standard §17 rule 4). 0.2.1 replaced the whole record and dropped unknown fields.
- 15 Dec (people may notice): Where it went shows the five biggest categories and "Other" for the rest when there are more than six (the mock-up shows "Other"); 0.2.1 listed every category and repeated chart colours after eight.
- 15 Dec: S3's line compares a week with "the week before" and a year with the year before by its number ("$38 less than 2025").
- 15 Dec: a written-in account at first open takes the first palette colour no ticked account has (with Bills, Spending and Savings ticked: #D2566B).

- 15 Dec: text reading is Plenty Core's `plenty-ocr` (`ocrs`, pure Rust), not Tesseract. On 15 made-up receipts through Budget's receipt reader: totals 14 of 15 and items 53 of 60 (`ocrs`), against 0 of 15 and 9 of 60 for Tesseract as 0.2.1 runs it, and 10 of 15 and 52 of 60 for Tesseract on one block. Real receipts are part 3's first check. Reason: Standard §4.4, and it reads better.
- 15 Dec: the receipt reader mends two text-reader slips at a price before reading (a price stuck to its word, "TOTAL51.47"; a point read as a space, "24 00", only on a line with letters and no other price). Every 0.2.1 vector still passes.
- 15 Dec: what's kept lives in Plenty Core's store, collection `budget`, each record under its server id with 0.2.1's fields and `meta`; entries, bills and goals in the bin are the store's bin (30 days); photos are the store's files by hash; `budget-app.json` beside it. Reason: as Warranty; 0.2.1's shapes unchanged on the server.
- 15 Dec: the takeover keeps each record's sync details and the deletes still to send, moves photos in only when they match their names (one that doesn't is fetched by the next sync), and reads `plenty_budget.xml` with Plenty Core's reader; 0.2.1's files are only read.
- 15 Dec (people may notice): the first delete explains the bin once in a Plenty dialog, then "Moved to the bin · Undo" (handover §4 #9, Standard §6.5); no "Delete …?" question anywhere (answer 36).
- 15 Dec (as every Rust app, people may notice): About follows Plenty Core's family order (Privacy is not last), and the Recycle bin row has a › (family review, the bin is a page).
- 15 Dec: Investments' colour #7A5CA8 and the reminder time 6:00 pm are built as the handover suggests (§15).

## Held (waiting for Declan's go)

- Choose what to export and import's **Settings** and **Plenty Connect details** ticks (handover §7.5): suggested and to be built as Warranty's (held there too): Budget's exports and Transfer carry the records and photos, and settings travel through Plenty Core's settings copy. A settings file inside Budget's own export would be new.

## Before release

- `cargo deny` over the new crates (`ocrs`, `rten` and their parts) and credit them in About and the README; credit the text reader's models (robertknight/ocrs-models) with their licence, checked then.
- Part 3 first: real receipts (Woolworths, Coles, Bunnings, a petrol station) photographed on the Pixel 9a and read by the debug build; reading time and memory there.

## For the Plenty Core chat

- `plenty_backup::csv` (the formula guard) is new on `budget-core`; Warranty's `csv.rs` should use it with its next update.
- `budget-core` (aa69605) is ready to release as Plenty Core 0.17.0 once Budget's part 2 has used it; Recipes and Camera can read text with `plenty-ocr` from then.
- The Check job's `two_phones_pair_sync_and_unpair` (plenty-sync's LAN test) failed on two of `budget-core`'s pushes and passed on aa69605 with nothing changed there: it looks timing-dependent on GitHub's machines.

## For the Plenty Connect chat

- Handover §12: Standard §19.6 (Budget's exception), §5.3 and the layout sheet's step screens, the 0.21.0 listing words. Nothing for the server.
