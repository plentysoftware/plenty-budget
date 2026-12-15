# Plenty Budget in Rust: the inventory

The definition of done (design handover 1.1.0 §10), ticked against the new app. **E** = the engine has the rule
(`crates/budget`, tested); **L** = the app logic has it (`crates/logic`, tested through a fake phone); **A** = the app has it (`crates/app`, part 2: built for Android in GitHub's Build, not yet seen on a phone); a full tick waits for the Pixel check (part 3).

## Screens

- [ ] First open (welcome, Use Plenty Connect?, way of keeping track, accounts) · E: C1's list, the accounts and categories it makes · A
- [ ] Home (and empty) · E: Left to spend, the day's share, S2's bar, account cards' lines, Coming up · A
- [ ] Activity (and selecting) · E: rows with receipts together, day totals, the receipt row's line, 400 rows, S7 · A
- [ ] Scan · Check receipt · the photo viewer · E: the reader's rules, Draft (S5, C4), the check line, duplicates, saving · A
- [ ] Budget (with the plan and spent dialogs) · E: the sheet, rollover, Not planned, money in, Still to plan · A
- [ ] Insights (week, month, year) · E: ranges, totals, S3's line, slices with Other, bars, spoken words · A
- [ ] Add / Change (expense, income, transfer) · A
- [ ] Accounts · Add / Change an account · E: palette and next colour · A
- [ ] Categories · Add / Change a category · A
- [ ] Bills and pay · Add / Change a bill or pay · E: S9's groups, the line under each · A
- [ ] Savings goals · Add / Change a goal · E: progress and percent · A
- [ ] Settings and every page in §7 · E: Keeping track and Notifications keys and defaults · A
- [ ] Recycle bin · E: 0.2.1's bin kinds read and written · A
- [ ] The widget · the notification · E: S1's reminders, Mark paid · A

## Features today

- [ ] Five tabs: Home, Activity, Scan, Budget, Insights · A
- [ ] Several accounts, by account and category; starting balance, purpose, saving and left-to-spend flags; remove and use again · E · A
- [ ] Left to spend for the month or fortnight, with a day's share · E · A
- [ ] Budget sheet: Plan, Spent, Left per category and account; tap to change; money in planned; Still to plan / Over planned; Not planned; Put aside · E · A
- [ ] Ways of keeping track: Every dollar, Budget sheet, Both · E · A
- [ ] Monthly (start day 1 to 28) or fortnightly periods; rollover · E · A
- [ ] Receipts: take or pick a photo, read on the phone, items and suggested categories, check the total, duplicate check, one grouped entry set, the photo kept (switch), in backups and on the server · E (rules); the reader is Plenty Core's `ocr` · A
- [ ] Bills and pay: repeats, puts itself down or waits under Coming up, transfers too · E · L (put down on open) · A
- [ ] Savings goals: target, saving account, saved so far, a date, done · E · A
- [ ] Insights: week, month or year; in, out, put aside; by category (donut and list) and by account · E · A
- [ ] Bring in CSV, QIF, OFX; export CSV · E (OFX 1 and 2; Plenty Core's formula guard) · A
- [ ] Your data: choose what to export and import, Transfer between devices, Budget's own backup file · E (the file both ways) · A
- [ ] Backups (scheduled, password, copy on Plenty Connect) · A
- [ ] Recycle bin for entries, bills and goals · L (the store's bin, Undo, brought back whole and sent again) · A
- [ ] Plenty Connect sync (collection `budget`, photos by hash, settings copy); Other ways to sync · E (record shapes, laying changes over, deletes, plans' duplicates) · A
- [ ] Left to spend widget · A
- [ ] App lock, Hide from screenshots, What leaves this phone · A
- [ ] Every Plenty app's shared parts: connect, sync, data, look, privacy, tinker · A

## New in the rewrite

- [ ] C1 · E · A
- [ ] C4 · E · A
- [ ] S1 bill reminders · E (which, words, Mark paid) · A
- [ ] S2 the bar · E · A
- [ ] S3 the Insights line · E · A
- [ ] S4 Hide from screenshots on at first · A
- [ ] S5 up to 4 photos · E · A
- [ ] S6 shortcuts · A
- [ ] S7 change category and move account for several · E · A
- [ ] S8 Keeping track · A
- [ ] S9 Bills and pay grouped · E · A
- [ ] Every fix in §4 · A (§4 #1 to #22; the tablet layouts of §5.12 are one column for now)

## The takeover (§9.1)

- [ ] `files/budget/*.json` read once with their `meta` · E (vector: 0.2.1's shapes, written back byte for byte) · L (into the store, once; old files only read) · A
- [ ] `*.unreadable` left and named in What's stored · E (unreadable files listed) · A
- [ ] `plenty_budget` settings · E (0.2.1's reading rules) · L (from `shared_prefs/plenty_budget.xml`) · A
- [ ] Bin kinds `budget_txn`, `budget_bill`, `budget_goal` · E · A
- [ ] Photos checked against their names · E · L (moved into the store by hash) · A

**Permissions:** camera, post notifications, internet (Plenty Connect only), the shared ones · A. **Notifications:** bill reminders · L · A. **Widgets:** Left to spend (0.2.1's `BudgetWidget`) · L · A. **Shortcuts:** `add`, `scan` · L · A.

**Logic (part 2, 15 tests):** Plenty Connect's round with photos by hash (and an older server left an hour) · Your data · Backups · Other ways to sync · Keeping track, Notifications, Permissions · Check receipt · what each screen shows · reminders and Mark paid · the widget and shortcuts · the bin's takeover.
