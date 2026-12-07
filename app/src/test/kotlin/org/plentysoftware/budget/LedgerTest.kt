package org.plentysoftware.budget

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import java.time.LocalDate

/** The sample figures in the Plenty Budget designs (December 2026) must come out of these sums. */
class LedgerTest {
    private fun d(s: String) = LocalDate.parse(s)
    private val bills = Account("bills", "Bills", 0, startCents = 0)
    private val spending = Account("spending", "Spending", 0, daily = true, order = 1)
    private val savings = Account("savings", "Savings", 0, saving = true, order = 2)
    private val lexi = Account("lexi", "Lexi", 0, order = 3)
    private val accounts = listOf(bills, spending, savings, lexi)
    private val rules = Rules()
    private val dec = rules.of(d("2026-12-06"))

    private fun exp(account: String, cat: String, cents: Long, date: String = "2026-12-03", group: String = "") =
        Txn(type = Txn.EXPENSE, cents = cents, account = account, category = cat, date = date, group = group)

    private val txns = listOf(
        // Bills paid this month: 419.10
        exp("bills", "electricity", 28410, "2026-12-02"), exp("bills", "internet", 13500, "2026-12-04"),
        // Spending: 967.90 = groceries 512.40 + petrol 196.30 + eating out 171.20 + day to day 88.00
        exp("spending", "groceries", 51240), exp("spending", "petrol", 19630), exp("spending", "eating", 17120), exp("spending", "daytoday", 8800),
        // Lexi: 39.00
        exp("lexi", "lexifood", 3900),
        Txn(type = Txn.INCOME, cents = 170000, account = "spending", category = "pay", date = "2026-11-21"),
        Txn(type = Txn.INCOME, cents = 170000, account = "spending", category = "pay", date = "2026-12-05"),
        Txn(type = Txn.TRANSFER, cents = 30000, account = "spending", toAccount = "savings", date = "2026-12-05"),
        Txn(type = Txn.TRANSFER, cents = 30000, account = "spending", toAccount = "savings", date = "2026-12-01"),
    )

    private fun plan(account: String, cat: String, cents: Long, period: String = dec.key, typed: Long? = null) =
        Plan(period = period, account = account, category = cat, cents = cents, typedSpent = typed)

    private val plans = listOf(
        plan("bills", "electricity", 30000), plan("bills", "gas", 8000), plan("bills", "internet", 13500), plan("bills", "car", 35000),
        plan("spending", "groceries", 80000), plan("spending", "petrol", 28000), plan("spending", "eating", 15000), plan("spending", "daytoday", 20000),
        plan("lexi", "lexifood", 12000), plan("lexi", "vet", 10000),
        plan("savings", Category.PUT_ASIDE, 60000),
        plan("", "pay", 340000),
    )

    @Test fun balancesFollowMoney() {
        val a = Account("a", "A", 0, startCents = 10000)
        val t = listOf(
            Txn(type = Txn.INCOME, cents = 5000, account = "a", date = "2026-12-01"),
            Txn(type = Txn.EXPENSE, cents = 1250, account = "a", date = "2026-12-02"),
            Txn(type = Txn.TRANSFER, cents = 2000, account = "a", toAccount = "b", date = "2026-12-03"),
            Txn(type = Txn.TRANSFER, cents = 700, account = "b", toAccount = "a", date = "2026-12-04"),
        )
        assertEquals(10000 + 5000 - 1250 - 2000 + 700L, Ledger.balance(a, t))
        // a later transaction isn't in the balance now
        assertEquals(10000 + 5000 - 1250L, Ledger.balance(a, t, upTo = d("2026-12-02")))
        // a transfer is money in for one account and money out for the other, and nothing is lost
        val b = Account("b", "B", 0)
        assertEquals(0L, Ledger.balance(a, t.filter { it.type == Txn.TRANSFER }) + Ledger.balance(b, t.filter { it.type == Txn.TRANSFER }) - a.startCents)
    }

    @Test fun spentIsExpensesOnly() {
        assertEquals(96790L, Ledger.spentAll(txns, "spending", dec.start, dec.end))
        assertEquals(41910L, Ledger.spentAll(txns, "bills", dec.start, dec.end))
        assertEquals(51240L, Ledger.spent(txns, "spending", "groceries", dec.start, dec.end))
        // outside the period
        assertEquals(0L, Ledger.spent(txns, "spending", "groceries", d("2026-11-01"), d("2026-11-30")))
    }

