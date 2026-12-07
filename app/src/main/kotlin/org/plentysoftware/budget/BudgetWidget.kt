package org.plentysoftware.budget

import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.widget.RemoteViews
import java.time.LocalDate

/** A home-screen widget: what is left to spend this period. It reads only this phone's own data. */
class BudgetWidget : AppWidgetProvider() {
    override fun onUpdate(context: Context, manager: AppWidgetManager, ids: IntArray) {
        ids.forEach { manager.updateAppWidget(it, views(context)) }
    }

    companion object {
        /** Draws every widget again (after a change in the app). Safe to call any time. */
        fun refresh(context: Context) {
            try {
                val manager = AppWidgetManager.getInstance(context)
                val ids = manager.getAppWidgetIds(ComponentName(context, BudgetWidget::class.java))
                if (ids.isNotEmpty()) ids.forEach { manager.updateAppWidget(it, views(context)) }
            } catch (_: Exception) {
            }
        }

        private fun views(context: Context): RemoteViews {
            val v = RemoteViews(context.packageName, R.layout.budget_widget)
            try {
                val data = BudgetStore.get(context)
                val prefs = BudgetPrefs(context)
                val rules = prefs.rules()
                val today = LocalDate.now()
                val accounts = data.activeAccounts()
                if (accounts.isEmpty()) {
                    v.setTextViewText(R.id.widget_amount, "—")
                    v.setTextViewText(R.id.widget_sub, context.getString(R.string.bd_widget_open))
                } else {
                    val period = rules.of(today)
                    val sheet = Ledger.sheet(period, rules, accounts, data.plans.all(), data.txns.all(), prefs.tracking, prefs.rollover, data.categories.all().associate { it.id to it.order })
                    val left = Ledger.leftToSpend(sheet, today)
                    v.setTextViewText(R.id.widget_amount, Fmt.money(context, left.left))
                    v.setTextViewText(R.id.widget_sub, if (left.left > 0) context.getString(R.string.bd_widget_per_day, Fmt.money(context, left.perDay)) else context.getString(R.string.bd_widget_none_left))
                }
            } catch (_: Exception) {
                v.setTextViewText(R.id.widget_amount, "—")
            }
            val open = PendingIntent.getActivity(context, 0, Intent(context, MainActivity::class.java), PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE)
            v.setOnClickPendingIntent(R.id.widget_root, open)
            return v
        }
    }
}
