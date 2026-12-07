package org.plentysoftware.budget

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class MoneyTest {
    @Test fun parsesPlainAmounts() {
        assertEquals(1200L, Money.parse("12"))
        assertEquals(1250L, Money.parse("12.5"))
        assertEquals(1250L, Money.parse("12.50"))
        assertEquals(5L, Money.parse("0.05"))
        assertEquals(5L, Money.parse(".05"))
        assertEquals(1200L, Money.parse("12."))
        assertEquals(0L, Money.parse("0"))
    }

    @Test fun parsesSymbolsAndGroups() {
        assertEquals(128460L, Money.parse("$1,284.60"))
        assertEquals(128460L, Money.parse(" \$ 1 284.60 "))
        assertEquals(100000000L, Money.parse("1,000,000"))
    }

    @Test fun commaDecimalRegions() {
        assertEquals(128460L, Money.parse("1.284,60", decimal = ',', thousands = '.'))
        assertEquals(1250L, Money.parse("12,5", decimal = ',', thousands = '.'))
        assertEquals(123400L, Money.parse("1.234", decimal = ',', thousands = '.'))
    }

    @Test fun otherMarkIsUnderstoodWhenUnambiguous() {
        // an Australian typing a comma decimal
        assertEquals(1250L, Money.parse("12,50"))
        // three digits after a comma in a region that groups with commas: thousands
        assertEquals(123400L, Money.parse("1,234"))
    }

    @Test fun refusesWhatIsNotMoney() {
        assertNull(Money.parse(""))
        assertNull(Money.parse("abc"))
        assertNull(Money.parse("."))
        assertNull(Money.parse("12.345"))
        assertNull(Money.parse("1.2.50"))
        assertNull(Money.parse("-5"))
        assertNull(Money.parse("1000000000000"))
    }

    @Test fun negativeWhenAllowed() {
        assertEquals(-8000L, Money.parse("-80", allowNegative = true))
        assertEquals(-8000L, Money.parse("(80.00)", allowNegative = true))
        assertEquals(-8000L, Money.parse("80.00-", allowNegative = true))
        assertEquals(-8000L, Money.parse("−80", allowNegative = true))
    }

    @Test fun largestAmount() {
        assertEquals(Money.MAX, Money.parse("999,999,999.99"))
        assertNull(Money.parse("1,000,000,000.00"))
    }

    @Test fun formats() {
        assertEquals("1,284.60", Money.plain(128460))
        assertEquals("0.05", Money.plain(5))
        assertEquals("−80.00", Money.plain(-8000))
        assertEquals("1.284,60", Money.plain(128460, ',', '.'))
        assertEquals("$1,284.60", Money.format(128460))
        assertEquals("−$80.00", Money.format(-8000))
        assertEquals("+$1,700.00", Money.format(170000, plus = true))
        assertEquals("$0.00", Money.format(0, plus = true))
        assertEquals("10.00 kr", Money.format(1000, "kr", symbolAfter = true))
    }

    @Test fun wholeDollars() {
        assertEquals("$3,400", Money.whole(340000))
        assertEquals("$1,426", Money.whole(142600))
        assertEquals("$1,427", Money.whole(142650))
        assertEquals("−$5", Money.whole(-500))
    }

    @Test fun boxText() {
        assertEquals("", Money.forBox(0))
        assertEquals("12.50", Money.forBox(1250))
        assertEquals("1284.60", Money.forBox(128460))
        assertEquals("12,50", Money.forBox(1250, ','))
    }

    @Test fun roundTrips() {
        for (c in listOf(0L, 1L, 99L, 100L, 12345L, 99999999999L)) {
            assertEquals(c, Money.parse(Money.plain(c)))
            assertEquals(c, Money.parse(Money.plain(c, ',', '.'), ',', '.'))
        }
    }

    @Test fun splitsWithoutLosingACent() {
        assertEquals(listOf(34L, 33L, 33L), Money.split(100, 3))
        assertEquals(100L, Money.split(100, 3).sum())
        assertEquals(listOf(5000L, 5000L), Money.split(10000, 2))
        assertEquals(emptyList<Long>(), Money.split(100, 0))
    }
}
