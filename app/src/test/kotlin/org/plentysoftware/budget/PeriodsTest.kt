package org.plentysoftware.budget

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import java.time.DayOfWeek
import java.time.LocalDate

class PeriodsTest {
    private fun d(s: String) = LocalDate.parse(s)

    @Test fun calendarMonth() {
        val r = Rules(Rules.MONTH, 1)
        val p = r.of(d("2026-12-06"))
        assertEquals(d("2026-12-01"), p.start)
        assertEquals(d("2026-12-31"), p.end)
        assertEquals(31, p.days)
        assertEquals("2026-12-01", p.key)
        assertTrue(d("2026-12-31") in p)
        assertFalse(d("2027-01-01") in p)
    }

    @Test fun monthStartingOnAnotherDay() {
        val r = Rules(Rules.MONTH, 15)
        val a = r.of(d("2026-12-20"))
        assertEquals(d("2026-12-15"), a.start)
        assertEquals(d("2027-01-14"), a.end)
        val b = r.of(d("2026-12-10"))
        assertEquals(d("2026-11-15"), b.start)
        assertEquals(d("2026-12-14"), b.end)
        // the day itself belongs to the new period
        assertEquals(d("2026-12-15"), r.of(d("2026-12-15")).start)
        assertEquals(d("2026-11-15"), r.of(d("2026-12-14")).start)
    }

    @Test fun startDayIsKeptSafe() {
        assertEquals(d("2026-12-28"), Rules(Rules.MONTH, 31).of(d("2026-12-30")).start)
        assertEquals(d("2026-12-01"), Rules(Rules.MONTH, 0).of(d("2026-12-30")).start)
    }

    @Test fun februaryEndsOnTheRightDay() {
        val p = Rules(Rules.MONTH, 1).of(d("2027-02-10"))
        assertEquals(d("2027-02-28"), p.end)
        assertEquals(28, p.days)
        val leap = Rules(Rules.MONTH, 1).of(d("2028-02-10"))
        assertEquals(d("2028-02-29"), leap.end)
    }

    @Test fun nextAndPreviousJoinUp() {
        val r = Rules(Rules.MONTH, 1)
        var p = r.of(d("2026-11-20"))
        repeat(14) {
            val n = r.next(p)
            assertEquals(p.end.plusDays(1), n.start)
            assertEquals(p, r.previous(n))
            p = n
        }
    }

    @Test fun fortnights() {
        val r = Rules(Rules.FORTNIGHT, anchor = d("2026-12-04")) // a Friday pay day
        val a = r.of(d("2026-12-06"))
        assertEquals(d("2026-12-04"), a.start)
        assertEquals(d("2026-12-17"), a.end)
        assertEquals(14, a.days)
        val b = r.of(d("2026-12-18"))
        assertEquals(d("2026-12-18"), b.start)
        // before the anchor works too
        val c = r.of(d("2026-12-03"))
        assertEquals(d("2026-11-20"), c.start)
        assertEquals(d("2026-12-03"), c.end)
        assertEquals(b, r.next(a))
        assertEquals(a, r.previous(b))
    }

    @Test fun daysLeftNeverNothing() {
        val p = Rules().of(d("2026-12-06"))
        assertEquals(25, p.daysAfter(d("2026-12-06")))
        assertEquals(1, p.daysAfter(d("2026-12-31")))
        assertEquals(1, p.daysAfter(d("2027-01-05")))
    }

    @Test fun byKey() {
        val r = Rules()
        assertEquals(d("2026-12-01"), r.byKey("2026-12-01")?.start)
        assertEquals(null, r.byKey("not a day"))
    }

    @Test fun ranges() {
        // a week starting on Monday
        val (a, b) = Ranges.of(Ranges.WEEK, d("2026-12-06"), DayOfWeek.MONDAY)
        assertEquals(d("2026-11-30"), a)
        assertEquals(d("2026-12-06"), b)
        // starting on Sunday
        val (c, e) = Ranges.of(Ranges.WEEK, d("2026-12-06"), DayOfWeek.SUNDAY)
        assertEquals(d("2026-12-06"), c)
        assertEquals(d("2026-12-12"), e)
        val (y1, y2) = Ranges.of(Ranges.YEAR, d("2028-06-01"))
        assertEquals(d("2028-01-01"), y1)
        assertEquals(d("2028-12-31"), y2)
        val (m1, m2) = Ranges.of(Ranges.MONTH, d("2026-12-20"), rules = Rules(Rules.MONTH, 15))
        assertEquals(d("2026-12-15"), m1)
        assertEquals(d("2027-01-14"), m2)
        // fortnightly budgets still show calendar months
        val (f1, f2) = Ranges.of(Ranges.MONTH, d("2026-12-20"), rules = Rules(Rules.FORTNIGHT))
        assertEquals(d("2026-12-01"), f1)
        assertEquals(d("2026-12-31"), f2)
    }

    @Test fun stepsBetweenRanges() {
        val (a, b) = Ranges.of(Ranges.WEEK, d("2026-12-06"))
        val (pa, pb) = Ranges.previous(Ranges.WEEK, a)
        assertEquals(a.minusDays(7), pa)
        assertEquals(a.minusDays(1), pb)
        val (na, nb) = Ranges.next(Ranges.WEEK, b)
        assertEquals(b.plusDays(1), na)
        assertEquals(b.plusDays(7), nb)
    }
}
