package org.plentysoftware.budget

import android.app.DatePickerDialog
import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.provider.MediaStore
import android.text.InputFilter
import android.text.InputType
import android.view.Gravity
import android.view.ViewGroup
import android.widget.EditText
import android.widget.HorizontalScrollView
import android.widget.LinearLayout
import android.widget.ScrollView
import androidx.activity.result.contract.ActivityResultContracts
import org.fossify.commons.extensions.getDatePickerDialogTheme
import org.fossify.commons.extensions.getProperBackgroundColor
import org.fossify.commons.extensions.getProperTextColor
import org.fossify.commons.extensions.setNavigationBarAppearance
import org.fossify.commons.extensions.setStatusBarAppearance
import org.fossify.commons.extensions.toast
import org.plentysoftware.share.PlentyFileProvider
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyChoice
import org.plentysoftware.ui.PlentyDialogs
import org.plentysoftware.ui.PlentyTopBar
import org.plentysoftware.ui.PlentyUi
import org.plentysoftware.ui.choose
import java.io.File
import java.time.LocalDate
import java.time.format.DateTimeFormatter
import java.util.Locale

/** Take or pick a photo of a receipt, read it on the phone, check it, and save its items. */
class ScanActivity : BudgetBaseActivity() {
    private val data by lazy { BudgetStore.get(this) }
    private lateinit var top: PlentyTopBar
    private lateinit var body: LinearLayout
    private var photo: File? = null
    /** The picture kept for this receipt (if "Keep receipt photos" is on), until the receipt is saved. */
    private var kept: PhotoRef? = null
    private var saved = false

    private class Item(var name: String, var cents: String, var category: String)

    private var stage = START
    private var shop = ""
    private var date: LocalDate = LocalDate.now()
    private var account = ""
    private var total: Long? = null
    private val items = ArrayList<Item>()
    private var note = ""
    private val shopBox by lazy { box(InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_CAP_WORDS, R.string.sc_shop, 60) }
    private val nameBoxes = ArrayList<EditText>()
    private val amountBoxes = ArrayList<EditText>()

    private val pick = registerForActivityResult(ActivityResultContracts.GetContent()) { uri -> if (uri != null) read(uri) else if (stage == START && intent.hasExtra(MODE)) finish() }
    private val take = registerForActivityResult(ActivityResultContracts.StartActivityForResult()) { r ->
        val f = photo
        if (r.resultCode == RESULT_OK && f != null && f.exists()) read(PlentyFileProvider.uri(this, f)) else {
            f?.delete()
            if (stage == START && intent.hasExtra(MODE)) finish()
        }
    }

