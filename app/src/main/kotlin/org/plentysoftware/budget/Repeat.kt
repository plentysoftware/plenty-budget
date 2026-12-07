package org.plentysoftware.budget

import java.time.LocalDate
import java.time.temporal.ChronoUnit

/** How often a bill, pay or transfer comes. */
object Repeat {
    const val WEEKLY = "weekly"
    const val FORTNIGHTLY = "fortnightly"
    const val MONTHLY = "monthly"
    const val QUARTERLY = "quarterly"
    const val YEARLY = "yearly"
    val ALL = listOf(WEEKLY, FORTNIGHTLY, MONTHLY, QUARTERLY, YEARLY)

    /**
     * The day after [from] this repeats on. [dayOfMonth] keeps monthly, quarterly and yearly ones on their day (a bill
     * on the 31st comes on the 28th in February and the 31st in March); 0 means [from]'s own day.
     */
    fun after(from: LocalDate, repeat: String, dayOfMonth: Int = 0): LocalDate = when (repeat) {
        WEEKLY -> from.plusWeeks(1)
        FORTNIGHTLY -> from.plusWeeks(2)
        QUARTERLY -> months(from, 3, dayOfMonth)
        YEARLY -> months(from, 12, dayOfMonth)
        else -> months(from, 1, dayOfMonth)
    }

    private fun months(from: LocalDate, n: Long, dayOfMonth: Int): LocalDate {
        val first = from.withDayOfMonth(1).plusMonths(n)
        val day = (if (dayOfMonth in 1..31) dayOfMonth else from.dayOfMonth).coerceAtMost(first.lengthOfMonth())
        return first.withDayOfMonth(day)
    }

    fun isValid(repeat: String) = repeat in ALL

    /** Every day it falls on from [from] to [to], both included, starting at [start] (when it's next due). Never more than [max]. */
    fun between(start: LocalDate, repeat: String, dayOfMonth: Int, from: LocalDate, to: LocalDate, max: Int = 500): List<LocalDate> {
        val out = ArrayList<LocalDate>()
        var d = start
        var guard = 0
        while (!d.isAfter(to) && guard++ < 5000 && out.size < max) {
            if (!d.isBefore(from)) out.add(d)
            val n = after(d, repeat, dayOfMonth)
            if (!n.isAfter(d)) break
            d = n
        }
        return out
    }

    /** Roughly how many days between two of them (for "every second Thursday"). */
    fun days(repeat: String) = when (repeat) {
        WEEKLY -> 7
        FORTNIGHTLY -> 14
        QUARTERLY -> 91
        YEARLY -> 365
        else -> 30
    }

    fun daysBetween(a: LocalDate, b: LocalDate) = ChronoUnit.DAYS.between(a, b)
}
