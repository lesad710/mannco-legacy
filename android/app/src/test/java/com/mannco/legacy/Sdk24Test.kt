package com.mannco.legacy

import android.os.Looper
import org.junit.Assert.assertNotNull
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [24])
class Sdk24Test {
    @Test
    fun authAndMainInflateOnApi24() {
        Api.saveToken(null)
        val c1 = Robolectric.buildActivity(MainActivity::class.java).setup()
        shadowOf(Looper.getMainLooper()).idle()
        assertNotNull(c1.get())
        Api.saveToken("fake-token-for-layout-test")
        val c2 = Robolectric.buildActivity(MainActivity::class.java).setup()
        shadowOf(Looper.getMainLooper()).idle()
        assertNotNull(c2.get())
        Api.saveToken(null)
    }
}
