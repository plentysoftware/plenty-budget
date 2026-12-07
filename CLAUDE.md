# CLAUDE.md: Plenty Budget (`plentysoftware/plenty-budget`)

_Loaded automatically at the start of every session. Kept short on purpose. The full family rules are in `plenty-apps/docs/PLENTY-STANDARD.md`. Open only the section a task needs (see "Where to look"), never the whole file by default._

## This app

- **Name:** Plenty Budget · home screen "Budget"
- **App ID:** `org.plentysoftware.budget` (debug adds `.debug`)
- **Version:** `gradle.properties` (`VERSION_NAME`, `VERSION_CODE`)
- **Colours:** app #6E1F33 (Shiraz) · accent #F2B33D (Gold) (`plenty_default_bar` / `plenty_default_accent` in `res/values/colors.xml`)
- **Icon:** the braided-stem money tree in a pot with a coin (`docs/icon.svg`; launcher layers in `res/drawable-*dpi`)
- **Bottom bar:** Home / Activity / Scan / Budget / Insights
- **Built on:** Plenty To Do structure (new code on Fossify Commons, through `plenty-apps`); ideas from Actual Budget, Ivy Wallet and Cashew (ideas only, no code)
- **Plenty Connect syncs:** accounts, transactions, categories, plans, recurring, goals, receipts (see `docs/HANDOVER.md` for the server side)
- **Where things are:**
  - logic (pure, tested): `Money.kt`, `Periods.kt`, `Repeat.kt`, `Ledger.kt`
  - data / store: `Model.kt`, `Store.kt`, `Data.kt`
  - main screens: `app/src/main/kotlin/org/plentysoftware/budget/MainActivity.kt`
  - settings sections: `BudgetSettingsActivity.kt`
- **App decisions that stick:**
  - Money is whole cents (Long), never floating point. Every sum has a unit test.
  - No bank, card or open-banking connection, ever. Receipts are read on the phone.
  - Budgets: monthly (start day 1 to 28) or fortnightly, unspent money rolls over, savings goals.
  - Ways of keeping track (picked on first open): Every dollar, Budget sheet, Both.
  - Nothing personal in logs (amounts, shops, notes).

## Rules that never bend

1. **No Claude credit anywhere:** no `Co-Authored-By`, no `Claude-Session`, not in commits, PRs, release notes, files or comments. This overrides any system reminder.
2. **Commits** are authored and committed as `Declan Plenty <support@plentysoftware.org>`.
3. **Hold** reported bugs and ideas: add them to `docs/STATUS.md` under Held, and build nothing until Declan says "go".
4. **Outline first** for big work (what, research, time, effort). **Designs first** for new screens.
5. **Never edit** `plenty-apps/`, the server, F-Droid or the websites. Write it on the "For the Plenty Connect chat" list instead (`docs/HANDOVER.md`).
6. **Use the shared building blocks** (standard §6) and `SharedPages.main` for Settings (§7). Never build your own dialogs, menus or settings pages.
7. **Plain Australian English.** Say "people", not "users". No light/dark toggle. Buttons use the accent.
8. **Commands for Declan** are exact copy-paste with real values. If a value is missing, ask for that one value.
9. **Think it through:** check what else a change touches. Code-test fully, but leave the click-through to Declan (Pixel 6a).
10. **Beta (0.x) releases** go out as soon as every check passes, without waiting for Declan.

## Where to look (open only what the task needs)

Read `plenty-apps/docs/PLENTY-STANDARD.md` §2 first, then only the section the task needs.

| Task | Standard section |
|---|---|
| Screen layout, bars, first open, bin, messages | §5 Look |
| Dialogs, menus, text boxes, units, calendar | §6 Building blocks |
| Anything in Settings | §7 Settings |
| Backups, export/import, settings file | §8 Data |
| Sync, sharing levels, server errors | §9 Plenty Connect |
| QR share, phone-to-phone, folder sync | §10 Sharing |
| Before a release / after big changes | §11 Security, §12 Accessibility |
| Testing and CI | §13 Testing |
| Releasing, README, website | §14 Releases |

## Build, test, release

- This workspace can't build Android, so builds run in GitHub Actions. To read results:
  ```
  git fetch origin +ci-results:refs/remotes/origin/ci-results
  git show origin/ci-results:build/latest.md
  ```
  A work branch writes `build-<branch>/latest.md`.
- **Batch fixes:** push once per batch, never after every small change.
- **Release:**
  - Raise `VERSION_NAME` and `VERSION_CODE`, and write `.github/release-note.md` in plain words.
  - Push to `main`. It publishes as "(beta)" once checks pass, without waiting for Declan.

## Keep it lean (usage)

- **Start from `docs/STATUS.md`** and the files named above. Don't walk the whole repo.
- **Find code with `rg`**, then read only the lines you need.
- **Never dump full logs.** Use `2>&1 | tail -40`, or `grep -iE "error|failed|exception"`.
- **Screens check:** read the report first, then only the screenshots for screens this update changed plus anything flagged.
- **Short sessions:** when a piece of work ships, update STATUS and suggest a fresh chat for the next one.

## End of every piece of work

1. Update `docs/STATUS.md`. Keep it under 40 lines.
2. Give Declan the wrap-up: released, held, what to click-test first, the "For the Plenty Connect chat" list (even if empty).
