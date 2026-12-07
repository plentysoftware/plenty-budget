# Plenty Budget: status

**Now:** 0.1.0 (beta) ready to release once the checks pass. Branch `p2-screens`; build and unit tests pass.

## Done
- Logic (tested): whole cents, periods, repeats, ledger, sheet, rollover, receipt parser, statement parser.
- Screens: Home, Activity, Scan, Budget, Insights, Add / change / delete, Accounts, Categories, Bills and pay, Savings goals, Settings (shared pages plus a Budget page).
- Scan: photo or pick, read on the phone (Tesseract, English), Check receipt, saves as one grouped entry per item. The photo is never kept.
- Bring in CSV, QIF or OFX; export CSV; the shared export and import; recycle bin for entries, bills and goals.
- Plenty Connect sync (collection `budget`), widget (Left to spend), app lock and hide-from-recents via the shared Privacy page.
- Handover for the Plenty Connect chat: `docs/HANDOVER.md`.

## Before release
- Pin the receipt reader's language file: set `TESSDATA_SHA256` in `gradle.properties` (Declan runs the one command).
- Screens and household checks on the newest commit.

## Next (after 0.1.0)
- Phone-to-phone sync (PlentySync), shared budgets (needs a server decision), more import formats, notifications for bills.

## Held (build nothing until Declan says "go")
- Nothing held.
