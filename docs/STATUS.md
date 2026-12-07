# Plenty Budget: status

**Now:** 0.1.0 (beta) in progress. Branch `p2-screens` builds and passes its 61 unit tests (run 47777251483).

## Done
- Logic (tested): money in whole cents, periods (monthly 1 to 28, fortnightly), repeats, ledger, budget sheet, rollover.
- Data: tables with atomic writes, recycle bin restore for transactions, export and import (adds only missing records).
- Screens: Home, Activity, Budget (tap plan or spent to change), Insights (donut, by account), Add / change / delete, Settings (Budget page plus the shared pages).
- First open: pick Every dollar, Budget sheet or Both, then the starter accounts.
- New icon (S2): braided money tree in a pot with a coin.

## Next, in order
1. Screens, light and dark, read the report, fix what is flagged.
2. Accounts and Categories pages (add, rename, archive, order, colour).
3. Bills (recurring) and Goals pages.
4. Scan tab: on-phone receipt reading and the Check receipt screen.
5. Plenty Connect sync (needs the server side first, see HANDOVER).
6. Import formats (CSV, QIF, OFX), widget, app lock.

## Held (build nothing until Declan says "go")
- Nothing held yet.

## Not done yet, so 0.1.0 is not published
- Screens and household checks not run.
- Signing secrets not confirmed: `gh secret list --repo plentysoftware/plenty-budget`.
