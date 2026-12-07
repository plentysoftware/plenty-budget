package org.plentysoftware.budget

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import java.time.LocalDate

class RepeatTest {
    private fun d(s: String) = LocalDate.parse(s)

    @Test fun weeksAndFortnights() {
        assertEquals(d("2026-12-13"), Repeat.after(d("2026-12-06"), Repeat.WEEKLY))
        assertEquals(d("2026-12-20"), Repeat.after(d("2026-12-06"), Repeat.FORTNIGHTLY))
    }

    @Test fun monthsKeepTheirDay() {
        assertEquals(d("2027-02-28"), Repeat.after(d("2027-01-31"), Repeat.MONTHLY, 31))
        assertEquals(d("2027-03-31"), Repeat.after(d("2027-02-28"), Repeat.MONTHLY, 31))
        assertEquals(d("2028-02-29"), Repeat.after(d("2028-01-31"), Repeat.MONTHLY, 31))
        // with no day kept, the day it was on
        assertEquals(d("2027-02-28"), Repeat.after(d("2027-01-31"), Repeat.MONTHLY))
        assertEquals(d("2027-01-12"), Repeat.after(d("2026-12-12"), Repeat.MONTHLY, 12))
    }

    @Test fun quartersAndYears() {
        assertEquals(d("2027-03-15"), Repeat.after(d("2026-12-15"), Repeat.QUARTERLY, 15))
        assertEquals(d("2027-12-15"), Repeat.after(d("2026-12-15"), Repeat.YEARLY, 15))
        assertEquals(d("2027-02-28"), Repeat.after(d("2026-02-28"), Repeat.YEARLY, 29))
        assertEquals(d("2028-02-29"), Repeat.after(d("2027-02-28"), Repeat.YEARLY, 29))
    }

    @Test fun anythingUnknownIsMonthly() {
        assertEquals(d("2027-01-06"), Repeat.after(d("2026-12-06"), "sometimes"))
        assertFalse(Repeat.isValid("sometimes"))
        assertTrue(Repeat.isValid(Repeat.YEARLY))
    }

    @Test fun listsOccurrences() {
        val l = Repeat.between(d("2026-12-04"), Repeat.FORTNIGHTLY, 0, d("2026-12-01"), d("2027-01-31"))
        assertEquals(listOf(d("2026-12-04"), d("2026-12-18"), d("2027-01-01"), d("2027-01-15"), d("2027-01-29")), l)
    }

    @Test fun occurrencesBeforeTheWindowAreSkipped() {
        val l = Repeat.between(d("2026-10-01"), Repeat.MONTHLY, 1, d("2026-12-01"), d("2026-12-31"))
        assertEquals(listOf(d("2026-12-01")), l)
    }

    @Test fun nothingBeforeItStarts() {
        assertEquals(emptyList<LocalDate>(), Repeat.between(d("2027-06-01"), Repeat.MONTHLY, 1, d("2026-12-01"), d("2026-12-31")))
    }

    @Test fun neverRunsAway() {
        val l = Repeat.between(d("1990-01-01"), Repeat.WEEKLY, 0, d("1990-01-01"), d("2100-01-01"), max = 50)
        assertEquals(50, l.size)
    }
}
