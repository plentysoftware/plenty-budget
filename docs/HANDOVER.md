# Handover: Plenty Budget for the Plenty Connect chat

For the chat that looks after `plenty-connect` (server and app), `plenty-apps`, `plenty-fdroid` and the websites.
Plenty Budget (`plentysoftware/plenty-budget`, app ID `org.plentysoftware.budget`, home screen "Budget") never edits those.
Everything here is what they need so Budget works properly. The app is already built to match it.

Order that works: 1 (server), 2 (shared code), 3 (F-Droid), 4 (websites), then test with section 6.

---

## 1. Server: a new Plenty Connect collection `budget`

Budget uses the same `/api/v1/sync` calls as To Do, with one collection named **`budget`**. Records say what they are in `data._kind`.

**Calls (unchanged shape):**
- `GET /api/v1/sync?c=budget&since=<n>&limit=500` returns `{ changes: [...], until, more }`.
- `POST /api/v1/sync` with `{ lastWins: true, changes: [{ c: "budget", id, base, share: "private", deleted, data }] }`, up to 200 changes a call. The answer is `results[]` in the same order: `{ ok, rev }`, or `{ conflict: true, current }`, or `{ error, message }`.
- Deletion: `deleted: true` with the last `base` rev; keep the record as a deleted note like every other collection.

**Record ids** are `"<kind>.<local id>"`, for example `txn.t_9f2c...`, `account.a_spending`, `plan.p_...`, `bill.r_...`, `goal.g_...`, `receipt.x_...`, `category.c_groceries`. Local ids are random except the starter accounts and categories (`a_bills`, `a_spending`, `a_savings`, `c_groceries` and so on). So **ids must be unique per person (owner), not across the whole server**, or two people's starter records would clash.

**`data` by kind** (all money is a whole number of cents, a JSON integer, never a float; dates are `YYYY-MM-DD`; `_kind` is always present):

