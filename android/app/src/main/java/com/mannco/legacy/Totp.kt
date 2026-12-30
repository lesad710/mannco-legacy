package com.mannco.legacy

import android.content.Context
import java.io.ByteArrayOutputStream
import java.util.Locale
import javax.crypto.Mac
import javax.crypto.spec.SecretKeySpec

/** RFC 6238 TOTP (HMAC-SHA1, 30s, 6 digits) — the Android client doubles as the 2FA authenticator. */
object Totp {
    private const val ALPHABET = "ABCDEFGHIJKLMNOPQRSTUVWXYZ234567"

    fun base32Decode(input: String): ByteArray {
        val s = input.trim().replace("=", "").replace(" ", "").uppercase(Locale.US)
        val out = ByteArrayOutputStream()
        var buffer = 0
        var bits = 0
        for (ch in s) {
            val v = ALPHABET.indexOf(ch)
            if (v < 0) continue
            buffer = (buffer shl 5) or v
            bits += 5
            if (bits >= 8) {
                bits -= 8
                out.write((buffer shr bits) and 0xFF)
            }
        }
        return out.toByteArray()
    }

    fun code(secret: String, timeSec: Long = System.currentTimeMillis() / 1000L, period: Long = 30, digits: Int = 6): String {
        val key = base32Decode(secret)
        if (key.isEmpty()) return ""
        val counter = timeSec / period
        val msg = ByteArray(8)
        var c = counter
        for (i in 7 downTo 0) {
            msg[i] = (c and 0xFF).toByte()
            c = c shr 8
        }
        val mac = Mac.getInstance("HmacSHA1")
        mac.init(SecretKeySpec(key, "HmacSHA1"))
        val hash = mac.doFinal(msg)
        val off = hash[hash.size - 1].toInt() and 0x0F
        val bin = ((hash[off].toInt() and 0x7F) shl 24) or
                ((hash[off + 1].toInt() and 0xFF) shl 16) or
                ((hash[off + 2].toInt() and 0xFF) shl 8) or
                (hash[off + 3].toInt() and 0xFF)
        val mod = Math.pow(10.0, digits.toDouble()).toInt()
        return String.format(Locale.US, "%0${digits}d", bin % mod)
    }

    fun secondsLeft(period: Long = 30, nowMs: Long = System.currentTimeMillis()): Long = period - ((nowMs / 1000L) % period)
}

/** Local storage of TOTP secrets on the device, so the Android app can generate login codes offline. */
object TwoFaStore {
    private const val PREFS = "mcl_2fa"

    private fun prefs() = App.ctx.getSharedPreferences(PREFS, Context.MODE_PRIVATE)

    fun saveSecret(username: String, secret: String) {
        prefs().edit().putString("s_" + username.lowercase(Locale.US), secret).apply()
    }

    fun getSecret(username: String): String? =
        prefs().getString("s_" + username.lowercase(Locale.US), null)?.takeIf { it.isNotEmpty() }

    fun removeSecret(username: String) {
        prefs().edit().remove("s_" + username.lowercase(Locale.US)).apply()
    }
}
