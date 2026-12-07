package org.plentysoftware.budget

import java.time.LocalDate

/** How the budget sheet gets its Spent column (Settings > Budget). */
object Tracking {
    /** Log every expense and income; the budget fills in from them. */
    const val DOLLAR = "dollar"
    /** Plan amounts and type spending into the sheet. */
    const val SHEET = "sheet"
    /** A sheet that fills itself in from what's logged and scanned. */
    const val BOTH = "both"
    val ALL = listOf(DOLLAR, SHEET, BOTH)
}

/**
 * Every sum in Plenty Budget, as plain functions over plain lists (so each one is tested on its own).
 * Amounts are whole cents.
 */
object Ledger {
    /** An account's balance on [upTo] (and not counting anything dated later): start + money in − money out ± transfers. */
    fun balance(account: Account, txns: List<Txn>, upTo: LocalDate? = null): Long {
        var sum = account.startCents
        for (t in txns) {
            if (upTo != null && t.day?.isAfter(upTo) == true) continue
            when (t.type) {
                Txn.INCOME -> if (t.account == account.id) sum += t.cents
                Txn.EXPENSE -> if (t.account == account.id) sum -= t.cents
                Txn.TRANSFER -> {
                    if (t.account == account.id) sum -= t.cents
                    if (t.toAccount == account.id) sum += t.cents
                }
            }
        }
        return sum
    }

    private fun inRange(t: Txn, from: LocalDate, to: LocalDate): Boolean {
        val d = t.day ?: return false
        return !d.isBefore(from) && !d.isAfter(to)
    }

    /** What went out of [account] in [category] between [from] and [to]. Expenses only (a transfer isn't spending). */
    fun spent(txns: List<Txn>, account: String, category: String, from: LocalDate, to: LocalDate): Long =
        txns.filter { it.type == Txn.EXPENSE && it.account == account && it.category == category && inRange(it, from, to) }.sumOf { it.cents }

    /** All expenses out of [account] between [from] and [to]. */
    fun spentAll(txns: List<Txn>, account: String, from: LocalDate, to: LocalDate): Long =
        txns.filter { it.type == Txn.EXPENSE && it.account == account && inRange(it, from, to) }.sumOf { it.cents }

    /** Money put aside into [account] (a saving account): transfers in minus transfers out, between [from] and [to]. */
    fun putAside(txns: List<Txn>, account: String, from: LocalDate, to: LocalDate): Long =
        txns.filter { it.type == Txn.TRANSFER && inRange(it, from, to) }.sumOf { t ->
            (if (t.toAccount == account) t.cents else 0L) - (if (t.account == account) t.cents else 0L)
        }

    /** Money in between [from] and [to]. */
    fun income(txns: List<Txn>, from: LocalDate, to: LocalDate): Long =
        txns.filter { it.type == Txn.INCOME && inRange(it, from, to) }.sumOf { it.cents }

    class Row(
        val account: String,
        val category: String,
        val plan: Long,
        val spent: Long,
        /** Surplus brought in from earlier periods (Settings > Budget > Roll over what's left). */
        val carry: Long,
        /** Spent was typed into the sheet (not worked out from what's logged). */
        val typed: Boolean,
        /** The plan line behind it, or null for spending nobody planned. */
        val planId: String?,
    ) {
        val left: Long get() = plan + carry - spent
    }

    class Group(val account: Account, val rows: List<Row>) {
        val plan: Long get() = rows.sumOf { it.plan }
        val spent: Long get() = rows.sumOf { it.spent }
        val carry: Long get() = rows.sumOf { it.carry }
        val left: Long get() = plan + carry - spent
    }

    class Sheet(val period: Period, val groups: List<Group>, val moneyIn: Long) {
        val planned: Long get() = groups.sumOf { it.plan }
        val spent: Long get() = groups.sumOf { it.spent }
        val left: Long get() = groups.sumOf { it.left }
        val stillToPlan: Long get() = moneyIn - planned
    }

