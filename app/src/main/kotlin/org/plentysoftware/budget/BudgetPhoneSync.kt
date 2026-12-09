package org.plentysoftware.budget

import android.content.Context
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.longOrNull
import org.plentysoftware.sync.FileRef
import org.plentysoftware.sync.PlentySyncSource

/**
 * Budget on your other phone or through a folder (Other ways to sync, no server needed): every account, entry,
 * category, plan, bill, goal and receipt, with receipt photos, the same records as go to Plenty Connect.
 */
object BudgetPhoneSync : PlentySyncSource {
    override val collections = listOf(BudgetSync.BUDGET)

    override fun records(context: Context, collection: String) = BudgetSync.phoneRecords(context)

    override fun write(context: Context, collection: String, localId: String?, data: JsonObject) = BudgetSync.phoneWrite(context, localId, data)

    override fun delete(context: Context, collection: String, localId: String) = BudgetSync.phoneDelete(context, localId)

    /** The same id on every phone (and on Plenty Connect): "kind.id". */
    override fun sharedIdOf(context: Context, collection: String, localId: String, data: JsonObject) = localId

    override fun files(context: Context, collection: String, data: JsonObject): List<FileRef> =
        (data["files"] as? JsonArray).orEmpty().mapNotNull { e ->
            val o = e as? JsonObject ?: return@mapNotNull null
            val hash = o["hash"]?.jsonPrimitive?.contentOrNull?.takeIf { ReceiptPhotos.isHash(it) } ?: return@mapNotNull null
            FileRef(hash, o["size"]?.jsonPrimitive?.longOrNull ?: -1, o["type"]?.jsonPrimitive?.contentOrNull ?: ReceiptPhotos.TYPE)
        }

    override fun openFile(context: Context, collection: String, ref: FileRef): java.io.InputStream? =
        ReceiptPhotos.file(BudgetStore.get(context), ref.hash)?.takeIf { it.isFile }?.inputStream()

    override fun saveFile(context: Context, collection: String, ref: FileRef, file: java.io.File): Boolean =
        BudgetPrefs(context).keepPhotos && ReceiptPhotos.adopt(BudgetStore.get(context), file, ref.hash)
}
