package org.plentysoftware.budget

import org.junit.Assert.*
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import java.io.File
import java.time.LocalDate

class DataTest {
    @get:Rule val tmp = TemporaryFolder()
    private fun d(s: String) = LocalDate.parse(s)

    @Test fun savesAndReloads() {
        val dir = tmp.newFolder()
        val a = Data(dir)
        a.txns.put(Txn(id = "t1", type = Txn.EXPENSE, cents = 1250, account = "x", date = "2026-12-01"))
        val b = Data(dir)
        assertEquals(1250L, b.txns.get("t1")?.cents)
        assertTrue(b.txns.get("t1")!!.meta.dirty)
    }

    @Test fun replacesAndRemoves() {
        val t = Data(tmp.newFolder()).txns
        t.put(Txn(id = "t1", type = Txn.EXPENSE, cents = 100, account = "x", date = "2026-12-01"))
        t.put(Txn(id = "t1", type = Txn.EXPENSE, cents = 200, account = "x", date = "2026-12-01"))
        assertEquals(1, t.all().size)
        assertEquals(200L, t.get("t1")!!.cents)
        assertNotNull(t.remove("t1"))
        assertNull(t.remove("t1"))
        assertTrue(t.all().isEmpty())
    }

    @Test fun anUnreadableFileIsKeptNotOverwritten() {
        val dir = tmp.newFolder()
        File(dir, "transactions.json").writeText("{ not json")
        val t = Data(dir).txns
        assertTrue(t.all().isEmpty())
        assertEquals("{ not json", File(dir, "transactions.json.unreadable").readText())
    }

    @Test fun cleanPutKeepsCleanFlag() {
        val t = Data(tmp.newFolder()).txns
        t.put(Txn(id = "t1", type = Txn.EXPENSE, cents = 1, account = "x", date = "2026-12-01", meta = Meta(dirty = false, rev = 4)), changed = false)
        assertFalse(t.get("t1")!!.meta.dirty)
        assertTrue(t.dirty().isEmpty())
    }

    @Test fun phoneOnlyIsNeverSent() {
        val t = Data(tmp.newFolder()).txns
        t.put(Txn(id = "t1", type = Txn.EXPENSE, cents = 1, account = "x", date = "2026-12-01", meta = Meta(phoneOnly = true)))
        assertTrue(t.dirty().isEmpty())
    }

    @Test fun listenersHear() {
        val t = Data(tmp.newFolder()).txns
        var n = 0
        t.addListener { n++ }
        t.put(Txn(id = "t1", type = Txn.EXPENSE, cents = 1, account = "x", date = "2026-12-01"))
        assertEquals(1, n)
    }

    @Test fun starterBudgetStyle() {
        val data = Data(tmp.newFolder())
        data.seed(Starter.Style.BUDGET)
        assertEquals(listOf("Bills", "Spending", "Savings"), data.activeAccounts().map { it.name })
        assertEquals(1, data.accounts.all().count { it.daily })
        assertTrue(data.categories.all().any { it.kind == Category.INCOME })
        // seeding twice adds nothing
        data.seed(Starter.Style.SIMPLE)
        assertEquals(3, data.accounts.all().size)
    }

    @Test fun recurringBillsPostOnceEach() {
        val data = Data(tmp.newFolder())
        data.recurring.put(Recurring(id = "r1", title = "Internet", cents = 13500, account = "bills", repeat = Repeat.MONTHLY,
            next = "2026-10-04", dayOfMonth = 4, auto = true))
        assertEquals(3, data.processRecurring(d("2026-12-06")))
        assertEquals("2027-01-04", data.recurring.get("r1")!!.next)
        // running again does nothing
        assertEquals(0, data.processRecurring(d("2026-12-06")))
        assertEquals(3, data.txns.all().size)
        // two phones posting the same bill make the same ids, so a merge never doubles it
        val other = Data(tmp.newFolder())
        other.recurring.put(Recurring(id = "r1", title = "Internet", cents = 13500, account = "bills", repeat = Repeat.MONTHLY,
            next = "2026-10-04", dayOfMonth = 4, auto = true))
        other.processRecurring(d("2026-12-06"))
        assertEquals(data.txns.all().map { it.id }.toSet(), other.txns.all().map { it.id }.toSet())
    }

