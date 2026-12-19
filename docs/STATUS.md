# Plenty Budget: status

## 0.22.0 released (19 Dec 2026)

- **Released:** https://github.com/plentysoftware/plenty-budget/releases/tag/v0.22.0 (pre-release, beta), from `main` 91cd1dc, Release run 50462635561.
- **Signing:** all three APKs (arm64, armv7, x86_64) checked with `apksigner verify --print-certs`: SHA-256 `1a5e1a45d5a311f2806e65d273ced968aea737f7d70c9c5c8eb4bfe62a45d83b`, the family key.
- **F-Droid:** plenty-fdroid repo.yml 50463695782 green; https://apps.plentysoftware.org/repo/index-v1.json lists 0.22.0.
- **Website:** plentysoftware.org deploy.yml 50465295625 green; plentysoftware.org/apps/budget/ shows 0.22.0.
- **Old releases:** 0.2.1 deleted; 0.21.0 kept as the fallback. Tags kept.

## 0.22.0 ready (18 Dec 2026, on `rust`; released 19 Dec, above)

On **Plenty Core v0.33.0** (the submodule at the tag, b75dbcd; before it Core `main` 43bf3ad, from 0.17.0; v0.32.0 is the same code). VERSION_CODE 5 (APKs 51, 52, 53). Release note: `.github/release-note.md`. Runs: **paused 19 Dec (laptop heat) while the Core v0.33.0 commit's (f56d0d0) Build, Screens and Household ran on GitHub; not yet seen. Next: read every PROBLEM line of any red run, fix them in one push, then release (Recipes, Voice Recorder and Budget by this helper; Calculator by its own helper).** Code on v0.33.0, version, release note and this list are done.

**Plenty Core 0.32.0's changes, done:**
- `Tapped::Move(m)` answered as the moves were before; `Tapped::Open(url)` opens Help's Plenty Software row; Help opens the help page (Core 0.18.0).
- **The restore:** nothing to hand Plenty Connect. Budget's records keep their own ids (`<kind>.<id>`, 0.2.1's) and a first sync pulls everything before sending, so your own entries, bills, goals and receipts already come back after a reinstall or on a new phone, as yours; `AppInfo` already sent `group` and `install`. Household (plenty-apps' shared check, now also on `rust`) runs its reinstall and leave-and-join-again scenarios.
- Slint from `plenty-core/tools/slint.sh` (Build, Release, Screens, `tools/build-rust.sh` for Household); licence `GPL-3.0-only`.
- `privacy` in `Ctx`; `export` in `settings::App` is **no password and no Plenty Connect details** (Budget's file carries neither: Your data and Transfer no longer mention them).
- Receipt photos (Choose a photo) through Android's photo picker (`files::Pick::Image`).
- **The privacy round's pieces:** Offline mode (Budget reaches only your own Plenty Connect, which it stops), Is this app genuine? in About. Budget's own Privacy page (What leaves this phone, its own Our promise) gets them as Plenty Core's page does (a copy of Core's private `with_privacy`: a Core item).
- Screens: `PLENTY_SCREENS_BEFORE=tools/screens-before.sh` (screenshots allowed, plus made-up accounts, categories, this month's entries and a plan as 0.2.1's files), 180 minutes; Gradle with 4 GB.

**Findings fixed** (Phone click-through 1.2.0 §22; alignment findings part 1 §7):
- UI 4: with nothing planned, Home's card says **Spent so far** "$12.50" and "$12.50 spent · nothing planned yet: plan it on the Budget tab" (no ⚠, no red, no 100%), tested.
- UI 3: the categories sit straight under the amount, so they show above the keyboard while the amount is typed and Save doesn't move under the finger when it closes.
- UI 5: Activity names the account alone under a category title ("Eating out" over "Spending"; tested); the Budget tab's hint says "Tap Money in or a planned amount to change it."
- UI 2: the first questions' lines are short ("Log what comes in and goes out.", "Plan each category, then tick it off.", "A plan that fills in as you log."); Both stays chosen to start (the handover's suggestion).
- Part 1 §7.1: Home with nothing planned and nothing in or out is one line and one button ("Nothing in or out yet" · Add money in or out), Standard §6.2. §7.2 (five tab labels running together at large text): Plenty Core 0.32.0. §7.3 (the walk ending at Accounts): Core 0.32.0's walk; made-up money gives it more to see. §7.5: STATUS's stale "Next" and "Before release" are gone.
- Broken 1 and Missing 6 (Join with the camera denied, no paste): **left for Plenty Core 0.33.0's Join Plenty Connect flow** (the brief, step 5).

