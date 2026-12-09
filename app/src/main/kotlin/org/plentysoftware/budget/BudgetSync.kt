package org.plentysoftware.budget

import android.content.Context
import kotlinx.serialization.KSerializer
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.longOrNull
import kotlinx.serialization.json.put
import org.fossify.commons.helpers.ensureBackgroundThread
import org.plentysoftware.connect.Connect
import java.util.concurrent.atomic.AtomicBoolean

/**
 * Two-way sync with Plenty Connect, one collection ("budget") whose records say what they are in `data._kind`:
 * account, category, txn, plan, bill, goal or receipt. A record's id on the server is "<kind>.<local id>". Money is
 * always whole cents. Receipts go up as the items read off them and, with a server that has "budget-receipt-photos", their
 * photos (up to 4, kept by hash on the server and sealed there; only the person who scanned them can fetch them). The text
 * the reader read off a picture is never sent.
 *
 * The last change wins (the server keeps the copy it replaced). A deletion is kept here as a note until the server
 * has it. If the server doesn't know the "budget" collection yet (an older Plenty Connect) nothing is sent and
 * nothing is shown as a problem: the app tries again later, quietly.
 */
object BudgetSync {
    const val BUDGET = "budget"
    const val ACCOUNT = "account"
    const val CATEGORY = "category"
    const val TXN = "txn"
    const val PLAN = "plan"
    const val BILL = "bill"
    const val GOAL = "goal"
    const val RECEIPT = "receipt"
    private const val EVERY = 60 * 1000L
    private const val RETRY_OLD_SERVER = 60 * 60 * 1000L
    private val running = AtomicBoolean(false)
    private val again = AtomicBoolean(false)
    private val json = Json { ignoreUnknownKeys = true; encodeDefaults = true }
    private const val PHOTO_FEATURE = "budget-receipt-photos"
    private const val MAX_DOWNLOADS = 30

    /** This server takes receipt photos (set at each sync from `hello.features`, never from a version number). */
    @Volatile private var photosOn = false

    private fun prefs(c: Context) = c.getSharedPreferences("plenty_budget_sync", Context.MODE_PRIVATE)
    private fun since(c: Context) = prefs(c).getLong("since", 0)
    private fun setSince(c: Context, v: Long) = prefs(c).edit().putLong("since", v).apply()

    fun serverId(kind: String, id: String) = "$kind.$id"

    /** Something changed here: to Plenty Connect now, if there is something to send. */
    fun changed(context: Context) {
        if (running.get()) return
        val app = context.applicationContext
        if (!Connect.client(app).isJoined) return
        if (!BudgetStore.get(app).hasUnsent()) return
        maybeSync(app, force = true)
    }

    fun forget(context: Context) {
        prefs(context).edit().clear().apply()
        try { BudgetStore.get(context).forgetServer() } catch (_: Exception) { }
    }

    fun maybeSync(context: Context, force: Boolean = false, done: ((String?) -> Unit)? = null) {
        val app = context.applicationContext
        val client = Connect.client(app)
        val oldServer = System.currentTimeMillis() - prefs(app).getLong("old_server_at", 0) < RETRY_OLD_SERVER
        if (!client.isJoined || (oldServer && !force) || (!force && System.currentTimeMillis() - Connect.lastSync(app) < EVERY)) {
            done?.invoke(null)
            return
        }
        if (!running.compareAndSet(false, true)) {
            if (force) again.set(true)
            done?.invoke(null)
            return
        }
        ensureBackgroundThread {
            val problem = try {
                val warning = if (Connect.sends(app, BUDGET)) syncOnce(app) else null
                Connect.setLastSync(app, System.currentTimeMillis())
                warning
            } catch (e: org.plentysoftware.connect.ConnectClient.ConnectException) {
                if (e.code in UNKNOWN) {
                    prefs(app).edit().putLong("old_server_at", System.currentTimeMillis()).apply()
                    null
                } else e.message ?: e.javaClass.simpleName
            } catch (e: Exception) {
                e.message ?: e.javaClass.simpleName
            } finally {
                running.set(false)
            }
            Connect.setLastProblem(app, problem)
            done?.invoke(problem)
            if (again.getAndSet(false) && problem == null) maybeSync(app, force = true)
        }
    }

    /** Answers that mean "this server has no Budget collection yet". */
    private val UNKNOWN = setOf("unknown-collection", "bad-collection", "not-found", "unknown-kind")

    /** Answers that mean a change can't go up yet: it stays here and is sent again later. */
    private val WAIT = setOf("full", "too-big", "slow")

