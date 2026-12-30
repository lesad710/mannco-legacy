package com.mannco.legacy

import android.content.Context
import android.content.SharedPreferences
import android.os.Handler
import android.os.Looper
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.json.JSONArray
import org.json.JSONObject
import java.net.HttpURLConnection
import java.net.URL

class ApiException(message: String) : Exception(message)

object Api {
    const val BASE = "https://mannco.lesad710.duckdns.org"
    private const val PREFS = "mcl"
    private var prefs: SharedPreferences? = null

    @Volatile
    var token: String? = null
        private set

    var onUnauthorized: (() -> Unit)? = null

    fun init(ctx: Context) {
        val p = ctx.applicationContext.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
        prefs = p
        token = p.getString("token", null)
    }

    fun saveToken(t: String?) {
        token = t
        prefs?.edit()?.putString("token", t)?.apply()
    }

    fun isLoggedIn(): Boolean = !token.isNullOrEmpty()

    private suspend fun raw(
        method: String,
        path: String,
        body: ByteArray?,
        contentType: String?,
        auth: Boolean = true
    ): String = withContext(Dispatchers.IO) {
        val url = URL(if (path.startsWith("http")) path else BASE + path)
        val conn = url.openConnection() as HttpURLConnection
        try {
            conn.requestMethod = method
            conn.connectTimeout = 15000
            conn.readTimeout = 30000
            conn.setRequestProperty("Accept", "application/json")
            conn.setRequestProperty("User-Agent", "MannCoLegacyAndroid/1.0")
            val tk = token
            if (auth && !tk.isNullOrEmpty()) conn.setRequestProperty("Authorization", "Bearer $tk")
            if (body != null) {
                conn.doOutput = true
                conn.setRequestProperty("Content-Type", contentType ?: "application/json; charset=utf-8")
                conn.outputStream.use { it.write(body) }
            }
            val code = conn.responseCode
            val stream = if (code in 200..299) conn.inputStream else conn.errorStream
            val text = stream?.bufferedReader(Charsets.UTF_8)?.use { it.readText() } ?: ""
            if (code == 401 && auth) {
                saveToken(null)
                Handler(Looper.getMainLooper()).post { onUnauthorized?.invoke() }
                throw ApiException("Сессия истекла, войди заново")
            }
            if (code !in 200..299) {
                val msg = try {
                    JSONObject(text).optString("detail", "")
                } catch (e: Exception) {
                    ""
                }
                throw ApiException(msg.ifBlank { "Ошибка сервера ($code)" })
            }
            text
        } finally {
            conn.disconnect()
        }
    }

    private fun parse(text: String): Any {
        val t = text.trim()
        return if (t.startsWith("[")) JSONArray(t) else JSONObject(t.ifEmpty { "{}" })
    }

    suspend fun getAny(path: String, auth: Boolean = true): Any = parse(raw("GET", path, null, null, auth))
    suspend fun getObj(path: String, auth: Boolean = true): JSONObject = getAny(path, auth) as? JSONObject ?: JSONObject()
    suspend fun getArr(path: String, auth: Boolean = true): JSONArray = getAny(path, auth) as? JSONArray ?: JSONArray()
    suspend fun postObj(path: String, body: JSONObject = JSONObject(), auth: Boolean = true): Any =
        parse(raw("POST", path, body.toString().toByteArray(Charsets.UTF_8), null, auth))
    suspend fun post(path: String, body: JSONObject = JSONObject(), auth: Boolean = true): JSONObject =
        postObj(path, body, auth) as? JSONObject ?: JSONObject()
    suspend fun delete(path: String, auth: Boolean = true): JSONObject =
        parse(raw("DELETE", path, null, null, auth)) as? JSONObject ?: JSONObject()
    suspend fun uploadAvatar(bytes: ByteArray, mime: String): JSONObject =
        parse(raw("POST", "/api/me/avatar", bytes, mime.ifBlank { "image/png" })) as? JSONObject ?: JSONObject()

    fun imageUrl(it: JSONObject): String {
        val img = it.s("image")
        val key = it.s("item_key").ifEmpty { it.s("key") }
        val rel = img.ifEmpty { if (key.isNotEmpty()) "/static/icons/$key.png" else "" }
        if (rel.isEmpty()) return ""
        return if (rel.startsWith("http")) rel else BASE + (if (rel.startsWith("/")) rel else "/$rel")
    }

    fun avatarUrl(u: JSONObject?): String? {
        if (u == null) return null
        val id = u.i("id")
        val v = u.l("avatar_updated")
        if (id <= 0 || v <= 0L) return null
        return "$BASE/api/avatar/$id?v=$v"
    }
}

// ---- JSON helpers -----------------------------------------------------------

fun JSONObject.s(k: String): String = if (isNull(k)) "" else optString(k, "")
fun JSONObject.i(k: String): Int = optInt(k, 0)
fun JSONObject.l(k: String): Long = optLong(k, 0L)
fun JSONObject.d(k: String): Double = optDouble(k, 0.0)
fun JSONObject.b(k: String): Boolean = optBoolean(k, false)
fun JSONObject.o(k: String): JSONObject? = optJSONObject(k)
fun JSONObject.a(k: String): JSONArray = optJSONArray(k) ?: JSONArray()

fun JSONArray.objs(): List<JSONObject> {
    val out = ArrayList<JSONObject>(length())
    for (i in 0 until length()) optJSONObject(i)?.let { out.add(it) }
    return out
}

fun JSONArray.strs(): List<String> {
    val out = ArrayList<String>(length())
    for (i in 0 until length()) {
        val v = optString(i, "")
        if (v.isNotEmpty()) out.add(v)
    }
    return out
}