    /**
     * What's spent on one plan line: what was typed into the sheet when [tracking] allows it, otherwise what's logged
     * (a saving account's "Put aside" is the transfers into it).
     */
    fun spentOn(
        plan: Plan?, account: Account, category: String, txns: List<Txn>, period: Period, tracking: String,
    ): Pair<Long, Boolean> {
        val typed = plan?.typedSpent
        if (typed != null && tracking != Tracking.DOLLAR) return typed to true
        val logged = if (category == Category.PUT_ASIDE && account.saving) putAside(txns, account.id, period.start, period.end).coerceAtLeast(0)
        else spent(txns, account.id, category, period.start, period.end)
        return logged to false
    }

    /**
     * Surplus carried into [period] for one line: for each earlier period (oldest first, up to [back]) that has the line,
     * whatever was left over (never less than nothing) carries on. [plans] is every plan line.
     */
    fun carryInto(
        period: Period, rules: Rules, account: Account, category: String, plans: List<Plan>, txns: List<Txn>, tracking: String, back: Int = 36,
    ): Long {
        val mine = plans.filter { it.account == account.id && it.category == category }.associateBy { rules.byKey(it.period)?.key ?: it.period }
        if (mine.isEmpty()) return 0
        val periods = ArrayList<Period>()
        var p = rules.previous(period)
        repeat(back) { periods.add(p); p = rules.previous(p) }
        periods.reverse()
        var carry = 0L
        for (q in periods) {
            val line = mine[q.key]
            if (line == null) continue
            val (spent, _) = spentOn(line, account, category, txns, q, tracking)
            carry = (line.cents + carry - spent).coerceAtLeast(0)
        }
        return carry
    }

    /**
     * The budget sheet for [period]: a group per account (in order), a row per plan line, and a "Not planned" row for
     * spending nobody planned. [rollover] brings surplus in from earlier periods. Archived accounts show only if they
     * have something in them.
     */
    fun sheet(
        period: Period, rules: Rules, accounts: List<Account>, plans: List<Plan>, txns: List<Txn>,
        tracking: String, rollover: Boolean, categoryOrder: Map<String, Int> = emptyMap(),
    ): Sheet {
        val inPeriod = plans.filter { it.period == period.key }
        val groups = ArrayList<Group>()
        for (a in accounts.sortedBy { it.order }) {
            val lines = inPeriod.filter { it.account == a.id }.sortedBy { categoryOrder[it.category] ?: Int.MAX_VALUE }
            val rows = ArrayList<Row>()
            for (l in lines) {
                val (spent, typed) = spentOn(l, a, l.category, txns, period, tracking)
                val carry = if (rollover) carryInto(period, rules, a, l.category, plans, txns, tracking) else 0
                rows.add(Row(a.id, l.category, l.cents, spent, carry, typed, l.id))
            }
            // what was spent from this account on categories with no plan line
            if (tracking != Tracking.SHEET) {
                val planned = lines.map { it.category }.toSet()
                val unplanned = txns.filter {
                    it.type == Txn.EXPENSE && it.account == a.id && it.category !in planned && inRange(it, period.start, period.end)
                }.sumOf { it.cents }
                if (unplanned > 0) rows.add(Row(a.id, NOT_PLANNED, 0, unplanned, 0, false, null))
            }
            if (rows.isNotEmpty()) groups.add(Group(a, rows))
        }
        return Sheet(period, groups, moneyIn(period, plans, txns, accounts))
    }

    /** The category id of unplanned spending in a sheet's "Not planned" row. */
    const val NOT_PLANNED = "c_notplanned"
    /** The id plan lines for money coming in are filed under (the account is ""). */
    const val INCOME_ACCOUNT = ""

    /** Money in for a period: what's planned as coming in when something is, otherwise what actually came in. */
    fun moneyIn(period: Period, plans: List<Plan>, txns: List<Txn>, accounts: List<Account>): Long {
        val planned = plans.filter { it.period == period.key && it.account == INCOME_ACCOUNT }.sumOf { it.cents }
        return if (planned > 0) planned else income(txns, period.start, period.end)
    }

    class Left(val left: Long, val plan: Long, val spent: Long, val perDay: Long)