    @Test fun incomeAndPutAside() {
        assertEquals(170000L, Ledger.income(txns, dec.start, dec.end))
        assertEquals(60000L, Ledger.putAside(txns, "savings", dec.start, dec.end))
        // taking money out of savings counts against it
        val withdraw = txns + Txn(type = Txn.TRANSFER, cents = 10000, account = "savings", toAccount = "spending", date = "2026-12-05")
        assertEquals(50000L, Ledger.putAside(withdraw, "savings", dec.start, dec.end))
    }

    @Test fun sheetMatchesTheDesign() {
        val s = Ledger.sheet(dec, rules, accounts, plans, txns, Tracking.BOTH, rollover = false)
        val byName = s.groups.associateBy { it.account.id }
        assertEquals(86500L, byName.getValue("bills").plan)
        assertEquals(41910L, byName.getValue("bills").spent)
        assertEquals(44590L, byName.getValue("bills").left)
        assertEquals(143000L, byName.getValue("spending").plan)
        assertEquals(96790L, byName.getValue("spending").spent)
        assertEquals(46210L, byName.getValue("spending").left)
        assertEquals(22000L, byName.getValue("lexi").plan)
        assertEquals(3900L, byName.getValue("lexi").spent)
        assertEquals(18100L, byName.getValue("lexi").left)
        assertEquals(60000L, byName.getValue("savings").plan)
        assertEquals(60000L, byName.getValue("savings").spent)
        // the totals row
        assertEquals(311500L, s.planned)
        assertEquals(202600L, s.spent)
        assertEquals(108900L, s.left)
        // money in is what's planned as coming in
        assertEquals(340000L, s.moneyIn)
        assertEquals(28500L, s.stillToPlan)
    }

    @Test fun overspendingIsNegative() {
        val s = Ledger.sheet(dec, rules, accounts, plans, txns, Tracking.BOTH, rollover = false)
        val eating = s.groups.first { it.account.id == "spending" }.rows.first { it.category == "eating" }
        assertEquals(15000L, eating.plan)
        assertEquals(17120L, eating.spent)
        assertEquals(-2120L, eating.left)
    }

    @Test fun leftToSpendMatchesTheDesign() {
        val s = Ledger.sheet(dec, rules, accounts, plans, txns, Tracking.BOTH, rollover = false)
        val l = Ledger.leftToSpend(s, d("2026-12-06"))
        assertEquals(46210L, l.left)
        assertEquals(143000L, l.plan)
        assertEquals(96790L, l.spent)
        // $18.48 a day: 25 days after the 6th, never rounded up
        assertEquals(1848L, l.perDay)
    }

    @Test fun leftToSpendWhenOverspent() {
        val over = txns + exp("spending", "groceries", 60000)
        val s = Ledger.sheet(dec, rules, accounts, plans, over, Tracking.BOTH, rollover = false)
        val l = Ledger.leftToSpend(s, d("2026-12-06"))
        assertEquals(-13790L, l.left)
        assertEquals(0L, l.perDay)
    }

    @Test fun leftToSpendWithNoAccountMarked() {
        val none = accounts.map { it.copy(daily = false) }
        val s = Ledger.sheet(dec, rules, none, plans, txns, Tracking.BOTH, rollover = false)
        val l = Ledger.leftToSpend(s, d("2026-12-06"))
        // every account that isn't saving: bills, spending, lexi
        assertEquals(86500L + 143000 + 22000, l.plan)
        assertEquals(41910L + 96790 + 3900, l.spent)
    }

    @Test fun spendingNobodyPlannedStillShows() {
        val more = txns + exp("spending", "fun", 2500)
        val s = Ledger.sheet(dec, rules, accounts, plans, more, Tracking.BOTH, rollover = false)
        val row = s.groups.first { it.account.id == "spending" }.rows.last()
        assertEquals(Ledger.NOT_PLANNED, row.category)
        assertEquals(2500L, row.spent)
        assertEquals(-2500L, row.left)
        assertEquals(99290L, s.groups.first { it.account.id == "spending" }.spent)
    }

