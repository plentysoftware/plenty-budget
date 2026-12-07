package org.plentysoftware.budget

import android.app.DatePickerDialog
import android.os.Bundle
import android.text.InputType
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.EditText
import android.widget.HorizontalScrollView
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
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

/** Add or change one expense, income or transfer. */
class AddActivity : BudgetBaseActivity() {
    private val data by lazy { BudgetStore.get(this) }
    private var editing: Txn? = null
    private var type = Txn.EXPENSE
    private var account = ""
    private var toAccount = ""
    private var category = ""
    private var date: LocalDate = LocalDate.now()
    private lateinit var amount: EditText
    private lateinit var note: EditText
    private lateinit var form: LinearLayout
    private lateinit var top: PlentyTopBar

    private fun dp(v: Int) = PlentyUi.dp(this, v)

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val root = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        top = PlentyTopBar(this)
        root.addView(top)
        val scroll = ScrollView(this).apply { isFillViewport = true }
        form = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; setPadding(dp(16), dp(12), dp(16), dp(32)) }
        scroll.addView(form)
        root.addView(scroll, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f))
        root.keepClearOfBottomBar()
        setContentView(root)

        editing = intent.getStringExtra(ID)?.let { data.txns.get(it) }
        val e = editing
        if (e != null) {
            type = e.type; account = e.account; toAccount = e.toAccount; category = e.category
            date = e.day ?: date
        } else if (savedInstanceState != null) {
            type = savedInstanceState.getString("type") ?: type
            account = savedInstanceState.getString("account") ?: ""
            toAccount = savedInstanceState.getString("to") ?: ""
            category = savedInstanceState.getString("category") ?: ""
            savedInstanceState.getString("date")?.let { d -> try { date = LocalDate.parse(d) } catch (_: Exception) { } }
        }
        val accounts = data.activeAccounts()
        if (account.isEmpty()) account = (accounts.firstOrNull { it.daily } ?: accounts.firstOrNull())?.id ?: ""
        amount = EditText(this).apply {
            inputType = InputType.TYPE_CLASS_NUMBER or InputType.TYPE_NUMBER_FLAG_DECIMAL
            hint = getString(R.string.bd_amount)
            contentDescription = getString(R.string.bd_amount)
            textSize = 32f
            setTextColor(getProperTextColor())
            setHintTextColor(PlentyTheme.readableHint(getProperTextColor(), getProperBackgroundColor()))
            setText(savedInstanceState?.getString("amount") ?: e?.let { Fmt.box(it.cents) } ?: "")
            setSelection(text.length)
        }
        note = EditText(this).apply {
            inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_CAP_SENTENCES
            hint = getString(R.string.bd_note)
            contentDescription = getString(R.string.bd_note)
            setTextColor(getProperTextColor())
            setHintTextColor(PlentyTheme.readableHint(getProperTextColor(), getProperBackgroundColor()))
            setText(savedInstanceState?.getString("note") ?: e?.note ?: "")
            filters = arrayOf(android.text.InputFilter.LengthFilter(200))
        }
        draw()
    }

    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        outState.putString("type", type); outState.putString("account", account); outState.putString("to", toAccount)
        outState.putString("category", category); outState.putString("date", date.toString())
        outState.putString("amount", amount.text.toString()); outState.putString("note", note.text.toString())
    }

    override fun onResume() {
        super.onResume()
        top.colour()
        val bar = PlentyTheme.shownBarColor(this)
        window.setStatusBarAppearance(bar)
        window.setNavigationBarAppearance(bar)
        window.decorView.setBackgroundColor(getProperBackgroundColor())
    }

    private fun label(text: CharSequence, scale: Float = 1f, bold: Boolean = false, color: Int = getProperTextColor()) =
        PlentyUi.text(this, text, scale, color, bold)

    private fun soft() = PlentyTheme.readableHint(getProperTextColor(), getProperBackgroundColor())

    private fun chips(items: List<Pair<String, String>>, picked: String, pick: (String) -> Unit): View {
        val row = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL }
        val button = PlentyTheme.buttonColor(this)
        items.forEach { (id, name) ->
            val on = id == picked
            row.addView(label((if (on) "✓ " else "") + name, 0.95f, true, if (on) PlentyTheme.onColor(button) else getProperTextColor()).apply {
                contentDescription = if (on) name + ", " + getString(R.string.bd_selected) else name
                background = PlentyUi.rounded(this@AddActivity, if (on) button else PlentyUi.cardColor(this@AddActivity), 20)
                setPadding(dp(16), dp(8), dp(16), dp(8)); minHeight = dp(44); gravity = Gravity.CENTER; isClickable = true
                setOnClickListener { keep(); pick(id); draw() }
                layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { marginEnd = dp(8) }
            })
        }
        return HorizontalScrollView(this).apply { isHorizontalScrollBarEnabled = false; addView(row) }
    }

    /** The text boxes live on across redraws: take them off the form before it is rebuilt. */
    private fun keep() {
        (amount.parent as? ViewGroup)?.removeView(amount)
        (note.parent as? ViewGroup)?.removeView(note)
    }

    private fun heading(text: String) = label(text, 0.85f, true, soft()).apply { setPadding(dp(2), dp(16), 0, dp(6)) }

    private fun draw() {
        keep()
        form.removeAllViews()
        top.clearActions()
        top.setTitle(run {
            if (editing == null) getString(R.string.bd_add) else getString(R.string.bd_edit)
        })
        if (error.isNotEmpty()) {
            form.addView(label(error, 1f, true, PlentyTheme.readableAccent(0xFFB42318.toInt(), getProperBackgroundColor(), true)).apply { setPadding(dp(2), dp(4), 0, dp(8)); accessibilityLiveRegion = View.ACCESSIBILITY_LIVE_REGION_POLITE })
            error = ""
        }
        val accounts = data.activeAccounts()
        form.addView(chips(listOf(Txn.EXPENSE to getString(R.string.bd_expense), Txn.INCOME to getString(R.string.bd_income), Txn.TRANSFER to getString(R.string.bd_transfer)), type) {
            type = it
            if (type != Txn.EXPENSE) category = ""
        })
        form.addView(amount, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = dp(12) })
        if (accounts.isEmpty()) {
            form.addView(label(getString(R.string.bd_need_account), 1f, false, soft()).apply { setPadding(0, dp(16), 0, 0) })
        } else {
            form.addView(heading(getString(if (type == Txn.INCOME) R.string.bd_to_account else R.string.bd_from_account)))
            form.addView(chips(accounts.map { it.id to it.name }, account) { account = it })
            if (type == Txn.TRANSFER) {
                form.addView(heading(getString(R.string.bd_to_account)))
                form.addView(chips(accounts.map { it.id to it.name }, toAccount) { toAccount = it })
            }
        }
        if (type == Txn.EXPENSE) {
            val cats = data.categories.all().filter { !it.archived && it.kind == Category.SPEND }.sortedBy { it.order }
            val list = cats.map { it.id to it.name } + (if (data.accounts.get(account)?.saving == true) listOf(Category.PUT_ASIDE to getString(R.string.bd_put_aside)) else emptyList())
            if (list.isNotEmpty()) {
                form.addView(heading(getString(R.string.bd_category)))
                form.addView(chips(list, category) { category = it })
            }
        }
        form.addView(heading(getString(R.string.bd_date)))
        form.addView(label(DateTimeFormatter.ofPattern("EEEE d MMMM yyyy", Locale.getDefault()).format(date), 1f, true).apply {
            background = PlentyUi.rounded(this@AddActivity, PlentyUi.cardColor(this@AddActivity), 16)
            setPadding(dp(16), dp(12), dp(16), dp(12)); minHeight = dp(48); gravity = Gravity.CENTER_VERTICAL; isClickable = true
            setOnClickListener {
                DatePickerDialog(this@AddActivity, getDatePickerDialogTheme(), { _, y, m, d -> keep(); date = LocalDate.of(y, m + 1, d); draw() }, date.year, date.monthValue - 1, date.dayOfMonth).show()
            }
        })
        form.addView(heading(getString(R.string.bd_note)))
        form.addView(note, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))

        val button = PlentyTheme.buttonColor(this)
        form.addView(label(
            getString(if (editing != null) R.string.bd_save_changes else when (type) { Txn.INCOME -> R.string.bd_save_income; Txn.TRANSFER -> R.string.bd_save_transfer; else -> R.string.bd_save_expense }),
            1f, true, PlentyTheme.onColor(button)
        ).apply {
            background = PlentyUi.rounded(this@AddActivity, button, 28)
            gravity = Gravity.CENTER; minHeight = dp(52); isClickable = true
            setOnClickListener { save() }
            layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = dp(24) }
        })
        if (editing != null) {
            form.addView(label(getString(R.string.bd_delete), 1f, true, PlentyTheme.readableAccent(0xFFB42318.toInt(), getProperBackgroundColor(), true)).apply {
                gravity = Gravity.CENTER; minHeight = dp(52); isClickable = true
                setOnClickListener { delete() }
            })
        }
    }

    private var error = ""

    private fun fail(id: Int) {
        keep()
        error = getString(id)
        draw()
    }

    private fun save() {
        val cents = Fmt.parse(amount.text.toString())
        if (cents == null || cents <= 0) return fail(R.string.bd_need_amount)
        if (cents > MAX_CENTS) return fail(R.string.bd_amount_too_big)
        if (data.accounts.get(account) == null) return fail(R.string.bd_need_account)
        if (type == Txn.TRANSFER && (data.accounts.get(toAccount) == null || toAccount == account)) return fail(R.string.bd_need_two_accounts)
        val old = editing
        val txn = (old ?: Txn(type = type, cents = cents, account = account, date = date.toString())).copy(
            type = type, cents = cents, account = account,
            toAccount = if (type == Txn.TRANSFER) toAccount else "",
            category = if (type == Txn.EXPENSE) category else "",
            date = date.toString(), note = note.text.toString().trim(), updated = System.currentTimeMillis(),
        )
        data.txns.put(txn)
        toast(R.string.bd_saved)
        finish()
    }

    private fun delete() {
        val t = editing ?: return
        PlentyBin.put(this, BudgetApp.BIN_TXN, t.note.ifEmpty { getString(R.string.bd_transfer).takeIf { t.type == Txn.TRANSFER } ?: getString(R.string.bd_expense) },
            Fmt.money(this, t.cents), kotlinx.serialization.json.Json.encodeToString(Txn.serializer(), t))
        data.txns.remove(t.id)
        toast(R.string.bd_deleted)
        finish()
    }

    companion object {
        const val ID = "txn"
        private const val MAX_CENTS = 9_999_999_999_999L
    }
}
