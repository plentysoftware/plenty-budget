package org.plentysoftware.budget

import android.content.Context
import java.time.LocalDate

/** Budget's own settings. What is about this phone alone (the tab it was left on, whether it has been welcomed) is `phoneOnly`. */
class BudgetPrefs(context: Context) {
    private val p = context.applicationContext.getSharedPreferences(FILE, Context.MODE_PRIVATE)

    var tracking: String
        get() = p.getString("tracking", Tracking.BOTH)!!.takeIf { it in Tracking.ALL } ?: Tracking.BOTH
        set(v) = p.edit().putString("tracking", if (v in Tracking.ALL) v else Tracking.BOTH).apply()

    var periodKind: String
        get() = p.getString("period", Rules.MONTH)!!.takeIf { it == Rules.MONTH || it == Rules.FORTNIGHT } ?: Rules.MONTH
        set(v) = p.edit().putString("period", if (v == Rules.FORTNIGHT) v else Rules.MONTH).apply()

    var startDay: Int
        get() = p.getInt("start_day", 1).coerceIn(1, 28)
        set(v) = p.edit().putInt("start_day", v.coerceIn(1, 28)).apply()

    /** A day a fortnight started on, yyyy-MM-dd. */
    var anchor: String
        get() = p.getString("anchor", DEFAULT_ANCHOR)!!.let { s -> try { LocalDate.parse(s); s } catch (_: Exception) { DEFAULT_ANCHOR } }
        set(v) = p.edit().putString("anchor", try { LocalDate.parse(v).toString() } catch (_: Exception) { DEFAULT_ANCHOR }).apply()

    var rollover: Boolean
        get() = p.getBoolean("rollover", true)
        set(v) = p.edit().putBoolean("rollover", v).apply()

    /** Keep the photo of each receipt that is scanned (on this phone, in backups and on the server). A new scan only. */
    var keepPhotos: Boolean
        get() = p.getBoolean("keep_photos", true)
        set(v) = p.edit().putBoolean("keep_photos", v).apply()

    var welcomed: Boolean
        get() = p.getBoolean("welcomed", false)
        set(v) = p.edit().putBoolean("welcomed", v).apply()

    var savedTab: String?
        get() = p.getString("tab", null)
        set(v) = p.edit().putString("tab", v).apply()

    fun rules(): Rules = Rules(periodKind, startDay, try { LocalDate.parse(anchor) } catch (_: Exception) { LocalDate.of(2026, 1, 1) })

    companion object {
        const val FILE = "plenty_budget"
        const val DEFAULT_ANCHOR = "2026-01-01"
    }
}
