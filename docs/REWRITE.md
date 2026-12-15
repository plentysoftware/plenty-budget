# Plenty Budget in Rust: the inventory

The definition of done (design handover 1.1.0 §10), ticked against the new app. **E** = the engine has the rule
(`crates/budget`, tested); **L** = the app logic has it (`crates/logic`, tested through a fake phone); **A** = the app has it (`crates/app`, built for Android in GitHub's Build); **P** = seen working on the Pixel 9a (part 3, 15 Dec, made-up data). A tick means seen on the phone; what's left unticked couldn't be checked there (docs/STATUS.md says why).

## Screens

- [x] First open (welcome, Use Plenty Connect?, way of keeping track, accounts) · E: C1's list, the accounts and categories it makes · A · P
- [x] Home (and empty) · E: Left to spend, the day's share, S2's bar, account cards' lines, Coming up · A · P
- [x] Activity (and selecting) · E: rows with receipts together, day totals, the receipt row's line, 400 rows, S7 · A · P
- [x] Scan · Check receipt · the photo viewer · E: the reader's rules, Draft (S5, C4), the check line, duplicates, saving · A · P
- [x] Budget (with the plan and spent dialogs) · E: the sheet, rollover, Not planned, money in, Still to plan · A · P
- [x] Insights (week, month, year) · E: ranges, totals, S3's line, slices with Other, bars, spoken words · A · P
- [x] Add / Change (expense, income, transfer) · A · P
- [x] Accounts · Add / Change an account · E: palette and next colour · A · P
- [x] Categories · Add / Change a category · A · P
- [x] Bills and pay · Add / Change a bill or pay · E: S9's groups, the line under each · A · P
- [x] Savings goals · Add / Change a goal · E: progress and percent · A · P
- [x] Settings and every page in §7 · E: Keeping track and Notifications keys and defaults · A · P
- [x] Recycle bin · E: 0.2.1's bin kinds read and written · A · P
- [ ] The widget · the notification · E: S1's reminders, Mark paid · A · P: the notification and Mark paid (the widget not: the home screen is off limits)

## Features today

- [x] Five tabs: Home, Activity, Scan, Budget, Insights · A · P
- [x] Several accounts, by account and category; starting balance, purpose, saving and left-to-spend flags; remove and use again · E · A · P
- [x] Left to spend for the month or fortnight, with a day's share · E · A · P
- [x] Budget sheet: Plan, Spent, Left per category and account; tap to change; money in planned; Still to plan / Over planned; Not planned; Put aside · E · A · P
- [x] Ways of keeping track: Every dollar, Budget sheet, Both · E · A · P
- [x] Monthly (start day 1 to 28) or fortnightly periods; rollover · E · A · P
- [x] Receipts: take or pick a photo, read on the phone, items and suggested categories, check the total, duplicate check, one grouped entry set, the photo kept (switch), in backups and on the server · E (rules); the reader is Plenty Core's `ocr` · A · P
- [x] Bills and pay: repeats, puts itself down or waits under Coming up, transfers too · E · L (put down on open) · A · P
- [x] Savings goals: target, saving account, saved so far, a date, done · E · A · P
- [x] Insights: week, month or year; in, out, put aside; by category (donut and list) and by account · E · A · P
- [x] Bring in CSV, QIF, OFX; export CSV · E (OFX 1 and 2; Plenty Core's formula guard) · A · P
- [ ] Your data: choose what to export and import, Transfer between devices, Budget's own backup file · E (the file both ways) · A · P: export and import both ways, a 0.2.1-shaped file in (Transfer not: no second phone)
- [ ] Backups (scheduled, password, copy on Plenty Connect) · A
- [x] Recycle bin for entries, bills and goals · L (the store's bin, Undo, brought back whole and sent again) · A · P
- [ ] Plenty Connect sync (collection `budget`, photos by hash, settings copy); Other ways to sync · E (record shapes, laying changes over, deletes, plans' duplicates) · A
- [ ] Left to spend widget · A
- [ ] App lock, Hide from screenshots, What leaves this phone · A · P: Hide from screenshots and What leaves this phone (App lock not)
- [ ] Every Plenty app's shared parts: connect, sync, data, look, privacy, tinker · A

## New in the rewrite

- [x] C1 · E · A · P
- [x] C4 · E · A · P
- [x] S1 bill reminders · E (which, words, Mark paid) · A · P
- [ ] S2 the bar · E · A · P: on Home (the widget not checked)
- [x] S3 the Insights line · E · A · P
- [x] S4 Hide from screenshots on at first · A · P
- [x] S5 up to 4 photos · E · A · P
- [x] S6 shortcuts · A · P
- [x] S7 change category and move account for several · E · A · P
- [x] S8 Keeping track · A · P
- [x] S9 Bills and pay grouped · E · A · P
- [ ] Every fix in §4 · A (§4 #1 to #22; the tablet layouts of §5.12 are one column for now)

## The takeover (§9.1)

- [x] `files/budget/*.json` read once with their `meta` · E (vector: 0.2.1's shapes, written back byte for byte) · L (into the store, once; old files only read) · A · P
- [ ] `*.unreadable` left and named in What's stored · E (unreadable files listed) · A
- [x] `plenty_budget` settings · E (0.2.1's reading rules) · L (from `shared_prefs/plenty_budget.xml`) · A · P
- [ ] Bin kinds `budget_txn`, `budget_bill`, `budget_goal` · E · A
- [x] Photos checked against their names · E · L (moved into the store by hash) · A · P

**Permissions:** camera, post notifications, internet (Plenty Connect only), the shared ones · A · P (asked when first needed; Permissions page). **Notifications:** bill reminders · L · A. **Widgets:** Left to spend (0.2.1's `BudgetWidget`) · L · A. **Shortcuts:** `add`, `scan` · L · A.

**Logic (part 2, 15 tests):** Plenty Connect's round with photos by hash (and an older server left an hour) · Your data · Backups · Other ways to sync · Keeping track, Notifications, Permissions · Check receipt · what each screen shows · reminders and Mark paid · the widget and shortcuts · the bin's takeover.
