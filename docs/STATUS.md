# Plenty Budget: status

## Version

Released: **0.2.1 (beta), Kotlin** (`main`). In progress: **0.21.0 (beta), rewritten in Rust** on branch `rust`, VERSION_CODE 4 (APKs 41, 42, 43).

## The Rust rewrite (branch `rust`)

- **15 Dec:** the outline (`docs/20261215 Plenty Budget Rust outline 1.0.0.md`, also in the inbox) was written, and work went straight ahead on the family's earlier answers (Declan asleep, "keep flowing when the answers exist").
- **Part 1 (15 Dec):** the engine (`crates/budget`), Plenty Core's pieces (branch `budget-core`), then `crates/logic`.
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

## Held (waiting for Declan's go)

- None yet.

## For the Plenty Core chat

- `plenty_backup::csv` (the formula guard) is new on `budget-core`; Warranty's `csv.rs` should use it with its next update.

## For the Plenty Connect chat

- Handover §12: Standard §19.6 (Budget's exception), §5.3 and the layout sheet's step screens, the 0.21.0 listing words. Nothing for the server.
