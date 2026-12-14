20261215 · Plenty Budget Rust outline · 1.0.0

# Plenty Budget in Rust: the outline

**For:** Declan. **From:** the build session, 15 December 2026. **Built from:** `Handovers/20261214 Plenty Budget design handover 1.1.0.md`, the Standard 3.2.0, the layout sheet 2.2.0, the family review answers 1.0.0, and the released Rust apps (Warranty is the closest shape: it built the receipt scanner Budget reuses). Declan said to keep flowing through apps when the answers already exist, so work started straight after this was written, on the family's earlier answers. Anything that truly works differently and couldn't be decided is under "Held" in the repo's `docs/STATUS.md`, with the answer that was built.

## What gets built

Plenty Budget **0.21.0 (beta)**: everything 0.2.1 does, on Plenty Core, plus everything new the handover lists (C1 tick-box accounts with Investments and your own, C4 receipts split by account, S1 bill reminders, S2 the bar under Left to spend, S3 the Insights line, S4 Hide from screenshots on at first, S5 up to four photos a receipt, S6 icon shortcuts, S7 changing several entries at once, S8 Keeping track, S9 Bills and pay grouped) and every fix in its §4. Same app ID (`org.plentysoftware.budget`), key, icon, colours (Shiraz and Gold), data and Plenty Connect collection (`budget`, protocol v1, nothing new on the server). `VERSION_CODE` 4 (0.2.1 is 3); one APK per processor (41, 42, 43).

The version is 0.21.0, not the handover's 0.3.0: Standard 3.2.0 §15 and family answer 73 ("every rewrite comes out as 0.21.0, Budget and Camera too").

## The crates

| Crate | Where | What |
|---|---|---|
| `budget` (the engine) | `crates/budget` | Money in whole cents (`i64`); monthly and fortnightly periods and Insights' ranges; repeats that keep their day; the ledger and the sheet (rollover, Not planned, money in, Left to spend and its day's share); bills put down once each, Mark paid, the evening-before reminders; statements (CSV, QIF, OFX 1 and 2) and Adds only what's new; the receipt reader's rules (shop, day, total, items, discounts, the category by shop) with C4 and S5; records read and written in 0.2.1's shapes with unknown fields kept; the takeover of 0.2.1's files; Plenty Connect's record shapes; the backup file both ways (JSON or zip with photos); the activity CSV; first open's accounts and the starting categories; the settings; Insights' line, slices and bars; selecting. 0.2.1's 80 tests are Rust tests with the same inputs and answers. No screens, no phone calls. |
| `budget-logic` | `crates/logic` | What's kept (Plenty Core's store), the takeover into it, the changes people make (with the bin and Undo), bills put down on open, later Plenty Connect's round, Your data, Backups, Other ways to sync, the Settings pages, the widget, shortcuts and reminders, all tested on the computer through a `Phone` trait with a fake. |
| `app` | `crates/app` | Slint screens on `plenty-ui` (part 2). |
| `android/` | | The shell's manifest, 0.2.1's component names kept (the widget's provider class too), one APK per processor (part 2). |

**Plenty Core pieces first** (branch `budget-core`, from 0.16.0), only what 0.16.0 lacks (handover §12):

1. First open's setup steps: `StepScreen` ("Step 1 of 2"), `RadioCard`, `TickList` with `WriteYourOwn` (the rules in `plenty_ui::setup`).
2. Chips inside the top bar: already in 0.16.0.
3. The period switcher (`PeriodSwitcher`).
4. Charts: `DonutChart` (total in the middle, its list beside it), `BarRows`, `ProgressBar`, each with its full spoken sentence; the chart palette (eight colours, 3:1 on the cards of all three themes); the "over" colour and the money-in green, each 4.5:1 as text.
5. Selecting with Undo and the first-delete dialog: already in 0.16.0.
6. Reminders with buttons that reach Rust: already in 0.16.0 (`remind::Button`, `notify::show_at`).
7. **Text reading** (`plenty-ocr`, new crate): one piece for Budget, Recipes and Camera, wired to the scanner's `Reader` hook.
8. Colour swatches (`SwatchPicker`).
9. Notifications with a switch, a time (`settings::make::time`, the shared `TimePicker`) and Android's settings last (the page itself is already in 0.16.0).
10. The icons `account` and `goal`.

Also found on the way: Plenty Core's CSV formula guard (`plenty_backup::csv`, which the Standard names but Core lacked) and `files::asset` in the shell (to read the text reader's models from the app). Sample screens: Settings › Sample checks › Budget pieces.

**Other people's crates** (each `cargo deny`-checked before release, credited in About and the README):

