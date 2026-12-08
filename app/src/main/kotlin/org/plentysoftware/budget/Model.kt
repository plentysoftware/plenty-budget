package org.plentysoftware.budget

import kotlinx.serialization.Serializable
import java.time.LocalDate
import java.util.UUID

/**
 * How a record lives on Plenty Connect (every record kind carries one): the server's id for it, its revision, whether it
 * changed here since it was sent, whose it is (a person id, "household", or "" for yours), who it's shared with, and
 * whether it's only kept on this phone.
 */
@Serializable
data class Meta(
    val remote: String = "",
    val rev: Long = 0,
    val dirty: Boolean = true,
    val ownerId: String = "",
    val share: String = "private",
    val viewOnly: Boolean = false,
    val phoneOnly: Boolean = false,
) {
    /** Yours (made here or on your other phone). */
    val isMine get() = ownerId.isEmpty()
}

/** Anything kept in the store and synced. */
interface Rec {
    val id: String
    val meta: Meta
}

fun newId(prefix: String = "b"): String = prefix + "_" + UUID.randomUUID().toString().replace("-", "").take(20)

/** Money is whole cents, never floating point. */
@Serializable
data class Account(
    override val id: String = newId("a"),
    val name: String,
    val colour: Int,
    /** A key from [Icons]. */
    val icon: String = "wallet",
    val startCents: Long = 0,
    /** What it pays for, in the person's words ("Automatic payments and bigger costs"). */
    val purpose: String = "",
    /** Money put aside: transfers in count as "Put aside" in the budget. */
    val saving: Boolean = false,
    /** Counts towards "Left to spend" on Home (Spending, usually). */
    val daily: Boolean = false,
    val archived: Boolean = false,
    val order: Int = 0,
    val updated: Long = System.currentTimeMillis(),
    override val meta: Meta = Meta(),
) : Rec

@Serializable
data class Category(
    override val id: String = newId("c"),
    val name: String,
    val icon: String = "tag",
    val colour: Int = 0,
    /** "spend" or "income". */
    val kind: String = SPEND,
    /** Where spending in this category usually comes from (pet things from the Lexi account), or "". */
    val account: String = "",
    val order: Int = 0,
    /** Deleted ones stay as a note so other phones hear about it; they show nowhere. */
    val archived: Boolean = false,
    val updated: Long = System.currentTimeMillis(),
    override val meta: Meta = Meta(),
) : Rec {
    companion object {
        const val SPEND = "spend"
        const val INCOME = "income"
        /** The category transfers into a saving account are budgeted under. */
        const val PUT_ASIDE = "c_putaside"
    }
}

@Serializable
data class Txn(
    override val id: String = newId("t"),
    /** [EXPENSE], [INCOME] or [TRANSFER]. */
    val type: String,
    /** Always more than zero: the type says which way it goes. */
    val cents: Long,
    /** Money comes out of (expense, transfer) or goes into (income) this account. */
    val account: String,
    /** Transfers only: the account it goes into. */
    val toAccount: String = "",
    val category: String = "",
    /** yyyy-MM-dd */
    val date: String,
    val note: String = "",
    /** The receipt it came from, or "". */
    val receipt: String = "",
    /** Expenses made together from one receipt share a group. */
    val group: String = "",
    /** A transfer towards a savings goal. */
    val goal: String = "",
    /** The bill or pay it was made from. */
    val recurring: String = "",
    val updated: Long = System.currentTimeMillis(),
    override val meta: Meta = Meta(),
) : Rec {
    val day: LocalDate? get() = try { LocalDate.parse(date) } catch (_: Exception) { null }

    companion object {
        const val EXPENSE = "expense"
        const val INCOME = "income"
        const val TRANSFER = "transfer"
        val TYPES = setOf(EXPENSE, INCOME, TRANSFER)
    }
}

/** What's planned for one category of one account in one budget period. */
@Serializable
data class Plan(
    override val id: String = newId("p"),
    /** The period's key: its first day, yyyy-MM-dd. */
    val period: String,
    val account: String,
    val category: String,
    val cents: Long,
    /** Budget sheet only: what was typed into Spent (it wins over what's logged). */
    val typedSpent: Long? = null,
    val updated: Long = System.currentTimeMillis(),
    override val meta: Meta = Meta(),
) : Rec {
    val key get() = "$period|$account|$category"
}

/** A bill, pay or regular transfer. */
@Serializable
data class Recurring(
    override val id: String = newId("r"),
    val title: String,
    val type: String = Txn.EXPENSE,
    val cents: Long,
    val account: String,
    val toAccount: String = "",
    val category: String = "",
    /** One of [Repeat.ALL]. */
    val repeat: String = Repeat.MONTHLY,
    /** The next day it's due, yyyy-MM-dd. */
    val next: String,
    /** The day of the month it started on, so a bill on the 31st comes on the 28th, then the 31st again. */
    val dayOfMonth: Int = 0,
    /** True: it adds itself when it's due. False: it reminds, and you mark it paid. */
    val auto: Boolean = false,
    val note: String = "",
    val updated: Long = System.currentTimeMillis(),
    override val meta: Meta = Meta(),
) : Rec {
    val nextDay: LocalDate? get() = try { LocalDate.parse(next) } catch (_: Exception) { null }
}

@Serializable
data class Goal(
    override val id: String = newId("g"),
    val name: String,
    val targetCents: Long,
    /** The saving account the money is in. */
    val account: String = "",
    /** Already saved before it was added here. */
    val savedCents: Long = 0,
    /** yyyy-MM-dd, or "". */
    val by: String = "",
    val done: Boolean = false,
    val updated: Long = System.currentTimeMillis(),
    override val meta: Meta = Meta(),
) : Rec

@Serializable
data class ReceiptItem(val name: String, val cents: Long, val category: String = "", val account: String = "")

/** A receipt photo: its SHA-256 (base64url, 43 characters), its type and its size in bytes. */
@Serializable
data class PhotoRef(val hash: String, val type: String = "image/jpeg", val size: Long = 0)

@Serializable
data class Receipt(
    override val id: String = newId("x"),
    val shop: String = "",
    val date: String = "",
    val totalCents: Long = 0,
    val items: List<ReceiptItem> = emptyList(),
    /** The picture's file name in the app's own storage, or "". */
    val image: String = "",
    /** The picture's SHA-256, once it's been sent to Plenty Connect. */
    val hash: String = "",
    /** What the reader read, kept on this phone only (it can hold shop numbers and card digits). */
    val text: String = "",
    /** The receipt's photos (up to 4), kept on this phone and, with Plenty Connect, on the server. Found by hash. */
    val files: List<PhotoRef> = emptyList(),
    val updated: Long = System.currentTimeMillis(),
    override val meta: Meta = Meta(),
) : Rec


/** A record deleted here that Plenty Connect hasn't been told about yet. Kept until it is sent. */
@Serializable
data class Tomb(
    override val id: String,
    /** The kind of record it was (see [BudgetSync]). */
    val kind: String,
    val rev: Long = 0,
    val updated: Long = System.currentTimeMillis(),
    override val meta: Meta = Meta(),
) : Rec
