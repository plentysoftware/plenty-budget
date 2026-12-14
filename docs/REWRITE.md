# Plenty Budget in Rust: the inventory

The definition of done (design handover 1.1.0 §10), ticked against the new app. **E** = the engine has the rule
(`crates/budget`, tested); **L** = the app logic has it (`crates/logic`, tested through a fake phone); a full tick waits for the screen (part 2) and the Pixel check (part 3).

## Screens

- [ ] First open (welcome, Use Plenty Connect?, way of keeping track, accounts) · E: C1's list, the accounts and categories it makes
- [ ] Home (and empty) · E: Left to spend, the day's share, S2's bar, account cards' lines, Coming up
- [ ] Activity (and selecting) · E: rows with receipts together, day totals, the receipt row's line, 400 rows, S7
- [ ] Scan · Check receipt · the photo viewer · E: the reader's rules, Draft (S5, C4), the check line, duplicates, saving
- [ ] Budget (with the plan and spent dialogs) · E: the sheet, rollover, Not planned, money in, Still to plan
- [ ] Insights (week, month, year) · E: ranges, totals, S3's line, slices with Other, bars, spoken words
- [ ] Add / Change (expense, income, transfer)
- [ ] Accounts · Add / Change an account · E: palette and next colour
- [ ] Categories · Add / Change a category
- [ ] Bills and pay · Add / Change a bill or pay · E: S9's groups, the line under each
- [ ] Savings goals · Add / Change a goal · E: progress and percent
- [ ] Settings and every page in §7 · E: Keeping track and Notifications keys and defaults
- [ ] Recycle bin · E: 0.2.1's bin kinds read and written
- [ ] The widget · the notification · E: S1's reminders, Mark paid

## Features today

- [ ] Five tabs: Home, Activity, Scan, Budget, Insights
- [ ] Several accounts, by account and category; starting balance, purpose, saving and left-to-spend flags; remove and use again · E
- [ ] Left to spend for the month or fortnight, with a day's share · E
- [ ] Budget sheet: Plan, Spent, Left per category and account; tap to change; money in planned; Still to plan / Over planned; Not planned; Put aside · E
- [ ] Ways of keeping track: Every dollar, Budget sheet, Both · E
- [ ] Monthly (start day 1 to 28) or fortnightly periods; rollover · E
- [ ] Receipts: take or pick a photo, read on the phone, items and suggested categories, check the total, duplicate check, one grouped entry set, the photo kept (switch), in backups and on the server · E (rules); the reader is Plenty Core's `ocr`
- [ ] Bills and pay: repeats, puts itself down or waits under Coming up, transfers too · E · L (put down on open)
- [ ] Savings goals: target, saving account, saved so far, a date, done · E
- [ ] Insights: week, month or year; in, out, put aside; by category (donut and list) and by account · E
- [ ] Bring in CSV, QIF, OFX; export CSV · E (OFX 1 and 2; Plenty Core's formula guard)
- [ ] Your data: choose what to export and import, Transfer between devices, Budget's own backup file · E (the file both ways)
- [ ] Backups (scheduled, password, copy on Plenty Connect)
- [ ] Recycle bin for entries, bills and goals · L (the store's bin, Undo, brought back whole and sent again)
- [ ] Plenty Connect sync (collection `budget`, photos by hash, settings copy); Other ways to sync · E (record shapes, laying changes over, deletes, plans' duplicates)
- [ ] Left to spend widget
- [ ] App lock, Hide from screenshots, What leaves this phone
- [ ] Every Plenty app's shared parts: connect, sync, data, look, privacy, tinker

## New in the rewrite

- [ ] C1 · E
- [ ] C4 · E
- [ ] S1 bill reminders · E (which, words, Mark paid)
- [ ] S2 the bar · E
- [ ] S3 the Insights line · E
- [ ] S4 Hide from screenshots on at first
- [ ] S5 up to 4 photos · E
- [ ] S6 shortcuts
- [ ] S7 change category and move account for several · E
- [ ] S8 Keeping track
- [ ] S9 Bills and pay grouped · E
- [ ] Every fix in §4

## The takeover (§9.1)

- [ ] `files/budget/*.json` read once with their `meta` · E (vector: 0.2.1's shapes, written back byte for byte) · L (into the store, once; old files only read)
- [ ] `*.unreadable` left and named in What's stored · E (unreadable files listed)
- [ ] `plenty_budget` settings · E (0.2.1's reading rules) · L (from `shared_prefs/plenty_budget.xml`)
- [ ] Bin kinds `budget_txn`, `budget_bill`, `budget_goal` · E
- [ ] Photos checked against their names · E · L (moved into the store by hash)

**Permissions:** camera, post notifications, internet (Plenty Connect only), the shared ones. **Notifications:** bill reminders. **Widgets:** Left to spend. **Shortcuts:** `add`, `scan`.
