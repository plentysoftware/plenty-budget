package org.plentysoftware.budget

import java.time.LocalDate
import java.util.Locale

/**
 * Turns the text read off a till receipt into a shop, a date, a total and a list of items. Pure and tested: it never
 * touches the camera or the phone. Prices are whole cents. What it can't be sure of it leaves out (null), so the
 * Check receipt screen asks instead of guessing.
 */
object ReceiptParser {
    class Line(val name: String, val cents: Long)
    class Parsed(val shop: String, val date: LocalDate?, val total: Long?, val items: List<Line>) {
        val itemsTotal: Long get() = items.sumOf { it.cents }
    }

    private val price = Regex("""(-)?\s*\$?\s*(\d{1,5})[.,](\d{2})\s*(-)?\s*[A-Za-z]{0,2}\s*$""")
    private val skip = Regex(
        """(?i)\b(sub\s*-?\s*total|total|gst|tax|change|cash|visa|master\s*card|mastercard|eftpos|card|tender|rounding|round|balance|amount|due|paid|savings|saved|points|rewards|member|payment|surcharge|tip)\b"""
    )
    private val totalWord = Regex("""(?i)\b(grand\s+total|total\s+due|total|amount\s+due|balance\s+due|total\s+payable|amount\s+payable)\b""")
    private val notTotal = Regex("""(?i)\b(sub\s*-?\s*total|gst|tax|savings|saved|items|points|discount)\b""")
    private val discount = Regex("""(?i)\b(discount|special|saving|savings|off|coupon|promo|redeem)\b""")
    private val headerSkip = Regex("""(?i)(tax\s*invoice|invoice|receipt|abn|a\.b\.n|store\s*(no|number)|phone|tel|www\.|http|thank|welcome|open|trading|\bpos\b|till|cashier|operator)""")

    private val months = listOf("jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec")

    fun parse(text: String, today: LocalDate = LocalDate.now()): Parsed {
        val lines = text.lines().map { it.replace(Regex("""\s+"""), " ").trim() }.filter { it.isNotEmpty() }
        return Parsed(shop(lines), date(lines, today), total(lines), items(lines))
    }

    private fun shop(lines: List<String>): String {
        for (l in lines.take(6)) {
            val letters = l.count { it.isLetter() }
            if (letters < 3 || headerSkip.containsMatchIn(l) || price.containsMatchIn(l)) continue
            if (l.count { it.isDigit() } > letters) continue
            return tidy(l.take(40))
        }
        return ""
    }

    fun tidy(s: String): String {
        val t = s.trim(' ', '-', '*', '.', ':', '#')
        val letters = t.filter { it.isLetter() }
        if (letters.isNotEmpty() && letters.all { it.isUpperCase() }) {
            return t.lowercase(Locale.ROOT).split(' ').joinToString(" ") { w -> w.replaceFirstChar { it.uppercase() } }
        }
        return t
    }

    fun date(lines: List<String>, today: LocalDate): LocalDate? {
        val numeric = Regex("""\b(\d{1,2})[/\-.](\d{1,2})[/\-.](\d{4}|\d{2})\b""")
        val iso = Regex("""\b(\d{4})-(\d{2})-(\d{2})\b""")
        val named = Regex("""(?i)\b(\d{1,2})\s*(jan|feb|mar|apr|may|jun|jul|aug|sep|oct|nov|dec)[a-z]*\.?,?\s*(\d{4}|\d{2})\b""")
        fun ok(y: Int, m: Int, d: Int): LocalDate? = try {
            val year = if (y < 100) 2000 + y else y
            LocalDate.of(year, m, d).takeIf { !it.isAfter(today.plusDays(1)) && it.year >= 2000 }
        } catch (_: Exception) {
            null
        }
        for (l in lines) {
            iso.find(l)?.let { m -> ok(m.groupValues[1].toInt(), m.groupValues[2].toInt(), m.groupValues[3].toInt())?.let { return it } }
            named.find(l)?.let { m ->
                val mon = months.indexOf(m.groupValues[2].lowercase(Locale.ROOT)) + 1
                ok(m.groupValues[3].toInt(), mon, m.groupValues[1].toInt())?.let { return it }
            }
            numeric.find(l)?.let { m -> ok(m.groupValues[3].toInt(), m.groupValues[2].toInt(), m.groupValues[1].toInt())?.let { return it } }
        }
        return null
    }

    /** The cents at the end of a line, negative when it has a minus before or after it; null when the line has no price. */
    fun priceOf(line: String): Long? {
        val m = price.find(line) ?: return null
        val v = m.groupValues[2].toLong() * 100 + m.groupValues[3].toLong()
        return if (m.groupValues[1].isNotEmpty() || m.groupValues[4].isNotEmpty()) -v else v
    }

    private fun nameOf(line: String): String {
        val m = price.find(line) ?: return line
        return line.substring(0, m.range.first)
    }

    private fun total(lines: List<String>): Long? {
        val found = lines.filter { totalWord.containsMatchIn(it) && !notTotal.containsMatchIn(it) }.mapNotNull { priceOf(it) }.filter { it > 0 }
        return found.maxOrNull()
    }

    private fun items(lines: List<String>): List<Line> {
        val out = ArrayList<Line>()
        for (l in lines) {
            val cents = priceOf(l) ?: continue
            val raw = nameOf(l)
            if (skip.containsMatchIn(l) && !discount.containsMatchIn(l)) continue
            val name = raw.replace(Regex("""^\s*\d{4,}\s+"""), "").replace(Regex("""^\s*\d+\s*[xX@]\s*\$?[\d.,]*\s*"""), "").trim(' ', '-', '*', '.', ':', '$')
            if (name.count { it.isLetter() } < 2) continue
            if (cents < 0) {
                // a discount takes money off the item above it
                if (out.isNotEmpty() && out.last().cents + cents > 0) out[out.size - 1] = Line(out.last().name, out.last().cents + cents)
                continue
            }
            if (cents == 0L) continue
            if (discount.containsMatchIn(name) && out.isNotEmpty()) continue
            out.add(Line(tidy(name.take(60)), cents))
        }
        return out
    }
}
