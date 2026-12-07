package org.plentysoftware.budget

import android.app.DatePickerDialog
import android.os.Bundle
import org.fossify.commons.extensions.getDatePickerDialogTheme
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

    private fun page(id: String): SettingsPage? = when (id) {
        PlentySettingsScreen.MAIN -> main()
        BUDGET -> budget()
        SharedPages.PRIVACY -> SharedPages.privacy(this, { screen.draw() }, more = listOf(
            SettingsSection(s(R.string.bd_privacy_leaves), listOf(SettingsRow.Note(s(R.string.bd_privacy_leaves_note)))),
        ))
        else -> SharedPages.shared(this, id) { screen.draw() }
    }

    private fun main(): SettingsPage {
        SharedPages.issuesUrl = "$REPO/issues"
        return SharedPages.main(
            context = this,
            icon = org.fossify.commons.R.drawable.plenty_ic_home,
            description = s(R.string.bd_desc),
            appSections = listOf(
                SettingsSection(
                    s(R.string.bm_manage), listOf(
                        SettingsRow.Action(s(R.string.bm_accounts), onClick = { ManageActivity.open(it, ManageActivity.ACCOUNTS) }),
                        SettingsRow.Action(s(R.string.bm_categories), onClick = { ManageActivity.open(it, ManageActivity.CATEGORIES) }),
                        SettingsRow.Action(s(R.string.bm_bills), onClick = { ManageActivity.open(it, ManageActivity.BILLS) }),
                        SettingsRow.Action(s(R.string.bm_goals), onClick = { ManageActivity.open(it, ManageActivity.GOALS) }),
                    )
                ),
                SettingsSection(
                    s(R.string.bd_settings_budget), listOf(
                        SettingsRow.Page(s(R.string.bd_settings_budget), org.fossify.commons.R.drawable.plenty_ic_checklist, BUDGET),
                    )
                ),
            ),
            notifications = false,
            // Plenty Connect arrives with sync: no row until it works
            connect = false,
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
                    )
                ),
            )
        )
    }

    companion object {
        const val BUDGET = "budget"
        private const val REPO = "https://github.com/plentysoftware/plenty-budget"
    }
}
