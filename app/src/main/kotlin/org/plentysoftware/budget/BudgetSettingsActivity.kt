package org.plentysoftware.budget

import android.app.DatePickerDialog
import android.net.Uri
import android.os.Bundle
import androidx.activity.result.contract.ActivityResultContracts
import org.fossify.commons.extensions.toast
import org.plentysoftware.ui.PlentyChoice
import org.plentysoftware.ui.PlentyDialogs
import org.plentysoftware.ui.choose
import org.fossify.commons.extensions.getDatePickerDialogTheme
import org.plentysoftware.settings.ConnectPage
import org.plentysoftware.settings.PlentySettingsScreen
import org.plentysoftware.settings.SettingsPage
import org.plentysoftware.settings.SettingsRow
import org.plentysoftware.settings.SettingsSection
import org.plentysoftware.settings.SharedPages
import java.time.LocalDate
import java.time.format.DateTimeFormatter
import java.util.Locale

/** Budget's settings, in the same order as every Plenty app. */
class BudgetSettingsActivity : BudgetBaseActivity() {
    private lateinit var screen: PlentySettingsScreen

    private val pickStatement = registerForActivityResult(ActivityResultContracts.OpenDocument()) { uri -> if (uri != null) readStatement(uri) }
    private val saveCsv = registerForActivityResult(ActivityResultContracts.CreateDocument("text/csv")) { uri -> if (uri != null) writeCsv(uri) }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        screen = PlentySettingsScreen(this, ::page) { row -> if (SharedPages.changesLook(row, this)) recreate() }
        screen.onCreate()
    }

    override fun onResume() {
        super.onResume()
        screen.onResume()
    }

    private fun s(id: Int) = getString(id)

    private fun readStatement(uri: Uri) {
        val text = try {
            val bytes = contentResolver.openInputStream(uri)?.use { it.readNBytes(MAX_BYTES + 1) } ?: return
            if (bytes.size > MAX_BYTES) return toast(R.string.im_too_big)
            String(bytes, Charsets.UTF_8)
        } catch (_: Exception) {
            return toast(R.string.im_nothing)
        }
        val name = uri.lastPathSegment ?: ""
        val rows = try { StatementParser.parse(name, text) } catch (_: Exception) { emptyList() }
        if (rows.isEmpty()) return toast(R.string.im_nothing)
        val data = BudgetStore.get(this)
        val accounts = data.activeAccounts()
        if (accounts.isEmpty()) return toast(R.string.bd_need_account)
        val first = rows.minOf { it.date }
        val last = rows.maxOf { it.date }
        PlentyDialogs.choose(this, s(R.string.im_pick_account), getString(R.string.im_ask, rows.size, first.toString(), last.toString()),
            accounts.map { a -> PlentyChoice(a.name) { addRows(a.id, rows) } })
    }

    private fun addRows(account: String, rows: List<StatementParser.Row>) {
        val data = BudgetStore.get(this)
        val seen = HashMap<String, Int>()
        data.txns.all().filter { it.account == account }.forEach { seen.merge(key(it.date, if (it.type == Txn.INCOME) it.cents else -it.cents, it.note), 1, Int::plus) }
        val add = ArrayList<Txn>()
        var skipped = 0
        for (r in rows) {
            val k = key(r.date.toString(), r.cents, r.note)
            val n = seen[k] ?: 0
            // the same line twice in one file is two entries; one already here is skipped once
            if (n > 0) { seen[k] = n - 1; skipped++; continue }
            add.add(Txn(type = if (r.cents > 0) Txn.INCOME else Txn.EXPENSE, cents = Math.abs(r.cents), account = account, date = r.date.toString(), note = r.note))
        }
        data.txns.putAll(add)
        toast(getString(R.string.im_done, add.size, skipped))
    }

    private fun key(date: String, signed: Long, note: String) = date + "|" + signed + "|" + note.trim().lowercase()

    private fun writeCsv(uri: Uri) {
        try {
            val data = BudgetStore.get(this)
            fun cell(v: String): String {
                // a cell that starts like a formula would run in a spreadsheet: put a quote in front
                val safe = if (v.isNotEmpty() && v[0] in "=+-@\t\r") "'" + v else v
                return "\"" + safe.replace("\"", "\"\"") + "\""
            }
            val sb = StringBuilder(s(R.string.im_csv_head)).append("\r\n")
            data.txns.all().sortedBy { it.date }.forEach { t ->
                sb.append(listOf(
                    t.date, t.type, data.accounts.get(t.account)?.name ?: "", data.accounts.get(t.toAccount)?.name ?: "",
                    data.categories.get(t.category)?.name ?: "", Money.forBox(if (t.type == Txn.EXPENSE) -t.cents else t.cents, '.'), t.note,
                ).joinToString(",") { cell(it) }).append("\r\n")
            }
            contentResolver.openOutputStream(uri)?.use { it.write(sb.toString().toByteArray(Charsets.UTF_8)) }
            toast(R.string.im_exported)
        } catch (_: Exception) {
            toast(R.string.im_export_failed)
        }
    }

    private fun page(id: String): SettingsPage? = when (id) {
        PlentySettingsScreen.MAIN -> main()
        BUDGET -> budget()
        SharedPages.PRIVACY -> SharedPages.privacy(this, { screen.draw() }, more = listOf(
            SettingsSection(s(R.string.bd_privacy_leaves), listOf(SettingsRow.Note(s(R.string.bd_privacy_leaves_note)))),
        ))
        ConnectPage.ID -> ConnectPage.page(
            activity = this,
            kinds = listOf(BudgetSync.BUDGET to s(R.string.bd_sync_budget)),
            syncNow = {
                toast(org.fossify.commons.R.string.plenty_connect_syncing)
                BudgetSync.maybeSync(this, force = true) { problem ->
                    runOnUiThread {
                        toast(problem ?: s(org.fossify.commons.R.string.plenty_connect_sync_done))
                        if (!isDestroyed) screen.draw()
                    }
                }
            },
            redraw = { screen.draw() },
        )
        else -> SharedPages.shared(this, id) { screen.draw() }
    }

    private fun main(): SettingsPage {
        SharedPages.issuesUrl = "$REPO/issues"
        return SharedPages.main(
            context = this,
            icon = org.fossify.commons.R.drawable.plenty_ic_home,
            description = s(R.string.bd_desc),
            backupRows = org.plentysoftware.share.PlentyBackups.rows(this) { screen.draw() },
            appSections = listOf(
                SettingsSection(
                    s(R.string.bm_manage), listOf(
                        SettingsRow.Action(s(R.string.bm_accounts), icon = R.drawable.bd_ic_home, onClick = { ManageActivity.open(it, ManageActivity.ACCOUNTS) }),
                        SettingsRow.Action(s(R.string.bm_categories), icon = org.fossify.commons.R.drawable.plenty_ic_filter, onClick = { ManageActivity.open(it, ManageActivity.CATEGORIES) }),
                        SettingsRow.Action(s(R.string.bm_bills), icon = org.fossify.commons.R.drawable.plenty_ic_bell, onClick = { ManageActivity.open(it, ManageActivity.BILLS) }),
                        SettingsRow.Action(s(R.string.bm_goals), icon = R.drawable.bd_ic_budget, onClick = { ManageActivity.open(it, ManageActivity.GOALS) }),
                        SettingsRow.Action(s(R.string.im_import), s(R.string.im_import_info), icon = org.fossify.commons.R.drawable.plenty_ic_import, onClick = { pickStatement.launch(arrayOf("*/*")) }),
                        SettingsRow.Action(s(R.string.im_export), s(R.string.im_export_info), icon = org.fossify.commons.R.drawable.plenty_ic_send, onClick = { saveCsv.launch("plenty-budget-activity.csv") }),
                    )
                ),
                SettingsSection(
                    s(R.string.bd_settings_budget), listOf(
                        SettingsRow.Page(s(R.string.bd_settings_budget), org.fossify.commons.R.drawable.plenty_ic_checklist, BUDGET),
                    )
                ),
            ),
            notifications = false,
            helpUrl = "$REPO#help",
            about = SharedPages.AboutInfo(sourceUrl = REPO),
        )
    }

    private fun budget(): SettingsPage {
        val p = BudgetPrefs(this)
        return SettingsPage(
            BUDGET, s(R.string.bd_settings_budget), org.fossify.commons.R.drawable.plenty_ic_checklist, s(R.string.bd_tracking_info), listOf(
                SettingsSection(
                    null, listOf(
                        SettingsRow.Choice(
                            s(R.string.bd_tracking), s(R.string.bd_tracking_info),
                            options = { listOf(Tracking.DOLLAR to s(R.string.bd_tracking_dollar), Tracking.SHEET to s(R.string.bd_tracking_sheet), Tracking.BOTH to s(R.string.bd_tracking_both)) },
                            get = { p.tracking },
                            set = { p.tracking = it },
                        ),
                        SettingsRow.Choice(
                            s(R.string.bd_period_kind), null,
                            options = { listOf(Rules.MONTH to s(R.string.bd_period_month), Rules.FORTNIGHT to s(R.string.bd_period_fortnight)) },
                            get = { p.periodKind },
                            set = { p.periodKind = it },
                        ),
                        SettingsRow.Choice(
                            s(R.string.bd_start_day), s(R.string.bd_start_day_info),
                            options = { (1..28).map { it to it.toString() } },
                            get = { p.startDay },
                            set = { p.startDay = it },
                            visible = { p.periodKind == Rules.MONTH },
                        ),
                        SettingsRow.Action(
                            s(R.string.bd_anchor), s(R.string.bd_anchor_info),
                            value = { DateTimeFormatter.ofPattern("d MMM yyyy", Locale.getDefault()).format(p.rules().anchor) },
                            visible = { p.periodKind == Rules.FORTNIGHT },
                            onClick = { a ->
                                val d = p.rules().anchor
                                DatePickerDialog(a, a.getDatePickerDialogTheme(), { _, y, m, day -> p.anchor = LocalDate.of(y, m + 1, day).toString(); screen.draw() }, d.year, d.monthValue - 1, d.dayOfMonth).show()
                            },
                        ),
                        SettingsRow.Toggle(s(R.string.bd_rollover), s(R.string.bd_rollover_info), { p.rollover }, { p.rollover = it }),
                        SettingsRow.Toggle(s(R.string.bd_keep_photos), s(R.string.bd_keep_photos_info), { p.keepPhotos }, { p.keepPhotos = it }),
                    )
                ),
            )
        )
    }

    companion object {
        const val BUDGET = "budget"
        private const val MAX_BYTES = 5 * 1024 * 1024
        private const val REPO = "https://github.com/plentysoftware/plenty-budget"
    }
}