**Feature parity (0.22.0)** — 0.2.1's README and screens, the handover, the family review answers and the Standard 3.3.0:
- [x] Five tabs: Home, Activity, Scan, Budget, Insights
- [x] Accounts with a starting balance, what each is for, counting towards Left to spend or for saving; colours; Write your own
- [x] Left to spend for the month or fortnight with a day's share (and Spent so far while nothing is planned)
- [x] The budget sheet: Plan, Spent and Left per category and account, Money in, Still to plan, Not planned, Put aside
- [x] Every dollar, Budget sheet or Both; monthly (any day 1 to 28) or fortnightly, with rollover
- [x] Scanning receipts on the phone (Take a photo or Choose a photo): items, suggested categories, the total checked, a duplicate check, the photo kept if you like, several photos for a long receipt
- [x] Bills and pay that put themselves down or wait under Coming up; reminders with Mark paid
- [x] Savings goals with Want it by
- [x] Insights by week, month or year, by category and by account
- [x] CSV, QIF and OFX statements in; the activity CSV out (with the formula guard)
- [x] Budget's own backup file; Transfer between devices (all six buttons); scheduled backups carrying the recycle bin
- [x] The recycle bin with Undo, explained once
- [x] Plenty Connect (with receipt photos where the server keeps them) and Other ways to sync; your own back after a reinstall
- [x] The Left to spend widget; two icon shortcuts
- [x] Make it yours, Accessibility, Language and region, Format, Notifications, Permissions
- [x] Privacy and security: App lock, Hide from screenshots, **Offline mode (new)**; About with App and Core versions, Privacy last, **Is this app genuine? (new)**
- [x] Join Plenty Connect, one way (Plenty Core 0.33.0): Use Plenty Connect? when another Plenty app here is joined, else Scan the QR code and Paste a join link on one page, from first open and Settings; the camera asked for only on Scan
- [x] Share privately and plain file names for receipt photos and exports (Plenty Core 0.33.0's `privacy_round`)
- [x] The private keyboard (the privacy round's table: "Budget (account numbers)") — nothing to turn on: Budget keeps no account numbers (an account has a name, a purpose and a colour), and App lock's and the backup password's boxes are Plenty Core's
- [ ] A group title for bill notifications ("3 bills due tomorrow") — **needs Plenty Core** (its notifications have no group title; Android groups them without one)
- [ ] Tablet layouts of the handover's §5.12 — **needs Declan's eye on a tablet** (decided 15 Dec: one and two a row everywhere until a tablet check; no tablet here)

- [x] Help and Send feedback as the app's own pages (Plenty Core 0.33.0's HelpScreen and FeedbackScreen): the app's questions from its README, then the family's; More help on the web on plentysoftware.org
- [x] Choice dialogs act on one tap (ChoiceDialog); a dialog's only text box takes the focus
- [x] Debug builds signed with one key kept in the repo (`android/app/debug.keystore`), so each installs over the last on the test phone

**Left, and why:** real shop receipts (Declan's, held since 15 Dec: no camera shots from here); the phone round (the main session's); README screenshots, the website's and F-Droid's pictures, one tagline everywhere and the inbox card (the main session's, at the 0.22.0 milestone).

## Version

Released: **0.21.0 (beta), rewritten in Rust** (15 Dec 2026, `v0.21.0 at 8f9c39f`), on `main` and `rust`, VERSION_CODE 4 (APKs 41, 42, 43), on **Plenty Core 0.17.0** (8fb511d, Budget's pieces released). Before it: 0.2.1 (beta), Kotlin.

## The Rust rewrite (branch `rust`)

- **Part 1 (15 Dec, done):** the outline (`docs/20261215 Plenty Budget Rust outline 1.0.0.md`), the engine (`crates/budget`, 116 tests), Plenty Core's pieces on `budget-core`, the OCR comparison.
- **Part 2 (15 Dec, done):** `crates/logic` finished (15 tests: Plenty Connect's round with photos, Your data, Backups, Other ways to sync, Settings pages, Check receipt, the screens in words, reminders and Mark paid, the widget and shortcuts); `crates/app` (every screen of handover §5 and §7, built for Android); `android/` (0.2.1's names kept); Build (fmt, clippy, tests, licences, Android clippy, three debug APKs with the text reader's models) and Release as Warranty's. `docs/REWRITE.md` has the ticks (**A** = in the app).
- **Part 3 (15 Dec, the Pixel 9a check, done):** GitHub's debug APK checked on the Pixel with made-up data (below); 19 things fixed on `rust` and 5 on Plenty Core's `budget-core` (Check green). Screenshots in `/srv/plenty-inbox/4-Apps/Budget/20261215 Budget 0.21.0 Pixel screenshots/`.
- **Released (15 Dec):** Plenty Core 0.17.0 with Budget's pieces, the submodule moved to it, then 0.21.0 (beta) to GitHub, F-Droid and the website.

## Checked on the Pixel 9a (15 Dec, part 3)

- **Works:** first open (welcome, Step 1's radio cards, Step 2's ticks with Write your own, a name already there refused, "Tick at least one account."); Home, Activity (account chips that scroll, search, hold to select, Delete, Change category, Move, Undo), Budget (period switcher, plan dialog, Add a line, ⋮), Insights (S3's line, donut, bars), Add and Change with the pinned Save and "Save your changes?"; Accounts, Categories (search, Add), Bills and pay (S9), Savings goals; Settings in the family order ending Help, Send feedback, About, Plenty Software; Keeping track, Notifications (the time picker), Your data, Permissions, Privacy, About, the bin (Bring it back); S4 on at first; statements in (CSV, QIF, OFX; a second CSV into the same account adds nothing); the activity CSV and Budget's backup out (zip with photos) and a 0.2.1-shaped backup in; the bill reminder ("Phone, $65.00 tomorrow" · "From Bills. Due Wed 16 Dec.") and **Mark paid** from the notification (the entry on its due day, "Phone marked paid"); both shortcuts (open and already open); **the takeover** of 0.2.1-shaped files put in the app's folder before its first open (14 records, the receipt's photo, 0.2.1's settings, Insights first, the bill under Coming up).
- **Receipts (made-up thermal-style pictures, 12 MP, through Choose a photo and the corners):** the models load from the APK; reading takes **2.4 to 4.5 s** a photo (to Check receipt); the app's memory (PSS) is about 130 MB at rest, **peaks at 350 to 475 MB** while reading and settles near 200 MB. Hardware 4 of 4, long receipt 8 of 8 then S5's second photo 4 of 4 ($86.90, both photos kept), petrol 2 of 2 (after the fix), grocery 6 of 7 (the reader read "DOG BISCUITS 3KG 18.00" without its point; Check receipt's line says the items don't add up, and the person adds it). C4: an item's account and category changed, saved as one receipt "2 categories · Spending and Lexi". Part 1's set read 54 of 60 items (53 before the fixes).
- **Fixed (on `rust` 98fa199, 73d591f, 14ccf1f, 9b43ba3; Plenty Core `budget-core` f718764):** Android's Back crashed the app on every screen but the tabs; leaving a changed form never asked "Save your changes?" (entry, account, category, bill, goal, Check receipt); the entry's amount box (big, the money sign, focused); wrapped chips drifted right, More… looked chosen, no ✓ on the chosen chip; a bill lost its account after picking a category, repeat or day; the sheet's Plan, Spent and Left didn't line up; Home's account cards were uneven; Budget's empty state had no title; an empty plan saved 0.00; no Undo after the bin's first explanation; Add a photo only opened the camera (now Take a photo or Choose a photo); Check receipt's item chips had no outline, Remove item left gaps, the shop's box was cut short; a statement's count crammed into the picker's title; petrol receipts lost the fuel line (the name on the line above); a lost decimal point (taken only when it makes the total); "want it by no date"; the bin's raw dates; Our promise twice on Privacy; "No category · No category"; Core: first open's icon was a white square (`whole-icon`), rows with a wrapped line drew over each other (Your data, Permissions, Notifications), no export icon, "already got one called lexi" (now "Lexi"), the five shared words now Core's.
- **Not checked, and why:** real shop receipts (none to photograph tonight; Declan will try them); Take a photo (it opens a camera app, which could show something personal; Choose a photo went through the same corners and reader); the update over a real 0.2.1 (a 0.2.1 debug build won't install beside Declan's apps: it redeclares `SHARE_PAIR`, owned by Warranty; and each debug build has its own key), so the takeover was checked with its files placed by hand and by `crates/logic`'s tests; the widget (the home screen is off limits; its rows are tested); Plenty Connect, Transfer between devices, phone to phone and folder sync (no server or second phone for a debug build); scheduled backups and App lock; the before-10 am day (the phone's zone is used, as Warranty's fix); tablets.

## Decisions made for Declan

- 15 Dec: **released 0.21.0 before real shop receipts were tried**, as a beta, because made-up receipts read 54 of 60 items and Check receipt flags any that don't add up; Declan keeps flowing through the apps. People may notice: an odd item on a real receipt missing until 0.21.1.
- Part 1's (15 Dec): version 0.21.0 (answer 73); workspace as Warranty's; Core's CSV guard; our own OFX, CSV and QIF readers; records laid over and unknown fields kept; Where it went's five and Other; S3's "week before"; colours for written-in accounts; `ocrs` not Tesseract; the store's `budget` collection and bin; the takeover; the bin explained once; About's family order; Investments #7A5CA8, reminders 6:00 pm.
- Declan's yes, 15 Dec: part 1's decisions (`ocrs` as the receipt reader, version 0.21.0), and Choose what to export and import's **Settings** and **Plenty Connect details** ticks built as suggested: Budget's file and Transfer carry the records and photos, settings travel through Plenty Core's settings copy (as Warranty).
- **The text reader's models are CC BY-SA 4.0** (they inherit Google Research's HierText dataset's licence; part 1 said MIT or Apache-2.0, which is only their code's). CC BY-SA 4.0 goes one way into GPL-3.0, so they ship in the APK, credited in About and the README in the words their author asks for. Plenty Core's note is fixed on `budget-core`.
- `cargo deny check licenses` runs in Build for the engine and the app (`deny.toml`, found by cargo-deny above each manifest); the release build makes the text reader (`ocrs`, `rten`) fast (opt-level 3), the rest small.
- Camera: declared through Plenty Core's shell (as Warranty) and asked for, with its reason, the first time you scan. 0.2.1 borrowed the camera app without it. Choose a photo also goes through the scanner's corners before reading.
- (People may notice) Bill reminders are one notification per bill; Android groups several itself, without the handover's "3 bills due tomorrow" title (Plenty Core's notifications have no group title yet).
- (People may notice) Tapping a receipt's row in Activity opens its first item (0.2.1: "tap opens the entry"); its photos are on Scan's Recent receipts.
- (People may notice) Every picker (category, account, Add a line, Move to another account) is Plenty Core's list picker with a search; the entry form shows 7 categories then More….
- Budget's sheet and Home's cards are one and two a row on every screen; the tablet layouts of §5.12 wait for the Pixel and tablet screens check.
- The widget always shows S2's bar under the amount (a widget can't know its height); a new Plenty Core piece draws it (`WidgetView::progress`).
- Accounts, Categories, Bills and pay and Savings goals are rows with › on Settings' main page that open the app's own screens; Want it by is Pick a date or No date.
- A Plenty Connect backup copy over 8 MB (photos) stays in the folder only, and Backups says so; Choose what to export saves Budget's backup file.
- The five shared words Budget lacked now come from Plenty Core 0.16.1 (`plenty_perm_camera`, `plenty_perm_notifications`, `plenty_bin`, `plenty_core_allow_notifications`, `plenty_core_back`); Budget's own copies are gone.
- 15 Dec (part 3, people may notice): Add a photo on Check receipt offers Take a photo or Choose a photo (it only opened the camera).
- 15 Dec (part 3): the receipt reader takes a priced line's name from the line above when it has none of its own ("PUMP 3 UNLEADED 91" over "38.52L @ 189.9  73.15"), and a price that lost its point ("1800") only when that makes the items add up exactly to the total. Shops with "fuel" or "servo" in their name suggest Petrol.
- 15 Dec (part 3, people may notice): after the takeover Hide from screenshots stays on until the person answers "Allow screenshots in this app?" (Plenty Core's rule for every app, as Warranty), not the handover's "keeps today's value".
- 15 Dec (part 3): statements' dates are read day first, as 0.2.1 (a US-style QIF, month first, reads nothing; Australian banks write day first). With Budget sheet there's no Not planned row (0.2.1's rule).
- 15 Dec (part 3): Plenty Core's `PlentyWindow::take-back-focus()` (added while chasing the Back crash, whose real cause was Budget's double borrow) is kept: Budget calls it on each screen and tab change so Back always reaches the window.
- Laptop: the app was checked for Android locally (`cargo ndk check` and clippy, -j 4; Slint's desktop build needs fontconfig, which the laptop lacks); no Gradle ran here. Screens and Household still use the shared Kotlin workflows, as Warranty's.
- 17 Dec: the old Kotlin app/ removed on rust; main gets it at the next release. Screens now checks the Rust app with Plenty Core's screens check on the six screens, as Calendar and Camera do. Before the first start, tools/screens-before.sh has the made-up person allow screenshots (shared_prefs/Prefs.xml, taken over at the first start): until that's answered the app hides itself, so every picture was black (Price Tracker's find, 17 Dec); a broken step fails the check. Household keeps plenty-apps' shared check (its scenarios and the release build), whose one Gradle task, android/'s :app:checkDebug or :app:checkRelease, builds the Rust library for the emulator first (tools/build-rust.sh), as Files and Music do; its pictures are still black (it has no step before the first start). The root settings.gradle.kts, build.gradle.kts and gradle/libs.versions.toml went with app/ (the Rust build uses android/'s own); gradlew, gradle/wrapper and gradle.properties stay. tools/words.py read app/'s strings once; to run it again, take them from the old tag.
- 17 Dec, Declan ("all yes"): **every app's backup carries the bin.** The backup file (`plenty-budget-backup.json`, or `budget.json` in the zip) gets a `bin` list (each binned entry, bill and goal by its server id, with its fields and the time it went in; 0.2.1 and older Rust builds ignore it); bringing a backup in puts them back in the bin with their times, never live, skipping ids already here and anything binned 30 days or more, and no longer brings back to life something this phone has in its bin. Also: Screens pictures keep showing the app already set up for first open; the privacy round's design calls are accepted as in Plenty Core's STATUS.

## Held (waiting for Declan's go)

- Nothing.

## For the Plenty Core chat

- `budget-core` (6fc784a, 0.16.1 merged) adds `WidgetView::progress` (Java `PlentyWidget` too), the ocrs-models licence note, and part 3's family fixes: FirstOpen's `whole-icon` (Warranty, Wallet and To Do pass a full-colour icon too and show a white square), Row and SwitchRow as tall as a wrapped line (Warranty's Your data has the same overlap), an `export` icon (Warranty's Save out rows name it), Write your own naming the one already there, `PlentyWindow::take-back-focus()`. Release it as 0.17.0. Notifications could use a group title ("3 bills due tomorrow").
- Privacy's Going online still says "Switch off any you don't want" for apps with notes only (Budget, Warranty).
- `plenty_backup::csv` is new; Warranty's `csv.rs` should use it with its next update.

## For the Plenty Connect chat

- Handover §12: Standard §19.6 (Budget's exception), §5.3 and the layout sheet's step screens, the 0.21.0 listing words. Nothing for the server.
