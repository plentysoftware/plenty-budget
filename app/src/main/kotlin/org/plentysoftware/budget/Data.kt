package org.plentysoftware.budget

import java.io.File
import java.time.LocalDate

/** Everything the app keeps, one file per kind, in a folder (the app's private storage). */
class Data(val dir: File) {
    /** Receipt photos: one file each, named by its hash (see [ReceiptPhotos]). */
    val photoDir = File(dir, "photos")
    val accounts = Table(File(dir, "accounts.json"), Account.serializer()) { r, m -> r.copy(meta = m) }
    val categories = Table(File(dir, "categories.json"), Category.serializer()) { r, m -> r.copy(meta = m) }
    val txns = Table(File(dir, "transactions.json"), Txn.serializer()) { r, m -> r.copy(meta = m) }
    val plans = Table(File(dir, "plans.json"), Plan.serializer()) { r, m -> r.copy(meta = m) }
    val recurring = Table(File(dir, "recurring.json"), Recurring.serializer()) { r, m -> r.copy(meta = m) }
    val goals = Table(File(dir, "goals.json"), Goal.serializer()) { r, m -> r.copy(meta = m) }
    val receipts = Table(File(dir, "receipts.json"), Receipt.serializer()) { r, m -> r.copy(meta = m) }
    /** Deletions waiting to be sent to Plenty Connect. */
    val tombs = Table(File(dir, "deleted.json"), Tomb.serializer()) { r, m -> r.copy(meta = m) }

    init {
        accounts.onRemove = { tomb(BudgetSync.ACCOUNT, it) }
        categories.onRemove = { tomb(BudgetSync.CATEGORY, it) }
        txns.onRemove = { tomb(BudgetSync.TXN, it) }
        plans.onRemove = { tomb(BudgetSync.PLAN, it) }
        recurring.onRemove = { tomb(BudgetSync.BILL, it) }
        goals.onRemove = { tomb(BudgetSync.GOAL, it) }
        receipts.onRemove = { tomb(BudgetSync.RECEIPT, it); dropPhotos(it) }
    }

    /** A deleted receipt's photos go too, unless another receipt still names the same photo. */
    private fun dropPhotos(r: Rec) {
        val gone = r as? Receipt ?: return
        val others = receipts.all().filter { it.id != gone.id }.flatMap { o -> o.files.map { it.hash } }.toHashSet()
        gone.files.forEach { f -> if (f.hash !in others) ReceiptPhotos.file(this, f.hash)?.delete() }
    }

    /** Remembers a deletion for the server, but only when the server has ever heard of the record. */
    private fun tomb(kind: String, r: Rec) {
        if (r.meta.remote.isEmpty()) return
        tombs.put(Tomb(id = r.id, kind = kind, rev = r.meta.rev))
    }

    /** Anything changed here that Plenty Connect hasn't been sent. */
    fun hasUnsent(): Boolean = listOf(accounts.dirty(), categories.dirty(), txns.dirty(), plans.dirty(), recurring.dirty(), goals.dirty(), receipts.dirty(), tombs.dirty()).any { it.isNotEmpty() }

    /** Left the server: everything counts as new for the next one, and the deletions are forgotten. */
    fun forgetServer() {
        fun <T : Rec> redo(t: Table<T>) = t.putAll(t.all().map { t.withMeta(it, Meta()) }, changed = false)
        redo(accounts); redo(categories); redo(txns); redo(plans); redo(recurring); redo(goals); redo(receipts)
        tombs.clear()
    }

    fun activeAccounts() = accounts.all().filter { !it.archived }.sortedBy { it.order }

    /** Adds the starting accounts and categories on first open (people can change or delete all of them). */
    fun seed(style: Starter.Style) {
        if (accounts.all().isNotEmpty()) return
        val a = Starter.accounts(style)
        accounts.putAll(a)
        categories.putAll(Starter.categories(a))
    }

    /** Puts down every bill, pay and transfer that came due up to [today]. Safe to run again: ids never repeat. */
    fun processRecurring(today: LocalDate): Int {
        val existing = txns.all().map { it.id }.toHashSet()
        val made = mutableListOf<Txn>()
        val moved = mutableListOf<Recurring>()
        for (r in recurring.all()) {
            if (!r.auto) continue
            var next = r.nextDay ?: continue
            var guard = 0
            var changed = false
            while (!next.isAfter(today) && guard++ < 400) {
                val id = "r_" + r.id.removePrefix("r_") + "_" + next
                if (id !in existing) {
                    made.add(Txn(id = id, type = r.type, cents = r.cents, account = r.account, toAccount = r.toAccount,
                        category = r.category, date = next.toString(), note = r.title, recurring = r.id))
                    existing.add(id)
                }
                next = Repeat.after(next, r.repeat, r.dayOfMonth)
                changed = true
            }
            if (changed) moved.add(r.copy(next = next.toString(), updated = System.currentTimeMillis()))
        }
        txns.putAll(made)
        recurring.putAll(moved)
        return made.size
    }
}

object Starter {
    enum class Style { SIMPLE, BUDGET }

    fun accounts(style: Style): List<Account> = when (style) {
        Style.SIMPLE -> listOf(
            Account(id = "a_spending", name = "Spending", colour = 0xFF6E1F33.toInt(), icon = "wallet", daily = true, order = 0),
            Account(id = "a_savings", name = "Savings", colour = 0xFF2E7D5B.toInt(), icon = "piggy", saving = true, order = 1),
        )
        Style.BUDGET -> listOf(
            Account(id = "a_bills", name = "Bills", colour = 0xFF3F5BA9.toInt(), icon = "receipt", purpose = "Automatic payments and bigger costs", order = 0),
            Account(id = "a_spending", name = "Spending", colour = 0xFF6E1F33.toInt(), icon = "wallet", daily = true, order = 1),
            Account(id = "a_savings", name = "Savings", colour = 0xFF2E7D5B.toInt(), icon = "piggy", saving = true, order = 2),
        )
    }

    fun categories(accounts: List<Account>): List<Category> {
        val spend = accounts.firstOrNull { it.daily }?.id ?: accounts.firstOrNull()?.id ?: ""
        val bills = accounts.firstOrNull { it.name == "Bills" }?.id ?: spend
        var n = 0
        fun c(id: String, name: String, icon: String, account: String) =
            Category(id = "c_$id", name = name, icon = icon, account = account, order = n++)
        return listOf(
            c("groceries", "Groceries", "cart", spend), c("eating", "Eating out", "fork", spend),
            c("petrol", "Petrol", "fuel", spend), c("daytoday", "Day to day", "tag", spend),
            c("fun", "Fun", "star", spend), c("health", "Health", "heart", spend),
            c("electricity", "Electricity", "bolt", bills), c("internet", "Internet", "wifi", bills),
            c("gas", "Gas", "flame", bills), c("rent", "Rent or mortgage", "home", bills),
            c("car", "Car", "car", bills),
            Category(id = "c_pay", name = "Pay", icon = "coin", kind = Category.INCOME, order = n++),
            Category(id = "c_other_in", name = "Other money in", icon = "coin", kind = Category.INCOME, order = n++),
        )
    }
}
