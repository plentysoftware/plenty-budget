package org.plentysoftware.budget

import java.time.DayOfWeek
import java.time.LocalDate
import java.time.temporal.ChronoUnit
import java.time.temporal.TemporalAdjusters

/** One budget period: a month (from [Rules.startDay]) or a fortnight. [end] is its last day. */
data class Period(val kind: String, val start: LocalDate, val end: LocalDate) {
    /** The key plan lines are filed under: the first day. */
    val key: String get() = start.toString()
    val days: Int get() = (ChronoUnit.DAYS.between(start, end) + 1).toInt()
    operator fun contains(d: LocalDate) = !d.isBefore(start) && !d.isAfter(end)
    /** Days left after [today] (never less than 1, so "a day" never divides by nothing). */
    fun daysAfter(today: LocalDate): Int = ChronoUnit.DAYS.between(today, end).toInt().coerceAtLeast(1)
}

/** How the budget is cut into periods (Settings > Budget). */
data class Rules(
    val kind: String = MONTH,
    /** Monthly: the day of the month a period starts, 1 to 28. */
    val startDay: Int = 1,
    /** Fortnightly: any day a fortnight started on. */
    val anchor: LocalDate = LocalDate.of(2026, 1, 1),
) {
    fun of(date: LocalDate): Period = if (kind == FORTNIGHT) {
        val n = Math.floorDiv(ChronoUnit.DAYS.between(anchor, date), 14L)
        val s = anchor.plusDays(n * 14)
        Period(FORTNIGHT, s, s.plusDays(13))
    } else {
        val day = startDay.coerceIn(1, 28)
        val first = if (date.dayOfMonth >= day) date.withDayOfMonth(day) else date.minusMonths(1).withDayOfMonth(day)
        Period(MONTH, first, first.plusMonths(1).minusDays(1))
    }

    fun next(p: Period): Period = of(p.end.plusDays(1))
    fun previous(p: Period): Period = of(p.start.minusDays(1))

    /** The period that starts on [key] (a plan line's period), or the one it falls in if the rules changed since. */
    fun byKey(key: String): Period? = try { of(LocalDate.parse(key)) } catch (_: Exception) { null }

    companion object {
        const val MONTH = "month"
        const val FORTNIGHT = "fortnight"
    }
}

/** The ranges Insights shows. */
object Ranges {
    const val WEEK = "week"
    const val MONTH = "month"
    const val YEAR = "year"
    val ALL = listOf(WEEK, MONTH, YEAR)

    /** [first] is the first day of the week (Monday to Sunday), from Format. */
    fun of(range: String, date: LocalDate, first: DayOfWeek = DayOfWeek.MONDAY, rules: Rules = Rules()): Pair<LocalDate, LocalDate> = when (range) {
        WEEK -> {
            val s = date.with(TemporalAdjusters.previousOrSame(first))
            s to s.plusDays(6)
        }
        YEAR -> date.withDayOfYear(1) to date.withDayOfYear(date.lengthOfYear())
        else -> {
            // the budget's own month when it starts on another day; the calendar month otherwise (fortnights too)
            val p = if (rules.kind == Rules.MONTH) rules.of(date) else Rules(Rules.MONTH, 1).of(date)
            p.start to p.end
        }
    }

    fun previous(range: String, from: LocalDate, rules: Rules = Rules(), first: DayOfWeek = DayOfWeek.MONDAY): Pair<LocalDate, LocalDate> =
        of(range, from.minusDays(1), first, rules)

    fun next(range: String, to: LocalDate, rules: Rules = Rules(), first: DayOfWeek = DayOfWeek.MONDAY): Pair<LocalDate, LocalDate> =
        of(range, to.plusDays(1), first, rules)
}
