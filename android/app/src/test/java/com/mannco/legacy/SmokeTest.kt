package com.mannco.legacy

import android.os.Looper
import kotlinx.coroutines.runBlocking
import org.json.JSONObject
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [34])
class SmokeTest {
    private fun idle(ms: Long) {
        val end = System.currentTimeMillis() + ms
        while (System.currentTimeMillis() < end) {
            try {
                shadowOf(Looper.getMainLooper()).idle()
            } catch (t: Throwable) {
                System.err.println("MAIN LOOPER EXCEPTION: " + android.util.Log.getStackTraceString(t))
                throw t
            }
            Thread.sleep(25)
        }
    }

    @Test
    fun authScreenInflates() {
        Api.saveToken(null)
        val c = Robolectric.buildActivity(MainActivity::class.java).setup()
        idle(400)
        val a = c.get()
        assertNotNull(a)
        assertFalse(a.isFinishing)
    }

    @Test
    fun mainFlowWithLogin() {
        val app = RuntimeEnvironment.getApplication()
        assertNotNull(app)
        val res = runBlocking {
            Api.post("/api/login", JSONObject().put("username", "mcl_test_acc").put("password", "TestPass12345"), auth = false)
        }
        val tok = res.s("token")
        assertTrue("no token: $res", tok.isNotEmpty())
        Api.saveToken(tok)
        val c = Robolectric.buildActivity(MainActivity::class.java).setup()
        idle(3000)
        val a = c.get()
        assertFalse(a.isFinishing)
        for (id in listOf(R.id.nav_items, R.id.nav_social, R.id.nav_profile, R.id.nav_admin, R.id.nav_play)) {
            a.openTab(id)
            idle(2500)
            assertFalse("finishing after tab $id", a.isFinishing)
        }
        Api.saveToken(null)
    }

    @Test
    fun horizontalRowsAndNavLabelsAreUsable() {
        val ctx = RuntimeEnvironment.getApplication()
        // input + button in a horizontal row (chat send / search rows)
        val row = hrow()
        val ed = ctx.input("Сообщение…")
        val btn = ctx.btn("Отправить", 0) {}
        row.add(ed, weight = 1f, end = 6)
        row.add(btn)
        val wSpec = android.view.View.MeasureSpec.makeMeasureSpec(800, android.view.View.MeasureSpec.EXACTLY)
        val hSpec = android.view.View.MeasureSpec.makeMeasureSpec(0, android.view.View.MeasureSpec.UNSPECIFIED)
        row.measure(wSpec, hSpec)
        row.layout(0, 0, row.measuredWidth, row.measuredHeight)
        assertTrue("input is invisible: ${ed.measuredWidth}", ed.measuredWidth > 100)
        // Robolectric's font metrics are much narrower than a real device; the
        // button still must be non-zero (on device ~90dp including padding).
        assertTrue("send button is invisible: ${btn.measuredWidth}", btn.measuredWidth > 20)
        assertTrue("row overflows: ${ed.measuredWidth}+${btn.measuredWidth}", ed.measuredWidth + btn.measuredWidth <= 800)

        // several pills in one horizontal row must not hide each other
        val pills = hrow()
        val p1 = ctx.pill("Уровень 20")
        val p2 = ctx.pill("Предметов: 12")
        pills.add(p1, end = 6)
        pills.add(p2)
        pills.measure(wSpec, hSpec)
        pills.layout(0, 0, pills.measuredWidth, pills.measuredHeight)
        assertTrue(p1.measuredWidth in 1..400)
        assertTrue(p2.measuredWidth in 1..400)
        assertTrue(p1.measuredWidth + p2.measuredWidth < 800)

        // bottom navigation captions are proper UTF-8 Russian, not mojibake
        val nav = com.google.android.material.bottomnavigation.BottomNavigationView(
            android.view.ContextThemeWrapper(ctx, R.style.Theme_MannCo)
        )
        nav.inflateMenu(R.menu.bottom_nav)
        val titles = listOf(R.id.nav_play, R.id.nav_items, R.id.nav_social, R.id.nav_profile, R.id.nav_admin)
            .map { nav.menu.findItem(it).title.toString() }
        assertTrue("bad nav titles: $titles", titles == listOf("Играть", "Предметы", "Общение", "Профиль", "Админ"))
    }

    @Test
    fun rapidFragmentReplacementDoesNotCrash() {
        val res = runBlocking {
            Api.post("/api/login", JSONObject().put("username", "mcl_test_acc").put("password", "TestPass12345"), auth = false)
        }
        val tok = res.s("token")
        assertTrue("no token: $res", tok.isNotEmpty())
        Api.saveToken(tok)
        val c = Robolectric.buildActivity(MainActivity::class.java).setup()
        val a = c.get()
        // Replacing PlayFragment while its load coroutine is in flight must not
        // turn CancellationException into an error view on a detached fragment.
        repeat(3) {
            a.supportFragmentManager.beginTransaction()
                .replace(R.id.content, PlayFragment())
                .commitNow()
        }
        idle(2500)
        assertFalse(a.isFinishing)
        a.openTab(R.id.nav_items)
        a.openTab(R.id.nav_social)
        a.openTab(R.id.nav_play)
        idle(2500)
        assertFalse(a.isFinishing)
        Api.saveToken(null)
    }
}
