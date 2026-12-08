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
import org.plentysoftware.share.PlentyFiles
import java.io.File
import java.time.LocalDate
import java.util.zip.ZipEntry
import java.util.zip.ZipFile
import java.util.zip.ZipOutputStream

/**
 * Your data: everything in one file, and the same file back in. With no receipt photos it is one .json file; with photos it
 * is a .zip holding `budget.json` and `photos/<hash>.jpg` (a photo's name is its SHA-256, checked on the way back in). Bringing it in only adds what is missing (same
 * id: kept as it is here), never removes or replaces, and every record is checked first.
 */
object BudgetData : PlentyDataSource {
    override val appName = "Plenty Budget"
    override val kind = "budget"
    const val KIND = "plenty-budget"
    const val VERSION = 1
    private const val JSON_ENTRY = "budget.json"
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
            // the picture's old file name and the text read off it stay on the phone; the photos go in the zip
            "receipts" to json.encodeToJsonElement(ListSerializer(Receipt.serializer()), d.receipts.all().map { it.copy(image = "", hash = "", text = "") }),
        ))
        val photos = d.receipts.all().flatMap { ReceiptPhotos.here(d, it) }.distinctBy { it.first.hash }
        if (photos.isEmpty()) return PlentyExport("plenty-budget-backup.json", "application/json", o.toString().toByteArray(Charsets.UTF_8))
        val zip = PlentyFiles.temp(context, ".zip")
        ZipOutputStream(zip.outputStream().buffered()).use { z ->
            z.putNextEntry(ZipEntry(JSON_ENTRY))
            z.write(o.toString().toByteArray(Charsets.UTF_8))
            z.closeEntry()
            photos.forEach { (p, f) ->
                z.putNextEntry(ZipEntry("photos/" + p.hash + ".jpg"))
                f.inputStream().use { it.copyTo(z, 64 * 1024) }
                z.closeEntry()
            }
        }
        return PlentyExport("plenty-budget-backup.zip", "application/zip", zip)
    }

    override fun importFile(context: Context, file: File, name: String?): String? {
        val zipped = file.inputStream().use { i -> ByteArray(4).also { i.read(it) } }.let { it[0] == 'P'.code.toByte() && it[1] == 'K'.code.toByte() }
        if (!zipped) return super.importFile(context, file, name)
        val zip = try { ZipFile(file) } catch (_: Exception) { throw IllegalArgumentException(context.getString(R.string.bd_not_backup)) }
        zip.use {
            val entry = it.getEntry(JSON_ENTRY) ?: throw IllegalArgumentException(context.getString(R.string.bd_not_backup))
            if (entry.size > PlentyFiles.MAX_BYTES) throw IllegalArgumentException(context.getString(R.string.bd_not_backup))
            val text = it.getInputStream(entry).use { i -> PlentyFiles.readLimited(i) }
            return bringIn(context, text, it)
        }
    }

    override fun import(context: Context, bytes: ByteArray, name: String?): String? {
        if (bytes.size > 4 && bytes[0] == 'P'.code.toByte() && bytes[1] == 'K'.code.toByte()) {
            val tmp = PlentyFiles.temp(context, ".zip")
            try { tmp.writeBytes(bytes); return importFile(context, tmp, name) } finally { tmp.delete() }
        }
        return bringIn(context, bytes, null)
    }

    private fun bringIn(context: Context, bytes: ByteArray, zip: ZipFile?): String? {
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
        val haveX = d.receipts.all().map { it.id }.toHashSet()
        d.receipts.putAll(readList(o, "receipts", Receipt.serializer()).filter { r ->
            r.id.isNotBlank() && r.id.length <= 100 && r.id !in haveX && r.shop.length <= 100 && r.items.size <= 1000 &&
                r.totalCents in 0..MAX_CENTS && r.items.all { it.cents in 0..MAX_CENTS && it.name.length <= 200 } &&
                try { LocalDate.parse(r.date); true } catch (_: Exception) { false }
        }.map { r -> r.copy(image = "", hash = "", text = "", files = keepPhotos(d, zip, r), meta = Meta(dirty = true)) })
        return context.getString(R.string.bd_imported, newAccounts.size, newCategories.size, newTxns.size)
    }

    /** The photos of an imported receipt that are in the file and are what their name says (4 at most, 8 MB each). */
    private fun keepPhotos(d: Data, zip: ZipFile?, r: Receipt): List<PhotoRef> {
        if (zip == null) return emptyList()
        val kept = ArrayList<PhotoRef>()
        for (p in r.files) {
            if (kept.size >= ReceiptPhotos.MAX_PER_RECEIPT) break
            if (!ReceiptPhotos.isHash(p.hash) || kept.any { it.hash == p.hash }) continue
            if (ReceiptPhotos.has(d, p.hash)) { kept.add(PhotoRef(p.hash, ReceiptPhotos.TYPE, p.size)); continue }
            val e = zip.getEntry("photos/" + p.hash + ".jpg") ?: continue
            if (e.size <= 0 || e.size > ReceiptPhotos.MAX_BYTES) continue
            val bytes = try { zip.getInputStream(e).use { PlentyFiles.readLimited(it, ReceiptPhotos.MAX_BYTES) } } catch (_: Exception) { continue }
            val saved = ReceiptPhotos.put(d, bytes) ?: continue
            if (saved.hash == p.hash) kept.add(saved)
        }
        return kept
    }

    private fun <T> readList(o: JsonObject, key: String, s: kotlinx.serialization.KSerializer<T>): List<T> {
        val arr = o[key] as? JsonArray ?: return emptyList()
        if (arr.size > MAX_RECORDS) return emptyList()
        // one bad record never stops the rest
        return arr.mapNotNull { e -> try { json.decodeFromJsonElement(s, e) } catch (_: Exception) { null } }
    }
}