| `_kind` | Fields |
|---|---|
| `account` | name, colour (int ARGB), icon, startCents, purpose, saving (bool), daily (bool), archived (bool), order (int), updated (ms) |
| `category` | name, icon, colour, **kind** ("spend" or "income"), account (account local id or ""), order, archived, updated |
| `txn` | type ("expense", "income", "transfer"), cents (> 0), account, toAccount, category, date, note, receipt, group, goal, recurring, updated |
| `plan` | period (the period's first day), account ("" means money coming in), category, cents, typedSpent (int or null), updated |
| `bill` | title, type, cents, account, toAccount, category, repeat ("weekly", "fortnightly", "monthly", "quarterly", "yearly"), next (date), dayOfMonth (0 to 31), auto (bool), note, updated |
| `goal` | name, targetCents, account, savedCents, by (date or ""), done (bool), updated |
| `receipt` | shop, date, totalCents, items[{ name, cents, category, account }], updated. Photos go in `files` ([{ hash, type, size }], up to 4), uploaded first with `PUT /api/v1/files` (server feature `budget-receipt-photos`, Plenty Connect 0.20.3). `image`, `hash` and `text` are never sent; reject them if they ever arrive. |

`category.kind` is a real field of a category and is not the same thing as `_kind`.

**What the server should enforce:**
- `share` is always `"private"` from Budget. Budget has no sharing yet. Do not offer household or shared views of money until Declan decides (see section 5).
- Reject a record over 16 KB, a receipt with more than 200 items, `cents` that is not an integer from 0 to 9,999,999,999,999 (`startCents` and `savedCents` can be 0 or more; nothing in Budget sends negatives), and text fields over 200 characters. Use the existing `too-big` answer.
- Use the existing `full` and `slow` answers when they apply: Budget keeps the change and sends it again later.
- **Unknown collection:** an older server must answer `{ error: "unknown-collection" }` (any of `unknown-collection`, `bad-collection`, `not-found` or `unknown-kind` works). Budget then stops quietly (no red problem) and tries again in an hour. A server that already has the collection never sends these.
- Include `budget` in the server's own backups and in the "download my data" an admin can take after someone leaves. A person who leaves with "delete my data" has `budget` deleted in 30 days like the rest.
- Money is private: **no admin web page of other people's money** (see section 5).

## 2. Shared code and docs (`plenty-apps`, `plenty-connect` app)

1. `PlentyApps.kt`: add `const val BUDGET = "org.plentysoftware.budget"` (with a doc line: "Plenty Budget: Plenty Connect keeps accounts, entries, plans, bills, goals and the items read off receipts (the `budget` collection), and receipt photos (by hash)"), and add `BUDGET` to `SYNCING`, after `TODO` (the order the Connect app lists apps).
2. `commons/src/main/AndroidManifest.xml`: add `<package android:name="org.plentysoftware.budget" />` and `org.plentysoftware.budget.debug` to the `<queries>` list, so Plenty apps can see Budget on the phone (join codes, "other Plenty apps on this phone").
3. The Plenty Connect app: add Budget to the app list with its name "Budget", icon `docs/icon.svg` (braided money tree in a pot with a coin, Shiraz `#6E1F33` and Gold `#F2B33D`), and the line "Accounts, entries, bills, goals".
4. `docs/PLENTY-STANDARD.md`: §3 table gets the row **Budget | plenty-budget | budget | accounts, entries, categories, plans, bills, goals, receipt items**. §1 and the "In design" line (§3): this app is named **Budget** now (was Plenty Money), and it is built.
5. `docs/core-requests.md` and `docs/next-round.md`: mark the Plenty Money items done, or move them.
6. Optional later, not needed for 0.1.0: a shared receipt reader. Budget has its own (Tesseract on the phone, see section 5). If Restock's reader and Budget's should become one shared piece, that is a `plenty-apps` job and needs Declan's go.

## 3. F-Droid repo (`plenty-fdroid`)

Add an `apps.py` entry the same way as the other Plenty apps:
- **repo**: `plentysoftware/plenty-budget`, **package**: `org.plentysoftware.budget`, **name**: `Budget`
- **summary**: "Your income, spending and budgets, kept by you." (the app's `bd_desc`)
- **description**: use the first paragraph of the README's "What it does".
- **icon**: `docs/icon.png`; **license**: same as the other Plenty apps.
- **anti-features**: none.
- It reads releases from GitHub, signed with the one Plenty Apps key (already set as secrets on the repo, so the release workflow signs it).

Budget has no ads, no tracking, no bank connection and no Google services. The one unusual build step: the receipt reader's English language file is downloaded when the app is built (from `tesseract-ocr/tessdata_fast`, tag 4.1.0), checked against a pinned SHA-256 and bundled in the APK. If the F-Droid repo ever builds Budget itself rather than taking the GitHub release APK, that download needs allowing in its build recipe.

## 4. Websites

- A Budget page on `apps.plentysoftware.org/budget/` like the other apps: name, one-line summary, the icon, the download badges (`docs/badge-download-apk.svg`, `docs/badge-fdroid.svg`), and the shots Declan picks from the screens report on the `ci-results` branch.
- The apps list on the Plenty Apps site and the Plenty Software site: add Budget.
- Say plainly on the page: no bank or card connection, ever; receipts are read on the phone, the photo is kept (backups, and your server if you join Plenty Connect); Plenty Connect only if you join it.

## 5. Decisions only Declan can make (nothing is blocking 0.1.0)

- Should two people ever **share** a budget (a household's shared bills account)? Today everything is private. If yes, it needs a sharing level per account on the server first.
- **Admin visibility** of other people's money: the recommendation above is none.
- **Restore on a new phone:** Budget's ids are not named after the phone, like To Do's, so `ConnectRestore` is not used; a new install joins and takes everything back with its first sync (the sync looks at the server before it sends anything). Say if a "restore from another phone" step is wanted.
- **Phone-to-phone** (PlentySync, QR share) is not in 0.1.0.

## 6. How to test it together

1. Update the server with section 1. On an old server, join with Budget: the Connect page works and nothing shows as a problem.
2. With a new server: join, add an account and one entry in Budget. "Sync now" in Settings > Plenty Connect should say done. The record `account.<id>` and `txn.<id>` should exist for that person with `data._kind` set.
3. Join the same person on a second phone: the first sync should bring the account and entry down without sending anything first.
4. Change the same entry on both phones offline, sync both: the later change wins on both, and no entry is doubled.
5. Delete an entry on one phone: it goes from the other after its next sync.
6. Scan a receipt (Scan tab): the receipt record has items only and no picture fields.

## 7. For the Plenty Connect chat (the list)

1. Server: the `budget` collection (section 1).
2. `PlentyApps.kt`, manifest `<queries>`, the Connect app's app list (section 2).
3. `PLENTY-STANDARD.md` §3 row and rename (section 2).
4. `plenty-fdroid` `apps.py` entry (section 3).
5. Websites: Budget page and the apps lists (section 4).

## 8. Things Declan does himself

- Nothing for signing: the three secrets are set on `plentysoftware/plenty-budget`.
- Click-test on the Pixel 6a: Scan (take a photo and pick one), the Check receipt screen, Add and change an entry, the Budget sheet, Insights, a bill that puts itself down, and joining Plenty Connect once the server has `budget`.