    @Test fun sheetOnlyUsesTypedAmounts() {
        val typed = plans.map { if (it.account == "spending" && it.category == "groceries") it.copy(typedSpent = 30000) else it }
        // sheet only: typed wins, nothing is added from what's logged
        val s = Ledger.sheet(dec, rules, accounts, typed, txns, Tracking.SHEET, rollover = false)
        val g = s.groups.first { it.account.id == "spending" }.rows.first { it.category == "groceries" }
        assertEquals(30000L, g.spent)
        assertTrue(g.typed)
        // every dollar ignores typed amounts
        val d1 = Ledger.sheet(dec, rules, accounts, typed, txns, Tracking.DOLLAR, rollover = false)
        val g1 = d1.groups.first { it.account.id == "spending" }.rows.first { it.category == "groceries" }
        assertEquals(51240L, g1.spent)
        assertFalse(g1.typed)
        // both: what's typed corrects what's logged
        val b = Ledger.sheet(dec, rules, accounts, typed, txns, Tracking.BOTH, rollover = false)
        assertEquals(30000L, b.groups.first { it.account.id == "spending" }.rows.first { it.category == "groceries" }.spent)
    }

    @Test fun sheetOnlyHasNoUnplannedRow() {
        val more = txns + exp("spending", "fun", 2500)
        val s = Ledger.sheet(dec, rules, accounts, plans, more, Tracking.SHEET, rollover = false)
        assertTrue(s.groups.first { it.account.id == "spending" }.rows.none { it.category == Ledger.NOT_PLANNED })
    }

    @Test fun rolloverBringsSurplusIn() {
        val nov = rules.previous(dec)
        val novPlans = listOf(plan("spending", "groceries", 80000, period = nov.key))
        val novTxns = listOf(exp("spending", "groceries", 65000, "2026-11-10"))
        val s = Ledger.sheet(dec, rules, accounts, plans + novPlans, txns + novTxns, Tracking.BOTH, rollover = true)
        val row = s.groups.first { it.account.id == "spending" }.rows.first { it.category == "groceries" }
        assertEquals(15000L, row.carry)
        assertEquals(80000L, row.plan)
        // 800 + 150 - 512.40
        assertEquals(80000 + 15000 - 51240L, row.left)
        // off: nothing carries
        val off = Ledger.sheet(dec, rules, accounts, plans + novPlans, txns + novTxns, Tracking.BOTH, rollover = false)
        assertEquals(0L, off.groups.first { it.account.id == "spending" }.rows.first { it.category == "groceries" }.carry)
    }

    @Test fun overspendingDoesNotCarry() {
        val nov = rules.previous(dec)
        val novPlans = listOf(plan("spending", "groceries", 80000, period = nov.key))
        val novTxns = listOf(exp("spending", "groceries", 95000, "2026-11-10"))
        val s = Ledger.sheet(dec, rules, accounts, plans + novPlans, txns + novTxns, Tracking.BOTH, rollover = true)
        assertEquals(0L, s.groups.first { it.account.id == "spending" }.rows.first { it.category == "groceries" }.carry)
    }

    @Test fun rolloverBuildsUpOverSeveralPeriods() {
        val p1 = rules.previous(rules.previous(dec))
        val p2 = rules.previous(dec)
        val earlier = listOf(plan("spending", "groceries", 80000, period = p1.key), plan("spending", "groceries", 80000, period = p2.key))
        val spent = listOf(exp("spending", "groceries", 70000, "2026-10-10"), exp("spending", "groceries", 75000, "2026-11-10"))
        // 100 left in the first month, then 100 + 800 - 750 = 150 in the second
        assertEquals(15000L, Ledger.carryInto(dec, rules, spending, "groceries", earlier, spent, Tracking.BOTH))
    }

    @Test fun rolloverIsPerLine() {
        val nov = rules.previous(dec)
        val novPlans = listOf(plan("spending", "groceries", 80000, period = nov.key))
        assertEquals(0L, Ledger.carryInto(dec, rules, spending, "petrol", novPlans, emptyList(), Tracking.BOTH))
        assertEquals(0L, Ledger.carryInto(dec, rules, lexi, "groceries", novPlans, emptyList(), Tracking.BOTH))
    }

    @Test fun moneyInFallsBackToWhatCameIn() {
        val noIncomePlan = plans.filter { it.account != "" }
        assertEquals(170000L, Ledger.moneyIn(dec, noIncomePlan, txns, accounts))
    }