    // ---------------------------------------------------------------- kinds

    private class Kind<T : Rec>(val name: String, val table: Table<T>, val ser: KSerializer<T>) {
        fun data(r: T): JsonObject = buildJsonObject {
            json.encodeToJsonElement(ser, r).jsonObject.forEach { (k, v) -> if (k != "meta" && k != "id" && !(name == RECEIPT && (k in PRIVATE_RECEIPT || (k == "files" && !photosOn)))) put(k, v) }
            put("_kind", name)
        }

        fun fromData(id: String, d: JsonObject, rev: Long, share: String, owner: String): T? = try {
            val body = JsonObject(d.filterKeys { it != "_kind" && it != "_id" } + ("id" to JsonPrimitive(id)))
            val r = json.decodeFromJsonElement(ser, body)
            table.withMeta(r, Meta(remote = serverId(name, id), rev = rev, dirty = false, ownerId = owner, share = share))
        } catch (_: Exception) {
            null
        }
    }

    /** What a receipt keeps on this phone only: never sent (the old picture name and hash, and the text, which can hold shop and card details). */
    private val PRIVATE_RECEIPT = setOf("image", "hash", "text")

    private fun kinds(d: Data): List<Kind<*>> = listOf(
        Kind(ACCOUNT, d.accounts, Account.serializer()), Kind(CATEGORY, d.categories, Category.serializer()),
        Kind(GOAL, d.goals, Goal.serializer()), Kind(BILL, d.recurring, Recurring.serializer()),
        Kind(PLAN, d.plans, Plan.serializer()), Kind(RECEIPT, d.receipts, Receipt.serializer()), Kind(TXN, d.txns, Txn.serializer()),
    )

    private class Out(val kind: String, val id: String, val rev: Long, val deleted: Boolean, val data: JsonObject?, val share: String, val sent: Rec?)

    // ---------------------------------------------------------------- one sync

    private fun syncOnce(context: Context): String? {
        val client = Connect.client(context)
        val data = BudgetStore.get(context)
        val problems = ArrayList<String>()
        val all = kinds(data)
        photosOn = (client.hello()["features"] as? JsonArray)?.any { it.jsonPrimitive.contentOrNull == PHOTO_FEATURE } == true
        // a first sync (a new install, or joining again) looks at the server before sending anything
        if (since(context) == 0L) pull(context, client, data, all)

        val out = ArrayList<Out>()
        all.forEach { k -> collect(k, out) }
        // a receipt whose photo could not go up yet waits (its photo is not on the server for the record to name)
        val held = uploadPhotos(context, client, data, problems)
        if (held.isNotEmpty()) out.removeAll { it.kind == RECEIPT && it.id in held }
        data.tombs.dirty().forEach { t -> out.add(Out(t.kind, t.id, t.rev, true, null, "private", t)) }
        out.chunked(200).forEach { batch ->
            val body = buildJsonObject {
                put("lastWins", true)
                put("changes", JsonArray(batch.map { o ->
                    buildJsonObject {
                        put("c", BUDGET)
                        put("id", serverId(o.kind, o.id))
                        put("base", o.rev)
                        put("share", o.share)
                        put("deleted", o.deleted)
                        if (!o.deleted && o.data != null) put("data", o.data)
                    }
                }))
            }
            val results = client.call("POST", "/api/v1/sync", body).jsonObject["results"]?.jsonArray ?: JsonArray(emptyList())
            results.forEachIndexed { i, e ->
                val r = e.jsonObject
                val o = batch.getOrNull(i) ?: return@forEachIndexed
                val code = (r["error"] as? JsonPrimitive)?.contentOrNull
                when {
                    r["ok"]?.jsonPrimitive?.booleanOrNull == true -> sent(data, all, o, r["rev"]?.jsonPrimitive?.longOrNull ?: 0)
                    r["conflict"]?.jsonPrimitive?.booleanOrNull == true -> conflict(data, all, o, r["current"] as? JsonObject)
                    code != null && code in UNKNOWN -> throw org.plentysoftware.connect.ConnectClient.ConnectException(code, "")
                    code != null && code in WAIT -> problems += (r["message"] as? JsonPrimitive)?.contentOrNull ?: context.getString(R.string.bd_sync_wait)
                    else -> {
                        problems += (r["message"] as? JsonPrimitive)?.contentOrNull ?: context.getString(R.string.bd_sync_refused)
                        // not kept and not coming back: take the server's copy back
                        if (o.deleted) data.tombs.removeQuiet(o.id)
                    }
                }
            }
        }
        pull(context, client, data, all)
        downloadPhotos(context, client, data)
        return when (problems.size) {
            0 -> null
            1 -> problems[0]
            else -> problems[0] + " " + context.getString(R.string.bd_sync_more, problems.size - 1)
        }
    }

