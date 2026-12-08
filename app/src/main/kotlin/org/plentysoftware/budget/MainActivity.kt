package org.plentysoftware.budget

import android.content.Intent
import android.content.res.ColorStateList
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.RectF
import android.os.Bundle
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.LinearLayout
import android.widget.TextView
import org.fossify.commons.activities.BaseSimpleActivity
import org.fossify.commons.extensions.getProperBackgroundColor
import org.fossify.commons.extensions.getProperTextColor
import org.fossify.commons.extensions.setNavigationBarAppearance
import org.fossify.commons.extensions.setStatusBarAppearance
import org.fossify.commons.extensions.toast
import org.fossify.commons.extensions.viewBinding
import org.plentysoftware.budget.databinding.ActivityMainBinding
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyBottomBar
import org.plentysoftware.ui.PlentyChoice
import org.plentysoftware.ui.PlentyDialogs
import org.plentysoftware.ui.PlentyTopBar
import org.plentysoftware.ui.PlentyUi
import org.plentysoftware.ui.ask
import org.plentysoftware.ui.choose
import org.plentysoftware.ui.showPlenty
import java.time.DayOfWeek
import java.time.LocalDate
import java.time.format.DateTimeFormatter
import java.util.Locale

/** Every Plenty Budget screen: Fossify's base screen with Plenty Budget's name and icon. */
abstract class BudgetBaseActivity : BaseSimpleActivity() {
    override fun getAppIconIDs() = arrayListOf(R.mipmap.ic_launcher)
    override fun getAppLauncherName() = getString(R.string.app_launcher_name)
    override fun getRepositoryName() = null
}