| Job | Crate | Licence | Note |
|---|---|---|---|
| Dates, periods, repeats | `jiff` | MIT or Unlicense | The family's; our own period and repeat rules on it |
| JSON | `serde_json` | MIT or Apache-2.0 | |
| Receipt text patterns | `regex` | MIT or Apache-2.0 | 0.2.1's patterns, our own code |
| Backup zip | `zip`, `flate2` (pure-Rust deflate) | MIT; MIT or Apache-2.0 | As Plenty Core |
| Photo names | `sha2`, `base64` | MIT or Apache-2.0 | As Plenty Core |
| Reading receipts | `ocrs` 0.14 with `rten` 0.28 (in Plenty Core's `plenty-ocr`) | MIT or Apache-2.0 | Pure Rust. Its English models (2.5 MB and 9.7 MB, ONNX) are fetched at build time and pinned by SHA-256, as 0.2.1's Tesseract file was; never in a repo |
| Pictures | `image` (in Plenty Core) | MIT or Apache-2.0 | Upright by EXIF, grey, resized, JPEG: already Core's picture piece, so `kamadak-exif` isn't needed |
| CSV, OFX 2 | none | | 0.2.1's reading rules in our own code (one small tag reader for OFX 1 and 2), and Core's formula guard on export: `csv` and `quick-xml` aren't needed |
| Money | none | | Whole cents as `i64` |

Nothing wraps C or C++. Tesseract and `leptess` are not used.

## Does `ocrs` read clearly worse than today's Tesseract?

**No. On the receipts we could test, it reads clearly better through Budget's receipt reader.** Recommendation: `ocrs`, as built.

How it was tested: there are no real receipt photos to hand (none in the repos, the inbox, or Warranty's tests), so `plenty-core/tools/ocr-receipts.py` draws five made-up Australian receipts (a supermarket, another supermarket, a hardware store, a petrol station, a chemist), each in three states a phone gives the reader after the scanner: clean, pale faded thermal paper, and a photo (soft, a little crooked, uneven light, JPEG). The workflow **OCR compare** on `rust` reads all 15 with `ocrs` (as Plenty Core runs it) and with Tesseract 5 and 0.2.1's own language file (`tessdata_fast` 4.1.0, checked against 0.2.1's pin) after 0.2.1's own grey-and-contrast step, then puts each text through Budget's receipt reader:

| Reader | Shop | Day | Total | Items with the right price | Text match |
|---|---|---|---|---|---|
| `ocrs` (Plenty Core) | 14 of 15 | 14 of 15 | **14 of 15** | **53 of 60** | 98.0% |
| Tesseract, as 0.2.1 runs it (page layout automatic) | 15 | 15 | 0 of 15 | 9 of 60 | 58.7% |
| Tesseract on one block (its best setting for receipts, for fairness) | 15 | 14 | 10 of 15 | 52 of 60 | 87.0% |

Tesseract as 0.2.1 runs it splits the prices off into their own column, so items lose their prices. Set to one block it matches `ocrs` on flat scans but falls apart on the crooked photos (no total on any of the five). Plenty Core reads a receipt in whole rows along the page's slope, so a crooked photo keeps each item with its price; the receipt reader also now mends two slips any reader makes at a price ("TOTAL51.47", "24 00"). Reading takes about 0.5 to 0.9 seconds a receipt on the laptop.

**Not tested, honestly:** real thermal receipts, and speed and memory on the Pixel 9a. Both are part 3's first check (Woolworths, Coles, Bunnings and a petrol station receipt photographed on the Pixel, read by the debug build). If `ocrs` reads clearly worse there, the fallback is Tesseract through `leptess` (which wraps C and C++ and needs Declan's yes, Standard §4.3).

## Order

1. This outline; branch `rust`; the build workflow on GitHub (engine tests run there). **Done.**
2. The engine with 0.2.1's 80 tests as vectors and the handover's examples. **Done.**
3. Plenty Core pieces on `budget-core`, with tests, sample screens and docs. **Done** (not merged, not released).
4. `crates/logic`: what's kept, the takeover, the bin and Undo, bills on open, the `Phone` trait with a fake. **Started.**
5. Part 2: the rest of `crates/logic` (Plenty Connect's round with photos, Your data, Backups, Other ways to sync, Settings pages, widget, shortcuts, reminders), `crates/app` (every screen in §5 and §7), `android/`, Build and Release as Warranty's, GitHub's APK with the text reader's models in it.
6. Part 3: the Pixel 9a check (real receipts first), fixes, Plenty Core released with Budget's pieces, then 0.21.0 (beta).

## How long

Part 1 (outline, engine, Core pieces, the start of the logic): a day. Part 2 (the rest of the logic, every screen, Android, workflows): about two days; Budget has more screens than Warranty. Part 3 (phone checks, fixes, release): about half a day, plus Declan's click-test.

## Decisions taken from the family's earlier answers (recorded in STATUS)

- 0.21.0 (answer 73), whole cents (answer 50), no delete questions with the bin explained once (answer 36, Standard §6.5), Hide from screenshots on for everyone with the one-time question (answer 23: the handover's S4 already matches), backups once a day keeping 7 (answer 20), "device" in pairing words, the promise ending "No ads, no tracking, no account." (Standard §6.1).
- Where it went shows the five biggest categories and "Other" for the rest (the mock-up's way); 0.2.1 listed every one.
- Records from Plenty Connect are laid over the one here and keep fields this version doesn't know (Standard §17 rule 4).
