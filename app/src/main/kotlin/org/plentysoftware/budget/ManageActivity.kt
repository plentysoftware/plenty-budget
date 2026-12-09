package org.plentysoftware.budget

import android.app.DatePickerDialog
import android.content.Intent
import android.content.res.ColorStateList
import android.os.Bundle
import android.text.InputFilter
import android.text.InputType
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.EditText
import android.widget.HorizontalScrollView
import android.widget.LinearLayout
import android.widget.ScrollView
import androidx.activity.OnBackPressedCallback
import org.fossify.commons.extensions.getDatePickerDialogTheme
import org.fossify.commons.extensions.getProperBackgroundColor
import org.fossify.commons.extensions.getProperTextColor
import org.fossify.commons.extensions.setNavigationBarAppearance
import org.fossify.commons.extensions.setStatusBarAppearance
import org.fossify.commons.extensions.toast
import org.plentysoftware.bin.PlentyBin
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyTopBar
import org.plentysoftware.ui.PlentyUi
import java.time.LocalDate
import java.time.format.DateTimeFormatter
import java.util.Locale

/** Accounts, categories, bills and savings goals: a list of each, and a form to add or change one. */
class ManageActivity : BudgetBaseActivity() {
    private val data by lazy { BudgetStore.get(this) }
    private lateinit var kind: String
    private lateinit var top: PlentyTopBar
    private lateinit var body: LinearLayout
    private lateinit var fab: android.widget.ImageButton

    /** The record being changed ("" = a new one), or null while the list shows. */
    private var editId: String? = null
    private val form = HashMap<String, String>()
    private val boxes = HashMap<String, EditText>()
    private val back = object : OnBackPressedCallback(false) {
        override fun handleOnBackPressed() { closeForm() }
    }
    private val changed = { runOnUiThread { if (editId == null) draw() } }

