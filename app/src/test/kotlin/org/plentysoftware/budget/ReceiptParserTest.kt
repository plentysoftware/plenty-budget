package org.plentysoftware.budget

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test
import java.time.LocalDate

class ReceiptParserTest {
    private val today = LocalDate.of(2026, 12, 7)

    private val sample = """
        WOOLWORTHS TOWNSVILLE
        ABN 88 000 014 675
        Tax Invoice
        07/12/2026 10:41
        MILK 2L                 3.40
        BREAD WHITE             2.80
        1234567 CHEESE BLOCK    7.50
        Member Discount        -1.00
        APPLES                  4.20 T
        SUBTOTAL               16.90
        GST                     0.00
        TOTAL                  16.90
        VISA                   16.90
        CHANGE                  0.00
    """.trimIndent()

    @Test fun readsShopDateAndTotal() {
        val p = ReceiptParser.parse(sample, today)
        assertEquals("Woolworths Townsville", p.shop)
        assertEquals(LocalDate.of(2026, 12, 7), p.date)
        assertEquals(1690L, p.total)
    }

    @Test fun readsItemsAndTakesDiscountOffTheItemAbove() {
        val p = ReceiptParser.parse(sample, today)
        assertEquals(listOf("Milk 2l", "Bread White", "Cheese Block", "Apples"), p.items.map { it.name })
        assertEquals(listOf(340L, 280L, 650L, 420L), p.items.map { it.cents })
        assertEquals(1690L, p.itemsTotal)
    }

    @Test fun datesInOtherShapes() {
        assertEquals(LocalDate.of(2026, 3, 5), ReceiptParser.date(listOf("5 Mar 2026"), today))
        assertEquals(LocalDate.of(2026, 3, 5), ReceiptParser.date(listOf("05-03-26"), today))
        assertEquals(LocalDate.of(2026, 3, 5), ReceiptParser.date(listOf("2026-03-05 14:00"), today))
    }

    @Test fun futureAndImpossibleDatesAreLeftOut() {
        assertNull(ReceiptParser.date(listOf("31/02/2026"), today))
        assertNull(ReceiptParser.date(listOf("01/01/2030"), today))
    }

    @Test fun pricesAreWholeCents() {
        assertEquals(1250L, ReceiptParser.priceOf("COFFEE \$12.50"))
        assertEquals(-150L, ReceiptParser.priceOf("DISCOUNT 1.50-"))
        assertEquals(-150L, ReceiptParser.priceOf("DISCOUNT -1.50"))
        assertNull(ReceiptParser.priceOf("THANK YOU"))
    }

    @Test fun noPriceMeansNoItems() {
        val p = ReceiptParser.parse("Hello\nThank you for shopping", today)
        assertEquals(0, p.items.size)
        assertNull(p.total)
    }
}