/** Home, Activity, Budget and Insights, in one screen with a bottom bar. */
class MainActivity : BudgetBaseActivity() {
    private val binding by viewBinding(ActivityMainBinding::inflate)
    private val data by lazy { BudgetStore.get(this) }
    private val prefs by lazy { BudgetPrefs(this) }
    private lateinit var top: PlentyTopBar
    private lateinit var bottom: PlentyBottomBar
    private var tab = HOME
    private var query = ""
    /** Periods away from this one (Home, Budget). */
    private var offset = 0
    private var range = Ranges.MONTH
    private var rangeShift = 0
    private val changed = { runOnUiThread { draw() } }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(binding.root)
        tab = (savedInstanceState?.getString("tab") ?: prefs.savedTab ?: HOME).takeIf { it in TABS } ?: HOME
        top = PlentyTopBar(this)
        binding.mainTop.addView(top)
        top.enableSearch(getString(R.string.bd_search)) {
            query = it
            backCallback.isEnabled = top.isSearching
            draw()
        }
        bottom = PlentyBottomBar(this)
        binding.mainBottom.addView(bottom)
        onBackPressedDispatcher.addCallback(this, backCallback)
        bottom.onSelect = { id -> open(id) }
        bottom.onReselect = { binding.mainScroll.smoothScrollTo(0, 0) }
        PlentyUi.placeFab(binding.mainNew, bottom)
        binding.mainNew.setOnClickListener { startActivity(Intent(this, AddActivity::class.java)) }
        listOf(data.accounts, data.txns).forEach { it.addListener(changed) }
        data.receipts.addListener(changed)
        data.plans.addListener(changed)
        data.recurring.addListener(changed)
        // first open: the shared welcome (privacy, backup), then how to keep track and which accounts
        org.plentysoftware.welcome.PlentyWelcome.maybeShow(this)
        if (!prefs.welcomed) firstOpen()
    }

    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        outState.putString("tab", tab)
    }

    override fun onDestroy() {
        super.onDestroy()
        listOf(data.accounts, data.txns).forEach { it.removeListener(changed) }
        data.plans.removeListener(changed)
        data.recurring.removeListener(changed)
    }

    override fun onResume() {
        super.onResume()
        top.colour()
        binding.root.setBackgroundColor(getProperBackgroundColor())
        val bar = PlentyTheme.shownBarColor(this)
        window.setStatusBarAppearance(bar)
        window.setNavigationBarAppearance(bar)
        val button = PlentyTheme.buttonColor(this)
        binding.mainNew.backgroundTintList = ColorStateList.valueOf(button)
        binding.mainNew.imageTintList = ColorStateList.valueOf(PlentyTheme.onColor(button))
        bottom.setTabs(listOf(
            PlentyBottomBar.Tab(HOME, R.drawable.bd_ic_home, getString(R.string.bd_home)),
            PlentyBottomBar.Tab(ACTIVITY, R.drawable.bd_ic_activity, getString(R.string.bd_activity)),
            PlentyBottomBar.Tab(SCAN, R.drawable.bd_ic_scan, getString(R.string.bd_scan)),
            PlentyBottomBar.Tab(BUDGET, R.drawable.bd_ic_budget, getString(R.string.bd_budget)),
            PlentyBottomBar.Tab(INSIGHTS, R.drawable.bd_ic_insights, getString(R.string.bd_insights)),
        ), tab)
        bottom.colour()
        try {
            data.processRecurring(LocalDate.now())
        } catch (_: Exception) {
        }
        draw()
        org.plentysoftware.bin.PlentyBin.tellIfPending(this)
    }

    override fun onPause() {
        super.onPause()
        prefs.savedTab = tab
    }

    private val backCallback = object : androidx.activity.OnBackPressedCallback(false) {
        override fun handleOnBackPressed() {
            top.clearSearch()
        }
    }

    private fun open(id: String) {
        tab = id
        if (top.isSearching) top.clearSearch()
        offset = 0
        rangeShift = 0
        draw()
        binding.mainScroll.scrollTo(0, 0)
    }

    // ------------------------------------------------------------------ first open

    private fun firstOpen() {
        PlentyDialogs.choose(
            this, getString(R.string.bd_welcome_title), getString(R.string.bd_welcome_info), listOf(
                PlentyChoice(getString(R.string.bd_tracking_dollar), getString(R.string.bd_welcome_dollar), false) { pickAccounts(Tracking.DOLLAR) },
                PlentyChoice(getString(R.string.bd_tracking_sheet), getString(R.string.bd_welcome_sheet), false) { pickAccounts(Tracking.SHEET) },
                PlentyChoice(getString(R.string.bd_tracking_both), getString(R.string.bd_welcome_both), false) { pickAccounts(Tracking.BOTH) },
            ), picked = 2
        )
    }

    private fun pickAccounts(tracking: String) {
        prefs.tracking = tracking
        PlentyDialogs.choose(
            this, getString(R.string.bd_welcome_accounts), getString(R.string.bd_welcome_accounts_info), listOf(
                PlentyChoice(getString(R.string.bd_welcome_bills), null, false) { finishSetup(Starter.Style.BUDGET) },
                PlentyChoice(getString(R.string.bd_welcome_simple), null, false) { finishSetup(Starter.Style.SIMPLE) },
            )
        )
    }

    private fun finishSetup(style: Starter.Style) {
        data.seed(style)
        prefs.welcomed = true
        draw()
    }

    // ------------------------------------------------------------------ drawing

    private fun dp(v: Int) = PlentyUi.dp(this, v)

    private fun draw() {
        if (isDestroyed) return
        top.clearActions()
        (top.searchField?.parent as? View)?.visibility = if (tab == ACTIVITY) View.VISIBLE else View.GONE
        val content = binding.mainContent
        content.removeAllViews()
        val rules = prefs.rules()
        val today = LocalDate.now()
        top.setSubtitle(null)
        when (tab) {
            HOME -> {
                top.setTitle(getString(R.string.bd_home))
                homeScreen(content, rules, today)
            }
            ACTIVITY -> {
                top.setTitle(getString(R.string.bd_activity))
                activityScreen(content)
            }
            SCAN -> {
                top.setTitle(getString(R.string.bd_scan))
                scanScreen(content)
            }
            BUDGET -> {
                top.setTitle(getString(R.string.bd_budget))
                budgetScreen(content, rules, today)
            }
            else -> {
                top.setTitle(getString(R.string.bd_insights))
                insightsScreen(content, rules, today)
            }
        }
        // the settings cog sits at the top right, the same in every Plenty app
        top.addAction(org.fossify.commons.R.drawable.ic_settings_cog_vector, getString(R.string.bd_settings)) {
            startActivity(Intent(this, BudgetSettingsActivity::class.java))
        }
    }

    // ---- shared bits

    private fun card(): LinearLayout = LinearLayout(this).apply {
        orientation = LinearLayout.VERTICAL
        background = PlentyUi.rounded(this@MainActivity, PlentyUi.cardColor(this@MainActivity), 20)
        setPadding(dp(16), dp(14), dp(16), dp(14))
        layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { bottomMargin = dp(10) }
    }

    private fun label(text: CharSequence, scale: Float = 1f, bold: Boolean = false, color: Int = getProperTextColor()) =
        PlentyUi.text(this, text, scale, color, bold)

    private fun soft(): Int = PlentyTheme.readableHint(getProperTextColor(), PlentyUi.cardColor(this))

    private fun heading(text: String) = label(text, 0.85f, true, soft()).apply { setPadding(dp(4), dp(8), 0, dp(6)) }

    private fun red() = PlentyTheme.readableAccent(0xFFB42318.toInt(), PlentyUi.cardColor(this), true)
    private fun green() = PlentyTheme.readableAccent(0xFF137A4F.toInt(), PlentyUi.cardColor(this), true)

    private fun nameOf(accountId: String) = data.accounts.get(accountId)?.name ?: ""
    private fun categoryName(id: String) = when (id) {
        "" -> getString(R.string.bd_uncategorised)
        Ledger.NOT_PLANNED -> getString(R.string.bd_not_planned)
        Category.PUT_ASIDE -> getString(R.string.bd_put_aside)
        else -> data.categories.get(id)?.name ?: getString(R.string.bd_uncategorised)
    }

    private fun dot(colour: Int, size: Int = 12) = View(this).apply {
        background = PlentyUi.rounded(this@MainActivity, colour, size)
        layoutParams = LinearLayout.LayoutParams(dp(size), dp(size)).apply { marginEnd = dp(8) }
        importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
    }

    private fun periodFor(rules: Rules, today: LocalDate): Period {
        var p = rules.of(today)
        var n = offset
        while (n > 0) { p = rules.next(p); n-- }
        while (n < 0) { p = rules.previous(p); n++ }
        return p
    }

    private fun periodTitle(p: Period): String {
        val f = DateTimeFormatter.ofPattern(if (p.kind == Rules.FORTNIGHT) "d MMM" else "MMMM yyyy", Locale.getDefault())
        return if (p.kind == Rules.FORTNIGHT) f.format(p.start) + " – " + f.format(p.end) else f.format(p.start)
    }

    private fun periodSwitcher(content: LinearLayout, title: String, shift: (Int) -> Unit) {
        val row = LinearLayout(this).apply { gravity = Gravity.CENTER_VERTICAL; orientation = LinearLayout.HORIZONTAL }
        fun arrow(symbol: String, desc: String, by: Int) = label(symbol, 1.4f, true).apply {
            gravity = Gravity.CENTER
            minWidth = dp(48); minHeight = dp(48)
            contentDescription = desc
            isClickable = true
            setOnClickListener { shift(by) }
        }
        row.addView(arrow("‹", getString(R.string.bd_period_previous), -1))
        row.addView(label(title, 1.1f, true).apply { gravity = Gravity.CENTER }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        row.addView(arrow("›", getString(R.string.bd_period_next), 1))
        content.addView(row)
    }

    private fun accent(button: TextView): TextView {
        val c = PlentyTheme.buttonColor(this)
        button.background = PlentyUi.rounded(this, c, 24)
        button.setTextColor(PlentyTheme.onColor(c))
        button.gravity = Gravity.CENTER
        button.minHeight = dp(48)
        button.setPadding(dp(20), dp(10), dp(20), dp(10))
        button.isClickable = true
        return button
    }

    private fun empty(content: LinearLayout, title: String, body: String, button: String, onClick: () -> Unit) {
        val c = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; gravity = Gravity.CENTER_HORIZONTAL; setPadding(dp(24), dp(48), dp(24), dp(16)) }
        c.addView(label(title, 1.2f, true).apply { gravity = Gravity.CENTER })
        c.addView(label(body, 1f, false, soft()).apply { gravity = Gravity.CENTER; setPadding(0, dp(8), 0, dp(20)) })
        c.addView(accent(label(button, 1f, true)).apply { setOnClickListener { onClick() } })
        content.addView(c)
    }

    // ---- Home

    private fun homeScreen(content: LinearLayout, rules: Rules, today: LocalDate) {
        val accounts = data.activeAccounts()
        if (accounts.isEmpty()) {
            empty(content, getString(R.string.bd_empty_activity_title), getString(R.string.bd_empty_activity_body), getString(R.string.bm_add_account)) {
                ManageActivity.open(this, ManageActivity.ACCOUNTS)
            }
            return
        }
        val period = periodFor(rules, today)
        periodSwitcher(content, periodTitle(period)) { by -> offset += by; draw() }
        val txns = data.txns.all()
        val sheet = Ledger.sheet(period, rules, accounts, data.plans.all(), txns, prefs.tracking, prefs.rollover, categoryOrder())
        val left = Ledger.leftToSpend(sheet, today)

        content.addView(card().apply {
            addView(label(getString(R.string.bd_left_to_spend), 0.9f, true, soft()))
            val big = label(Fmt.money(this@MainActivity, left.left), 2.4f, true, if (left.left < 0) red() else getProperTextColor())
            addView(big)
            addView(label(
                if (left.left < 0) getString(R.string.bd_overspent_by, Fmt.money(this@MainActivity, -left.left), Fmt.money(this@MainActivity, left.plan))
                else getString(R.string.bd_spent_of, Fmt.money(this@MainActivity, left.spent), Fmt.money(this@MainActivity, left.plan), Fmt.money(this@MainActivity, left.perDay)),
                0.9f, false, soft()
            ))
        })

        content.addView(heading(getString(R.string.bd_accounts)))
        accounts.chunked(2).forEach { pair ->
            val row = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL }
            pair.forEachIndexed { i, a ->
                val g = sheet.groups.firstOrNull { it.account.id == a.id }
                val c = card().apply {
                    layoutParams = LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f).apply {
                        bottomMargin = dp(10); if (i == 0) marginEnd = dp(5) else marginStart = dp(5)
                    }
                    val title = LinearLayout(this@MainActivity).apply { gravity = Gravity.CENTER_VERTICAL }
                    title.addView(dot(a.colour))
                    title.addView(label(a.name, 1f, true))
                    addView(title)
                    addView(label(Fmt.money(this@MainActivity, Ledger.balance(a, txns, today)), 1.3f, true).apply { setPadding(0, dp(6), 0, 0) })
                    if (g != null && g.plan > 0) {
                        val l = g.left
                        addView(label(
                            if (l < 0) getString(R.string.bd_over_in_budget, Fmt.money(this@MainActivity, -l)) else getString(R.string.bd_left_in_budget, Fmt.money(this@MainActivity, l)),
                            0.8f, false, if (l < 0) red() else soft()
                        ))
                    }
                    isClickable = true
                    setOnClickListener { open(ACTIVITY); query = ""; accountFilter = a.id; draw() }
                }
                row.addView(c)
            }
            if (pair.size == 1) row.addView(View(this), LinearLayout.LayoutParams(0, 1, 1f))
            content.addView(row)
        }

        content.addView(heading(getString(R.string.bd_coming_up)))
        val to = today.plusDays(30)
        val coming = data.recurring.all().filter { it.type == Txn.EXPENSE }.flatMap { r ->
            val s = r.nextDay ?: return@flatMap emptyList()
            Repeat.between(s, r.repeat, r.dayOfMonth, today, to, 6).map { r to it }
        }.sortedBy { it.second }.take(8)
        content.addView(card().apply {
            if (coming.isEmpty()) addView(label(getString(R.string.bd_nothing_coming), 0.95f, false, soft()))
            coming.forEach { (r, day) ->
                val line = LinearLayout(this@MainActivity).apply { gravity = Gravity.CENTER_VERTICAL; setPadding(0, dp(6), 0, dp(6)) }
                val names = LinearLayout(this@MainActivity).apply { orientation = LinearLayout.VERTICAL }
                names.addView(label(r.title, 1f, true))
                names.addView(label(DateTimeFormatter.ofPattern("EEE d MMM", Locale.getDefault()).format(day) + " · " + nameOf(r.account), 0.8f, false, soft()))
                line.addView(names, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
                line.addView(label(Fmt.money(this@MainActivity, -r.cents), 1f, true))
                addView(line)
            }
        })
    }

    private fun categoryOrder(): Map<String, Int> = data.categories.all().associate { it.id to it.order }

    // ---- Activity

    private var accountFilter: String? = null

    private fun activityScreen(content: LinearLayout) {
        val accounts = data.activeAccounts()
        if (accounts.isNotEmpty()) {
            val chips = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL }
            fun chip(text: String, on: Boolean, pick: () -> Unit) = label((if (on) "✓ " else "") + text, 0.9f, true, if (on) PlentyTheme.onColor(PlentyTheme.buttonColor(this)) else getProperTextColor()).apply {
                background = PlentyUi.rounded(this@MainActivity, if (on) PlentyTheme.buttonColor(this@MainActivity) else PlentyUi.cardColor(this@MainActivity), 20)
                setPadding(dp(14), dp(8), dp(14), dp(8))
                minHeight = dp(40)
                gravity = Gravity.CENTER
                isClickable = true
                setOnClickListener { pick() }
                layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { marginEnd = dp(6) }
            }
            chips.addView(chip(getString(R.string.bd_all), accountFilter == null) { accountFilter = null; draw() })
            accounts.forEach { a -> chips.addView(chip(a.name, accountFilter == a.id) { accountFilter = a.id; draw() }) }
            content.addView(android.widget.HorizontalScrollView(this).apply { isHorizontalScrollBarEnabled = false; addView(chips) })
        }
        val q = query.trim().lowercase()
        val all = data.txns.all().filter { t ->
            (accountFilter == null || t.account == accountFilter || t.toAccount == accountFilter) &&
                (q.isEmpty() || t.note.lowercase().contains(q) || categoryName(t.category).lowercase().contains(q) || nameOf(t.account).lowercase().contains(q))
        }.sortedWith(compareByDescending<Txn> { it.date }.thenByDescending { it.updated })
        if (all.isEmpty()) {
            if (data.txns.all().isEmpty()) empty(content, getString(R.string.bd_empty_activity_title), getString(R.string.bd_empty_activity_body), getString(R.string.bd_add_first)) {
                startActivity(Intent(this, AddActivity::class.java))
            }
            return
        }
        val shown = all.take(MAX_ROWS)
        val today = LocalDate.now()
        val byDay = Ledger.rows(shown).groupBy { it.first.date }
        byDay.forEach { (date, rows) ->
            val day = try { LocalDate.parse(date) } catch (_: Exception) { null }
            val title = when (day) {
                today -> getString(R.string.bd_today)
                today.minusDays(1) -> getString(R.string.bd_yesterday)
                else -> if (day != null) DateTimeFormatter.ofPattern("EEE d MMM", Locale.getDefault()).format(day) else date
            }
            val total = Ledger.dayTotal(rows)
            val head = LinearLayout(this).apply { setPadding(dp(4), dp(10), dp(4), dp(6)) }
            head.addView(label(title, 0.85f, true, soft()), LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            head.addView(label(Fmt.money(this, total, plus = true), 0.85f, true, soft()))
            content.addView(head)
            content.addView(card().apply {
                setPadding(dp(16), dp(4), dp(16), dp(4))
                rows.forEach { r -> addView(txnRow(r)) }
            })
        }
        if (all.size > MAX_ROWS) content.addView(label(getString(R.string.bd_older_hidden, MAX_ROWS), 0.85f, false, soft()).apply { setPadding(dp(4), dp(8), dp(4), dp(8)) })
    }

    private fun txnRow(r: Ledger.DayRow): View {
        val t = r.first
        val line = LinearLayout(this).apply { gravity = Gravity.CENTER_VERTICAL; minimumHeight = dp(56); setPadding(0, dp(8), 0, dp(8)); isClickable = true }
        val names = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        val accountsIn = r.txns.map { nameOf(it.account) }.distinct()
        when (t.type) {
            Txn.TRANSFER -> {
                names.addView(label(t.note.ifEmpty { getString(R.string.bd_transfer) }, 1f, true))
                names.addView(label(getString(R.string.bd_transfer_to, nameOf(t.account), nameOf(t.toAccount)), 0.8f, false, soft()))
            }
            else -> {
                names.addView(label(if (r.isGroup) (data.receipts.get(t.receipt)?.shop?.ifEmpty { null } ?: t.note) else t.note.ifEmpty { categoryName(t.category) }, 1f, true))
                names.addView(label(
                    if (r.isGroup) getString(R.string.bd_items, r.txns.map { it.category }.distinct().size) + " · " + accountsIn.joinToString(" and ")
                    else (if (t.type == Txn.INCOME) getString(R.string.bd_income_word) else categoryName(t.category)) + " · " + nameOf(t.account),
                    0.8f, false, soft()
                ))
            }
        }
        line.addView(names, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        val amount = when (t.type) {
            Txn.INCOME -> Fmt.money(this, r.signed, plus = true)
            Txn.EXPENSE -> Fmt.money(this, r.signed)
            else -> Fmt.money(this, t.cents)
        }
        line.addView(label(amount, 1f, true, if (t.type == Txn.INCOME) green() else getProperTextColor()))
        line.setOnClickListener { startActivity(Intent(this, AddActivity::class.java).putExtra(AddActivity.ID, t.id)) }
        return line
    }

    // ---- Scan

    private fun scanScreen(content: LinearLayout) {
        content.addView(label(getString(R.string.sc_intro), 1f).apply { setPadding(dp(4), dp(8), dp(4), dp(8)) })
        content.addView(label(getString(R.string.sc_tips), 0.9f, false, soft()).apply { setPadding(dp(4), 0, dp(4), dp(12)) })
        content.addView(accent(label(getString(R.string.sc_take), 1f, true)).apply {
            setOnClickListener { ScanActivity.open(this@MainActivity, ScanActivity.CAMERA) }
            layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { bottomMargin = dp(8) }
        })
        content.addView(label(getString(R.string.sc_pick), 1f, true).apply {
            background = PlentyUi.rounded(this@MainActivity, PlentyUi.cardColor(this@MainActivity), 24)
            gravity = Gravity.CENTER; minHeight = dp(48); isClickable = true
            setOnClickListener { ScanActivity.open(this@MainActivity, ScanActivity.GALLERY) }
            layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT)
        })
        content.addView(heading(getString(R.string.sc_recent)))
        val recent = data.receipts.all().sortedByDescending { it.updated }.take(10)
        content.addView(card().apply {
            if (recent.isEmpty()) addView(label(getString(R.string.sc_no_recent), 0.95f, false, soft()))
            recent.forEach { r ->
                val line = LinearLayout(this@MainActivity).apply { gravity = Gravity.CENTER_VERTICAL; setPadding(0, dp(6), 0, dp(6)) }
                val names = LinearLayout(this@MainActivity).apply { orientation = LinearLayout.VERTICAL }
                names.addView(label(r.shop.ifEmpty { getString(R.string.bd_expense) }, 1f, true))
                names.addView(label(r.date + " · " + getString(R.string.sc_receipt_items, r.items.size), 0.8f, false, soft()))
                line.addView(names, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
                line.addView(label(Fmt.money(this@MainActivity, r.totalCents), 1f, true))
                // a receipt with a photo kept opens it
                if (r.files.isNotEmpty()) {
                    line.isClickable = true
                    line.setOnClickListener { showPhotos(r) }
                    names.addView(label(getString(R.string.sc_photo_tap), 0.8f, false, soft()))
                }
                addView(line)
            }
        })
    }

    /** The photos kept for a receipt, one under the other, in the Plenty look. */
    private fun showPhotos(r: Receipt) {
        val here = ReceiptPhotos.here(data, r)
        if (here.isEmpty()) return toast(R.string.sc_photo_missing)
        val column = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; setPadding(dp(16), dp(8), dp(16), dp(8)) }
        here.forEach { (_, f) ->
            val bmp = try { android.graphics.BitmapFactory.decodeFile(f.absolutePath) } catch (_: Throwable) { null } ?: return@forEach
            column.addView(android.widget.ImageView(this).apply {
                setImageBitmap(bmp); adjustViewBounds = true
                contentDescription = getString(R.string.sc_photo_desc, r.shop.ifEmpty { getString(R.string.bd_expense) })
            }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { bottomMargin = dp(8) })
        }
        androidx.appcompat.app.AlertDialog.Builder(this).setTitle(r.shop.ifEmpty { getString(R.string.bd_expense) })
            .setView(android.widget.ScrollView(this).apply { addView(column) })
            .setPositiveButton(R.string.sc_close, null)
            .showPlenty(this)
    }

    // ---- Budget

    private fun budgetScreen(content: LinearLayout, rules: Rules, today: LocalDate) {
        val accounts = data.activeAccounts()
        if (accounts.isEmpty()) {
            empty(content, getString(R.string.bd_empty_budget_title), getString(R.string.bd_empty_budget_body), getString(R.string.bm_add_account)) {
                ManageActivity.open(this, ManageActivity.ACCOUNTS)
            }
            return
        }
        val period = periodFor(rules, today)
        periodSwitcher(content, periodTitle(period)) { by -> offset += by; draw() }
        val plans = data.plans.all()
        val sheet = Ledger.sheet(period, rules, accounts, plans, data.txns.all(), prefs.tracking, prefs.rollover, categoryOrder())

        content.addView(card().apply {
            val row = LinearLayout(this@MainActivity)
            fun stat(title: String, cents: Long, danger: Boolean = false) = LinearLayout(this@MainActivity).apply {
                orientation = LinearLayout.VERTICAL
                addView(label(title, 0.8f, true, soft()))
                addView(label(Fmt.money(this@MainActivity, cents), 1.05f, true, if (danger) red() else getProperTextColor()))
            }
            row.addView(stat(getString(R.string.bd_money_in), sheet.moneyIn).apply {
                isClickable = true
                setOnClickListener { editPlan(period, Ledger.INCOME_ACCOUNT, "", getString(R.string.bd_money_in_plan), plans) }
            }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            row.addView(stat(getString(R.string.bd_planned), sheet.planned), LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            val still = sheet.stillToPlan
            row.addView(stat(if (still < 0) getString(R.string.bd_over_planned) else getString(R.string.bd_still_to_plan), Math.abs(still), still < 0), LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            addView(row)
            addView(label(getString(R.string.bd_tap_to_change), 0.8f, false, soft()).apply { setPadding(0, dp(8), 0, 0) })
        })

        content.addView(accent(label(getString(R.string.bd_add_line), 1f, true)).apply {
            setOnClickListener { addLine(period, plans) }
            layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { bottomMargin = dp(10) }
        })

        manageLinks(content)
        if (sheet.groups.isEmpty()) {
            content.addView(label(getString(R.string.bd_empty_budget_body), 1f, false, soft()).apply { setPadding(dp(4), dp(8), dp(4), dp(8)) })
            return
        }
        sheet.groups.forEach { g ->
            content.addView(card().apply {
                addView(sheetRow(g.account.name, getString(R.string.bd_plan), getString(R.string.bd_spent), getString(R.string.bd_left), head = true, colour = g.account.colour))
                addView(sheetRow(g.account.name, Fmt.plain(g.plan + g.carry), Fmt.plain(g.spent), Fmt.plain(g.left), total = true, danger = g.left < 0))
                g.rows.forEach { r ->
                    val name = categoryName(r.category)
                    val row = sheetRow(name, Fmt.plain(r.plan), Fmt.plain(r.spent), Fmt.plain(r.left), danger = r.left < 0)
                    // plan and spent are tappable
                    if (r.planId != null || r.category != Ledger.NOT_PLANNED) {
                        (row.getChildAt(1) as View).apply { isClickable = true; setOnClickListener { editPlan(period, r.account, r.category, getString(R.string.bd_plan_title, name), plans) } }
                        if (prefs.tracking != Tracking.DOLLAR) (row.getChildAt(2) as View).apply { isClickable = true; setOnClickListener { editSpent(period, r, name, plans) } }
                    }
                    addView(row)
                    if (r.carry > 0) addView(label(getString(R.string.bd_carried, Fmt.money(this@MainActivity, r.carry)), 0.75f, false, soft()))
                    if (r.left < 0) addView(label(getString(R.string.bd_over_note, name, Fmt.money(this@MainActivity, -r.left)), 0.75f, false, red()))
                }
            })
        }
        content.addView(card().apply {
            addView(sheetRow(getString(R.string.bd_total), Fmt.plain(sheet.groups.sumOf { it.plan + it.carry }), Fmt.plain(sheet.spent), Fmt.plain(sheet.left), total = true, danger = sheet.left < 0))
        })
    }

    private fun manageLinks(content: LinearLayout) {
        val row = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL }
        listOf(R.string.bm_accounts to ManageActivity.ACCOUNTS, R.string.bm_categories to ManageActivity.CATEGORIES, R.string.bm_bills to ManageActivity.BILLS, R.string.bm_goals to ManageActivity.GOALS).forEach { (name, kind) ->
            row.addView(label(getString(name), 0.9f, true).apply {
                background = PlentyUi.rounded(this@MainActivity, PlentyUi.cardColor(this@MainActivity), 20)
                setPadding(dp(14), dp(8), dp(14), dp(8)); minHeight = dp(44); gravity = Gravity.CENTER; isClickable = true
                setOnClickListener { ManageActivity.open(this@MainActivity, kind) }
                layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { marginEnd = dp(8) }
            })
        }
        content.addView(android.widget.HorizontalScrollView(this).apply { isHorizontalScrollBarEnabled = false; addView(row); setPadding(0, 0, 0, dp(10)) })
    }

    private fun sheetRow(name: String, plan: String, spent: String, left: String, head: Boolean = false, total: Boolean = false, danger: Boolean = false, colour: Int = 0): LinearLayout {
        val row = LinearLayout(this).apply { gravity = Gravity.CENTER_VERTICAL; minimumHeight = dp(if (head) 32 else 44) }
        val scale = if (head) 0.75f else 0.95f
        val bold = head || total
        val ink = if (head) soft() else getProperTextColor()
        val nameBox = LinearLayout(this).apply { gravity = Gravity.CENTER_VERTICAL }
        if (head && colour != 0) nameBox.addView(dot(colour))
        nameBox.addView(label(if (head) name else name, if (head) 0.95f else scale, bold || head, if (head) getProperTextColor() else ink))
        row.addView(nameBox, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1.5f))
        fun col(text: String, tinted: Boolean = false) = label(text, scale, bold, if (tinted) red() else ink).apply {
            gravity = Gravity.END or Gravity.CENTER_VERTICAL
            minHeight = dp(44)
        }
        row.addView(col(plan), LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        row.addView(col(spent), LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        row.addView(col(left, danger && !head), LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        return row
    }

    private fun editPlan(period: Period, account: String, category: String, title: String, plans: List<Plan>) {
        val existing = plans.firstOrNull { it.period == period.key && it.account == account && it.category == category }
        PlentyDialogs.ask(this, title, getString(R.string.bd_amount), initial = Fmt.box(existing?.cents ?: 0), inputType = android.text.InputType.TYPE_CLASS_NUMBER or android.text.InputType.TYPE_NUMBER_FLAG_DECIMAL) { text ->
            val cents = Fmt.parse(text)
            if (cents == null || cents < 0 || cents > MAX_CENTS) {
                toast(R.string.bd_need_amount)
            } else {
                data.plans.put((existing ?: Plan(period = period.key, account = account, category = category, cents = cents)).copy(cents = cents, updated = System.currentTimeMillis()))
            }
        }
    }

    private fun editSpent(period: Period, row: Ledger.Row, name: String, plans: List<Plan>) {
        val existing = plans.firstOrNull { it.period == period.key && it.account == row.account && it.category == row.category }
        PlentyDialogs.ask(this, getString(R.string.bd_spent_title, name), getString(R.string.bd_amount), initial = Fmt.box(row.spent), inputType = android.text.InputType.TYPE_CLASS_NUMBER or android.text.InputType.TYPE_NUMBER_FLAG_DECIMAL) { text ->
            val cents = Fmt.parse(text)
            if (cents == null || cents < 0 || cents > MAX_CENTS) {
                toast(R.string.bd_need_amount)
            } else {
                val base = existing ?: Plan(period = period.key, account = row.account, category = row.category, cents = 0)
                data.plans.put(base.copy(typedSpent = cents, updated = System.currentTimeMillis()))
            }
        }
    }

    private fun addLine(period: Period, plans: List<Plan>) {
        val accounts = data.activeAccounts()
        PlentyDialogs.choose(this, getString(R.string.bd_pick_account), null, accounts.map { a ->
            PlentyChoice(a.name, a.purpose.ifEmpty { null }, false) {
                val cats = data.categories.all().filter { !it.archived && it.kind == Category.SPEND }.sortedBy { it.order }
                val choices = cats.map { c -> PlentyChoice(c.name, null, false) { editPlan(period, a.id, c.id, getString(R.string.bd_plan_title, c.name), plans) } } +
                    (if (a.saving) listOf(PlentyChoice(getString(R.string.bd_put_aside), null, false) { editPlan(period, a.id, Category.PUT_ASIDE, getString(R.string.bd_plan_title, getString(R.string.bd_put_aside)), plans) }) else emptyList())
                PlentyDialogs.choose(this, getString(R.string.bd_pick_category), null, choices)
            }
        })
    }

    // ---- Insights

    private fun insightsScreen(content: LinearLayout, rules: Rules, today: LocalDate) {
        val first = DayOfWeek.of(org.plentysoftware.theme.PlentyRegion.firstDayOfWeek(this).let { ((it + 5) % 7) + 1 })
        var (from, to) = Ranges.of(range, today, first, rules)
        var n = rangeShift
        while (n > 0) { val r = Ranges.next(range, to, rules, first); from = r.first; to = r.second; n-- }
        while (n < 0) { val r = Ranges.previous(range, from, rules, first); from = r.first; to = r.second; n++ }
        val chips = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER }
        listOf(Ranges.WEEK to R.string.bd_week, Ranges.MONTH to R.string.bd_month, Ranges.YEAR to R.string.bd_year).forEach { (id, name) ->
            val on = range == id
            chips.addView(label((if (on) "✓ " else "") + getString(name), 0.95f, true, if (on) PlentyTheme.onColor(PlentyTheme.buttonColor(this)) else getProperTextColor()).apply {
                background = PlentyUi.rounded(this@MainActivity, if (on) PlentyTheme.buttonColor(this@MainActivity) else PlentyUi.cardColor(this@MainActivity), 20)
                setPadding(dp(18), dp(8), dp(18), dp(8)); minHeight = dp(44); gravity = Gravity.CENTER; isClickable = true
                setOnClickListener { range = id; rangeShift = 0; draw() }
                layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { marginEnd = dp(8) }
            })
        }
        content.addView(chips)
        val fmt = DateTimeFormatter.ofPattern(if (range == Ranges.YEAR) "yyyy" else if (range == Ranges.MONTH) "MMMM yyyy" else "d MMM", Locale.getDefault())
        periodSwitcher(content, if (range == Ranges.WEEK) fmt.format(from) + " – " + fmt.format(to) else fmt.format(from)) { by -> rangeShift += by; draw() }

        val totals = Ledger.totals(data.txns.all(), data.activeAccounts(), from, to)
        content.addView(card().apply {
            val row = LinearLayout(this@MainActivity)
            fun stat(title: String, cents: Long, ink: Int) = LinearLayout(this@MainActivity).apply {
                orientation = LinearLayout.VERTICAL
                addView(label(title, 0.8f, true, soft()))
                addView(label(Fmt.whole(this@MainActivity, cents), 1.3f, true, ink))
            }
            row.addView(stat(getString(R.string.bd_in), totals.moneyIn, green()), LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            row.addView(stat(getString(R.string.bd_out), totals.out, getProperTextColor()), LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            row.addView(stat(getString(R.string.bd_put_aside), totals.putAside, getProperTextColor()), LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            addView(row)
        })

        content.addView(heading(getString(R.string.bd_where_it_went)))
        content.addView(card().apply {
            if (totals.byCategory.isEmpty()) {
                addView(label(getString(R.string.bd_nothing_spent), 0.95f, false, soft()))
            } else {
                val palette = intArrayOf(0xFF6E1F33.toInt(), 0xFFF2B33D.toInt(), 0xFF2E7D5B.toInt(), 0xFF3F5BA9.toInt(), 0xFFD2566B.toInt(), 0xFF8A6D3B.toInt(), 0xFF5E8C9A.toInt(), 0xFF7A5CA8.toInt())
                val values = totals.byCategory.map { it.second }
                val pct = Ledger.percents(values)
                addView(DonutView(this@MainActivity, values, palette, PlentyUi.cardColor(this@MainActivity), Fmt.whole(this@MainActivity, totals.out), getProperTextColor()), LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(200)))
                totals.byCategory.forEachIndexed { i, (cat, cents) ->
                    val line = LinearLayout(this@MainActivity).apply { gravity = Gravity.CENTER_VERTICAL; setPadding(0, dp(6), 0, dp(6)) }
                    line.addView(dot(palette[i % palette.size]))
                    line.addView(label(categoryName(cat), 0.95f), LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
                    line.addView(label(Fmt.money(this@MainActivity, cents) + "  " + pct[i] + "%", 0.95f, true))
                    addView(line)
                }
            }
        })

        content.addView(heading(getString(R.string.bd_by_account)))
        content.addView(card().apply {
            if (totals.byAccount.isEmpty()) addView(label(getString(R.string.bd_nothing_spent), 0.95f, false, soft()))
            val max = totals.byAccount.maxOfOrNull { it.second } ?: 1L
            totals.byAccount.forEach { (id, cents) ->
                val a = data.accounts.get(id)
                addView(label(nameOf(id) + " · " + Fmt.money(this@MainActivity, cents), 0.9f, true).apply { setPadding(0, dp(6), 0, dp(4)) })
                addView(View(this@MainActivity).apply { background = PlentyUi.rounded(this@MainActivity, a?.colour ?: getProperTextColor(), 6) },
                    LinearLayout.LayoutParams(((resources.displayMetrics.widthPixels - dp(80)) * (cents.toDouble() / max)).toInt().coerceAtLeast(dp(6)), dp(10)))
            }
        })
    }

    /** A donut: each category's share of what was spent, with the total in the middle. */
    private class DonutView(
        context: android.content.Context, private val values: List<Long>, private val palette: IntArray,
        private val hole: Int, private val centre: String, private val ink: Int,
    ) : View(context) {
        private val paint = Paint(Paint.ANTI_ALIAS_FLAG)
        init {
            contentDescription = centre
        }

        override fun onDraw(canvas: Canvas) {
            val total = values.sum().toFloat().takeIf { it > 0 } ?: return
            val size = Math.min(width, height) * 0.9f
            val r = RectF((width - size) / 2, (height - size) / 2, (width + size) / 2, (height + size) / 2)
            var start = -90f
            values.forEachIndexed { i, v ->
                paint.color = palette[i % palette.size]
                val sweep = v / total * 360f
                canvas.drawArc(r, start, Math.max(sweep - 1f, 0.5f), true, paint)
                start += sweep
            }
            paint.color = hole
            canvas.drawCircle(width / 2f, height / 2f, size * 0.32f, paint)
            paint.color = ink
            paint.textAlign = Paint.Align.CENTER
            paint.isFakeBoldText = true
            paint.textSize = size * 0.13f
            canvas.drawText(centre, width / 2f, height / 2f + paint.textSize / 3f, paint)
        }
    }

    companion object {
        const val HOME = "home"
        const val ACTIVITY = "activity"
        const val SCAN = "scan"
        const val BUDGET = "budget"
        const val INSIGHTS = "insights"
        val TABS = setOf(HOME, ACTIVITY, SCAN, BUDGET, INSIGHTS)
        private const val MAX_ROWS = 400
        private const val MAX_CENTS = 9_999_999_999_999L
    }
}