    @Test fun reminderOnlyBillsAreNotPosted() {
        val data = Data(tmp.newFolder())
        data.recurring.put(Recurring(id = "r1", title = "Rego", cents = 41230, account = "bills", repeat = Repeat.YEARLY,
            next = "2026-11-01", auto = false))
        assertEquals(0, data.processRecurring(d("2026-12-06")))
    }
}

class ReceiptPhotosTest {
    @get:Rule val tmp = TemporaryFolder()

    @Test fun hashIsTheNameAndIsChecked() {
        val bytes = ByteArray(300) { it.toByte() }
        val h = ReceiptPhotos.sha256(bytes)
        assertEquals(43, h.length)
        assertTrue(ReceiptPhotos.isHash(h))
        assertFalse(ReceiptPhotos.isHash("../../etc/passwd"))
        assertFalse(ReceiptPhotos.isHash(h + "a"))
    }

    @Test fun keepsOnePhotoOnceAndRefusesTooBig() {
        val d = Data(tmp.newFolder())
        val bytes = ByteArray(500) { (it * 7).toByte() }
        val a = ReceiptPhotos.put(d, bytes)!!
        val b = ReceiptPhotos.put(d, bytes)!!
        assertEquals(a.hash, b.hash)
        assertEquals(1, d.photoDir.listFiles()!!.size)
        assertTrue(ReceiptPhotos.has(d, a.hash))
        assertNull(ReceiptPhotos.put(d, ByteArray((ReceiptPhotos.MAX_BYTES + 1).toInt())))
    }

    @Test fun adoptRefusesAFileThatIsNotWhatItIsCalled() {
        val d = Data(tmp.newFolder())
        val good = ByteArray(100) { it.toByte() }
        val name = ReceiptPhotos.sha256(good)
        val bad = File(tmp.newFolder(), "x.part").apply { writeBytes(ByteArray(100) { 9 }) }
        assertFalse(ReceiptPhotos.adopt(d, bad, name))
        val ok = File(tmp.newFolder(), "y.part").apply { writeBytes(good) }
        assertTrue(ReceiptPhotos.adopt(d, ok, name))
        assertTrue(ReceiptPhotos.has(d, name))
    }

    @Test fun deletingAReceiptDropsItsPhotoButNotOneAnotherReceiptUses() {
        val d = Data(tmp.newFolder())
        val one = ReceiptPhotos.put(d, ByteArray(80) { 1 })!!
        val two = ReceiptPhotos.put(d, ByteArray(80) { 2 })!!
        d.receipts.put(Receipt(id = "a", date = "2026-12-01", files = listOf(one, two)))
        d.receipts.put(Receipt(id = "b", date = "2026-12-01", files = listOf(two)))
        d.receipts.remove("a")
        assertFalse(ReceiptPhotos.has(d, one.hash))
        assertTrue(ReceiptPhotos.has(d, two.hash))
    }

    @Test fun pruneRemovesPhotosNoReceiptNames() {
        val d = Data(tmp.newFolder())
        val kept = ReceiptPhotos.put(d, ByteArray(80) { 3 })!!
        val loose = ReceiptPhotos.put(d, ByteArray(80) { 4 })!!
        d.receipts.put(Receipt(id = "a", date = "2026-12-01", files = listOf(kept)))
        ReceiptPhotos.prune(d)
        assertTrue(ReceiptPhotos.has(d, kept.hash))
        assertFalse(ReceiptPhotos.has(d, loose.hash))
    }

    @Test fun anOldReceiptWithoutFilesStillLoads() {
        val json = kotlinx.serialization.json.Json { ignoreUnknownKeys = true }
        val r = json.decodeFromString(Receipt.serializer(), """{"id":"x1","shop":"IGA","date":"2026-12-01","totalCents":500}""")
        assertTrue(r.files.isEmpty())
    }
}
