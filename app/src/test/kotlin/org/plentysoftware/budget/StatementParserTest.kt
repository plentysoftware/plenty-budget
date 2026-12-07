package org.plentysoftware.budget

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test
import java.time.LocalDate

class StatementParserTest {
    @Test fun amounts() {
        assertEquals(123450L, StatementParser.cents("1,234.50"))
        assertEquals(-1250L, StatementParser.cents("-12.50"))
        assertEquals(-1250L, StatementParser.cents("(12.50)"))
        assertEquals(-1250L, StatementParser.cents("12.50-"))
        assertEquals(1250L, StatementParser.cents("12,50"))
        assertEquals(1200L, StatementParser.cents("\$12"))
        assertNull(StatementParser.cents("abc"))
        assertNull(StatementParser.cents(""))
    }

    @Test fun datesAreDayFirst() {
        assertEquals(LocalDate.of(2026, 3, 5), StatementParser.date("05/03/2026"))
        assertEquals(LocalDate.of(2026, 3, 5), StatementParser.date("5/3/26"))
        assertEquals(LocalDate.of(2026, 3, 5), StatementParser.date("2026-03-05"))
        assertEquals(LocalDate.of(2026, 3, 5), StatementParser.date("20260305120000"))
        assertEquals(LocalDate.of(2026, 3, 5), StatementParser.date("5 Mar 2026"))
        assertEquals(LocalDate.of(2026, 3, 5), StatementParser.date("5/3'26"))
        assertNull(StatementParser.date("31/02/2026"))
    }

    @Test fun csvWithOneAmountColumn() {
        val rows = StatementParser.csv("Date,Description,Amount\n05/03/2026,\"Shop, the\",-12.50\n06/03/2026,Pay,2000.00\nbad,row,1.00\n")
        assertEquals(2, rows.size)
        assertEquals(-1250L, rows[0].cents)
        assertEquals("Shop, the", rows[0].note)
        assertEquals(200000L, rows[1].cents)
    }

    @Test fun csvWithDebitAndCreditColumns() {
        val rows = StatementParser.csv("Date;Details;Debit;Credit\n05/03/2026;Coffee;4.50;\n06/03/2026;Refund;;10.00\n")
        assertEquals(listOf(-450L, 1000L), rows.map { it.cents })
    }

    @Test fun qifRecords() {
        val rows = StatementParser.qif("!Type:Bank\nD05/03/2026\nT-12.50\nPCoffee\n^\nD06/03/2026\nT100.00\nMGift\n^\n")
        assertEquals(listOf(-1250L, 10000L), rows.map { it.cents })
        assertEquals(listOf("Coffee", "Gift"), rows.map { it.note })
    }

    @Test fun ofxTransactions() {
        val rows = StatementParser.ofx("<STMTTRN><TRNTYPE>DEBIT<DTPOSTED>20260305<TRNAMT>-12.50<NAME>Coffee &amp; cake</STMTTRN><STMTTRN><DTPOSTED>20260306<TRNAMT>50.00<MEMO>Gift</STMTTRN>")
        assertEquals(listOf(-1250L, 5000L), rows.map { it.cents })
        assertEquals("Coffee & cake", rows[0].note)
    }

    @Test fun parseChoosesByNameOrContent() {
        assertEquals(1, StatementParser.parse("a.qif", "!Type:Bank\nD05/03/2026\nT-1.00\n^\n").size)
        assertEquals(1, StatementParser.parse("a.txt", "<STMTTRN><DTPOSTED>20260305<TRNAMT>-1.00</STMTTRN>").size)
    }
}