    private fun dp(v: Int) = PlentyUi.dp(this, v)

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        kind = intent.getStringExtra(KIND) ?: ACCOUNTS
        val root = android.widget.FrameLayout(this)
        val column = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        top = PlentyTopBar(this)
        column.addView(top)
        val scroll = ScrollView(this).apply { isFillViewport = true }
        body = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; setPadding(dp(16), dp(12), dp(16), dp(96)) }
        scroll.addView(body)
        column.addView(scroll, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f))
        root.addView(column, android.widget.FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
        fab = android.widget.ImageButton(this).apply {
            setImageResource(org.fossify.commons.R.drawable.ic_plus_vector)
            contentDescription = getString(R.string.bd_add)
            background = PlentyUi.rounded(this@ManageActivity, PlentyTheme.buttonColor(this@ManageActivity), 18)
            val b = PlentyTheme.buttonColor(this@ManageActivity)
            imageTintList = ColorStateList.valueOf(PlentyTheme.onColor(b))
            setOnClickListener { openForm("") }
        }
        root.addView(fab, android.widget.FrameLayout.LayoutParams(dp(56), dp(56), Gravity.BOTTOM or Gravity.END).apply { setMargins(0, 0, dp(20), dp(24)) })
        root.keepClearOfBottomBar()
        setContentView(root)
        onBackPressedDispatcher.addCallback(this, back)
        data.accounts.addListener(changed); data.categories.addListener(changed)
        data.recurring.addListener(changed); data.goals.addListener(changed)
        editId = savedInstanceState?.getString("edit")
        savedInstanceState?.getBundle("form")?.let { b -> b.keySet().forEach { k -> form[k] = b.getString(k) ?: "" } }
        draw()
    }

    override fun onDestroy() {
        super.onDestroy()
        data.accounts.removeListener(changed); data.categories.removeListener(changed)
        data.recurring.removeListener(changed); data.goals.removeListener(changed)
    }

    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        readBoxes()
        outState.putString("edit", editId)
        outState.putBundle("form", Bundle().apply { form.forEach { (k, v) -> putString(k, v) } })
    }

    override fun onResume() {
        super.onResume()
        top.colour()
        val bar = PlentyTheme.shownBarColor(this)
        window.setStatusBarAppearance(bar)
        window.setNavigationBarAppearance(bar)
        window.decorView.setBackgroundColor(getProperBackgroundColor())
    }

    // ---------------------------------------------------------------- bits

    private fun label(text: CharSequence, scale: Float = 1f, bold: Boolean = false, color: Int = getProperTextColor()) =
        PlentyUi.text(this, text, scale, color, bold)

    private fun soft() = PlentyTheme.readableHint(getProperTextColor(), getProperBackgroundColor())
    private fun cardSoft() = PlentyTheme.readableHint(getProperTextColor(), PlentyUi.cardColor(this))
    private fun red() = PlentyTheme.readableAccent(0xFFB42318.toInt(), getProperBackgroundColor(), true)

    private fun title(): String = getString(when (kind) { ACCOUNTS -> R.string.bm_accounts; CATEGORIES -> R.string.bm_categories; BILLS -> R.string.bm_bills; else -> R.string.bm_goals })

    private fun card() = LinearLayout(this).apply {
        orientation = LinearLayout.HORIZONTAL
        gravity = Gravity.CENTER_VERTICAL
        background = PlentyUi.rounded(this@ManageActivity, PlentyUi.cardColor(this@ManageActivity), 20)
        setPadding(dp(16), dp(12), dp(16), dp(12))
        minimumHeight = dp(60)
        isClickable = true
        layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { bottomMargin = dp(8) }
    }

    private fun dot(colour: Int) = View(this).apply {
        background = PlentyUi.rounded(this@ManageActivity, colour, 14)
        layoutParams = LinearLayout.LayoutParams(dp(14), dp(14)).apply { marginEnd = dp(12) }
        importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
    }

    private fun nameOf(id: String) = data.accounts.get(id)?.name ?: getString(R.string.bm_none)

    // ---------------------------------------------------------------- lists

    private fun draw() {
        if (isDestroyed) return
        body.removeAllViews()
        top.clearActions()
        top.setTitle(title())
        fab.visibility = View.VISIBLE
        fab.contentDescription = getString(when (kind) { ACCOUNTS -> R.string.bm_add_account; CATEGORIES -> R.string.bm_add_category; BILLS -> R.string.bm_add_bill; else -> R.string.bm_add_goal })
        back.isEnabled = false
        val id = editId
        if (id != null) return drawForm(id)
        when (kind) {
            ACCOUNTS -> listAccounts()
            CATEGORIES -> listCategories()
            BILLS -> listBills()
            else -> listGoals()
        }
    }

    private fun empty(text: Int) {
        body.addView(label(getString(text), 1f, false, soft()).apply { gravity = Gravity.CENTER; setPadding(dp(16), dp(48), dp(16), dp(16)) })
    }

    private fun listAccounts() {
        val list = data.accounts.all().sortedWith(compareBy<Account> { it.archived }.thenBy { it.order })
        if (list.isEmpty()) return empty(R.string.bm_empty_accounts)
        val txns = data.txns.all()
        list.forEach { a ->
            body.addView(card().apply {
                addView(dot(a.colour))
                val names = LinearLayout(this@ManageActivity).apply { orientation = LinearLayout.VERTICAL }
                names.addView(label(a.name, 1f, true))
                val sub = listOfNotNull(a.purpose.ifEmpty { null }, if (a.saving) getString(R.string.bm_saving) else null, if (a.archived) getString(R.string.bm_archived_tag) else null).joinToString(" · ")
                if (sub.isNotEmpty()) names.addView(label(sub, 0.8f, false, cardSoft()))
                addView(names, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
                addView(label(Fmt.money(this@ManageActivity, Ledger.balance(a, txns)), 1f, true))
                setOnClickListener { openForm(a.id) }
            })
        }
    }

    private fun listCategories() {
        val list = data.categories.all().filter { !it.archived }.sortedWith(compareBy<Category> { it.kind }.thenBy { it.order })
        if (list.isEmpty()) return empty(R.string.bm_empty_categories)
        list.forEach { c ->
            body.addView(card().apply {
                val names = LinearLayout(this@ManageActivity).apply { orientation = LinearLayout.VERTICAL }
                names.addView(label(c.name, 1f, true))
                val sub = if (c.kind == Category.INCOME) getString(R.string.bm_kind_income) else data.accounts.get(c.account)?.name ?: getString(R.string.bm_kind_spend)
                names.addView(label(sub, 0.8f, false, cardSoft()))
                addView(names, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
                setOnClickListener { openForm(c.id) }
            })
        }
    }

    private fun listBills() {
        val list = data.recurring.all().sortedBy { it.next }
        if (list.isEmpty()) return empty(R.string.bm_empty_bills)
        val f = DateTimeFormatter.ofPattern("EEE d MMM yyyy", Locale.getDefault())
        list.forEach { r ->
            body.addView(card().apply {
                val names = LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f)
                val box = LinearLayout(this@ManageActivity).apply { orientation = LinearLayout.VERTICAL }
                box.addView(label(r.title, 1f, true))
                box.addView(label(getString(R.string.bm_next_on, r.nextDay?.let { f.format(it) } ?: "") + " · " + nameOf(r.account), 0.8f, false, cardSoft()))
                addView(box, names)
                addView(label(Fmt.money(this@ManageActivity, if (r.type == Txn.EXPENSE) -r.cents else r.cents), 1f, true))
                setOnClickListener { openForm(r.id) }
            })
        }
    }

    private fun listGoals() {
        val list = data.goals.all().sortedBy { it.done }
        if (list.isEmpty()) return empty(R.string.bm_empty_goals)
        val txns = data.txns.all()
        list.forEach { g ->
            val saved = Ledger.saved(g, txns)
            body.addView(card().apply {
                orientation = LinearLayout.VERTICAL
                gravity = Gravity.START
                val head = LinearLayout(this@ManageActivity).apply { gravity = Gravity.CENTER_VERTICAL }
                head.addView(label(g.name, 1f, true), LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
                head.addView(label(getString(R.string.bm_of_target, Fmt.money(this@ManageActivity, saved), Fmt.money(this@ManageActivity, g.targetCents)), 0.85f, false, cardSoft()))
                addView(head)
                val pct = if (g.targetCents > 0) (saved.coerceAtLeast(0).toDouble() / g.targetCents).coerceIn(0.0, 1.0) else 0.0
                val bar = LinearLayout(this@ManageActivity).apply {
                    background = PlentyUi.rounded(this@ManageActivity, getProperTextColor() and 0x00FFFFFF or 0x22000000, 6)
                    layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(10)).apply { topMargin = dp(10) }
                    weightSum = 1000f
                }
                bar.addView(View(this@ManageActivity).apply { background = PlentyUi.rounded(this@ManageActivity, PlentyTheme.buttonColor(this@ManageActivity), 6) }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.MATCH_PARENT, (pct * 1000).toFloat()))
                addView(bar)
                setOnClickListener { openForm(g.id) }
            })
        }
    }

    // ---------------------------------------------------------------- forms

    private fun openForm(id: String) {
        form.clear(); boxes.clear()
        when (kind) {
            ACCOUNTS -> {
                val a = data.accounts.get(id)
                form["name"] = a?.name ?: ""; form["colour"] = (a?.colour ?: PALETTE[data.accounts.all().size % PALETTE.size]).toString()
                form["start"] = a?.let { Fmt.box(it.startCents).takeIf { _ -> it.startCents != 0L } } ?: ""
                form["purpose"] = a?.purpose ?: ""; form["daily"] = (a?.daily ?: false).toString(); form["saving"] = (a?.saving ?: false).toString()
            }
            CATEGORIES -> {
                val c = data.categories.get(id)
                form["name"] = c?.name ?: ""; form["kind"] = c?.kind ?: Category.SPEND; form["account"] = c?.account ?: ""
            }
            BILLS -> {
                val r = data.recurring.get(id)
                form["title"] = r?.title ?: ""; form["type"] = r?.type ?: Txn.EXPENSE
                form["cents"] = r?.let { Fmt.box(it.cents) } ?: ""
                form["account"] = r?.account ?: (data.activeAccounts().firstOrNull()?.id ?: "")
                form["to"] = r?.toAccount ?: ""; form["category"] = r?.category ?: ""
                form["repeat"] = r?.repeat ?: Repeat.MONTHLY; form["next"] = r?.next ?: LocalDate.now().toString()
                form["auto"] = (r?.auto ?: true).toString(); form["note"] = r?.note ?: ""
            }
            else -> {
                val g = data.goals.get(id)
                form["name"] = g?.name ?: ""; form["target"] = g?.let { Fmt.box(it.targetCents) } ?: ""
                form["account"] = g?.account ?: (data.activeAccounts().firstOrNull { it.saving }?.id ?: "")
                form["by"] = g?.by ?: ""; form["saved"] = g?.savedCents?.takeIf { it != 0L }?.let { Fmt.box(it) } ?: ""
            }
        }
        editId = id
        draw()
    }

    private var error = ""

    /** A problem with the form, shown at its top where it can't be missed (and read out). */
    private fun fail(id: Int) {
        readBoxes()
        error = getString(id)
        draw()
    }

    private fun closeForm() {
        readBoxes()
        editId = null
        boxes.clear()
        draw()
    }

    private fun readBoxes() { boxes.forEach { (k, b) -> form[k] = b.text.toString() } }

    private fun heading(text: String) = label(text, 0.85f, true, soft()).apply { setPadding(dp(2), dp(16), 0, dp(6)) }

    private fun field(key: String, hint: Int, number: Boolean = false, max: Int = 80) {
        body.addView(heading(getString(hint)))
        val e = boxes[key] ?: EditText(this).apply {
            inputType = if (number) InputType.TYPE_CLASS_NUMBER or InputType.TYPE_NUMBER_FLAG_DECIMAL else InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_CAP_SENTENCES
            contentDescription = getString(hint)
            setTextColor(getProperTextColor())
            setText(form[key] ?: "")
            filters = arrayOf(InputFilter.LengthFilter(max))
        }
        (e.parent as? ViewGroup)?.removeView(e)
        boxes[key] = e
        body.addView(e, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
    }

    private fun chips(key: String, hint: Int, items: List<Pair<String, String>>) {
        body.addView(heading(getString(hint)))
        val row = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL }
        val button = PlentyTheme.buttonColor(this)
        items.forEach { (id, name) ->
            val on = form[key] == id
            row.addView(label((if (on) "✓ " else "") + name, 0.95f, true, if (on) PlentyTheme.onColor(button) else getProperTextColor()).apply {
                contentDescription = if (on) name + ", " + getString(R.string.bd_selected) else name
                background = PlentyUi.rounded(this@ManageActivity, if (on) button else PlentyUi.cardColor(this@ManageActivity), 20)
                setPadding(dp(16), dp(8), dp(16), dp(8)); minHeight = dp(44); gravity = Gravity.CENTER; isClickable = true
                setOnClickListener { readBoxes(); form[key] = id; draw() }
                layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { marginEnd = dp(8) }
            })
        }
        body.addView(HorizontalScrollView(this).apply { isHorizontalScrollBarEnabled = false; addView(row) })
    }

    private fun yesNo(key: String, hint: Int) = chips(key, hint, listOf("true" to getString(R.string.bm_yes), "false" to getString(R.string.bm_no)))

    private fun colours(key: String) {
        body.addView(heading(getString(R.string.bm_colour)))
        val row = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL }
        PALETTE.forEachIndexed { i, c ->
            val on = form[key] == c.toString()
            row.addView(View(this).apply {
                background = PlentyUi.rounded(this@ManageActivity, c, 24, stroke = if (on) getProperTextColor() else 0)
                // every swatch has a name a screen reader can say, and the chosen one says so
                contentDescription = getString(R.string.bm_colour_n, i + 1, PALETTE.size) + if (on) ", " + getString(R.string.bd_selected) else ""
                isClickable = true
                setOnClickListener { readBoxes(); form[key] = c.toString(); draw() }
                layoutParams = LinearLayout.LayoutParams(dp(48), dp(48)).apply { marginEnd = dp(8) }
            })
        }
        body.addView(HorizontalScrollView(this).apply { isHorizontalScrollBarEnabled = false; addView(row) })
    }

    private fun date(key: String, hint: Int, optional: Boolean = false) {
        body.addView(heading(getString(hint)))
        val current = try { LocalDate.parse(form[key] ?: "") } catch (_: Exception) { null }
        val text = current?.let { DateTimeFormatter.ofPattern("EEEE d MMMM yyyy", Locale.getDefault()).format(it) } ?: getString(R.string.bm_no_date)
        body.addView(label(text, 1f, true).apply {
            background = PlentyUi.rounded(this@ManageActivity, PlentyUi.cardColor(this@ManageActivity), 16)
            setPadding(dp(16), dp(12), dp(16), dp(12)); minHeight = dp(48); gravity = Gravity.CENTER_VERTICAL; isClickable = true
            setOnClickListener {
                readBoxes()
                val d = current ?: LocalDate.now()
                DatePickerDialog(this@ManageActivity, getDatePickerDialogTheme(), { _, y, m, day -> form[key] = LocalDate.of(y, m + 1, day).toString(); draw() }, d.year, d.monthValue - 1, d.dayOfMonth).show()
            }
        })
        if (optional && current != null) body.addView(label(getString(R.string.bm_no_date), 0.9f, true, soft()).apply {
            minHeight = dp(44); gravity = Gravity.CENTER_VERTICAL; isClickable = true
            setOnClickListener { readBoxes(); form[key] = ""; draw() }
        })
    }

    private fun accountChips(key: String, hint: Int, withNone: Boolean = false) {
        val items = (if (withNone) listOf("" to getString(R.string.bm_none)) else emptyList()) + data.activeAccounts().map { it.id to it.name }
        chips(key, hint, items)
    }

    private fun drawForm(id: String) {
        back.isEnabled = true
        fab.visibility = View.GONE
        val existing = id.isNotEmpty()
        top.setTitle(if (existing) getString(R.string.bd_edit) else getString(R.string.bd_add))
        if (error.isNotEmpty()) {
            body.addView(label(error, 1f, true, red()).apply { setPadding(dp(2), dp(8), 0, dp(4)); accessibilityLiveRegion = View.ACCESSIBILITY_LIVE_REGION_POLITE })
            error = ""
        }
        when (kind) {
            ACCOUNTS -> {
                field("name", R.string.bm_name)
                colours("colour")
                field("start", R.string.bm_start_balance, number = true, max = 16)
                field("purpose", R.string.bm_purpose, max = 80)
                yesNo("daily", R.string.bm_daily)
                yesNo("saving", R.string.bm_saving)
            }
            CATEGORIES -> {
                field("name", R.string.bm_name)
                chips("kind", R.string.bm_kind, listOf(Category.SPEND to getString(R.string.bm_kind_spend), Category.INCOME to getString(R.string.bm_kind_income)))
                if (form["kind"] != Category.INCOME) accountChips("account", R.string.bm_usual_account, withNone = true)
            }
            BILLS -> {
                field("title", R.string.bm_title)
                chips("type", R.string.bm_kind, listOf(Txn.EXPENSE to getString(R.string.bd_expense), Txn.INCOME to getString(R.string.bd_income), Txn.TRANSFER to getString(R.string.bd_transfer)))
                field("cents", R.string.bd_amount, number = true, max = 16)
                accountChips("account", if (form["type"] == Txn.INCOME) R.string.bd_to_account else R.string.bd_from_account)
                if (form["type"] == Txn.TRANSFER) accountChips("to", R.string.bd_to_account)
                if (form["type"] == Txn.EXPENSE) {
                    val cats = data.categories.all().filter { !it.archived && it.kind == Category.SPEND }.sortedBy { it.order }
                    chips("category", R.string.bd_category, listOf("" to getString(R.string.bm_none)) + cats.map { it.id to it.name })
                }
                chips("repeat", R.string.bm_repeat, listOf(
                    Repeat.WEEKLY to getString(R.string.bm_repeat_weekly), Repeat.FORTNIGHTLY to getString(R.string.bm_repeat_fortnightly),
                    Repeat.MONTHLY to getString(R.string.bm_repeat_monthly), Repeat.QUARTERLY to getString(R.string.bm_repeat_quarterly), Repeat.YEARLY to getString(R.string.bm_repeat_yearly)))
                date("next", R.string.bm_next)
                yesNo("auto", R.string.bm_auto)
                body.addView(label(getString(R.string.bm_auto_info), 0.85f, false, soft()).apply { setPadding(dp(2), dp(6), 0, 0) })
                field("note", R.string.bd_note, max = 200)
            }
            else -> {
                field("name", R.string.bm_name)
                field("target", R.string.bm_target, number = true, max = 16)
                accountChips("account", R.string.bm_saving, withNone = true)
                date("by", R.string.bm_by, optional = true)
                field("saved", R.string.bm_saved_so_far, number = true, max = 16)
            }
        }
        val button = PlentyTheme.buttonColor(this)
        body.addView(label(getString(R.string.bm_save), 1f, true, PlentyTheme.onColor(button)).apply {
            background = PlentyUi.rounded(this@ManageActivity, button, 28)
            gravity = Gravity.CENTER; minHeight = dp(52); isClickable = true
            setOnClickListener { save(id) }
            layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = dp(24) }
        })
        if (existing) body.addView(label(getString(if (kind == ACCOUNTS || kind == CATEGORIES) R.string.bm_archive else R.string.bd_delete), 1f, true, red()).apply {
            gravity = Gravity.CENTER; minHeight = dp(52); isClickable = true
            setOnClickListener { remove(id) }
        })
    }

    private fun money(key: String, required: Boolean = false): Long? {
        val text = (form[key] ?: "").trim()
        if (text.isEmpty()) return if (required) null else 0L
        val v = Fmt.parse(text)
        return if (v == null || v < 0 || v > MAX_CENTS) null else v
    }

    private fun save(id: String) {
        readBoxes()
        val now = System.currentTimeMillis()
        when (kind) {
            ACCOUNTS -> {
                val name = form["name"]!!.trim()
                if (name.isEmpty()) return fail(R.string.bm_need_name)
                val start = money("start") ?: return fail(R.string.bd_need_amount)
                val old = data.accounts.get(id)
                data.accounts.put((old ?: Account(name = name, colour = 0, order = data.accounts.all().size)).copy(
                    name = name, colour = form["colour"]!!.toInt(), startCents = start, purpose = form["purpose"]!!.trim(),
                    daily = form["daily"] == "true", saving = form["saving"] == "true", archived = false, updated = now))
            }
            CATEGORIES -> {
                val name = form["name"]!!.trim()
                if (name.isEmpty()) return fail(R.string.bm_need_name)
                val old = data.categories.get(id)
                data.categories.put((old ?: Category(name = name, order = data.categories.all().size)).copy(
                    name = name, kind = form["kind"]!!, account = if (form["kind"] == Category.INCOME) "" else form["account"]!!, archived = false, updated = now))
            }
            BILLS -> {
                val title = form["title"]!!.trim()
                if (title.isEmpty()) return fail(R.string.bm_need_name)
                val cents = money("cents", required = true)
                if (cents == null || cents <= 0) return fail(R.string.bd_need_amount)
                val account = form["account"]!!
                if (data.accounts.get(account) == null) return fail(R.string.bd_need_account)
                val type = form["type"]!!
                val to = if (type == Txn.TRANSFER) form["to"]!! else ""
                if (type == Txn.TRANSFER && (data.accounts.get(to) == null || to == account)) return fail(R.string.bd_need_two_accounts)
                val next = try { LocalDate.parse(form["next"]) } catch (_: Exception) { return fail(R.string.bm_need_date) }
                val old = data.recurring.get(id)
                data.recurring.put((old ?: Recurring(title = title, cents = cents, account = account, next = next.toString())).copy(
                    title = title, type = type, cents = cents, account = account, toAccount = to,
                    category = if (type == Txn.EXPENSE) form["category"]!! else "",
                    repeat = form["repeat"]!!, next = next.toString(), dayOfMonth = if (form["repeat"] in listOf(Repeat.MONTHLY, Repeat.QUARTERLY, Repeat.YEARLY)) next.dayOfMonth else 0,
                    auto = form["auto"] == "true", note = form["note"]!!.trim(), updated = now))
                try { data.processRecurring(LocalDate.now()) } catch (_: Exception) { }
            }
            else -> {
                val name = form["name"]!!.trim()
                if (name.isEmpty()) return fail(R.string.bm_need_name)
                val target = money("target", required = true)
                if (target == null || target <= 0) return fail(R.string.bd_need_amount)
                val saved = money("saved") ?: return fail(R.string.bd_need_amount)
                val old = data.goals.get(id)
                data.goals.put((old ?: Goal(name = name, targetCents = target)).copy(
                    name = name, targetCents = target, account = form["account"]!!, by = form["by"]!!, savedCents = saved, updated = now))
            }
        }
        toast(R.string.bd_saved)
        editId = null; boxes.clear()
        draw()
    }

    private fun remove(id: String) {
        val now = System.currentTimeMillis()
        when (kind) {
            ACCOUNTS -> data.accounts.get(id)?.let { data.accounts.put(it.copy(archived = true, updated = now)); toast(R.string.bm_archived_note) }
            CATEGORIES -> data.categories.get(id)?.let { data.categories.put(it.copy(archived = true, updated = now)); toast(R.string.bm_archived_note) }
            BILLS -> data.recurring.get(id)?.let {
                PlentyBin.put(this, BudgetApp.BIN_BILL, it.title, Fmt.money(this, it.cents), kotlinx.serialization.json.Json.encodeToString(Recurring.serializer(), it))
                data.recurring.remove(id); toast(R.string.bm_deleted_bin)
            }
            else -> data.goals.get(id)?.let {
                PlentyBin.put(this, BudgetApp.BIN_GOAL, it.name, Fmt.money(this, it.targetCents), kotlinx.serialization.json.Json.encodeToString(Goal.serializer(), it))
                data.goals.remove(id); toast(R.string.bm_deleted_bin)
            }
        }
        editId = null; boxes.clear()
        draw()
    }

    companion object {
        const val KIND = "kind"
        const val ACCOUNTS = "accounts"
        const val CATEGORIES = "categories"
        const val BILLS = "bills"
        const val GOALS = "goals"
        private const val MAX_CENTS = 9_999_999_999_999L
        val PALETTE = intArrayOf(0xFF6E1F33.toInt(), 0xFF3F5BA9.toInt(), 0xFF2E7D5B.toInt(), 0xFFD2566B.toInt(), 0xFF8A6D3B.toInt(), 0xFF5E8C9A.toInt(), 0xFF7A5CA8.toInt(), 0xFFB5651D.toInt())

        fun open(c: android.content.Context, kind: String) = c.startActivity(Intent(c, ManageActivity::class.java).putExtra(KIND, kind))
    }
}
