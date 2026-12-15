# Plenty Budget: status

## Version

Released: **0.2.1 (beta), Kotlin** (`main`). In progress: **0.21.0 (beta), rewritten in Rust** on branch `rust`, VERSION_CODE 4 (APKs 41, 42, 43). Plenty Core at `budget-core` (not merged, not released).

## The Rust rewrite (branch `rust`)

- **Part 1 (15 Dec, done):** the outline (`docs/20261215 Plenty Budget Rust outline 1.0.0.md`), the engine (`crates/budget`, 116 tests), Plenty Core's pieces on `budget-core`, the OCR comparison.
- **Part 2 (15 Dec, done):** `crates/logic` finished (15 tests: Plenty Connect's round with photos, Your data, Backups, Other ways to sync, Settings pages, Check receipt, the screens in words, reminders and Mark paid, the widget and shortcuts); `crates/app` (every screen of handover §5 and §7, built for Android); `android/` (0.2.1's names kept); Build (fmt, clippy, tests, licences, Android clippy, three debug APKs with the text reader's models) and Release as Warranty's. `docs/REWRITE.md` has the ticks (**A** = in the app).
- **Part 3:** the Pixel 9a check (real receipts first), fixes, Plenty Core released with Budget's pieces, then 0.21.0 (beta).

## Decisions made for Declan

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
- Five words Plenty Core lacks (`plenty_permission_camera`, `plenty_permission_notifications`, `plenty_allow_notifications`, `plenty_bin_title`, `plenty_core_back`) are Budget's own for now.
- Laptop: the app was checked for Android locally (`cargo ndk check` and clippy, -j 4; Slint's desktop build needs fontconfig, which the laptop lacks); no Gradle ran here. Screens and Household still use the shared Kotlin workflows, as Warranty's.

## Held (waiting for Declan's go)

- Nothing.

## Before release (part 3)

- Real receipts (Woolworths, Coles, Bunnings, a petrol station) on the Pixel 9a; reading time and memory there. Then every screen against the mock-ups, the takeover from 0.2.1 on the phone, the widget kept in place.

## For the Plenty Core chat

- `budget-core` adds `WidgetView::progress` (Java `PlentyWidget` too) and the ocrs-models licence note; release it as 0.17.0 once Budget's part 3 passes. Notifications could use a group title ("3 bills due tomorrow").
- The five words above are missing from `plenty-ui`'s words; Warranty may show their keys (Permissions, Notifications).
- `plenty_backup::csv` is new; Warranty's `csv.rs` should use it with its next update.

## For the Plenty Connect chat

- Handover §12: Standard §19.6 (Budget's exception), §5.3 and the layout sheet's step screens, the 0.21.0 listing words. Nothing for the server.
