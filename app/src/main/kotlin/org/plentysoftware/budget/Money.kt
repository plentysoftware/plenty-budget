package org.plentysoftware.budget

/** Money in whole cents: reading what someone typed, and writing it back the way their region does. */
object Money {
    /** The most a single amount can be: 999,999,999.99. */
    const val MAX = 99_999_999_999L

    /**
     * What someone typed as cents, or null when it isn't an amount. Takes "12", "12.5", "12,50", "$1,284.60", "-80" and
     * "1.284,60" by the region's [decimal] and [thousands] marks; more than two decimals is refused (never rounded
     * quietly). Never negative unless [allowNegative].
     */
    fun parse(text: String, decimal: Char = '.', thousands: Char = ',', allowNegative: Boolean = false): Long? {
        var s = text.trim().replace('−', '-')
        if (s.isEmpty()) return null
        var negative = false
        if (s.startsWith("-") || s.startsWith("(") && s.endsWith(")")) {
            negative = true
            s = s.removePrefix("-").removePrefix("(").removeSuffix(")")
        }
        if (s.endsWith("-")) { negative = true; s = s.removeSuffix("-") }
        s = s.filter { it.isDigit() || it == '.' || it == ',' }
        if (s.isEmpty() || s.none { it.isDigit() }) return null
        val lastDot = s.lastIndexOf('.')
        val lastComma = s.lastIndexOf(',')
        val last = maxOf(lastDot, lastComma)
        var whole = s
        var frac = ""
        if (last >= 0) {
            val mark = s[last]
            val after = s.length - last - 1
            val isDecimal = when {
                after == 0 -> true // "12." is 12
                mark == decimal -> true
                mark == thousands -> after != 3 && after in 1..2
                else -> after in 1..2
            }
            if (isDecimal) {
                whole = s.substring(0, last)
                frac = s.substring(last + 1)
                // a second mark of the same kind before it can't be a decimal ("1.2.50")
                if (whole.count { it == mark } > 0) return null
            }
        }
        whole = whole.filter { it.isDigit() }
        if (frac.length > 2 || !frac.all { it.isDigit() }) return null
        if (whole.length > 12) return null
        val w = if (whole.isEmpty()) 0L else whole.toLong()
        val f = when (frac.length) { 0 -> 0L; 1 -> frac.toLong() * 10; else -> frac.toLong() }
        val cents = w * 100 + f
        if (cents > MAX) return null
        if (negative && !allowNegative) return null
        return if (negative) -cents else cents
    }

    /** "1,284.60" (no symbol): for the budget sheet's columns and for typing into a box. */
    fun plain(cents: Long, decimal: Char = '.', thousands: Char = ',', grouping: Boolean = true): String {
        val neg = cents < 0
        val abs = if (cents == Long.MIN_VALUE) Long.MAX_VALUE else Math.abs(cents)
        val whole = (abs / 100).toString()
        val grouped = if (grouping) whole.reversed().chunked(3).joinToString(thousands.toString()).reversed() else whole
        val f = (abs % 100).toString().padStart(2, '0')
        return (if (neg) "−" else "") + grouped + decimal + f
    }

    /** "$1,284.60", "−$80.00" (with [symbol] "$"); [plus] puts a + on money in. */
    fun format(cents: Long, symbol: String = "$", decimal: Char = '.', thousands: Char = ',', plus: Boolean = false, symbolAfter: Boolean = false): String {
        val body = plain(Math.abs(cents), decimal, thousands)
        val withSymbol = if (symbolAfter) "$body $symbol" else "$symbol$body"
        return when {
            cents < 0 -> "−$withSymbol"
            plus && cents > 0 -> "+$withSymbol"
            else -> withSymbol
        }
    }

    /** Without cents when it's a whole number of dollars ("$3,400"), as the Insights totals show it. */
    fun whole(cents: Long, symbol: String = "$", thousands: Char = ','): String {
        val abs = Math.abs(cents)
        val d = ((abs + 50) / 100).toString().reversed().chunked(3).joinToString(thousands.toString()).reversed()
        return (if (cents < 0) "−" else "") + symbol + d
    }

    /** What to put in a text box for an amount: 12.5 as "12.50", nothing for zero. */
    fun forBox(cents: Long, decimal: Char = '.'): String = if (cents == 0L) "" else plain(cents, decimal, ',', grouping = false)

    /** Splits [total] cents over [parts] as evenly as whole cents allow (the extra cents go to the first ones). */
    fun split(total: Long, parts: Int): List<Long> {
        if (parts <= 0) return emptyList()
        val base = total / parts
        var extra = (total - base * parts).toInt()
        return List(parts) { base + if (extra-- > 0) 1 else 0 }
    }
}