    private fun <T : Rec> collect(k: Kind<T>, out: MutableList<Out>) {
        k.table.dirty().forEach { r -> out.add(Out(k.name, r.id, r.meta.rev, false, k.data(r), r.meta.share.ifEmpty { "private" }, r)) }
    }

    @Suppress("UNCHECKED_CAST")
    private fun sent(data: Data, all: List<Kind<*>>, o: Out, rev: Long) {
        if (o.deleted) {
            data.tombs.removeQuiet(o.id)
            return
        }
        val k = all.first { it.name == o.kind } as Kind<Rec>
        val now = k.table.get(o.id) ?: return
        // changed again while it was going up: keep it to send again, with the server's new number
        val same = k.data(now) == o.data
        k.table.put(k.table.withMeta(now, now.meta.copy(remote = serverId(o.kind, o.id), rev = rev, dirty = !same)), changed = false)
    }

    @Suppress("UNCHECKED_CAST")
    private fun conflict(data: Data, all: List<Kind<*>>, o: Out, current: JsonObject?) {
        if (o.deleted) {
            data.tombs.removeQuiet(o.id)
            return
        }
        val k = all.first { it.name == o.kind } as Kind<Rec>
        val d = current?.get("data") as? JsonObject
        if (current == null || current["deleted"]?.jsonPrimitive?.booleanOrNull == true || d == null) {
            k.table.removeQuiet(o.id)
            return
        }
        k.fromData(o.id, d, current["rev"]?.jsonPrimitive?.longOrNull ?: 0, current["share"]?.jsonPrimitive?.contentOrNull ?: "private", "")?.let { k.table.put(checked(it), changed = false) }
    }

    // ---------------------------------------------------------------- everyone else's changes

    @Suppress("UNCHECKED_CAST")
    private fun pull(context: Context, client: org.plentysoftware.connect.ConnectClient, data: Data, all: List<Kind<*>>) {
        var since = since(context)
        var more = true
        while (more) {
            val answer = client.call("GET", "/api/v1/sync?c=$BUDGET&since=$since&limit=500").jsonObject
            val changes = answer["changes"]?.jsonArray ?: JsonArray(emptyList())
            changes.forEach { element ->
                val ch = element.jsonObject
                val sid = ch["id"]?.jsonPrimitive?.contentOrNull ?: return@forEach
                val kindName = sid.substringBefore('.', "")
                val id = sid.substringAfter('.', "")
                val k = all.firstOrNull { it.name == kindName } as Kind<Rec>? ?: return@forEach
                if (id.isEmpty()) return@forEach
                val d = ch["data"] as? JsonObject
                if (ch["deleted"]?.jsonPrimitive?.booleanOrNull == true || d == null) {
                    // a change of ours still waiting to go up is kept: it was made after what the server heard
                    if (k.table.get(id)?.meta?.dirty != true) k.table.removeQuiet(id)
                    return@forEach
                }
                val mine = k.table.get(id)
                if (mine != null && mine.meta.dirty) return@forEach
                val owner = ch["owner"]?.jsonPrimitive?.contentOrNull?.takeIf { it != client.personId } ?: ""
                val r = k.fromData(id, d, ch["rev"]?.jsonPrimitive?.longOrNull ?: 0, ch["share"]?.jsonPrimitive?.contentOrNull ?: "private", owner)?.let { checked(it) } ?: return@forEach
                if (r is Plan) dropDuplicatePlan(data, r)
                k.table.put(r, changed = false)
            }
            val until = answer["until"]?.jsonPrimitive?.longOrNull ?: since
            more = answer["more"]?.jsonPrimitive?.booleanOrNull == true && until > since
            since = until
            setSince(context, since)
        }
    }

    // ---------------------------------------------------------------- your other phone (no server)

    /** Every record here for Other ways to sync: "kind.id" -> its data, the same as goes to Plenty Connect (photos named). */
    fun phoneRecords(context: Context): Map<String, JsonObject> {
        val data = BudgetStore.get(context)
        val was = photosOn
        photosOn = true
        try {
            val out = LinkedHashMap<String, JsonObject>()
            @Suppress("UNCHECKED_CAST")
            kinds(data).forEach { k -> (k as Kind<Rec>).table.all().forEach { r -> out[serverId(k.name, r.id)] = JsonObject(k.data(r) + ("_id" to JsonPrimitive(r.id))) } }
            return out
        } finally {
            photosOn = was
        }
    }

