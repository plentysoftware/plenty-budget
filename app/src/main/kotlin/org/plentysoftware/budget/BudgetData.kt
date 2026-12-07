package org.plentysoftware.budget

import android.content.Context
import kotlinx.serialization.builtins.ListSerializer
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import org.plentysoftware.share.PlentyDataSource
import org.plentysoftware.share.PlentyExport
import java.time.LocalDate

/**
 * Your data: everything in one .json file, and the same file back in. Bringing it in only adds what is missing (same
 * id: kept as it is here), never removes or replaces, and every record is checked first.
 */
object BudgetData : PlentyDataSource {
    override val appName = "Plenty Budget"
    override val kind = "budget"
    const val KIND = "plenty-budget"
    const val VERSION = 1
    private const val MAX_RECORDS = 200_000
    private const val MAX_CENTS = 9_999_999_999_999L
    private val json = Json { ignoreUnknownKeys = true; encodeDefaults = true }

    override fun export(context: Context): PlentyExport {
        val d = BudgetStore.get(context)
        val o = JsonObject(mapOf(
            "kind" to JsonPrimitive(KIND),
            "version" to JsonPrimitive(VERSION),
            "accounts" to json.encodeToJsonElement(ListSerializer(Account.serializer()), d.accounts.all()),
            "categories" to json.encodeToJsonElement(ListSerializer(Category.serializer()), d.categories.all()),
            "transactions" to json.encodeToJsonElement(ListSerializer(Txn.serializer()), d.txns.all()),
            "plans" to json.encodeToJsonElement(ListSerializer(Plan.serializer()), d.plans.all()),
            "recurring" to json.encodeToJsonElement(ListSerializer(Recurring.serializer()), d.recurring.all()),
            "goals" to json.encodeToJsonElement(ListSerializer(Goal.serializer()), d.goals.all()),
        ))
        return PlentyExport("plenty-budget-backup.json", "application/json", o.toString().toByteArray(Charsets.UTF_8))
    }

    override fun import(context: Context, bytes: ByteArray, name: String?): String? {
        val o = try {
            json.parseToJsonElement(String(bytes, Charsets.UTF_8)).jsonObject
        } catch (_: Exception) {
            throw IllegalArgumentException(context.getString(R.string.bd_not_backup))
        }
        if (o["kind"]?.jsonPrimitive?.contentOrNull != KIND) throw IllegalArgumentException(context.getString(R.string.bd_not_backup))
        val d = BudgetStore.get(context)
        val accounts = readList(o, "accounts", Account.serializer()).filter { it.id.isNotBlank() && it.id.length <= 100 && it.name.length <= 100 }
        val have = d.accounts.all().map { it.id }.toSet()
        val newAccounts = accounts.filter { it.id !in have }.map { it.copy(meta = Meta(dirty = true)) }
        d.accounts.putAll(newAccounts)

        val haveC = d.categories.all().map { it.id }.toSet()
        val newCategories = readList(o, "categories", Category.serializer())
            .filter { it.id.isNotBlank() && it.id.length <= 100 && it.name.length <= 100 && it.id !in haveC }
            .map { it.copy(meta = Meta(dirty = true)) }
        d.categories.putAll(newCategories)

        val haveT = d.txns.all().map { it.id }.toHashSet()
        val newTxns = readList(o, "transactions", Txn.serializer()).filter { t ->
            t.id.isNotBlank() && t.id.length <= 100 && t.id !in haveT && t.type in Txn.TYPES && t.cents in 1..MAX_CENTS &&
                try { LocalDate.parse(t.date); true } catch (_: Exception) { false } && t.note.length <= 500
        }.map { it.copy(meta = Meta(dirty = true)) }
        d.txns.putAll(newTxns)

        val havePl = d.plans.all().map { it.key }.toHashSet()
        d.plans.putAll(readList(o, "plans", Plan.serializer()).filter { it.cents in 0..MAX_CENTS && it.key !in havePl }.map { it.copy(meta = Meta(dirty = true)) })
        val haveR = d.recurring.all().map { it.id }.toSet()
        d.recurring.putAll(readList(o, "recurring", Recurring.serializer()).filter { it.id !in haveR && it.cents in 1..MAX_CENTS && Repeat.isValid(it.repeat) && it.nextDay != null }.map { it.copy(meta = Meta(dirty = true)) })
        val haveG = d.goals.all().map { it.id }.toSet()
        d.goals.putAll(readList(o, "goals", Goal.serializer()).filter { it.id !in haveG && it.targetCents in 1..MAX_CENTS }.map { it.copy(meta = Meta(dirty = true)) })
        return context.getString(R.string.bd_imported, newAccounts.size, newCategories.size, newTxns.size)
    }

    private fun <T> readList(o: JsonObject, key: String, s: kotlinx.serialization.KSerializer<T>): List<T> {
        val arr = o[key] as? JsonArray ?: return emptyList()
        if (arr.size > MAX_RECORDS) return emptyList()
        // one bad record never stops the rest
        return arr.mapNotNull { e -> try { json.decodeFromJsonElement(s, e) } catch (_: Exception) { null } }
    }
}
