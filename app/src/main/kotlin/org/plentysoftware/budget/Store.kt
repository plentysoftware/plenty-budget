package org.plentysoftware.budget

import kotlinx.serialization.KSerializer
import kotlinx.serialization.builtins.ListSerializer
import kotlinx.serialization.json.Json
import java.io.File

/**
 * One kind of record kept in one file in the app's private folder. Writes go to a temporary file first and are then
 * renamed over the old one, so a crash or a full phone never leaves half a file. Nothing is logged: amounts and names
 * stay out of every log.
 */
class Table<T : Rec>(
    private val file: File,
    private val serializer: KSerializer<T>,
    private val copy: (T, Meta) -> T,
) {
    private val json = Json { ignoreUnknownKeys = true; encodeDefaults = true }
    private val listSerializer = ListSerializer(serializer)
    private var items: MutableList<T>? = null
    private val listeners = mutableListOf<() -> Unit>()

    @Synchronized private fun load(): MutableList<T> {
        items?.let { return it }
        val read = try {
            if (file.exists()) json.decodeFromString(listSerializer, file.readText()).toMutableList() else mutableListOf()
        } catch (e: Exception) {
            // keep the unreadable file for recovery instead of overwriting it
            runCatching { file.copyTo(File(file.path + ".unreadable"), overwrite = true) }
            mutableListOf()
        }
        items = read
        return read
    }

    @Synchronized fun all(): List<T> = load().toList()
    @Synchronized fun get(id: String): T? = load().firstOrNull { it.id == id }

    /** Adds or replaces a record, marking it as changed here so it is sent on the next sync. */
    @Synchronized fun put(item: T, changed: Boolean = true) {
        val list = load()
        val next = if (changed) copy(item, item.meta.copy(dirty = true)) else item
        val i = list.indexOfFirst { it.id == item.id }
        if (i >= 0) list[i] = next else list.add(next)
        save(list)
    }

    @Synchronized fun putAll(batch: List<T>, changed: Boolean = true) {
        if (batch.isEmpty()) return
        val list = load()
        for (item in batch) {
            val next = if (changed) copy(item, item.meta.copy(dirty = true)) else item
            val i = list.indexOfFirst { it.id == item.id }
            if (i >= 0) list[i] = next else list.add(next)
        }
        save(list)
    }

    /** Told when a record is deleted here, so the deletion can go to Plenty Connect (see BudgetSync). */
    var onRemove: ((T) -> Unit)? = null

    @Synchronized fun remove(id: String): T? {
        val gone = removeQuiet(id) ?: return null
        onRemove?.invoke(gone)
        return gone
    }

    /** Deletes without telling anyone: for a deletion that came from the server. */
    @Synchronized fun removeQuiet(id: String): T? {
        val list = load()
        val i = list.indexOfFirst { it.id == id }
        if (i < 0) return null
        val gone = list.removeAt(i)
        save(list)
        return gone
    }

    /** The record with other sync details. */
    fun withMeta(item: T, meta: Meta): T = copy(item, meta)

    @Synchronized fun replaceAll(batch: List<T>) {
        val list = load()
        list.clear(); list.addAll(batch)
        save(list)
    }

    @Synchronized fun clear() = replaceAll(emptyList())

    @Synchronized fun dirty(): List<T> = load().filter { it.meta.dirty && !it.meta.phoneOnly }

    @Synchronized fun addListener(l: () -> Unit) { listeners.add(l) }
    @Synchronized fun removeListener(l: () -> Unit) { listeners.remove(l) }

    private fun save(list: List<T>) {
        file.parentFile?.mkdirs()
        val tmp = File(file.path + ".tmp")
        tmp.writeText(json.encodeToString(listSerializer, list))
        if (!tmp.renameTo(file)) {
            file.delete()
            if (!tmp.renameTo(file)) throw java.io.IOException("could not save")
        }
        val ls = listeners.toList()
        ls.forEach { it() }
    }
}