    /** A record from your other phone: kept under the same id it has there. Returns the id, or null if it isn't understood. */
    @Suppress("UNCHECKED_CAST")
    fun phoneWrite(context: Context, localId: String?, d: JsonObject): String? {
        val data = BudgetStore.get(context)
        val kindName = d["_kind"]?.jsonPrimitive?.contentOrNull ?: return null
        val id = localId?.substringAfter('.', "")?.takeIf { it.isNotEmpty() } ?: d["_id"]?.jsonPrimitive?.contentOrNull ?: return null
        val k = kinds(data).firstOrNull { it.name == kindName } as Kind<Rec>? ?: return null
        val r = k.fromData(id, d, 0, "private", "")?.let { checked(it) } ?: return null
        if (r is Plan) dropDuplicatePlan(data, r)
        k.table.put(r)
        return serverId(kindName, id)
    }

    /** Deleted on your other phone: deleted here too (receipts' photos go with them, the same as deleting here). */
    fun phoneDelete(context: Context, localId: String) {
        val data = BudgetStore.get(context)
        val kindName = localId.substringBefore('.', "")
        val id = localId.substringAfter('.', "")
        kinds(data).firstOrNull { it.name == kindName }?.table?.remove(id)
    }

    /** A receipt that came from the server keeps only photos with a proper hash, and no more than four. */
    @Suppress("UNCHECKED_CAST")
    private fun <T : Rec> checked(r: T): T =
        if (r is Receipt) r.copy(files = r.files.filter { ReceiptPhotos.isHash(it.hash) && it.size <= ReceiptPhotos.MAX_BYTES }.take(ReceiptPhotos.MAX_PER_RECEIPT)) as T else r

    // ---------------------------------------------------------------- photos

    /**
     * Sends the photos of receipts waiting to go up (once each: the hash is the name, so the server keeps one copy).
     * Returns the receipts to hold back this time because a photo did not go.
     */
    private fun uploadPhotos(context: Context, client: org.plentysoftware.connect.ConnectClient, data: Data, problems: MutableList<String>): Set<String> {
        if (!photosOn) return emptySet()
        val done = HashSet(prefs(context).getStringSet("photos_up", emptySet()) ?: emptySet())
        val held = HashSet<String>()
        data.receipts.dirty().forEach { r ->
            for (p in r.files) {
                if (p.hash in done) continue
                val f = ReceiptPhotos.file(data, p.hash)?.takeIf { it.isFile } ?: continue
                try {
                    if (client.uploadFile(f, p.type) == p.hash) done.add(p.hash) else { held.add(r.id); break }
                } catch (e: org.plentysoftware.connect.ConnectClient.ConnectException) {
                    if (e.code in UNKNOWN) throw e
                    problems += e.message ?: context.getString(R.string.bd_sync_wait)
                    held.add(r.id)
                    break
                }
            }
        }
        prefs(context).edit().putStringSet("photos_up", done).apply()
        return held
    }

    /** Fetches photos of receipts that came from another phone, when "Keep receipt photos" is on. Quiet: what fails is tried next time. */
    private fun downloadPhotos(context: Context, client: org.plentysoftware.connect.ConnectClient, data: Data) {
        if (!photosOn || !BudgetPrefs(context).keepPhotos) return
        var left = MAX_DOWNLOADS
        for (r in data.receipts.all()) {
            for (p in r.files) {
                if (left <= 0) return
                if (ReceiptPhotos.has(data, p.hash)) continue
                left--
                data.photoDir.mkdirs()
                val tmp = java.io.File(data.photoDir, "${p.hash}.part")
                try {
                    tmp.outputStream().use { client.downloadStream("/api/v1/files/${p.hash}", it, p.hash) }
                    ReceiptPhotos.adopt(data, tmp, p.hash)
                } catch (_: Exception) {
                    tmp.delete()
                }
            }
        }
    }

    /** Two phones can each make a plan line for the same month, account and category: the older one goes. */
    private fun dropDuplicatePlan(data: Data, incoming: Plan) {
        data.plans.all().filter { it.id != incoming.id && it.key == incoming.key }.forEach { other ->
            if (other.updated <= incoming.updated) data.plans.remove(other.id)
        }
    }
}
