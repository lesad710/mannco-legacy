package com.mannco.legacy

import android.content.Context
import android.os.Build
import android.util.Log
import org.json.JSONObject
import java.io.File
import java.net.HttpURLConnection
import java.net.URL
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

/**
 * Remote diagnostics: every important log line is sent to the backend immediately
 * (POST /api/client-log), and crash stack traces are uploaded before the process dies.
 */
object RemoteLog {
    private val lines = ArrayDeque<String>()
    private val lock = Any()

    @Volatile
    private var appVersion = "1.1.4"

    @Volatile
    private var deviceDesc = ""

    fun init(ctx: Context, version: String) {
        appVersion = version
        deviceDesc = try {
            val abis = Build.SUPPORTED_ABIS?.joinToString(",") ?: ""
            "${Build.MANUFACTURER} ${Build.MODEL} · Android ${Build.VERSION.RELEASE} (API ${Build.VERSION.SDK_INT}) · $abis"
        } catch (e: Throwable) {
            "unknown"
        }
        try {
            val pending = File(ctx.filesDir, "last_crash_unsent.txt")
            if (pending.exists()) {
                val text = pending.readText()
                pending.delete()
                Thread { post("crash", text, true) }.start()
            }
        } catch (_: Throwable) {
        }
    }

    private fun ts(): String = SimpleDateFormat("HH:mm:ss.SSS", Locale.US).format(Date())

    fun log(tag: String, msg: String) {
        val line = "${ts()} [$tag] $msg"
        synchronized(lock) {
            lines.addLast(line)
            while (lines.size > 100) lines.removeFirst()
        }
        try {
            Log.i("MCL-$tag", msg)
        } catch (_: Throwable) {
        }
        Thread { post("log", line, false) }.start()
    }

    /** Uploads a crash report synchronously (with a short timeout) so it reaches the server before exit. */
    fun crash(trace: String, ctx: Context? = null) {
        val recent = synchronized(lock) { lines.joinToString("\n") }
        val full = trace + "\n--- recent logs ---\n" + recent
        try {
            ctx?.let { File(it.filesDir, "last_crash_unsent.txt").writeText(full) }
        } catch (_: Throwable) {
        }
        val th = Thread { post("crash", full, true) }
        th.start()
        try {
            th.join(3500)
        } catch (_: Throwable) {
        }
    }

    private fun post(kind: String, message: String, includeUser: Boolean): Boolean {
        try {
            val conn = URL(Api.BASE + "/api/client-log").openConnection() as HttpURLConnection
            conn.requestMethod = "POST"
            conn.connectTimeout = 4000
            conn.readTimeout = 4000
            conn.doOutput = true
            conn.setRequestProperty("Content-Type", "application/json; charset=utf-8")
            conn.setRequestProperty("User-Agent", "MannCoLegacyAndroid/$appVersion")
            val tok = Api.token
            if (includeUser && !tok.isNullOrEmpty()) {
                conn.setRequestProperty("Authorization", "Bearer $tok")
            }
            val body = JSONObject()
                .put("platform", "android")
                .put("app_version", appVersion)
                .put("kind", kind)
                .put("message", message.take(19000))
                .put("device", deviceDesc)
                .put("client_ts", System.currentTimeMillis() / 1000.0)
            conn.outputStream.use { it.write(body.toString().toByteArray(Charsets.UTF_8)) }
            val code = conn.responseCode
            try {
                conn.inputStream?.close()
            } catch (_: Throwable) {
            }
            conn.disconnect()
            return code in 200..299
        } catch (e: Throwable) {
            return false
        }
    }
}
