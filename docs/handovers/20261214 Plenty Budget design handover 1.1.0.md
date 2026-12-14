20261214 · Plenty Budget design handover · 1.1.0

# Plenty Budget: design handover for the Rust rewrite

**For:** Claude Code, building Plenty Budget again in Rust on Plenty Core. **From:** the Plenty Budget design chat, 14 December 2026, after reading the repo (`main` at 541625a, 0.2.1; the branches `p3-budget-020`, `p3-budget-021` and `p2-screens`; the screenshots on `ci-results`), the Standard 2.4.0, the app layout sheet 1.0.0, the new-app starter 2.4.0, the Plenty Calculator design handover 1.0.0, Plenty Core look changes 1.2.0, Plenty Core's icon set (`crates/plenty-ui/ui/icons/`), the app's card and the rewrite handover 1.1.0. **Replaces:** `20261212 Plenty Budget rewrite handover 1.1.0.md` and this handover's 1.0.0; move both to `9-Old/`. **New in 1.1.0:** every Settings icon is Plenty Core's own drawing (§4 #20, §7.1, §12 #10), on Declan's note that some weren't standard.

Budget is turn 5 of 14 in the move to Rust. It follows Calculator: where Calculator's handover already settled something shared (the Settings page style, Make it yours, About, the Recycle bin, first open), Budget does it the same way. Where this handover and `plenty-ui` disagree, fix `plenty-ui` first (Standard §17 rule 9), not the app.

## Contents

1. Read this first
2. Decisions Declan made (14 December 2026)
3. The app: what stays the same
4. Today's app against the Standard: every difference and its fix
5. The screens
6. What's new in the rewrite (S1 to S9, C1, C4)
7. Settings
8. The money: rules the engine must keep
9. Data: what's kept, the takeover, sync, import and export
10. Inventory: the definition of done
11. Crates
12. For Plenty Core and the Plenty Connect chat
13. Order of work
14. Checks
15. Still open
16. Pictures and where the files go

---

## 1. Read this first

- **Rules that never bend:** no Claude credit anywhere (no `Co-Authored-By`, no `Claude-Session`, nothing in commits, PRs, notes, files or comments); commits as `Declan Plenty <support@plentysoftware.org>`; hold new ideas and bugs in `docs/STATUS.md` under Held until Declan says "go"; plain Australian English, "people" never "users"; every document for Declan named `YYYYMMDD Title X.Y.Z` with the same as its first line; exact copy-paste commands with real values.
- **Outline first.** Before writing code, give Declan the rewrite outline the Standard asks for (§17 rule 7): what you'll build, in what order, the crates, how long. Wait for his go. This handover is what the outline is built from.
- **Our own code.** Today's Kotlin is a guide to what the app does. Don't copy it, or Fossify's, or any other project's (Actual Budget, Ivy Wallet and Cashew were ideas only). Record shapes, ids, keys and file formats are facts and must stay exactly as §9 says.
- **Android first.** No iPhone work, designs or documents.
- **Click-testing** is Declan's, on his Pixel 9a. Run every code check yourself, fully.
- **Pictures:** the mock-ups are in `4-Apps/Budget/Designs/` (list in §16), drawn in true black. They show the layout and words; the amounts and the account colours in them are made up. Where a screen has no picture, today's app is the design, as §5 describes. Today's screenshots are on `ci-results` in `screens/shots/` and `household/shots/`.
- **The branches:** `p3-budget-020` (receipt photos kept) is already merged into `main`, and `p3-budget-021` is the same commit as `main`. Read `main`; it is the whole of today's app.

## 2. Decisions Declan made (14 December 2026)

| Decision | Why |
|---|---|
| **All nine suggestions go into the rewrite release itself** (S1 to S9, §6) | Declan's call, the same exception Calculator has to Standard §19.6. Build and check everything today's app does first, then add them before release. The release note says both. |
| **C1: first open's "Which accounts?" is a tick-box list** (Bills, Spending, Savings, Investments, then "Write your own"; the first three ticked) | Replaces today's two fixed choices ("Bills, Spending and Savings" or "Spending and Savings"). People pick any mix and add as many of their own as they like. |
| **C2: everything syncs to Plenty Connect**: accounts, entries, categories, plans, bills, goals, receipts with their photos, and Budget's settings | Declan confirmed it. The screens say so (§5.1, §7.7). Nothing new is needed on the server: today's records already carry it, and settings ride along through Plenty Core's settings copy. |
| **C3: the way of keeping track stays** (Every dollar, Budget sheet, Both; Both picked to start) | Declan: "That's good." |
| **C4: a scanned receipt splits by category and account** | Today it splits by category only, with one account for the whole receipt; the website listing already promises both. Each item gets its own account (§5.9). |
| **C5: suggestions S1 to S9 all approved** | See §6. |
| **C6: the + adds an entry on every tab**, including Budget | One rule everywhere. "Add a line" stays as an outlined button under the sheet. |
| **Version 0.3.0 (beta)** | The next after 0.2.1, unless Declan says otherwise. `VERSION_CODE` 4 or higher. |
| **The outline go covers the crates** in §11 once they're tested on a real phone | Standard §17 "Our own code". |
| Approved earlier and still standing | No bank, card or open-banking connection, ever. Receipts read on the phone. Money is whole cents. Monthly (start day 1 to 28) or fortnightly budgets, rollover, savings goals. Shiraz with gold, the braided money-tree icon. Nothing personal in logs. |

## 3. The app: what stays the same

- **Name:** Plenty Budget · home screen "Budget" · widget "Left to spend"
- **App ID:** `org.plentysoftware.budget` (debug `.debug`), the family release key (alias `plenty-maps`), so it updates in place.
- **Colours:** app #6E1F33 (Shiraz) · accent #F2B33D (Gold); text on gold is dark (`plenty-ui` picks it). **Icon:** `Designs/Plenty Budget.svg`, unchanged; keep the themed one-colour icon (today's `ic_launcher_monochrome`).
- **Bottom bar:** Home / Activity / Scan / Budget / Insights, in that order, with today's icons (a house, a list, a camera, a table, bars).
- **Plenty Connect:** one private collection, `budget` (§9.3). Other ways to sync: phone to phone and folder, the same records with photos.
- **Internet:** only the person's own Plenty Connect server, and only once they join. No other address, ever.
- **Permissions:** camera (scanning receipts), notifications (bill reminders, new, S1). Each asked for when first needed, with a plain reason.

## 4. Today's app against the Standard: every difference and its fix

| # | Where | Today | The rewrite |
|---|---|---|---|
| 1 | First open | Four pages: "Your privacy, in plain words" with "I agree, carry on", "Bring in a backup?", "Join your household server?", then two pop-up choices | One screen (layout sheet page 7): icon, "Plenty Budget", a three-line promise, **Start fresh**, **Bring in a backup**, **Join Plenty Connect**, "Read the privacy policy". Then two full screens: way of keeping track, then accounts (C1). "Use Plenty Connect?" instead when the phone has already joined (§5.1). |
| 2 | Activity, Insights chips | Account chips and Week / Month / Year sit on the black under the bar; the chosen one is gold with a ✓ | Inside the top bar, under the search bar; the chosen chip filled white with Shiraz text (layout sheet page 2 #5). |
| 3 | Budget tab | A row of chips (Accounts, Categories, Bills and pay, Savings goals) used as links | Chips only switch what a screen shows, so these go under ⋮ in the top bar, before the cog. |
| 4 | Main actions | The + and a gold button together on Scan (Take a photo) and on every empty screen | One main action per screen: Scan has no +; empty screens have no + until there's an account. |
| 5 | Home with nothing yet | "No money in or out yet" above "Add an account" | "No accounts yet" · "Your accounts, what's left to spend and the bills coming up show here." · **Add an account**. |
| 6 | Sub-screens | Accounts, Categories, Bills and pay, Savings goals and their forms have no back arrow; forms are titled "Add" or "Change" | Back arrow at the far left everywhere; forms say what they are ("Add an account", "Change an account", "Add a bill or pay"). The entry form stays "Add" / "Change" with the Expense / Income / Transfer chips under it. |
| 7 | Forms | Yes / No chips for "Counts towards Left to spend", "Saving account" and "Put it down by itself" | Switches, on in gold. Same keys and meaning. |
| 8 | Lists | No search in Categories; Activity's search just says "Search"; no hold-to-select anywhere | Search bars that say what they search ("Search notes, shops and categories", "Search categories", "Search the bin"); hold selects in Activity (§5.10). Tap still opens. |
| 9 | Deleting | A toast every time: "Deleted. It waits in the Recycle bin for 30 days." | The first delete explains the bin once in a Plenty dialog; after that "Moved to the bin · Undo" (or "2 moved to the bin · Undo"). |
| 10 | Scan words | "Budget reads it on this phone: the picture never leaves it and is not kept", but Keep receipt photos is on by default and 0.2.0 keeps the photo | "Take a photo of the receipt or pick one from your photos. Budget reads it on this phone, finds the items and suggests categories." then "The photo is kept with the receipt, in your backups and on your Plenty Connect server. You can turn that off in Settings › Keeping track." (When Keep receipt photos is off: "The photo isn't kept. You can turn that on in Settings › Keeping track.") |
| 11 | Settings main page | A big "⚙ Settings" title on the black, the search below it, no header card | Top bar "Settings" with the search bar in it, then the centred header card (as Calculator §4 #8). |
| 12 | Budget's own sections | Two labels, "Manage" and "Budget", the second holding one row also called "Budget"; words under two rows | One section labelled "Budget": Accounts · Categories · Bills and pay · Savings goals · Keeping track. No words under main-page rows. |
| 13 | Statement and CSV rows | Bring in a statement and Export activity as CSV on the main page | In Your data under "Budget's own formats" (Standard §8). |
| 14 | Help and About | No Help or Send feedback rows; About has Privacy third and a Fossify row | Help · Send feedback · About; About ends with Privacy; no Fossify (none of its code is left). |
| 15 | Permissions | A reason string for notifications that Budget never asks for | Camera and Notifications (S1), both used, each with its reason (§7.6). |
| 16 | Sub-pages | Search under the header card; the Recycle bin in its own style with a bin icon to empty it | Page name and search bar in the top bar, header card under them. The bin like every other page: **Bring it back** on each item, **Empty bin** in red at the foot behind a Plenty dialog (Plenty Core `RecycleBin`). |
| 17 | Make it yours | Light or dark, True black switch, Theme colour, Accent colour, Use the Plenty Apps colours | Plenty Core's page: Widgets at the top (Add the Left to spend widget · Widget style: Match the app, Light, Dark) · Theme (True black for new installs; Follow phone only while carried over) · App colour · Accent · Same colours in every Plenty app · Names under the tabs · Style, Corners and Spacing (kept). |
| 18 | Charts and screen readers | The donut reads only the total; the account bars read nothing; chart colours typed into MainActivity, and the Shiraz slice is hard to see on a dark card | The donut reads every category with its amount and share ("Out $1,226. Groceries $412, 34 percent…"); each bar reads its account, amount and share; colours from a `plenty-ui` chart palette that passes 3:1 against the card in all three themes. The list beside the donut stays (it's the words). |
| 19 | Overspending | Red numbers alone, the same red as Delete | A lighter "over" colour from `plenty-ui`, always with ⚠ and the word "over" ("⚠ 14.20 over", "⚠ $14.20 over budget"). Red stays for Delete, Remove, Reset and Empty bin. Money in stays green with a "+". |
| 20 | Icons | A mix: Fossify-era icons (a spiky gear, a palette, the same globe for Format and Language and region, a filled feedback bubble), the Home tab's house for Accounts, the Budget tab's table for Savings goals, the bell for Bills and pay | **Plenty Core's `plenty-ui` icons exactly, the same as every Rust app** (`crates/plenty-ui/ui/icons/`, by name through `icons.rs`). Shared rows as `settings.rs` gives them: `plenty-connect`, `sync`, `data`, `backup`, `bin` (an action: no ›), `bell`, `shield`, `palette`, `accessibility`, `language`, `format`, `lock`, `help`, `feedback`, `about`; `gear` on every tab. Budget's rows: `filter` (Categories) and `checklist` (Keeping track) as today; `clock` (Bills and pay, since the bell is Notifications'); and two new ones, `account` (a card) and `goal` (a target), drawn to plenty-ui's rules and added to Plenty Core first (§12 #10). Each sub-page's header card uses its row's icon. No icon is drawn in the app. |
| 21 | Shared words | "Move to a new phone", "Sync with your other phone", "Bring in" | "Transfer between devices" (Take a copy, Bring in a copy) and "Sync with another device", from `plenty-ui`'s `words/core.json`. |
| 22 | Colours and sizes | Red, green, the chart palette and sizes typed into MainActivity, ManageActivity and the forms | All from `plenty-ui` (Standard §5: never hard-code a size, colour or corner). |

## 5. The screens

**The frame every screen shares:** the top bar in Shiraz, edge to edge, behind the status bar, curved bottom corners; rounded cards on true black; the bottom bar on the five tab screens only; one gold main action; no light/dark toggle anywhere. Everything from `plenty-ui`. Nothing typed into the app.

**The tab screens' top bar:** the tab's name on the left; the cog last on the right. Budget adds ⋮ before the cog. Activity adds a search bar and account chips; Insights adds the Week / Month / Year chips.

**The period switcher** (Home, Budget, Insights): pinned on the black just under the top bar, a card with ‹ (spoken "Earlier period"), the period's name ("December 2026"; a fortnight "4 – 17 Dec"; a week "8 Dec – 14 Dec"; a year "2026"), › ("Later period"). Monthly periods start on the start day (a period from the 25th says "25 Nov – 24 Dec").

### 5.1 First open (`… First open 1 welcome.png`, `… 2 keeping track.png`, `… 3 accounts.png`, `… Use Plenty Connect.png`)

**Screen 1, welcome.** The icon, "Plenty Budget", and: "Your money stays on this phone. There's no bank or card connection, no ads and no tracking. Nothing is sent anywhere unless you choose Plenty Connect." · "Read the privacy policy" (opens `https://apps.plentysoftware.org/privacy/` in the browser and stays on the screen) · **Start fresh** (gold) · **Bring in a backup** (outlined) · **Join Plenty Connect** (outlined, with the Plenty Connect logo) · "Next, two quick choices: how you keep track, and your accounts." Bring in a backup and Join Plenty Connect do what they do today; after either, the two choices still come unless the backup or the server already has accounts (then straight to Home).

**When the phone already joined Plenty Connect** through another Plenty app, screen 1 is instead "Use Plenty Connect?": the icon, "This phone is already in **[household name]**. Budget syncs everything there: your budget, your receipts and their photos, and your settings. Only you can see them.", a card listing what syncs (Accounts, entries, bills, goals and plans · Budget settings · Receipts and their photos), **Use Plenty Connect** (gold) · **Not now** (outlined) · "One tap, no QR code. Then the two quick choices." If the server already holds this person's budget, it comes down and the two choices are skipped.

**Screen 2, "How do you like to keep track?"** "Step 1 of 2". "You can change this any time in Settings › Keeping track." Three cards, one chosen (a radio group): **Every dollar** "Log each expense and income, and the budget fills in from them." · **Budget sheet** "Set how much goes to each category, then tick it off as you go. Like a spreadsheet." · **Both** "A budget sheet that fills itself in from what you log." **Both** is chosen to start. **Next**. Sets `tracking`.

**Screen 3, "Which accounts?" (C1, new).** "Step 2 of 2". "Tick the ones you use and add your own. You can add, rename and remove accounts later." A card of tick boxes:

| Row | Ticked to start | Line under it | Account it makes |
|---|---|---|---|
| Bills | yes | — | id `a_bills`, purpose "Automatic payments and bigger costs", colour #3F5BA9 |
| Spending | yes | Counts towards Left to spend | id `a_spending`, `daily` true, colour #6E1F33 |
| Savings | yes | Saving account | id `a_savings`, `saving` true, colour #2E7D5B |
| Investments | no | Saving account | id `a_investments`, `saving` true, colour #7A5CA8 (new) |
| each one written in | yes | Your own | a new id (`a_` + random), plain (not daily, not saving), the next colour in the palette (§5.12); an ✕ removes it from the list |

Then "Write your own": a box and **Add** (also the keyboard's Done), "Add as many as you like. Each one you add is ticked." A name already in the list (any letter case) isn't added twice: "You've already got one called Lexi." **Done** saves; with nothing ticked it says "Tick at least one account." Accounts are made in the list's order (`order` 0, 1, 2…). The fixed ids stay fixed so two phones that set up the same accounts don't make two of each.

Then the starting categories are added exactly as today (§9.6), and Home opens. No other questions. Permissions are asked for when first needed.

### 5.2 Home (`… Home.png`, `… Home nothing yet.png`)

- **Top bar:** "Home" · cog. Period switcher pinned under it.
- **Left to spend** card: "Left to spend" (muted), the amount (big; "over" colour with ⚠ when below zero), then "$887.60 of $1,500.00 spent · $34.02 a day", or when overspent "⚠ $42.10 over · $1,500.00 planned". **S2:** a bar under it (gold, on a dark track) showing the share of the plan spent, spoken "59 percent of the spending plan used"; full and in the "over" colour when overspent.
- **Accounts** (label), two cards a row: a colour dot and the name; the balance now (bold); under it "$210.00 left in budget", "⚠ $14.20 over budget", or for a saving account with money put aside "$300.00 put aside". Nothing under it when the account has no plan. Tap an account: Activity, filtered to it.
- **Coming up** (label), a card: the next 8 bills (expenses only) due in the next 30 days: title, "Thu 18 Dec · Bills", amount. None: "No bills coming up. Add one under Bills and pay."
- **+** (gold, bottom right): Add.
- **Nothing yet:** no accounts → the empty screen in §4 #5, no +, no period switcher.

### 5.3 Activity (`… Activity.png`)

- **Top bar:** "Activity" · cog; search bar "Search notes, shops and categories" (matches the note, the category and account names, and a receipt's shop); chips: **All** then each active account by name.
- **Days**, newest first: a small grey line with the day ("Today", "Yesterday", "Fri 12 Dec") and the day's total on the right (money in minus money out, "−$96.85", "+$1,861.00"); then a card with that day's rows.
- **A row:** title and a muted line, amount on the right:
  - expense: the note, or the category when there's no note · "Groceries · Spending" · "−$12.50"
  - income: the note · "Income · Bills" · "+$2,310.00" in green
  - transfer: the note or "Transfer" · "Bills → Savings" · "$300.00"
  - a receipt's items, as one row: the shop · "3 categories · Spending and Lexi" (the accounts it touches, joined with "and") · the total
- **Tap** opens the entry, as today. **Hold** selects (§5.10).
- Only the newest 400 rows show, then "Only the newest 400 are shown. Search to find older ones." (today's `MAX_ROWS`; keep the number).
- **Empty:** "No money in or out yet" · "Add what you spend or earn and it shows up here." · **Add the first one** (only once there's an account; otherwise Home's empty screen words and **Add an account**). No match: "Nothing matches that."
- **+**: Add.

### 5.4 Scan (`… Scan.png`)

- **Top bar:** "Scan" · cog. **No +.**
- A card: "Scan a receipt" (title), the two lines from §4 #10, then **Take a photo** (gold, camera icon) and **Choose a photo** (outlined).
- Under it, muted: "Lay the receipt flat on a dark table in good light, with the text upright and filling the photo."
- **Recent receipts** (label), a card: a thumbnail (or a receipt icon when the photo isn't here), the shop, "Today · 9 items · tap to see the photo" (or "Wed 10 Dec · 4 items", or "4 items · 2 photos"), the total. Tap: the photos, full screen, swipe between them ("Photo of the receipt from Woolworths, 1 of 2"), Close. A photo not here yet: "This photo is not on this phone yet. It comes down the next time Budget syncs." None: "No receipts yet."
- Reading: "Reading the receipt…" Failure: "Budget could not read that photo. Try again with better light, or add the spending by hand." with Take a photo and Choose a photo under it again, as today.

### 5.5 Budget (`… Budget.png`, `… Budget change a plan.png`)

- **Top bar:** "Budget" · ⋮ (Accounts · Categories · Bills and pay · Savings goals, each opening its screen) · cog. Period switcher pinned under it.
- **Summary card**, three columns: **Money in** (underlined: tap to plan it, dialog "Money in: plan") · **Planned** · **Still to plan** (or "Over planned" with ⚠ and the "over" colour). Under: "Tap any underlined number to change it."
- **A card per account** (in account order): a header row (the colour dot and the account; Plan, Spent, Left in small grey), the account's total row (bold, with a line under), then a row per plan line: category · Plan · Spent · Left. Plan is underlined and tappable; Spent is underlined and tappable only with Budget sheet or Both. Left below zero: "⚠ 14.20 over" in the "over" colour. Under a line, small and muted: "Fuel includes $20.00 carried over" when rollover brought money in. Spending nobody planned shows as a "Not planned" row. A saving account's "Put aside" line is the transfers into it.
- **Total** card: the whole sheet's Plan, Spent, Left.
- **Add a line** (outlined, under the sheet): pick an account (Plenty picker, each with its "What it's for"), then a category (a saving account also offers "Put aside"), then the plan dialog.
- **The plan dialog** (shared Plenty dialog): title "Groceries: plan", line "Spending account, December 2026." (plus "Unspent money rolls over to January." when rollover is on), an amount box with the decimal keyboard, Cancel (outlined) · **Save** (gold). Spent's dialog: "Groceries: spent", the same box. A bad amount: "Type an amount first, like 12.50." in the dialog, not a toast.
- **Empty:** no accounts → "Nothing planned for this period" · "Plan how much goes to each category, account by account, and Budget shows what is left." · **Add an account**. Accounts but no lines: the same two lines, then Add a line.
- **+**: Add an entry (C6).
- On a tablet or sideways, the account cards sit two to a row.

### 5.6 Insights (`… Insights.png`)

- **Top bar:** "Insights" · cog; chips Week · Month · Year (Month to start). Period switcher pinned under it (weeks start on Format's first day of the week; a month follows Budget's period rules: today's `Ranges`).
- **Totals card:** In (green, "+$4,620") · Out · Put aside, whole dollars.
- **S3, the summary line**, plain text under the totals: "Most went on Groceries: $412 of $1,226 (34%)." plus, when the period before had spending in that category, "That's $38 less than November." / "$38 more than November." / "The same as November." Nothing spent: "Nothing spent in this time."
- **Where it went** (label): the donut (the total in the middle) beside the list (colour square, category, "$412 · 34%"). Percents add up to exactly 100 (largest remainder, today's `Ledger.percents`). Spoken as §4 #18.
- **By account** (label): a row per account: name and "$722 · 59%", then a bar in the account's colour, longest = the most spent.
- **Empty:** "Nothing spent in this time." in each card.
- **+**: Add.

### 5.7 Add or change an entry (`… Add an expense.png`)

- **Top bar:** back · "Add" (or "Change"); chips Expense · Income · Transfer in the top bar.
- **Amount** (big box, the region's decimal keyboard, focused on open).
- **From account** (expense, transfer) or **Into account** (income): account chips, the chosen one gold with a ✓. **To account** for a transfer.
- **Category** (expense and income): category chips for that kind; a saving account adds **Put aside**. More than eight categories: the first seven, then **More…** opens the Plenty picker with a search.
- **Date** row (today to start; the shared date picker) · **Note** box.
- Foot: **Save expense** / **Save income** / **Save transfer** / **Save changes** (gold, full width). Changing an entry: **Delete** in red under it, then §4 #9.
- Problems, shown by the box: "Type an amount first, like 12.50." · "Pick an account first." · "A transfer needs two different accounts." · "That amount is too big." Saved: "Saved".

### 5.8 Accounts, Categories, Bills and pay, Savings goals (`… Accounts.png`, `… Add an account.png`, `… Categories.png`, `… Bills and pay.png`, `… Add a bill or pay.png`, `… Savings goals.png`)

Sub-screens: back arrow, the name, a gold + bottom right (no bottom bar). Opened from Settings and from Budget's ⋮.

- **Accounts:** "Tap one to change it." then a card: colour dot, name, "What it's for" (muted) or small grey pills ("Counts towards Left to spend", "Saving account"), the balance now. **Removed** (label): removed accounts, muted, "Past entries keep its name. Open it and save to use it again." Empty: "No accounts yet. Add one to start."
- **Add or change an account:** Name · Colour (8 swatches from the palette, 48dp, wrapping; the chosen one ringed; spoken "Colour 4 of 8, chosen") · Balance when you started · What it's for · switches **Counts towards Left to spend**, **Saving account** · **Save**. Changing: **Remove** in red ("Removed. Past entries keep their name.").
- **Categories:** search bar "Search categories"; **Spending** (label) then **Money in** (label); each: name, "Usually paid from Spending" (or "Spending" with no account, "Money in" for income). "Tap one to change or remove it. Removed categories keep their name on past entries." Empty: "No categories yet."
- **Add or change a category:** Name · Kind (chips Spending / Money in) · Usually paid from (account chips plus None; spending only) · **Save**; changing: **Remove** in red.
- **Bills and pay (S9 grouped):** **Going out** (expenses) · **Coming in** (income) · **Moving between accounts** (transfers), each a card: title, "Every month · next Mon 22 Dec · Bills" (transfers "Bills → Savings"), a grey pill "Puts itself down" or "Reminder", the amount (income green with +). A heading with nothing under it is left out. Empty: "No bills or pay yet. Add one and Budget puts it down on the day."
- **Add or change a bill or pay:** chips Expense · Income · Transfer in the top bar; Title and Amount side by side; From account (or Into, or From and To); then a card of rows with values in gold: **Category** · **Repeats** (Every week, Every fortnight, Every month, Every 3 months, Every year) · **Next one on**; then the switch **Put it down by itself** with "On the day it's due, Budget adds it to Activity. Off: it waits under Coming up for you to mark it paid, and Budget reminds you the day before." · Note · **Save**; changing: **Delete** in red (to the bin).
- **Savings goals:** a card each: name and percent (or "✓ Done"), a green bar (spoken "42 percent saved"), "$1,260 of $3,000 · want it by 1 Mar 2027 · Savings" ("no date" when none). "Tap a goal to change it." Empty: "No savings goals yet. Add something to save for."
- **Add or change a goal:** Name · Target · Saving account (account chips plus None) · Want it by (or No date) · Saved so far · **Save**; changing: **Delete** in red (to the bin).

### 5.9 Check receipt (`… Check receipt.png`) (C4 and S5)

- **Top bar:** back · "Check receipt".
- **Photos** card: a thumbnail per photo, "Photo kept · Tap to see it" (or "Photo not kept" when the setting is off), and **Add a photo** (S5) for a long receipt: up to 4 photos. Each new photo is read the same way and its items are added under the others; its total, if found, replaces the receipt's total only when it's lower down the receipt (the last photo's total wins). At 4: the button goes and a line says "That's the most: 4 photos a receipt."
- **Shop** and **Date** side by side.
- **Paid from (each item can change it)**: account chips; this account goes on every item to start, and picking another here changes every item still on the old one.
- **Items: tap a category or account to change it**: a card, a row per item: the name (a box), the amount (a box, right), then two small outlined chips under the name: the **category** (tap: the Plenty picker "Category for Bananas", with "No category") and the **account** (tap: the Plenty picker "Account for Dog treats"); an item on a different account from "Paid from" has its chip outlined in gold. **Remove item** in red under each row's chips (or under ⋮ on the row). The reader's suggested category comes first (§8.6).
- **Add an item** (outlined) and the check line beside it: "✓ Items add up to $84.35, the same as the receipt." / "Items add up to $84.35. The receipt says $86.10." / "Items add up to $84.35." Nothing found: "Nothing that looks like items was found. You can type them in below."
- Foot: **Save $84.35** (gold). Saves one receipt and one expense per item, each on its own account and category, all sharing the receipt's group (§9.2). Same shop, day and total as a saved receipt: "This looks like a receipt you already saved: same shop, day and total." · Cancel / **Save anyway**. Nothing to save: "Add at least one item with an amount." Saved: "Saved 9 items".

### 5.10 Selecting in Activity (`… Activity selecting.png`) (§4 #8 and S7)

- Hold a row: the top bar becomes ✕ (spoken "Stop selecting") · "1 selected" · bin (Delete) · ⋮ (S7: **Change category**, **Move to another account**). Tap more rows to add them; each selected row is tinted with a gold tick. A receipt row selects all its items.
- **Delete:** to the bin, then "2 moved to the bin · Undo" (§4 #9).
- **Change category** (S7): the Plenty picker of categories; expenses get spending categories, income gets money-in ones; when the selection mixes the two, only the matching ones change and the message says so ("Changed 3. Transfers and money in kept theirs."). Then "Changed 3 · Undo".
- **Move to another account** (S7): the picker of accounts; each entry's from (or into) account changes; a transfer that would end up with the same account at both ends is left alone. "Moved 3 · Undo".
- Back, ✕ or emptying the selection ends selecting.

### 5.11 Settings: see §7.

### 5.12 Small pieces

- **Account colours** (the palette for new accounts, in order): #6E1F33, #3F5BA9, #2E7D5B, #D2566B, #8A6D3B, #5E8C9A, #7A5CA8, #B5651D. An account keeps the colour it has. Account dots are decoration (the name always shows).
- **Messages** use the shared Plenty message with Undo where something can be put back.
- **Tablets and sideways:** Home's account cards three or four a row; Activity a list beside the open entry; Budget two cards a row; forms in one column no wider than the layout sheet's form width.

### 5.13 Widget, shortcuts and notifications (shell, Kotlin) (`… Widget and shortcuts.png`)

- **Left to spend widget:** unchanged in size (starts 2 × 1, resizes), words and behaviour: "Left to spend", the amount, "$34.02 a day", the period; "Nothing left this period" when overspent, now with "⚠ $42.10 over" under it (§4 #19); "Open Budget to start" before first open. Follows Widget style (Match the app, Light, Dark). Tap: Home. **S2:** the bar shows when the widget is tall enough. It reads this phone's own numbers, worked out in Rust. Keep the widget's provider class name so placed widgets keep working (Plenty Core `plenty_shell::widget`).
- **S6, icon shortcuts:** **Add an expense** (opens Add on Expense) and **Scan a receipt** (opens the camera from Scan). Ids `add` and `scan`.
- **S1, bill reminders:** the evening before (at the time in Settings › Notifications, default 6:00 pm) a bill that doesn't put itself down is due: title "Phone, $65.00 tomorrow", text "From Bills. Due Tue 22 Dec.", actions **Mark paid** (puts the entry down on the due day and moves the bill on, then "Phone marked paid") and **Open**. One notification per bill; several due the same day group under "3 bills due tomorrow". Bills that put themselves down never remind. The time and switch are this phone's own (§7.4).

## 6. What's new in the rewrite

Build these after everything in §10's "today" list checks out (§13). Each follows §5.

| # | What | Where it's described |
|---|---|---|
| C1 | Tick-box accounts at first open, with Investments and your own | §5.1 |
| C4 | Receipts split by account as well as category | §5.9 |
| S1 | Bill reminders (Notifications row, permission, Mark paid) | §5.13, §7.4 |
| S2 | The bar under Left to spend, on Home and the widget | §5.2, §5.13 |
| S3 | The one-line summary on Insights | §5.6 |
| S4 | Hide from screenshots on for new installs | §7.7 (takeover keeps the person's choice) |
| S5 | Up to 4 photos a receipt | §5.9 |
| S6 | Icon shortcuts: Add an expense, Scan a receipt | §5.13 |
| S7 | Change category, Move to another account, for several entries | §5.10 |
| S8 | The Budget settings page is called **Keeping track** | §7.3 |
| S9 | Bills and pay grouped: Going out, Coming in, Moving between accounts | §5.8 |

## 7. Settings

### 7.1 The main page (`… Settings main page top.png`, `… Settings main page scrolled.png`)

Built by `plenty-ui`'s shared main page, in the fixed order. Top bar: back arrow, "Settings", search bar "Search settings". Then the header card: the app icon, **Budget**, "Your income, spending and budgets, kept by you". No words under rows; accent icons (§4 #20); › on rows that open a page.

1. **Plenty Connect** (`plenty-connect`) · **Other ways to sync** (`sync`)
2. **Your data** (`data`) · **Backups** (`backup`) · **Recycle bin** (`bin`, no ›)
3. **Budget** (label): **Accounts** (`account`, new) · **Categories** (`filter`) · **Bills and pay** (`clock`) · **Savings goals** (`goal`, new) · **Keeping track** (`checklist`)
4. **Notifications** (`bell`; S1, shown)
5. **Permissions** (`shield`)
6. **Look and feel** (label): **Make it yours** (`palette`) · **Accessibility** (`accessibility`) · **Language and region** (`language`) · **Format** (`format`)
7. **Privacy and security** (`lock`)
8. ~~Advanced~~: none
9. **Help and About** (label): **Help** (`help`) · **Send feedback** (`feedback`) · **About** (`about`)

### 7.2 Plenty Connect and Other ways to sync

Plenty Core's shared pages. What syncs, as the page lists it: "Accounts, entries, bills, goals and plans", "Receipts and their photos", "Budget settings". Sync now, background sync, Leave: shared. A server without the `budget` collection: Budget stops quietly and tries again in an hour (today's behaviour); a server without `budget-receipt-photos` in `hello.features`: records sync, photos wait, and the page says "Your Plenty Connect server needs an update to keep receipt photos." Other ways to sync: "Sync with another device" and "Sync through a folder", the same records and photos.

### 7.3 Keeping track (S8) (`… Settings Keeping track.png`)

Header: "Keeping track" · "How your budget works: its period, rollover and receipt photos". Page id `budget` (today's `BUDGET`), so links and the search keep working.

| Section | Row | Values · default | Key | ⓘ / short line |
|---|---|---|---|---|
| Your budget | Ways of keeping track | Every dollar / Budget sheet / Both · **Both** | `tracking` (`dollar`, `sheet`, `both`) | ⓘ "Every dollar fills the budget from what you log. Budget sheet lets you type spending into the sheet. Both does each." |
| | Budget period | Monthly / Fortnightly · **Monthly** | `period` (`month`, `fortnight`) | — |
| | Month starts on day | 1 to 28 · **1** | `start_day` | ⓘ "A period that starts on the 25th, say, runs from the 25th to the 24th. Pick 1 to 28." Shows only with Monthly. |
| | A fortnight started on | a date · **1 Jan 2026** | `anchor` (`yyyy-MM-dd`, default `2026-01-01`) | ⓘ "Pick any day a fortnight started on, like a pay day." Shows only with Fortnightly. |
| | Roll over what is left | switch · **on** | `rollover` | ⓘ "Unspent money in a category carries into the next period. Overspending does not." |
| Receipts | Keep receipt photos | switch · **on** | `keep_photos` | ⓘ "Keeps the photo of each receipt you scan, in backups and, with Plenty Connect, on your server (only you can open them there). Off: new scans keep no photo and photos from other phones are not downloaded here." |

### 7.4 Notifications (S1)

Header: "Notifications" · "Reminders about bills coming up".

| Row | Values · default | Key |
|---|---|---|
| Bill reminders | switch · **on** · line "The evening before a bill that doesn't put itself down" | `bill_reminders` (phone only) |
| Remind me at | a time · **6:00 pm** (12 or 24-hour from Format) | `remind_at` (minutes after midnight, default 1080; phone only) |
| Android's notification settings | opens them | — |

The Plenty Connect admin's household defaults apply to new phones, as Standard §8 says.

### 7.5 Your data (`… Settings Your data.png`)

Header: "Your data" · "Take your budget out, bring it in, or transfer it to another device".
- **Choose what to export** · **Choose what to import** (shared, tick boxes: **Accounts and entries · Categories · Budget plans · Bills and pay · Savings goals · Receipts and photos · Settings · Plenty Connect details**) · **Transfer between devices**.
- **Budget's own formats** (label): **Bring in a statement** with the line "CSV, QIF or OFX, from your bank or another app. Adds only what isn't here yet." · **Export activity as CSV** with "A spreadsheet of every entry. It has no password, so keep it safe." (§9.5).
- **On this phone** (label): **What's stored** · **Reset all settings** (red, behind a dialog; leaves the budget alone).

### 7.6 Permissions

Camera: "To scan receipts. The photo is read on this phone." Notifications: "So Budget can remind you about bills coming up." Each with its state and ⓘ; App permissions opens Android's page.

### 7.7 The other shared pages

- **Backups:** Plenty Core's scheduled backups (daily or weekly to a folder, the backup password, the newest 8), with "Also keep a copy on Plenty Connect" (8 MB or less; a backup with photos over 8 MB stays in the folder only, and the page says so).
- **Recycle bin:** entries, bills and goals, each brought back whole; 30 days (§9.4). Accounts and categories are removed, not binned (as today).
- **Make it yours:** §4 #17. Widgets section: **Add the Left to spend widget** · **Widget style**.
- **Privacy and security:** App lock · **Hide from screenshots** (S4: on for new installs; a takeover keeps today's value) · **What leaves this phone**: "Nothing, unless you join Plenty Connect or pair another phone. Then everything goes to your own server: your records, your receipts and their photos, and your settings. Only you can open them there. There is no bank, card or online service in Budget." · **Our promise**: "No ads, no tracking, no accounts with us. Receipts are read on this phone. Nothing personal goes into logs: no amounts, shops or notes."
- **Language and region / Format:** shared. Money uses Format's currency; amounts are typed and shown with the region's marks.
- **Help:** the repo's `#help`. **Send feedback:** shared. **About** (`… Settings About.png`): Version (tap to copy) · Made by Plenty Software · GPL-3.0 · Source code · What's new · Credits (each crate in §11 with its licence; "Ideas from Actual Budget, Ivy Wallet and Cashew" stays in the README, not as code credits) · **Privacy** last.

## 8. The money: rules the engine must keep

Every rule here is in today's tested Kotlin (`Money.kt`, `Periods.kt`, `Repeat.kt`, `Ledger.kt`, `ReceiptParser.kt`, `StatementParser.kt`, `Data.kt`). The rewrite keeps each one, with today's 80 unit tests (`app/src/test/…`: Money 12, Ledger 22, Data 15, Periods 10, Repeat 8, Statement 7, Receipt 6) turned into Rust tests with the same inputs and answers, plus every example in this handover.

### 8.1 Money
- **Whole cents in `i64`, never floating point.** Every sum has a test. The most one amount can be is 999,999,999.99 (`99_999_999_999` cents); more says "That amount is too big."
- **Reading what's typed:** "12", "12.5", "12,50", "$1,284.60", "1.284,60" (by the region's decimal and thousands marks). More than two decimals is refused, never rounded. Never negative unless the box allows it.
- **Showing:** "$1,284.60", "−$80.00" (a real minus), "+$2,310.00" for money in; sheet columns without the symbol ("1,284.60"); Insights totals without cents when whole ("$3,400"); a box shows "12.50", nothing for zero.
- **Splitting** a total over parts: as even as whole cents allow, the extra cents to the first parts.

### 8.2 Periods
- Monthly: from the start day (1 to 28) to the day before it next month. Fortnightly: 14 days from any anchor day, forwards and backwards.
- A plan line is filed under its period's first day (`period` key, `yyyy-MM-dd`). When the rules change, an old key belongs to the period it falls in.
- Days left after today: never less than 1.
- Insights ranges: week (from Format's first day), month (Budget's periods), year (calendar year).

### 8.3 Repeats
- Weekly, fortnightly, monthly, quarterly, yearly. Monthly, quarterly and yearly keep their day: a bill on the 31st comes on 28 Feb (29 in a leap year), then 31 Mar (`dayOfMonth`).
- **Putting bills down:** on open, and daily in the background, every bill that puts itself down and came due up to today is added once, with the id `r_<bill id without r_>_<yyyy-MM-dd>`, so running it twice never doubles. The bill moves to its next day. No more than 400 a bill at once.

### 8.4 The ledger
- **Balance** of an account on a day: start + money in − money out ± transfers, nothing dated later.
- **Spent** in a category: expenses only (a transfer isn't spending). **Put aside** into a saving account: transfers in minus transfers out.
- **Spent on a plan line:** with Budget sheet or Both, a typed Spent (`typedSpent`) wins; with Every dollar, what's logged.
- **Rollover:** for each earlier period (oldest first, up to 36 back) that has the line, what was left (never below nothing) carries on.
- **The sheet:** a group per active account in order, a row per plan line, a "Not planned" row (`c_notplanned`) for spending nobody planned; removed accounts show only if they have something in them. Money in is planned under the account `""`: what's planned when something is, otherwise what actually came in.
- **Left to spend:** the accounts marked "Counts towards Left to spend"; with none marked, every account that isn't a saving one. Plan, spent, left, and a day's share for the days after today in whole cents, never rounded up; nothing to share when overspent.
- **A day's total:** money in minus money out (transfers count as nothing).
- **Percents** add up to 100 by largest remainder.
- **A goal's progress:** Saved so far plus every transfer whose `goal` names it. Today nothing in the app sets a transfer's `goal`, so in practice it's Saved so far; keep the rule (synced records from elsewhere may carry it). See §15.
- **Receipt rows** in Activity: expenses with the same `group` show as one row; with C4 the row names every account in the group.

### 8.5 Statements (Bring in a statement)
- CSV, QIF and OFX/QFX (chosen by file name, then by the text: `!Type` is QIF, `<STMTTRN>` is OFX). Files over 5 MB: "That file is too big (the limit is 5 MB)." Nothing readable: "Nothing readable was found in that file."
- Dates day first (Australian), then year first; two-digit years are 20xx. Amounts like "-1,234.50", "$12", "(12.50)", "12.50-", "12,50". A line it can't read is left out, never guessed.
- Then "Which account is it for?" with "Found 42 lines from 2026-11-01 to 2026-11-30." (show the dates in the region's format in the rewrite), and the account list.
- **Adds only what's new:** a line matches an entry on that account with the same date, signed amount and note (trimmed, lower case). The same line twice in one file is two entries; one already here is skipped once. "Added 40. Skipped 2 already here."

### 8.6 Receipts
- The reader turns text into a shop, a date, a total and items; what it can't be sure of it leaves out, so Check receipt asks. Prices are cents; a minus before or after a price makes it negative (a discount line).
- **The suggested category by shop** (today's `categoryFor`): Woolworths, Coles, Aldi, IGA, Foodworks, Costco, Harris Farm, fruit, butcher, bakery → Groceries; BP, Shell, Ampol, Caltex, 7-Eleven, United, Liberty, Puma, petrol → Petrol; chemist, pharmacy, Priceline, medical, doctor, dental → Health; McDonald's, KFC, Hungry Jack's, Domino's, Subway, cafe, coffee, bar, pub, restaurant, pizza, sushi, Thai → Eating out; Bunnings, Kmart, Big W, Target, Officeworks, JB Hi-Fi → Day to day. The words are matched in lower case; keep the list and its order.
- **The picture before reading:** upright (EXIF), grey, contrast up (thermal paper is pale), no bigger than the reader needs. Read on the phone, off the main thread. The text read is kept on this phone only (it can hold shop numbers and card digits) and never logged.
- **A kept photo:** the long side at most 2000 px, JPEG, named by its SHA-256 (base64url, 43 characters), in the `photos` folder. The same picture is never kept twice. A photo that arrives (server, backup, another device) is checked against its name and refused if it doesn't match; JPEG, PNG or WebP, 8 MB at most. Photos no receipt names any more are thrown away.
- **Duplicates:** same shop (any letter case), same day, same total → the "already saved" question.

## 9. Data: what's kept, the takeover, sync, import and export

### 9.1 What today's app keeps

All in the app's own storage. The takeover reads these once on first open of the new app, checks every record (the same checks as an import), moves them into Plenty Core's store, and keeps the old files until the new store has been written and read back.

| Where | Holds | Kept? |
|---|---|---|
| `files/budget/accounts.json` | `Account` list (§9.2) | Yes |
| `files/budget/categories.json` | `Category` list | Yes |
| `files/budget/transactions.json` | `Txn` list | Yes |
| `files/budget/plans.json` | `Plan` list | Yes |
| `files/budget/recurring.json` | `Recurring` list (bills, pay, transfers) | Yes |
| `files/budget/goals.json` | `Goal` list | Yes |
| `files/budget/receipts.json` | `Receipt` list | Yes, with `text` and `image` this phone's own |
| `files/budget/deleted.json` | `Tomb` list: deletions not yet sent to Plenty Connect | Yes, sent on the first sync |
| `files/budget/photos/<hash>.jpg` | receipt photos | Yes, checked against their names |
| `files/budget/*.unreadable` | a file the old app couldn't read | Leave it where it is; mention it in What's stored |
| shared preferences `plenty_budget` | `tracking`, `period`, `start_day`, `anchor`, `rollover`, `keep_photos` (settings, travel); `welcomed`, `tab` (this phone's own) | Yes. `welcomed` true means first open is skipped; `tab` opens that tab |
| Shared bin entries | kinds `budget_txn`, `budget_bill`, `budget_goal`, each holding the record's JSON | Plenty Core's bin takeover; keep the kinds so old entries can be brought back |
| Plenty Connect details and sync state | the shared Connect files; each record's `meta` | Kept: nobody rejoins, nothing is sent twice |
| Make it yours, Privacy, Backups | the shared settings | Plenty Core's takeover; Theme "Follow phone" carried over as it is |

### 9.2 Records (the same on the phone, in backups, between devices and on Plenty Connect)

Field names and meanings stay exactly as today. Money is whole cents (a JSON integer), dates `yyyy-MM-dd`. **Keep fields you don't understand; `null` clears; a missing field is left alone** (Standard §17 rule 4).

- **Account:** `id`, `name`, `colour` (ARGB int), `icon`, `startCents`, `purpose`, `saving`, `daily`, `archived`, `order`, `updated`.
- **Category:** `id`, `name`, `icon`, `colour`, `kind` (`spend` or `income`), `account` (usually paid from, or ""), `order`, `archived`, `updated`. The fixed id `c_putaside` is the "Put aside" line.
- **Txn:** `id`, `type` (`expense`, `income`, `transfer`), `cents` (always above zero), `account`, `toAccount`, `category`, `date`, `note`, `receipt`, `group`, `goal`, `recurring`, `updated`.
- **Plan:** `id`, `period`, `account` ("" for money in), `category`, `cents`, `typedSpent` (or null), `updated`.
- **Recurring:** `id`, `title`, `type`, `cents`, `account`, `toAccount`, `category`, `repeat` (`weekly`, `fortnightly`, `monthly`, `quarterly`, `yearly`), `next`, `dayOfMonth`, `auto`, `note`, `updated`.
- **Goal:** `id`, `name`, `targetCents`, `account`, `savedCents`, `by`, `done`, `updated`.
- **Receipt:** `id`, `shop`, `date`, `totalCents`, `items` (`name`, `cents`, `category`, `account`), `image`, `hash`, `text` (phone only), `files` (up to 4 of `hash`, `type`, `size`), `updated`. C4 uses each item's `account`, which already exists: older apps that set every item's account the same still read correctly.
- **Meta** on every record (phone only, never exported): `remote`, `rev`, `dirty`, `ownerId`, `share` (always `private`), `viewOnly`, `phoneOnly`.

### 9.3 Plenty Connect

- One collection, `budget`, private only (Standard §9: `PRIVATE_ONLY`). A record's server id is `<kind>.<local id>`; its `data._kind` is `account`, `category`, `txn`, `plan`, `bill`, `goal` or `receipt`.
- Photos go by hash (`uploadFile` / `downloadStream`) once the server has `budget-receipt-photos`; no more than 30 downloads a sync; none when Keep receipt photos is off.
- Settings: Plenty Core's settings copy keeps `plenty_budget` on the server as `budget-<personId>` in `settings`. Register the file with its defaults; mark `welcomed`, `tab`, `bill_reminders` and `remind_at` phone only.
- Leaving the server: every record counts as new for the next one and the deletions are forgotten (today's `forgetServer`).
- **No server change** is needed for this rewrite. Protocol v1 doesn't change (Standard §19.1).

### 9.4 Recycle bin
Entries, bills and goals go to the bin for 30 days and come back whole. Deleting one of a receipt's entries deletes that entry only, as today; the receipt record and its photos stay. A deleted receipt's photos go unless another receipt names them.

### 9.5 Import and export formats (all stay readable both ways)
- **Budget's own backup:** `plenty-budget-backup.json` (no photos) or `plenty-budget-backup.zip` (`budget.json` plus `photos/<hash>.jpg`). The JSON: `{"kind":"plenty-budget","version":1,"accounts":[…],"categories":[…],"transactions":[…],"plans":[…],"recurring":[…],"goals":[…],"receipts":[…]}`; receipts leave out `image`, `hash` and `text`. Bringing it in only adds what's missing (same id: kept as it is here), never removes or replaces; every record is checked first; no more than 200,000 records. Not a Budget file: "That is not a Plenty Budget file." Old files must import into the new app, and new files into 0.2.1.
- **Export activity as CSV:** `plenty-budget-activity.csv`, header `Date,Type,Account,To account,Category,Amount,Note`, oldest first, every cell quoted, an amount negative for expenses with a point for decimals, and a `'` put before any cell starting with `=`, `+`, `-`, `@`, a tab or a return (so a spreadsheet never runs it). "Saved the CSV." / "Could not save the file."
- **Statements in:** §8.5.
- **Phone full:** "The phone is full, so Budget could not save. Free some space and try again."

### 9.6 Starting categories (added once, after the accounts)
Spending, usually paid from the first "Counts towards Left to spend" account (else the first account): Groceries (`c_groceries`), Eating out (`c_eating`), Petrol (`c_petrol`), Day to day (`c_daytoday`), Fun (`c_fun`), Health (`c_health`). From the account named "Bills" (else the same as spending): Electricity (`c_electricity`), Internet (`c_internet`), Gas (`c_gas`), Rent or mortgage (`c_rent`), Car (`c_car`). Money in: Pay (`c_pay`), Other money in (`c_other_in`). Ids and names exactly as today.

## 10. Inventory: the definition of done

Copy this into `docs/REWRITE.md` and tick each one off against the new app.

**Screens:** First open (welcome, Use Plenty Connect?, way of keeping track, accounts) · Home (and empty) · Activity (and selecting) · Scan · Check receipt · the photo viewer · Budget (with the plan and spent dialogs) · Insights (week, month, year) · Add / Change (expense, income, transfer) · Accounts · Add / Change an account · Categories · Add / Change a category · Bills and pay · Add / Change a bill or pay · Savings goals · Add / Change a goal · Settings and every page in §7 · Recycle bin · the widget · the notification.

**Features today (from the listing and the code):**
- [ ] Five tabs: Home, Activity, Scan, Budget, Insights
- [ ] Several accounts, broken down by account and category; starting balance, purpose, saving and left-to-spend flags; remove and use again
- [ ] Left to spend for the month or fortnight, with a day's share
- [ ] Budget sheet: Plan, Spent, Left per category and account; tap to change; money in planned; Still to plan / Over planned; Not planned row; Put aside
- [ ] Ways of keeping track: Every dollar, Budget sheet, Both
- [ ] Monthly (start day 1 to 28) or fortnightly periods; rollover
- [ ] Receipts: take or pick a photo, read on the phone, items and suggested categories, check the total, duplicate check, one grouped entry set, the photo kept (switch), in backups and on the server
- [ ] Bills and pay: repeats, puts itself down or waits under Coming up, transfers too
- [ ] Savings goals: target, saving account, saved so far, a date, done
- [ ] Insights: week, month or year; in, out, put aside; by category (donut and list) and by account
- [ ] Bring in CSV, QIF, OFX; export CSV
- [ ] Your data: choose what to export and import, Transfer between devices, Budget's own backup file
- [ ] Backups (scheduled, password, copy on Plenty Connect)
- [ ] Recycle bin for entries, bills and goals
- [ ] Plenty Connect sync (collection `budget`, photos by hash, settings copy); Other ways to sync (another device, a folder)
- [ ] Left to spend widget
- [ ] App lock, Hide from screenshots, What leaves this phone
- [ ] Every Plenty app's shared parts: connect, sync, data, look, privacy, tinker (settings as readable JSON, What's stored)

**New in the rewrite:**
- [ ] C1 tick-box accounts with Investments and your own · C4 receipts split by account · S1 bill reminders · S2 the bar · S3 the Insights line · S4 Hide from screenshots on at first · S5 up to 4 photos · S6 shortcuts · S7 change category and move account for several · S8 Keeping track · S9 Bills and pay grouped
- [ ] Every fix in §4

**Permissions:** camera, post notifications, internet (Plenty Connect only), the shared ones for widgets and background work. Nothing else.

**Notifications:** bill reminders (S1). **Widgets:** Left to spend. **Shortcuts:** Add an expense, Scan a receipt.

## 11. Crates

Candidates. Test each on the Pixel 9a, run `cargo deny`, credit each in About and the README, and name them in the outline. Anything other apps also need goes into Plenty Core (§12), not this app.

| Job | Crate | Licence | Notes |
|---|---|---|---|
| Reading receipts | `ocrs` (with `rten` for its models) | MIT or Apache-2.0 | Pure Rust. English text detection and recognition models; pin each model file by its SHA-256 in the repo (this replaces today's `TESSDATA_SHA256` step). Test on real thermal receipts (Woolworths, Coles, Bunnings, a petrol station) against today's Tesseract results; if it reads clearly worse, say so in the outline before choosing another (`leptess`, which wraps Tesseract in C and C++, is the fallback, and the outline must say it wraps C). Shared with Recipes and Camera: put it in Plenty Core. |
| Preparing and keeping photos | `image`, `kamadak-exif` | MIT or Apache-2.0; BSD-2-Clause | Upright, grey, contrast, shrink to 2000 px, JPEG. |
| Photo names | `sha2`, `base64` | MIT or Apache-2.0 | SHA-256, base64url without padding (43 characters), as today. Probably already in Plenty Core. |
| Dates, periods, repeats | `jiff` | MIT or Unlicense | Calendar-correct months and years; the period and repeat rules are our own code (§8). |
| CSV in and out | `csv` | MIT or Unlicense | Quoting and the formula guard are our own. |
| OFX 2 (XML) | `quick-xml` | MIT | OFX 1 (SGML) and QIF are small and our own, as today. |
| Backup zip | `zip` | MIT | Probably already in Plenty Core's backup piece. |
| JSON | `serde`, `serde_json` | MIT or Apache-2.0 | Already in Plenty Core. |
| Money, the ledger, statements, the receipt parser | our own code | — | `i64` cents; no decimal crate needed. |

## 12. For Plenty Core and the Plenty Connect chat

**Plenty Core first (Standard §17 rule 9), because other apps need them too:**
1. **First open with setup steps:** the one-screen first open (look changes 1.2.0) plus **Join Plenty Connect**, then an app's own steps as full screens ("Step 1 of 2"): a radio-card step and a **tick-box list with "Write your own"** (Budget's accounts; To Do's look will want the radio step).
2. **Chips inside the top bar** for filtering a list (Activity's accounts), scrolling sideways when they don't fit.
3. **The period switcher** (‹ name ›, pinned under the bar), for any app that steps through days, weeks or months.
4. **Charts:** a donut with a centre label and a bar row, each with a full spoken summary, and a chart palette that passes 3:1 in all three themes. Plus the "over" colour and the money-in green, each tested for contrast.
5. **Selecting in a list:** the top bar's selection mode (✕, count, actions, ⋮), the first-delete explanation, and messages with Undo.
6. **Reminders with actions:** a scheduled notification at a set time with one or two action buttons that reach Rust (Mark paid), through the shell's notification bridge.
7. **Text reading (OCR):** one piece for Budget, Recipes and Camera (§11).
8. **A colour swatch picker** (8 colours, 48dp, wrapping), if Plenty Core doesn't have one.
9. Settings: Notifications shown with a switch, a time and Android's settings last.
10. **Two icons for `plenty-ui`** (`ui/icons/`, listed under "Plenty Core's own" in its README, with `icons.rs` names): `account`, a card (rounded rectangle 18 × 13 at 3,6, a line across at y 10, a short line at 15.5–17.5, 14.5) and `goal`, a target (circles of radius 9, 5 and 1 at the centre). White line, 24 × 24 grid, 2 wide, round ends, like the rest. Wallet and other apps may use them too. The exact drawings are in the pictures and on the design canvas.

**For the Plenty Connect chat** (it owns the Standard, the layout sheet and the listings):
1. Standard §19.6: note Declan's exception for Plenty Budget (C1, C4 and S1 to S9 in the rewrite release).
2. Standard §5.3 and layout sheet page 7: first open's app steps as full screens after the one screen, and a tick-box step with "Write your own".
3. `apps.py` and the website listing for Budget, at the 0.3.0 release: receipts "split by category and account" is now true; add bill reminders, up to 4 photos a receipt, icon shortcuts, Investments at first open, changing several entries at once. Keep "Bring in CSV, QIF and OFX" and "export a CSV".
4. The family table (Standard §18): Budget's bars unchanged; nothing else.
5. Nothing for the server.

## 13. Order of work

1. **Outline** to Declan (crates, order, time); wait for go.
2. **Plenty Core gaps** in §12 first, each with tests, in a new Plenty Core release.
3. **The engine:** §8, with today's 80 tests as Rust tests and every example here as a vector.
4. **The store and the takeover** (§9.1), with the takeover test (§14) running from the start.
5. **Home, Activity, Budget, Insights,** the period switcher, Add / Change.
6. **Scan and Check receipt** with the reader and kept photos (one photo, one account, as today).
7. **Accounts, Categories, Bills and pay, Savings goals** and their forms.
8. **Settings**, every page in §7 except Notifications.
9. **Data:** export and import both ways, statements, CSV, Backups, Transfer between devices, the bin.
10. **Sync:** Plenty Connect, photos, Other ways to sync, with the household check.
11. **Shell:** the widget.
12. **Check against the inventory (§10)** with every check green, before anything new.
13. **The new things (§6):** C1, C4, S5, S7, S9, S8, S2, S3, S4, S6, then S1 (Notifications page, permission, reminders).
14. **Release 0.3.0 (beta)** when every check passes. Release note: "Rewritten in Rust on Plenty Core. Everything is where it was, and there's more: pick your accounts when you start (with Investments, or write your own), split a receipt across accounts, reminders the evening before a bill, up to 4 photos a receipt, a bar under Left to spend, a one-line summary on Insights, changing several entries at once, and shortcuts on the Budget icon." Then the wrap-up, STATUS and the card.

## 14. Checks

- **Unit tests** for the engine (§8), the parsers, the takeover, sync records, and import and export (old files in, new files read by 0.2.1's rules).
- **Build, screens** (all six: phone, small phone, tablet, sideways, large text, dim dark); read every screenshot, because this is a rewrite. The screens check walks first open (all four screens, the accounts step with one written in), every tab with the household's data, selecting, Check receipt with two photos and an item on another account, and every Settings page.
- **Household check**, debug and release: an old phone's budget, receipts, photos and settings come back on the new app; a work phone's stay its own; a Kotlin 0.2.1 phone and the Rust app in one household both see each other's entries, receipts split by account and photos (Standard §19.3).
- **Takeover test:** install 0.2.1, set up Bills, Spending, Savings and Lexi, add entries of all three types, a scanned receipt with its photo, plans with typed Spent, rollover, a fortnightly period, bills that put themselves down and reminders, a goal, items in the bin, a placed widget, the app joined to Plenty Connect; update to the new app: everything is there, the widget still works, nothing is sent twice, first open doesn't show.
- **Money checks:** on the same data, the new app gives the same cents as 0.2.1 for every balance, Left to spend and its day share, sheet row, rollover, Insights total and percent, CSV line and statement import.
- **Accessibility:** every icon and chip spoken; selected and ticked states announced; the donut, bars and progress bars spoken; 48dp targets; contrast (gold on true black, the "over" colour, money-in green, chart colours) in all three themes; largest text with nothing cut off (the sheet's columns wrap the category, never the numbers).
- **No personal data in logs:** a check that greps the logs from the screens and household runs for amounts, shop names and notes from the sample data.

## 15. Still open

- **The receipt reader:** `ocrs` against today's Tesseract on real receipts (§11). Declan's go on the outline covers the choice once it's tested.
- **"Phone" in the shared pairing and Transfer steps** ("Pair a phone", "Waiting for the other phone…"): left to Plenty Core and the Plenty Apps chat (look changes 1.2.0).
- **Shared budgets** (two people seeing one account) stay out: everything is private, as today. A server decision would come first.
- **Goals and transfers:** a transfer can't be linked to a goal in today's app (the record has the field; no screen sets it). Linking one ("Towards a goal" on a transfer into a saving account) would be new: held for Declan's go, not in this rewrite.
- **The reminder time** (6:00 pm) and **Investments' colour** (#7A5CA8) are sensible starting points; Declan can change them.

## 16. Pictures and where the files go

**Declan puts these in the inbox:**
- This handover → `/srv/plenty-inbox/4-Apps/Budget/Handovers/`
- The pictures → `/srv/plenty-inbox/4-Apps/Budget/Designs/` (unzip `20261214 Plenty Budget design pictures 1.1.0.zip` there; the zip itself isn't needed after)
- `20261212 Plenty Budget rewrite handover 1.1.0.md` and `20261214 Plenty Budget design handover 1.0.0.md` (if filed) → `/srv/plenty-inbox/9-Old/`

Then a Claude Code session updates the card (`4-Apps/Budget/README.md`: the handover line, and "Next" pointing at this handover) and adds a line to `Inbox-log.md`.

**The pictures** (390 px wide at 2×, true black; amounts and account colours made up):

| Picture | Shows |
|---|---|
| `20261214 Plenty Budget Overview icon colours and icons.png` | The icon, the themed icon, the colours and their jobs, the bottom bar, the icon set |
| `20261214 Plenty Budget First open 1 welcome.png` | First open, one screen (§5.1) |
| `20261214 Plenty Budget First open 2 keeping track.png` | Way of keeping track (§5.1) |
| `20261214 Plenty Budget First open 3 accounts.png` | Tick-box accounts with your own (C1) |
| `20261214 Plenty Budget First open Use Plenty Connect.png` | Already joined: one tap (§5.1) |
| `20261214 Plenty Budget Home.png` | Home with the bar (§5.2, S2) |
| `20261214 Plenty Budget Home nothing yet.png` | Home with no accounts (§4 #5) |
| `20261214 Plenty Budget Activity.png` | Search and account chips in the bar (§5.3) |
| `20261214 Plenty Budget Activity selecting.png` | Selecting, then Undo (§5.10) |
| `20261214 Plenty Budget Scan.png` | Scan with the fixed words, no + (§5.4) |
| `20261214 Plenty Budget Check receipt.png` | Items with category and account, Add a photo (§5.9) |
| `20261214 Plenty Budget Budget.png` | The sheet, ⋮ for Manage, Add a line (§5.5) |
| `20261214 Plenty Budget Budget change a plan.png` | The plan dialog (§5.5) |
| `20261214 Plenty Budget Insights.png` | Chips in the bar, the summary line, donut and bars (§5.6) |
| `20261214 Plenty Budget Add an expense.png` | The entry form (§5.7) |
| `20261214 Plenty Budget Accounts.png` | Accounts with Removed (§5.8) |
| `20261214 Plenty Budget Add an account.png` | Switches, colour swatches (§5.8) |
| `20261214 Plenty Budget Categories.png` | Search, Spending and Money in (§5.8) |
| `20261214 Plenty Budget Bills and pay.png` | Grouped (§5.8, S9) |
| `20261214 Plenty Budget Add a bill or pay.png` | The bill form (§5.8) |
| `20261214 Plenty Budget Savings goals.png` | Goals with bars (§5.8) |
| `20261214 Plenty Budget Settings main page top.png` | The main page, top (§7.1) |
| `20261214 Plenty Budget Settings main page scrolled.png` | The main page, scrolled, with Notifications (§7.1) |
| `20261214 Plenty Budget Settings Keeping track.png` | Keeping track (§7.3) |
| `20261214 Plenty Budget Settings Your data.png` | Your data with Budget's own formats (§7.5) |
| `20261214 Plenty Budget Settings Make it yours.png` | Make it yours (§4 #17) |
| `20261214 Plenty Budget Settings Privacy and security.png` | Privacy and security (§7.7) |
| `20261214 Plenty Budget Settings About.png` | About, Privacy last (§7.7) |
| `20261214 Plenty Budget Settings Recycle bin.png` | The bin with Bring it back (§4 #16) |
| `20261214 Plenty Budget Widget and shortcuts.png` | The widget's three states and the shortcuts (§5.13) |

The live design canvas these came from is Declan's, in Claude ("Plenty Budget design").
