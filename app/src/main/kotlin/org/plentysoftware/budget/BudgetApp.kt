package org.plentysoftware.budget

import org.plentysoftware.bin.PlentyBin
import org.plentysoftware.settings.PlentySettingsFile
import java.time.LocalDate

/** Plenty Budget's application (Fossify's, which sets up the shared code). */
class BudgetApp : org.fossify.commons.FossifyApp() {
    override fun onCreate() {
        super.onCreate()
        settingsFiles()
        // Settings > Your data > Choose what to export / import
        org.plentysoftware.share.PlentyData.app = BudgetData
        org.plentysoftware.share.PlentyBackups.schedule(this)
        // your other phone, or a folder (Other ways to sync): no server needed
        org.plentysoftware.sync.PlentySync.register(this, BudgetPhoneSync)
        // Settings > Recycle bin: put back
        PlentyBin.restorers[BIN_TXN] = { c, e ->
            try {
                BudgetStore.get(c).txns.put(kotlinx.serialization.json.Json { ignoreUnknownKeys = true }.decodeFromString(Txn.serializer(), e.data))
                true
            } catch (_: Exception) {
                false
            }
        }
        PlentyBin.restorers[BIN_BILL] = { c, e ->
            try {
                BudgetStore.get(c).recurring.put(kotlinx.serialization.json.Json { ignoreUnknownKeys = true }.decodeFromString(Recurring.serializer(), e.data))
                true
            } catch (_: Exception) {
                false
            }
        }
        PlentyBin.restorers[BIN_GOAL] = { c, e ->
            try {
                BudgetStore.get(c).goals.put(kotlinx.serialization.json.Json { ignoreUnknownKeys = true }.decodeFromString(Goal.serializer(), e.data))
                true
            } catch (_: Exception) {
                false
            }
        }
        // Plenty Connect: background sync at the phone's interval, and soon after a change here
        org.plentysoftware.connect.ConnectSync.register(this) { c, force, done -> BudgetSync.maybeSync(c, force, done) }
        org.plentysoftware.connect.Connect.onLeft = { c -> BudgetSync.forget(c) }
        org.plentysoftware.welcome.PlentyWelcome.connectKinds = listOf(BudgetSync.BUDGET to getString(R.string.bd_sync_budget))
        val data = BudgetStore.get(this)
        val soon = { BudgetSync.changed(this); BudgetWidget.refresh(this) }
        listOf(data.accounts, data.categories, data.txns, data.plans, data.recurring, data.goals, data.receipts, data.tombs).forEach { it.addListener(soon) }
        // bills that came due while the app was closed
        try {
            BudgetStore.get(this).processRecurring(LocalDate.now())
        } catch (_: Exception) {
        }
    }

    /** Every setting Budget has, with its default, so a settings file or a new phone gets all of them. */
    private fun settingsFiles() {
        PlentySettingsFile.addFile(BudgetPrefs.FILE, defaults = mapOf(
            "tracking" to Tracking.BOTH,
            "period" to Rules.MONTH,
            "start_day" to 1,
            "anchor" to BudgetPrefs.DEFAULT_ANCHOR,
            "rollover" to true,
            "keep_photos" to true,
        ))
        PlentySettingsFile.phoneOnly(BudgetPrefs.FILE, "tab", "welcomed")
        org.plentysoftware.settings.PlentySettingsRules.appTextRules += mapOf(
            "tracking" to { v: String -> v in Tracking.ALL },
            "period" to { v: String -> v == Rules.MONTH || v == Rules.FORTNIGHT },
        )
    }

    companion object {
        const val BIN_TXN = "budget_txn"
        const val BIN_BILL = "budget_bill"
        const val BIN_GOAL = "budget_goal"
    }
}