    private fun dp(v: Int) = PlentyUi.dp(this, v)

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val root = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        top = PlentyTopBar(this)
        root.addView(top)
        val scroll = ScrollView(this).apply { isFillViewport = true }
        body = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; setPadding(dp(16), dp(12), dp(16), dp(32)) }
        scroll.addView(body)
        root.addView(scroll, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f))
        root.keepClearOfBottomBar()
        setContentView(root)
        val accounts = data.activeAccounts()
        account = (accounts.firstOrNull { it.daily } ?: accounts.firstOrNull())?.id ?: ""
        if (savedInstanceState == null) {
            when (intent.getStringExtra(MODE)) {
                CAMERA -> launchCamera()
                GALLERY -> pick.launch("image/*")
            }
        } else {
            stage = savedInstanceState.getInt("stage", START)
            shop = savedInstanceState.getString("shop") ?: ""
            savedInstanceState.getString("date")?.let { d -> try { date = LocalDate.parse(d) } catch (_: Exception) { } }
            account = savedInstanceState.getString("account") ?: account
            total = if (savedInstanceState.containsKey("total")) savedInstanceState.getLong("total") else null
            val n = savedInstanceState.getStringArrayList("names") ?: arrayListOf()
            val a = savedInstanceState.getStringArrayList("amounts") ?: arrayListOf()
            val c = savedInstanceState.getStringArrayList("cats") ?: arrayListOf()
            for (i in n.indices) items.add(Item(n[i], a.getOrElse(i) { "" }, c.getOrElse(i) { "" }))
            note = savedInstanceState.getString("note") ?: ""
            if (stage == READING) stage = START
        }
        draw()
    }

    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        collect()
        outState.putInt("stage", stage); outState.putString("shop", shop); outState.putString("date", date.toString())
        outState.putString("account", account); total?.let { outState.putLong("total", it) }
        outState.putStringArrayList("names", ArrayList(items.map { it.name }))
        outState.putStringArrayList("amounts", ArrayList(items.map { it.cents }))
        outState.putStringArrayList("cats", ArrayList(items.map { it.category }))
        outState.putString("note", note)
    }

    override fun onResume() {
        super.onResume()
        top.colour()
        val bar = PlentyTheme.shownBarColor(this)
        window.setStatusBarAppearance(bar)
        window.setNavigationBarAppearance(bar)
        window.decorView.setBackgroundColor(getProperBackgroundColor())
    }

    override fun onDestroy() {
        super.onDestroy()
        photo?.delete()
        // a picture kept for a receipt that was never saved goes
        if (!saved && kept != null) Thread { ReceiptPhotos.prune(data) }.start()
    }

    // ---------------------------------------------------------------- bits

    private fun label(text: CharSequence, scale: Float = 1f, bold: Boolean = false, color: Int = getProperTextColor()) =
        PlentyUi.text(this, text, scale, color, bold)

    private fun soft() = PlentyTheme.readableHint(getProperTextColor(), getProperBackgroundColor())
    private fun red() = PlentyTheme.readableAccent(0xFFB42318.toInt(), getProperBackgroundColor(), true)
    private fun green() = PlentyTheme.readableAccent(0xFF137A4F.toInt(), getProperBackgroundColor(), true)
    private fun heading(t: String) = label(t, 0.85f, true, soft()).apply { setPadding(dp(2), dp(16), 0, dp(6)) }

    private fun box(type: Int, hint: Int, max: Int) = EditText(this).apply {
        inputType = type
        contentDescription = getString(hint)
        this.hint = getString(hint)
        setTextColor(getProperTextColor())
        setHintTextColor(soft())
        filters = arrayOf(InputFilter.LengthFilter(max))
    }

    private fun button(text: String, onClick: () -> Unit) = label(text, 1f, true, PlentyTheme.onColor(PlentyTheme.buttonColor(this))).apply {
        background = PlentyUi.rounded(this@ScanActivity, PlentyTheme.buttonColor(this@ScanActivity), 28)
        gravity = Gravity.CENTER; minHeight = dp(52); isClickable = true
        setOnClickListener { onClick() }
        layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = dp(12) }
    }

    private fun outline(text: String, onClick: () -> Unit) = label(text, 1f, true).apply {
        background = PlentyUi.rounded(this@ScanActivity, PlentyUi.cardColor(this@ScanActivity), 28)
        gravity = Gravity.CENTER; minHeight = dp(52); isClickable = true
        setOnClickListener { onClick() }
        layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = dp(12) }
    }

    private fun launchCamera() {
        try {
            val f = PlentyFileProvider.file(this, "receipt-" + System.currentTimeMillis() + ".jpg")
            photo = f
            take.launch(Intent(MediaStore.ACTION_IMAGE_CAPTURE).putExtra(MediaStore.EXTRA_OUTPUT, PlentyFileProvider.uri(this, f)).addFlags(Intent.FLAG_GRANT_WRITE_URI_PERMISSION))
        } catch (_: Exception) {
            toast(R.string.sc_failed)
        }
    }

    // ---------------------------------------------------------------- reading

    private fun read(uri: Uri) {
        stage = READING
        draw()
        Thread {
            val bitmap = try { ReceiptReader.load(this, uri) } catch (_: Throwable) { null }
            val text = try {
                bitmap?.let { ReceiptReader.read(this, it) }
            } catch (_: Throwable) {
                null
            }
            // the photo is kept only when the receipt could be read and the switch is on; the camera's own copy always goes
            val keep = if (bitmap != null && text != null && BudgetPrefs(this).keepPhotos) ReceiptPhotos.save(data, bitmap) else null
            photo?.delete(); photo = null
            runOnUiThread {
                if (isDestroyed) return@runOnUiThread
                kept = keep
                if (text == null) {
                    stage = FAILED
                } else {
                    val p = ReceiptParser.parse(text)
                    shop = p.shop
                    date = p.date ?: LocalDate.now()
                    total = p.total
                    val cat = ReceiptReader.categoryFor(p.shop).takeIf { data.categories.get(it)?.archived == false } ?: ""
                    items.clear()
                    p.items.forEach { items.add(Item(it.name, Fmt.box(it.cents), cat)) }
                    note = if (items.isEmpty()) getString(R.string.sc_nothing_found) else ""
                    stage = CHECK
                }
                draw()
            }
        }.start()
    }

    // ---------------------------------------------------------------- screens

    private fun collect() {
        if (stage != CHECK) return
        if (nameBoxes.size == items.size) items.forEachIndexed { i, it -> it.name = nameBoxes[i].text.toString(); it.cents = amountBoxes[i].text.toString() }
        shop = shopBox.text.toString()
    }

    private fun draw() {
        if (isDestroyed) return
        body.removeAllViews()
        top.clearActions()
        top.setTitle(getString(if (stage == CHECK) R.string.sc_check_title else R.string.sc_title))
        (shopBox.parent as? ViewGroup)?.removeView(shopBox)
        when (stage) {
            READING -> body.addView(label(getString(R.string.sc_reading), 1.1f, true).apply { gravity = Gravity.CENTER; setPadding(0, dp(64), 0, 0) })
            FAILED -> {
                body.addView(label(getString(R.string.sc_failed), 1f).apply { setPadding(0, dp(32), 0, dp(8)) })
                start()
            }
            CHECK -> check()
            else -> {
                body.addView(label(getString(R.string.sc_intro), 1f).apply { setPadding(0, dp(16), 0, dp(8)) })
                body.addView(label(getString(R.string.sc_tips), 0.9f, false, soft()))
                start()
            }
        }
    }

    private fun start() {
        body.addView(button(getString(R.string.sc_take)) { launchCamera() })
        body.addView(outline(getString(R.string.sc_pick)) { pick.launch("image/*") })
    }

    private fun total(): Long = items.sumOf { Fmt.parse(it.cents.trim())?.takeIf { c -> c > 0 } ?: 0L }

    private fun check() {
        nameBoxes.clear(); amountBoxes.clear()
        if (note.isNotEmpty()) body.addView(label(note, 0.95f, false, soft()))
        body.addView(heading(getString(R.string.sc_shop)))
        if (shopBox.text.toString() != shop) shopBox.setText(shop)
        body.addView(shopBox, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        body.addView(heading(getString(R.string.bd_date)))
        body.addView(label(DateTimeFormatter.ofPattern("EEEE d MMMM yyyy", Locale.getDefault()).format(date), 1f, true).apply {
            background = PlentyUi.rounded(this@ScanActivity, PlentyUi.cardColor(this@ScanActivity), 16)
            setPadding(dp(16), dp(12), dp(16), dp(12)); minHeight = dp(48); gravity = Gravity.CENTER_VERTICAL; isClickable = true
            setOnClickListener {
                collect()
                DatePickerDialog(this@ScanActivity, getDatePickerDialogTheme(), { _, y, m, d -> date = LocalDate.of(y, m + 1, d); draw() }, date.year, date.monthValue - 1, date.dayOfMonth).show()
            }
        })
        val accounts = data.activeAccounts()
        if (accounts.size > 1) {
            body.addView(heading(getString(R.string.bd_from_account)))
            val row = LinearLayout(this)
            val b = PlentyTheme.buttonColor(this)
            accounts.forEach { a ->
                val on = a.id == account
                row.addView(label((if (on) "✓ " else "") + a.name, 0.95f, true, if (on) PlentyTheme.onColor(b) else getProperTextColor()).apply {
                    background = PlentyUi.rounded(this@ScanActivity, if (on) b else PlentyUi.cardColor(this@ScanActivity), 20)
                    setPadding(dp(16), dp(8), dp(16), dp(8)); minHeight = dp(44); gravity = Gravity.CENTER; isClickable = true
                    setOnClickListener { collect(); account = a.id; draw() }
                    layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { marginEnd = dp(8) }
                })
            }
            body.addView(HorizontalScrollView(this).apply { isHorizontalScrollBarEnabled = false; addView(row) })
        }
        body.addView(heading(getString(R.string.sc_items)))
        items.forEachIndexed { i, it ->
            val card = LinearLayout(this).apply {
                orientation = LinearLayout.VERTICAL
                background = PlentyUi.rounded(this@ScanActivity, PlentyUi.cardColor(this@ScanActivity), 16)
                setPadding(dp(12), dp(8), dp(12), dp(8))
                layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { bottomMargin = dp(8) }
            }
            val line = LinearLayout(this).apply { gravity = Gravity.CENTER_VERTICAL }
            val name = box(InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_CAP_SENTENCES, R.string.sc_item_name, 60).apply { setText(it.name) }
            val amount = box(InputType.TYPE_CLASS_NUMBER or InputType.TYPE_NUMBER_FLAG_DECIMAL, R.string.bd_amount, 12).apply { setText(it.cents); gravity = Gravity.END; minEms = 4 }
            nameBoxes.add(name); amountBoxes.add(amount)
            line.addView(name, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            line.addView(amount, LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT))
            card.addView(line)
            val bottom = LinearLayout(this).apply { gravity = Gravity.CENTER_VERTICAL }
            val catName = data.categories.get(it.category)?.name ?: getString(R.string.bd_uncategorised)
            bottom.addView(label(catName, 0.9f, true).apply {
                minHeight = dp(44); gravity = Gravity.CENTER_VERTICAL; isClickable = true
                setOnClickListener { collect(); pickCategory(i) }
            }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            bottom.addView(label(getString(R.string.sc_remove_item), 0.9f, true, red()).apply {
                minHeight = dp(44); gravity = Gravity.CENTER_VERTICAL; isClickable = true
                setOnClickListener { collect(); items.removeAt(i); draw() }
            })
            card.addView(bottom)
            body.addView(card)
        }
        body.addView(outline(getString(R.string.sc_add_item)) { collect(); items.add(Item("", "", items.lastOrNull()?.category ?: "")); draw() })
        val sum = total()
        val t = total
        body.addView(label(
            when {
                t == null -> getString(R.string.sc_items_only, Fmt.money(this, sum))
                t == sum -> getString(R.string.sc_adds_up_ok, Fmt.money(this, sum))
                else -> getString(R.string.sc_adds_up, Fmt.money(this, sum), Fmt.money(this, t))
            }, 0.95f, true, if (t == null) soft() else if (t == sum) green() else red()
        ).apply { setPadding(dp(2), dp(12), 0, 0) })
        body.addView(button(getString(R.string.sc_save, Fmt.money(this, sum))) { save() })
    }

    private fun pickCategory(i: Int) {
        val cats = data.categories.all().filter { !it.archived && it.kind == Category.SPEND }.sortedBy { it.order }
        val name = items[i].name.ifBlank { getString(R.string.sc_item_name) }
        PlentyDialogs.choose(this, getString(R.string.sc_pick_category, name), null,
            listOf(PlentyChoice(getString(R.string.bd_uncategorised)) { items[i].category = ""; draw() }) +
                cats.map { c -> PlentyChoice(c.name) { items[i].category = c.id; draw() } })
    }

    private fun save() {
        collect()
        val lines = items.mapNotNull { it ->
            val c = Fmt.parse(it.cents.trim())
            if (c == null || c <= 0 || c > MAX_CENTS) null else Triple(it.name.trim(), c, it.category)
        }
        if (lines.isEmpty() || data.accounts.get(account) == null) return toast(R.string.sc_save_none)
        val sum = lines.sumOf { it.second }
        val dup = data.receipts.all().any { it.shop.equals(shop.trim(), true) && it.date == date.toString() && it.totalCents == sum }
        if (dup) {
            PlentyDialogs.choose(this, getString(R.string.sc_duplicate), null, listOf(
                PlentyChoice(getString(R.string.sc_save_anyway)) { write(lines, sum) },
                PlentyChoice(getString(R.string.sc_cancel)) { },
            ))
        } else write(lines, sum)
    }

    private fun write(lines: List<Triple<String, Long, String>>, sum: Long) {
        val r = Receipt(shop = shop.trim(), date = date.toString(), totalCents = sum, items = lines.map { ReceiptItem(it.first, it.second, it.third, account) }, files = listOfNotNull(kept))
        data.receipts.put(r)
        saved = true
        data.txns.putAll(lines.map { (name, cents, cat) ->
            Txn(type = Txn.EXPENSE, cents = cents, account = account, category = cat, date = date.toString(), note = name.ifEmpty { r.shop }, receipt = r.id, group = r.id)
        })
        toast(getString(R.string.sc_saved, lines.size))
        finish()
    }

    companion object {
        const val MODE = "mode"
        const val CAMERA = "camera"
        const val GALLERY = "gallery"
        private const val START = 0
        private const val READING = 1
        private const val CHECK = 2
        private const val FAILED = 3
        private const val MAX_CENTS = 9_999_999_999_999L

        fun open(c: android.content.Context, mode: String? = null) = c.startActivity(Intent(c, ScanActivity::class.java).apply { if (mode != null) putExtra(MODE, mode) })
    }
}
