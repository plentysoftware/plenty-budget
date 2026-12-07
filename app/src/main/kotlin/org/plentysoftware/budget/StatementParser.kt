package org.plentysoftware.budget

import java.time.LocalDate
import java.util.Locale

/**
 * Reads a statement or another app's export (CSV, QIF or OFX) into plain rows. Pure and tested. Money is whole cents:
 * money in is positive, money out negative. A line it can't read is left out, never guessed. Nothing is logged.
 */
object StatementParser {
    class Row(val date: LocalDate, val cents: Long, val note: String)

    fun parse(name: String, text: String): List<Row> {
        val body = text.removePrefix("﻿")
        val lower = name.lowercase(Locale.ROOT)
        return when {
            lower.endsWith(".qif") || body.trimStart().startsWith("!Type") -> qif(body)
            lower.endsWith(".ofx") || lower.endsWith(".qfx") || body.contains("<STMTTRN>", ignoreCase = true) -> ofx(body)
            else -> csv(body)
        }
    }

    private val months = listOf("jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec")

    /** Day first (Australian), then year first; two-digit years are 20xx. Null when it isn't a real date. */
    fun date(raw: String): LocalDate? {
        val t = raw.trim().replace('\'', '/')
        fun make(y: Int, m: Int, d: Int): LocalDate? = try {
            LocalDate.of(if (y < 100) 2000 + y else y, m, d)
        } catch (_: Exception) {
            null
        }
        Regex("""^(\d{4})[-/.](\d{1,2})[-/.](\d{1,2})""").find(t)?.let { return make(it.groupValues[1].toInt(), it.groupValues[2].toInt(), it.groupValues[3].toInt()) }
        Regex("""^(\d{4})(\d{2})(\d{2})""").find(t)?.let { return make(it.groupValues[1].toInt(), it.groupValues[2].toInt(), it.groupValues[3].toInt()) }
        Regex("""^(\d{1,2})[-/. ](\d{1,2})[-/. ](\d{4}|\d{2})""").find(t)?.let { return make(it.groupValues[3].toInt(), it.groupValues[2].toInt(), it.groupValues[1].toInt()) }
        Regex("""(?i)^(\d{1,2})[- ]?([a-z]{3})[a-z]*[- ,]*(\d{4}|\d{2})""").find(t)?.let {
            val m = months.indexOf(it.groupValues[2].lowercase(Locale.ROOT)) + 1
            return if (m == 0) null else make(it.groupValues[3].toInt(), m, it.groupValues[1].toInt())
        }
        return null
    }

    /** Text like "-1,234.50", "$12", "(12.50)", "12.50-" or "12,50" to signed cents; null when it isn't an amount. */
    fun cents(raw: String): Long? {
        var t = raw.trim().replace("$", "").replace(" ", "").replace(" ", "")
        if (t.isEmpty()) return null
        var neg = false
        if (t.startsWith("(") && t.endsWith(")")) { neg = true; t = t.substring(1, t.length - 1) }
        if (t.endsWith("-")) { neg = true; t = t.dropLast(1) }
        if (t.startsWith("-")) { neg = !neg; t = t.drop(1) }
        if (t.startsWith("+")) t = t.drop(1)
        t = t.removeSuffix("CR").removeSuffix("DR")
        // the last . or , is the decimal mark when one or two digits follow it
        val last = Math.max(t.lastIndexOf('.'), t.lastIndexOf(','))
        val whole: String
        val frac: String
        if (last >= 0 && t.length - last - 1 in 1..2) { whole = t.substring(0, last); frac = t.substring(last + 1) } else { whole = t; frac = "" }
        val digits = whole.replace(".", "").replace(",", "")
        if (digits.isEmpty() || !digits.all { it.isDigit() } || !frac.all { it.isDigit() } || digits.length > 12) return null
        val v = digits.toLong() * 100 + (frac + "0").take(2).toLong()
        return if (neg) -v else v
    }

    // ---------------------------------------------------------------- CSV