    /**
     * "Left to spend": the accounts that count towards it (those marked [Account.daily]; with none marked, every account
     * that isn't a saving one), the plan, what's spent, and what's left a day for the days after [today]. A day's share is
     * whole cents, never rounded up; nothing is left to share when it's overspent.
     */
    fun leftToSpend(sheet: Sheet, today: LocalDate): Left {
        val daily = sheet.groups.filter { it.account.daily }.ifEmpty { sheet.groups.filter { !it.account.saving } }
        val plan = daily.sumOf { it.plan + it.carry }
        val spent = daily.sumOf { it.spent }
        val left = plan - spent
        val days = if (today in sheet.period) sheet.period.daysAfter(today) else sheet.period.days
        return Left(left, plan, spent, if (left > 0) left / days else 0)
    }

    /** Group the expenses made together (one receipt) into one line each, newest day first. */
    class DayRow(val txns: List<Txn>) {
        val first get() = txns.first()
        val isGroup get() = txns.size > 1
        /** Money in minus money out for the row (transfers count as nothing here). */
        val signed: Long get() = txns.sumOf { when (it.type) { Txn.INCOME -> it.cents; Txn.EXPENSE -> -it.cents; else -> 0L } }
    }

    fun rows(txns: List<Txn>): List<DayRow> {
        val out = ArrayList<DayRow>()
        val byGroup = txns.filter { it.group.isNotEmpty() }.groupBy { it.group }
        val seen = HashSet<String>()
        for (t in txns) {
            if (t.group.isEmpty()) out.add(DayRow(listOf(t)))
            else if (seen.add(t.group)) out.add(DayRow(byGroup.getValue(t.group)))
        }
        return out
    }

    /** What a day's rows add up to: money in minus money out (the "−$153.00" beside the day). */
    fun dayTotal(rows: List<DayRow>): Long = rows.sumOf { it.signed }

    class Totals(val moneyIn: Long, val out: Long, val putAside: Long, val byCategory: List<Pair<String, Long>>, val byAccount: List<Pair<String, Long>>)

    /** Insights: in, out and put aside between [from] and [to], and where the money out went. */
    fun totals(txns: List<Txn>, accounts: List<Account>, from: LocalDate, to: LocalDate): Totals {
        val range = txns.filter { inRange(it, from, to) }
        val expenses = range.filter { it.type == Txn.EXPENSE }
        val savings = accounts.filter { it.saving }.map { it.id }
        val put = savings.sumOf { putAside(txns, it, from, to) }
        return Totals(
            moneyIn = range.filter { it.type == Txn.INCOME }.sumOf { it.cents },
            out = expenses.sumOf { it.cents },
            putAside = put.coerceAtLeast(0),
            byCategory = expenses.groupBy { it.category }.map { it.key to it.value.sumOf { t -> t.cents } }.sortedByDescending { it.second },
            byAccount = expenses.groupBy { it.account }.map { it.key to it.value.sumOf { t -> t.cents } }.sortedByDescending { it.second },
        )
    }

    /** Whole percents that add up to 100 (largest remainder), so a donut's labels never say 99% or 101%. */
    fun percents(values: List<Long>): List<Int> {
        val total = values.sum()
        if (total <= 0) return values.map { 0 }
        val exact = values.map { it * 100.0 / total }
        val floors = exact.map { it.toInt() }.toMutableList()
        var short = 100 - floors.sum()
        exact.withIndex().sortedByDescending { it.value - floors[it.index] }.forEach { if (short > 0) { floors[it.index]++; short-- } }
        return floors
    }

    /** A goal's progress: what it started with plus every transfer made towards it. */
    fun saved(goal: Goal, txns: List<Txn>): Long = goal.savedCents + txns.filter { it.goal == goal.id && it.type == Txn.TRANSFER }.sumOf { it.cents }

    /**
     * The bills still to come in [period] and their total: recurring expenses due from [today] to the period's end
     * (a bill already paid has moved on to its next day, so it's not counted twice).
     */
    fun billsLeft(recs: List<Recurring>, account: String, from: LocalDate, to: LocalDate): List<Pair<Recurring, LocalDate>> =
        recs.filter { it.type == Txn.EXPENSE && it.account == account }.flatMap { r ->
            val start = r.nextDay ?: return@flatMap emptyList()
            Repeat.between(start, r.repeat, r.dayOfMonth, from, to, 60).map { r to it }
        }.sortedBy { it.second }
}
