package org.plentysoftware.budget

import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Canvas
import android.graphics.ColorMatrix
import android.graphics.ColorMatrixColorFilter
import android.graphics.Matrix
import android.graphics.Paint
import android.media.ExifInterface
import android.net.Uri
import com.googlecode.tesseract.android.TessBaseAPI
import java.io.File

/**
 * Reads the text off a photo of a receipt, on this phone. The photo is read from the uri, made bigger-text friendly
 * (upright, grey, more contrast), read by Tesseract and thrown away: nothing is saved and nothing leaves the phone.
 * Nothing the reader reads is written to a log.
 */
object ReceiptReader {
    private const val MAX_EDGE = 2600

    /** The folder Tesseract wants (it looks for tessdata/eng.traineddata inside it), made from the app's assets once. */
    private fun dataDir(c: Context): File? {
        val dir = File(c.filesDir, "reader")
        val file = File(dir, "tessdata/eng.traineddata")
        try {
            val size = c.assets.openFd("tessdata/eng.traineddata").use { it.length }
            if (!file.exists() || file.length() != size) {
                file.parentFile?.mkdirs()
                c.assets.open("tessdata/eng.traineddata").use { input -> file.outputStream().use { input.copyTo(it) } }
            }
        } catch (_: Exception) {
            return if (file.exists()) dir else null
        }
        return dir
    }

    fun available(c: Context): Boolean = dataDir(c) != null

    /** The picture, upright and no bigger than [MAX_EDGE], or null when it can't be opened. */
    fun load(c: Context, uri: Uri): Bitmap? {
        val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
        c.contentResolver.openInputStream(uri)?.use { BitmapFactory.decodeStream(it, null, bounds) }
        if (bounds.outWidth <= 0 || bounds.outHeight <= 0) return null
        var sample = 1
        while (Math.max(bounds.outWidth, bounds.outHeight) / (sample * 2) >= MAX_EDGE) sample *= 2
        val raw = c.contentResolver.openInputStream(uri)?.use { BitmapFactory.decodeStream(it, null, BitmapFactory.Options().apply { inSampleSize = sample }) } ?: return null
        val turn = try {
            c.contentResolver.openInputStream(uri)?.use {
                when (ExifInterface(it).getAttributeInt(ExifInterface.TAG_ORIENTATION, ExifInterface.ORIENTATION_NORMAL)) {
                    ExifInterface.ORIENTATION_ROTATE_90 -> 90f
                    ExifInterface.ORIENTATION_ROTATE_180 -> 180f
                    ExifInterface.ORIENTATION_ROTATE_270 -> 270f
                    else -> 0f
                }
            } ?: 0f
        } catch (_: Exception) {
            0f
        }
        return if (turn == 0f) raw else Bitmap.createBitmap(raw, 0, 0, raw.width, raw.height, Matrix().apply { postRotate(turn) }, true)
    }

    /** Grey with the contrast turned up: thermal paper is pale. */
    fun prepare(src: Bitmap): Bitmap {
        val out = Bitmap.createBitmap(src.width, src.height, Bitmap.Config.ARGB_8888)
        val grey = ColorMatrix().apply { setSaturation(0f) }
        val contrast = 1.6f
        val shift = (-0.5f * contrast + 0.5f) * 255f - 20f
        grey.postConcat(ColorMatrix(floatArrayOf(contrast, 0f, 0f, 0f, shift, 0f, contrast, 0f, 0f, shift, 0f, 0f, contrast, 0f, shift, 0f, 0f, 0f, 1f, 0f)))
        Canvas(out).drawBitmap(src, 0f, 0f, Paint().apply { colorFilter = ColorMatrixColorFilter(grey) })
        return out
    }

    /** The text in the picture, or null when the reader isn't there or fails. Slow: call it off the main thread. */
    fun read(c: Context, bitmap: Bitmap): String? {
        val dir = dataDir(c) ?: return null
        val api = TessBaseAPI()
        return try {
            if (!api.init(dir.absolutePath, "eng")) return null
            api.pageSegMode = TessBaseAPI.PageSegMode.PSM_AUTO
            api.setImage(prepare(bitmap))
            api.getUTF8Text()
        } catch (_: Throwable) {
            null
        } finally {
            try {
                api.recycle()
            } catch (_: Throwable) {
            }
        }
    }

    /** A category for a shop by its name, or "" when none fits. */
    fun categoryFor(shop: String): String {
        val s = shop.lowercase()
        fun has(vararg w: String) = w.any { s.contains(it) }
        return when {
            has("woolworths", "coles", "aldi", "iga", "foodworks", "costco", "harris farm", "fruit", "butcher", "bakery") -> "c_groceries"
            has("bp ", "shell", "ampol", "caltex", "7-eleven", "7 eleven", "united", "liberty", "puma", "petrol") -> "c_petrol"
            has("chemist", "pharmacy", "priceline", "medical", "doctor", "dental") -> "c_health"
            has("mcdonald", "kfc", "hungry jack", "domino", "subway", "cafe", "coffee", "bar ", "pub", "restaurant", "pizza", "sushi", "thai") -> "c_eating"
            has("bunnings", "kmart", "big w", "target", "officeworks", "jb hi", "k-mart") -> "c_daytoday"
            else -> ""
        }
    }
}
