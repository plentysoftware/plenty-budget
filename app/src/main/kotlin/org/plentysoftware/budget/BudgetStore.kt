package org.plentysoftware.budget

import android.content.Context
import java.io.File
import java.text.DecimalFormatSymbols
import java.util.Locale
import org.plentysoftware.theme.PlentyRegion

/** The one [Data] for the app, in its private folder. */
object BudgetStore {
    @Volatile private var data: Data? = null

    fun get(context: Context): Data = data ?: synchronized(this) {
        data ?: Data(File(context.applicationContext.filesDir, "budget")).also { data = it }
    }
}

/** Amounts as the person's region writes them (the currency from Settings > Format). */
object Fmt {
    private fun symbol(c: Context): String = try {
        PlentyRegion.currency(c).getSymbol(Locale.getDefault())
    } catch (_: Exception) {
        "$"
    }

    private fun marks(): Pair<Char, Char> {
        val s = DecimalFormatSymbols.getInstance(Locale.getDefault())
        return s.decimalSeparator to s.groupingSeparator.let { if (it.isWhitespace() || it == ' ' || it == ' ') ',' else it }
    }

    fun money(c: Context, cents: Long, plus: Boolean = false): String {
        val (d, t) = marks()
        return Money.format(cents, symbol(c), d, t, plus)
    }

    fun whole(c: Context, cents: Long): String = Money.whole(cents, symbol(c), marks().second)

    /** A column figure: no symbol. */
    fun plain(cents: Long): String {
        val (d, t) = marks()
        return Money.plain(cents, d, t)
    }

    /** Typed text to cents, reading the region's marks first and the other mark when that is unambiguous. */
    fun parse(text: String): Long? {
        val (d, t) = marks()
        return Money.parse(text, d, t)
    }

    fun box(cents: Long): String = Money.forBox(cents, marks().first)
}
