package org.plentysoftware.budget

import android.graphics.Bitmap
import java.io.File
import java.security.MessageDigest
import java.util.Base64

/**
 * Receipt photos kept on this phone: one JPEG per photo in the "photos" folder, named by its SHA-256 (base64url), so
 * the same picture is never kept twice and a copy that arrives from the server or a backup is checked by its name.
 * Nothing here is ever logged.
 */
object ReceiptPhotos {
    const val TYPE = "image/jpeg"
    const val MAX_PER_RECEIPT = 4
    const val MAX_BYTES = 8L * 1024 * 1024
    private const val EDGE = 2000
    private val HASH = Regex("^[A-Za-z0-9_-]{43}$")

    fun isHash(s: String) = HASH.matches(s)

    fun file(data: Data, hash: String): File? = if (isHash(hash)) File(data.photoDir, "$hash.jpg") else null

    fun has(data: Data, hash: String) = file(data, hash)?.let { it.isFile && it.length() > 0 } == true

    fun sha256(bytes: ByteArray): String = Base64.getUrlEncoder().withoutPadding().encodeToString(MessageDigest.getInstance("SHA-256").digest(bytes))

    fun sha256(file: File): String {
        val md = MessageDigest.getInstance("SHA-256")
        file.inputStream().use { input ->
            val buf = ByteArray(64 * 1024)
            while (true) {
                val n = input.read(buf)
                if (n < 0) break
                md.update(buf, 0, n)
            }
        }
        return Base64.getUrlEncoder().withoutPadding().encodeToString(md.digest())
    }

    /** Keeps a picture (shrunk so its long side is at most 2000 px, JPEG) and says what it is, or null if it can't. */
    fun save(data: Data, bitmap: Bitmap): PhotoRef? = try {
        val scale = EDGE.toFloat() / Math.max(bitmap.width, bitmap.height)
        val small = if (scale < 1f) Bitmap.createScaledBitmap(bitmap, Math.max(1, (bitmap.width * scale).toInt()), Math.max(1, (bitmap.height * scale).toInt()), true) else bitmap
        val out = java.io.ByteArrayOutputStream()
        var q = 85
        small.compress(Bitmap.CompressFormat.JPEG, q, out)
        while (out.size() > MAX_BYTES && q > 40) { out.reset(); q -= 15; small.compress(Bitmap.CompressFormat.JPEG, q, out) }
        if (small !== bitmap) small.recycle()
        val bytes = out.toByteArray()
        if (bytes.isEmpty() || bytes.size > MAX_BYTES) null else put(data, bytes)
    } catch (_: Throwable) {
        null
    }

    /** Keeps picture bytes whose name must be their hash, when they are one (a JPEG, PNG or WebP no bigger than 8 MB). */
    fun put(data: Data, bytes: ByteArray, type: String = TYPE): PhotoRef? {
        if (bytes.isEmpty() || bytes.size > MAX_BYTES) return null
        val hash = sha256(bytes)
        val f = file(data, hash) ?: return null
        if (!f.isFile || f.length() != bytes.size.toLong()) {
            data.photoDir.mkdirs()
            val tmp = File(data.photoDir, "$hash.part")
            tmp.writeBytes(bytes)
            if (!tmp.renameTo(f)) { tmp.delete(); return null }
        }
        return PhotoRef(hash, type, bytes.size.toLong())
    }

    /** Takes a file that was just downloaded as the photo with this hash, once it is checked. */
    fun adopt(data: Data, tmp: File, hash: String): Boolean {
        val f = file(data, hash) ?: return false
        if (tmp.length() <= 0 || tmp.length() > MAX_BYTES || sha256(tmp) != hash) { tmp.delete(); return false }
        data.photoDir.mkdirs()
        if (!tmp.renameTo(f)) { tmp.delete(); return false }
        return true
    }

    /** Throws away photos no receipt names any more (a receipt deleted, a scan that was never saved). */
    fun prune(data: Data) {
        val keep = data.receipts.all().flatMap { r -> r.files.map { it.hash } }.toHashSet()
        data.photoDir.listFiles()?.forEach { f ->
            val n = f.name
            if (n.endsWith(".part")) { if (System.currentTimeMillis() - f.lastModified() > 60 * 60 * 1000L) f.delete(); return@forEach }
            if (n.endsWith(".jpg") && n.removeSuffix(".jpg") !in keep) f.delete()
        }
    }

    /** All of a receipt's photos that are here now. */
    fun here(data: Data, r: Receipt): List<Pair<PhotoRef, File>> = r.files.mapNotNull { p -> file(data, p.hash)?.takeIf { it.isFile }?.let { p to it } }
}
