package com.mannco.legacy

import android.content.Context
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.withContext
import org.json.JSONObject
import java.io.File
import java.io.IOException
import java.net.HttpURLConnection
import java.net.URL
import java.security.MessageDigest

data class UpdateInfo(
    val version: String,
    val url: String,
    val notes: String,
    val sha256: String,
    val size: Long
)

/** Self-update for the sideloaded Android client (check -> download -> verify SHA-256 -> installer). */
object Updater {
    private const val UPDATES_DIR = "updates"

    fun currentVersion(ctx: Context): String = try {
        ctx.packageManager.getPackageInfo(ctx.packageName, 0).versionName ?: "0.0.0"
    } catch (_: Throwable) {
        "0.0.0"
    }

    /** Numeric semver-ish comparison: 1.10.0 > 1.9.9, 1.2.0 == 1.2. */
    fun compareVersions(a: String, b: String): Int {
        fun parts(s: String): List<Int> = s.trim().removePrefix("v").removePrefix("V")
            .split(Regex("[^0-9]+"))
            .filter { it.isNotEmpty() }
            .map { it.toIntOrNull() ?: 0 }
        val pa = parts(a)
        val pb = parts(b)
        val n = maxOf(pa.size, pb.size)
        for (i in 0 until n) {
            val x = pa.getOrElse(i) { 0 }
            val y = pb.getOrElse(i) { 0 }
            if (x != y) return if (x > y) 1 else -1
        }
        return 0
    }

    fun isNewer(remote: String, current: String): Boolean = compareVersions(remote, current) > 0

    /** Parses /api/launcher/version?platform=android and returns update info only if newer. */
    fun parseUpdate(currentVersion: String, d: JSONObject): UpdateInfo? {
        val version = d.s("version").trim().removePrefix("v").removePrefix("V")
        if (version.isEmpty() || !isNewer(version, currentVersion)) return null
        val url = d.s("exe").trim()
        if (url.isEmpty()) return null
        return UpdateInfo(
            version = version,
            url = url,
            notes = d.s("notes"),
            sha256 = d.s("sha256").trim().lowercase(),
            size = d.l("size")
        )
    }

    suspend fun fetchUpdate(ctx: Context, currentOverride: String? = null): UpdateInfo? {
        val d = Api.getObj("/api/launcher/version?platform=android", auth = false)
        return parseUpdate(currentOverride ?: currentVersion(ctx), d)
    }

    fun resolveUrl(url: String): String = if (url.startsWith("http://") || url.startsWith("https://")) url else Api.BASE + (if (url.startsWith("/")) url else "/$url")

    fun updatesDir(ctx: Context): File = File(ctx.filesDir, UPDATES_DIR).apply { mkdirs() }

    fun sha256Hex(file: File): String {
        val md = MessageDigest.getInstance("SHA-256")
        file.inputStream().use { input ->
            val buf = ByteArray(16 * 1024)
            while (true) {
                val n = input.read(buf)
                if (n <= 0) break
                md.update(buf, 0, n)
            }
        }
        return md.digest().joinToString("") { "%02x".format(it) }
    }

    fun verify(file: File, info: UpdateInfo): Boolean {
        if (!file.isFile) return false
        if (info.size > 0 && file.length() != info.size) return false
        if (info.sha256.isNotEmpty()) {
            return try {
                sha256Hex(file).equals(info.sha256, ignoreCase = true)
            } catch (_: Throwable) {
                false
            }
        }
        // No hash advertised: at least require a plausible APK with a zip magic.
        return try {
            file.inputStream().use { ins ->
                val head = ByteArray(4)
                ins.read(head) == 4 && head[0] == 'P'.code.toByte() && head[1] == 'K'.code.toByte()
            }
        } catch (_: Throwable) {
            false
        }
    }

    private fun safeName(version: String): String = version.replace(Regex("[^0-9A-Za-z._-]"), "_").ifEmpty { "update" }

    suspend fun download(ctx: Context, info: UpdateInfo, onProgress: (Int) -> Unit): File = withContext(Dispatchers.IO) {
        val dir = updatesDir(ctx)
        val target = File(dir, "MannCoLegacy-${safeName(info.version)}.apk")
        if (verify(target, info)) {
            onProgress(100)
            return@withContext target
        }
        val part = File(dir, target.name + ".part")
        if (part.exists()) part.delete()
        val conn = (URL(resolveUrl(info.url)).openConnection() as HttpURLConnection).apply {
            requestMethod = "GET"
            connectTimeout = 20000
            readTimeout = 30000
            instanceFollowRedirects = true
            setRequestProperty("Accept", "application/vnd.android.package-archive, */*")
            setRequestProperty("User-Agent", "MannCoLegacyAndroid/${currentVersion(ctx)}")
        }
        try {
            val code = conn.responseCode
            if (code !in 200..299) throw IOException("Сервер вернул HTTP $code")
            val total = when {
                conn.contentLengthLong > 0 -> conn.contentLengthLong
                info.size > 0 -> info.size
                else -> -1L
            }
            val md = MessageDigest.getInstance("SHA-256")
            var readTotal = 0L
            var lastPct = -1
            onProgress(0)
            conn.inputStream.use { input ->
                part.outputStream().use { out ->
                    val buf = ByteArray(32 * 1024)
                    while (true) {
                        currentCoroutineContext().ensureActive()
                        val n = input.read(buf)
                        if (n <= 0) break
                        out.write(buf, 0, n)
                        md.update(buf, 0, n)
                        readTotal += n
                        if (total > 0) {
                            val pct = ((readTotal * 100) / total).toInt().coerceIn(0, 100)
                            if (pct != lastPct) {
                                lastPct = pct
                                onProgress(pct)
                            }
                        }
                    }
                }
            }
            if (info.size > 0 && part.length() != info.size) {
                val got = part.length()
                part.delete()
                throw IOException("Размер файла не совпадает ($got из ${info.size})")
            }
            if (info.sha256.isNotEmpty()) {
                val actual = md.digest().joinToString("") { "%02x".format(it) }
                if (!actual.equals(info.sha256, ignoreCase = true)) {
                    part.delete()
                    throw IOException("Контрольная сумма файла не совпадает")
                }
            }
            if (target.exists()) target.delete()
            if (!part.renameTo(target)) {
                part.copyTo(target, overwrite = true)
                part.delete()
            }
            // remove older downloads to free space
            dir.listFiles()?.filter { it.name != target.name }?.forEach { it.delete() }
            onProgress(100)
            target
        } catch (e: CancellationException) {
            try {
                part.delete()
            } catch (_: Throwable) {
            }
            throw e
        } catch (e: IOException) {
            try {
                part.delete()
            } catch (_: Throwable) {
            }
            throw e
        } catch (e: Exception) {
            try {
                part.delete()
            } catch (_: Throwable) {
            }
            throw IOException(e.message ?: "Ошибка загрузки", e)
        } finally {
            conn.disconnect()
        }
    }
}