    fun splitCsv(line: String, sep: Char): List<String> {
        val out = ArrayList<String>()
        val cur = StringBuilder()
        var quoted = false
        var i = 0
        while (i < line.length) {
            val c = line[i]
            when {
                quoted && c == '"' && i + 1 < line.length && line[i + 1] == '"' -> { cur.append('"'); i++ }
                c == '"' -> quoted = !quoted
                c == sep && !quoted -> { out.add(cur.toString().trim()); cur.setLength(0) }
                else -> cur.append(c)
            }
            i++
        }
        out.add(cur.toString().trim())
        return out
    }

    fun csv(text: String): List<Row> {
        val lines = text.lines().filter { it.isNotBlank() }
        if (lines.isEmpty()) return emptyList()
        val sep = listOf(',', ';', '\t').maxByOrNull { s -> lines.first().count { it == s } } ?: ','
        val head = splitCsv(lines.first(), sep).map { it.lowercase(Locale.ROOT) }
        fun col(vararg words: String) = head.indexOfFirst { h -> words.any { h.contains(it) } }
        val hasHeader = col("date") >= 0
        val dateCol = if (hasHeader) col("date") else 0
        val debit = if (hasHeader) col("debit", "withdrawal", "paid out", "money out") else -1
        val credit = if (hasHeader) col("credit", "deposit", "paid in", "money in") else -1
        var amountCol = if (hasHeader) col("amount", "value") else 1
        if (hasHeader && amountCol < 0 && debit < 0 && credit < 0) amountCol = -1
        val noteCol = if (hasHeader) col("description", "payee", "details", "memo", "narrative", "note", "name") else 2
        val out = ArrayList<Row>()
        for (l in lines.drop(if (hasHeader) 1 else 0)) {
            val f = splitCsv(l, sep)
            val d = f.getOrNull(dateCol)?.let { date(it) } ?: continue
            var c: Long? = null
            if (amountCol >= 0) c = f.getOrNull(amountCol)?.let { cents(it) }
            if (c == null && (debit >= 0 || credit >= 0)) {
                val dr = f.getOrNull(debit)?.let { cents(it) }?.let { Math.abs(it) } ?: 0L
                val cr = f.getOrNull(credit)?.let { cents(it) }?.let { Math.abs(it) } ?: 0L
                if (dr != 0L || cr != 0L) c = cr - dr
            }
            if (c == null || c == 0L) continue
            out.add(Row(d, c, (f.getOrNull(noteCol) ?: "").take(120)))
        }
        return out
    }

    // ---------------------------------------------------------------- QIF

    fun qif(text: String): List<Row> {
        val out = ArrayList<Row>()
        var d: LocalDate? = null
        var c: Long? = null
        var payee = ""
        var memo = ""
        fun flush() {
            val dd = d
            val cc = c
            if (dd != null && cc != null && cc != 0L) out.add(Row(dd, cc, payee.ifEmpty { memo }.take(120)))
            d = null; c = null; payee = ""; memo = ""
        }
        for (raw in text.lines()) {
            val l = raw.trimEnd()
            if (l.isEmpty() || l.startsWith("!")) continue
            when (l[0]) {
                'D' -> d = date(l.substring(1))
                'T', 'U' -> if (c == null) c = cents(l.substring(1))
                'P' -> payee = l.substring(1).trim()
                'M' -> memo = l.substring(1).trim()
                '^' -> flush()
            }
        }
        flush()
        return out
    }

    // ---------------------------------------------------------------- OFX

    fun ofx(text: String): List<Row> {
        val out = ArrayList<Row>()
        val blocks = Regex("""(?is)<STMTTRN>(.*?)(</STMTTRN>|(?=<STMTTRN>)|$)""").findAll(text)
        fun tag(block: String, name: String): String? =
            Regex("""(?is)<$name>\s*([^<\r\n]*)""").find(block)?.groupValues?.get(1)?.trim()
        for (b in blocks) {
            val s = b.groupValues[1]
            val d = tag(s, "DTPOSTED")?.let { date(it) } ?: continue
            val c = tag(s, "TRNAMT")?.let { cents(it) } ?: continue
            if (c == 0L) continue
            out.add(Row(d, c, (tag(s, "NAME") ?: tag(s, "MEMO") ?: "").replace("&amp;", "&").take(120)))
        }
        return out
    }
}