    @Test fun insightsMatchTheDesign() {
        val t = Ledger.totals(txns, accounts, dec.start, dec.end)
        assertEquals(170000L, t.moneyIn)
        // 1,426: groceries + electricity + petrol + eating out + internet + day to day + lexi
        assertEquals(142600L, t.out)
        assertEquals(60000L, t.putAside)
        assertEquals("groceries", t.byCategory.first().first)
        assertEquals(142600L, t.byCategory.sumOf { it.second })
        assertEquals(142600L, t.byAccount.sumOf { it.second })
        assertEquals(listOf("spending" to 96790L, "bills" to 41910L, "lexi" to 3900L), t.byAccount)
    }

    @Test fun percentsAlwaysMakeAHundred() {
        val v = listOf(51240L, 28410L, 19630L, 17120L, 13500L, 8800L, 3900L)
        val p = Ledger.percents(v)
        assertEquals(100, p.sum())
        assertEquals(36, p[0])
        assertEquals(20, p[1])
        assertEquals(14, p[2])
        assertEquals(12, p[3])
        assertEquals(9, p[4])
        assertEquals(6, p[5])
        assertEquals(3, p[6])
        assertEquals(100, Ledger.percents(listOf(1L, 1L, 1L)).sum())
        assertEquals(listOf(0, 0), Ledger.percents(listOf(0L, 0L)))
        assertEquals(emptyList<Int>(), Ledger.percents(emptyList()))
    }

    @Test fun receiptsMakeOneRowInActivity() {
        val a = exp("spending", "groceries", 2580, group = "g1")
        val b = exp("lexi", "lexifood", 3900, group = "g1")
        val c = exp("household", "household", 1980, group = "g1")
        val coffee = exp("spending", "eating", 550)
        val rows = Ledger.rows(listOf(a, coffee, b, c))
        assertEquals(2, rows.size)
        assertTrue(rows[0].isGroup)
        assertEquals(3, rows[0].txns.size)
        assertEquals(-8460L, rows[0].signed)
        assertEquals(-550L, rows[1].signed)
        assertEquals(-9010L, Ledger.dayTotal(rows))
    }

    @Test fun transfersAreNotMoneyInOrOutOfADay() {
        val rows = Ledger.rows(listOf(
            Txn(type = Txn.INCOME, cents = 170000, account = "spending", date = "2026-12-05"),
            Txn(type = Txn.TRANSFER, cents = 100000, account = "spending", toAccount = "bills", date = "2026-12-05"),
            exp("spending", "eating", 550, "2026-12-05"),
        ))
        assertEquals(169450L, Ledger.dayTotal(rows))
    }

    @Test fun goalProgress() {
        val g = Goal(id = "g", name = "Holiday", targetCents = 500000, savedCents = 20000)
        val t = listOf(
            Txn(type = Txn.TRANSFER, cents = 30000, account = "spending", toAccount = "savings", goal = "g", date = "2026-12-01"),
            Txn(type = Txn.TRANSFER, cents = 10000, account = "spending", toAccount = "savings", goal = "other", date = "2026-12-01"),
        )
        assertEquals(50000L, Ledger.saved(g, t))
    }

    @Test fun billsLeftInThePeriod() {
        val recs = listOf(
            Recurring(id = "r1", title = "Gas bottles", cents = 8000, account = "bills", repeat = Repeat.MONTHLY, next = "2026-12-12", dayOfMonth = 12),
            Recurring(id = "r2", title = "Car service", cents = 35000, account = "bills", repeat = Repeat.YEARLY, next = "2026-12-20"),
            Recurring(id = "r3", title = "Car rego", cents = 41230, account = "bills", repeat = Repeat.YEARLY, next = "2027-01-02"),
            Recurring(id = "r4", title = "Pay", type = Txn.TRANSFER, cents = 100000, account = "spending", toAccount = "bills", repeat = Repeat.FORTNIGHTLY, next = "2026-12-10"),
        )
        val left = Ledger.billsLeft(recs, "bills", d("2026-12-06"), dec.end)
        assertEquals(listOf("Gas bottles", "Car service"), left.map { it.first.title })
        assertEquals(43000L, left.sumOf { it.first.cents })
        // after December's bills: balance less what's still to come
        val bal = 128460L
        assertEquals(85460L, bal - left.sumOf { it.first.cents })
    }
}
