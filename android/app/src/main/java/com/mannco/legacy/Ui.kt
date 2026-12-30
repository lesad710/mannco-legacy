package com.mannco.legacy

import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.graphics.Color
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.net.Uri
import android.text.InputType
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.ArrayAdapter
import android.widget.EditText
import android.widget.FrameLayout
import android.widget.HorizontalScrollView
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.Spinner
import android.widget.TextView
import android.widget.Toast
import androidx.core.content.res.ResourcesCompat
import coil.load
import coil.transform.CircleCropTransformation
import org.json.JSONObject
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale
import kotlin.math.abs

object C {
    const val bg = 0xFF191512.toInt()
    const val panel = 0xFF231E19.toInt()
    const val card = 0xFF262019.toInt()
    const val line = 0xFF3A322A.toInt()
    const val text = 0xFFF2E8D5.toInt()
    const val dim = 0xFFB6A892.toInt()
    const val muted = 0xFF8C7F6C.toInt()
    const val accent = 0xFFCF6A32.toInt()
    const val accentInk = 0xFF1C1008.toInt()
    const val ok = 0xFF8AB85C.toInt()
    const val bad = 0xFFD9614F.toInt()
    const val coin = 0xFFE6B24C.toInt()
    const val input = 0xFF15110E.toInt()
    const val okBg = 0xFF3F5A2B.toInt()
    const val infoBg = 0xFF3A465C.toInt()
    const val warnBg = 0xFF6B4A22.toInt()
}

val KIND_RU = mapOf(
    "weapon" to "Оружие", "cosmetic" to "Косметика", "hat" to "Шапка",
    "taunt" to "Насмешка", "tool" to "Инструмент", "action" to "Действие", "other" to "Прочее"
)
val RARITY_RU = mapOf("common" to "Обычный", "uncommon" to "Необычный", "rare" to "Редкий", "legendary" to "Легендарный")
val RARITY_COLOR = mapOf(
    "common" to 0xFFB2B2B2.toInt(), "uncommon" to 0xFF70B04A.toInt(),
    "rare" to 0xFF5885A2.toInt(), "legendary" to 0xFFE2B13C.toInt()
)
val RARITY_ORDER = mapOf("legendary" to 1, "rare" to 2, "uncommon" to 3, "common" to 4)
val CLASS_RU = mapOf(
    "scout" to "Разведчик", "soldier" to "Солдат", "pyro" to "Поджигатель", "demoman" to "Подрывник",
    "heavy" to "Пулемётчик", "engineer" to "Инженер", "medic" to "Медик", "sniper" to "Снайпер", "spy" to "Шпион"
)
val CLASS_ORDER = mapOf(
    "scout" to 1, "soldier" to 2, "pyro" to 3, "demoman" to 4, "heavy" to 5,
    "engineer" to 6, "medic" to 7, "sniper" to 8, "spy" to 9
)
val SLOT_RU = mapOf(
    "primary" to "Основное оружие", "secondary" to "Доп. оружие", "melee" to "Ближний бой", "pda" to "PDA",
    "pda2" to "PDA 2", "building" to "Постройка", "head" to "Голова", "misc" to "Разное",
    "action" to "Действие", "taunt" to "Насмешка"
)
val SLOT_ORDER = mapOf(
    "primary" to 1, "secondary" to 2, "melee" to 3, "pda" to 4, "pda2" to 5,
    "building" to 6, "head" to 7, "misc" to 8, "action" to 9, "taunt" to 10
)
val SRV_MODE = mapOf("pub" to "Паблик", "mvm" to "MvM", "comp" to "6v6")
val SRV_STATUS = mapOf("running" to "работает", "starting" to "запускается", "stopped" to "остановлен", "error" to "ошибка")
val INVITE_STATUS = mapOf("pending" to "ждёт ответа", "accepted" to "принял", "declined" to "отклонил", "revoked" to "отозвано")
val TRADE_STATUS = mapOf("pending" to "ожидает", "accepted" to "принят", "declined" to "отклонён", "cancelled" to "отменён")

fun kindRu(k: String) = KIND_RU[k] ?: k
fun rarityRu(r: String) = RARITY_RU[r] ?: r
fun rarityColor(r: String) = RARITY_COLOR[r] ?: C.dim
fun modeLabel(m: String) = SRV_MODE[m] ?: m
fun statusLabel(s: String) = SRV_STATUS[s] ?: s
fun inviteStatusLabel(s: String) = INVITE_STATUS[s] ?: s
fun tradeStatusLabel(s: String) = TRADE_STATUS[s] ?: s

fun classesList(it: JSONObject): List<String> = it.a("classes").strs()
fun classesLabel(it: JSONObject): String {
    val cls = classesList(it)
    if (cls.isEmpty() || cls.size >= 9) return "Все классы"
    return cls.joinToString(", ") { CLASS_RU[it] ?: it }
}
fun itemClassKey(it: JSONObject): String {
    val cls = classesList(it)
    if (cls.isEmpty() || cls.size >= 9) return "all"
    return cls.minByOrNull { CLASS_ORDER[it] ?: 99 } ?: "all"
}
fun itemMetaLine(it: JSONObject): String {
    val parts = ArrayList<String>()
    val slot = it.s("slot")
    if (slot.isNotEmpty()) parts.add(SLOT_RU[slot] ?: slot)
    val cls = classesList(it)
    if (cls.isNotEmpty() && cls.size < 9) parts.add(classesLabel(it))
    return parts.joinToString(" · ")
}

fun d(v: Int): Int = (v * App.ctx.resources.displayMetrics.density).toInt()
fun d(v: Double): Int = (v * App.ctx.resources.displayMetrics.density).toInt()
fun dF(v: Float): Float = v * App.ctx.resources.displayMetrics.density

fun roundedBg(color: Int, radiusDp: Float = 10f, strokeColor: Int? = null, strokeDp: Float = 1.2f): GradientDrawable {
    val g = GradientDrawable()
    g.shape = GradientDrawable.RECTANGLE
    g.cornerRadius = dF(radiusDp)
    g.setColor(color)
    if (strokeColor != null) g.setStroke(dF(strokeDp).toInt().coerceAtLeast(1), strokeColor)
    return g
}

fun hueColor(h: Double): Int {
    val hue = (((h % 360.0) + 360.0) % 360.0).toFloat()
    return Color.HSVToColor(floatArrayOf(hue, 0.72f, 0.58f))
}

fun toast(msg: String) {
    Toast.makeText(App.ctx, msg, Toast.LENGTH_SHORT).show()
}

fun copyText(text: String) {
    val cm = App.ctx.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
    cm.setPrimaryClip(ClipData.newPlainText("MannCo Legacy", text))
    toast("Скопировано: $text")
}

fun openUrl(ctx: Context, url: String) {
    try {
        ctx.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(url)))
    } catch (e: Exception) {
        toast("Не удалось открыть ссылку")
    }
}

// ---- formatting -------------------------------------------------------------

private val fmtDateTime = SimpleDateFormat("dd.MM.yyyy HH:mm", Locale("ru"))

fun fmtDate(ts: Double): String {
    if (ts <= 0.0) return "—"
    return fmtDateTime.format(Date((ts * 1000).toLong()))
}

fun ago(ts: Double): String {
    if (ts <= 0.0) return "—"
    val sec = (System.currentTimeMillis() / 1000.0 - ts).toLong().coerceAtLeast(0)
    return when {
        sec < 60 -> "только что"
        sec < 3600 -> "${sec / 60} мин назад"
        sec < 86400 -> "${sec / 3600} ч назад"
        else -> "${sec / 86400} дн назад"
    }
}

fun fmtPlay(sec: Double): String {
    val s = sec.toLong().coerceAtLeast(0)
    return if (s >= 3600) "${s / 3600} ч ${(s % 3600) / 60} мин" else "${(s + 59) / 60} мин"
}

fun fmtHms(seconds: Long): String {
    val s = seconds.coerceAtLeast(0)
    return String.format(Locale.US, "%02d:%02d:%02d", s / 3600, (s % 3600) / 60, s % 60)
}

// ---- widgets ----------------------------------------------------------------

fun Context.tv(text: String = "", size: Float = 13f, color: Int = C.text, bold: Boolean = false): TextView {
    val t = TextView(this)
    t.text = text
    t.setTextColor(color)
    t.textSize = size
    t.typeface = if (bold) ResourcesCompat.getFont(this, R.font.unbounded_semibold)
    else Typeface.create("sans-serif", Typeface.NORMAL)
    t.setLineSpacing(0f, 1.12f)
    return t
}

/** kind: 0 primary (accent), 1 ghost, 2 red, 3 green */
fun Context.btn(text: String, kind: Int = 0, click: () -> Unit): TextView {
    val bgColor = when (kind) {
        0 -> C.accent
        2 -> 0xFF8E3E1E.toInt()
        3 -> 0xFF4E6B31.toInt()
        else -> 0xFF261F19.toInt()
    }
    val txtColor = if (kind == 0) C.accentInk else C.text
    val stroke = if (kind == 1) C.line else null
    val t = tv(text, 12f, txtColor, bold = true)
    t.gravity = Gravity.CENTER
    t.setBackground(roundedBg(bgColor, 8f, stroke, 1.2f))
    t.setPadding(d(14), d(10), d(14), d(10))
    t.isClickable = true
    t.isFocusable = true
    t.setOnClickListener { click() }
    return t
}

fun Context.pill(text: String, color: Int = C.dim, solidBg: Int? = null): TextView {
    val t = tv(text, 10.5f, color)
    t.setBackground(roundedBg(solidBg ?: 0xFF1D1814.toInt(), 20f, if (solidBg == null) C.line else null, 1f))
    t.setPadding(d(8), d(4), d(8), d(4))
    return t
}

fun Context.input(hint: String, value: String = "", inputType: Int = InputType.TYPE_CLASS_TEXT): EditText {
    val e = EditText(this)
    e.hint = hint
    e.setText(value)
    e.inputType = inputType
    e.setTextColor(C.text)
    e.setHintTextColor(C.muted)
    e.textSize = 13f
    e.setBackground(roundedBg(C.input, 8f, C.line, 1.2f))
    e.setPadding(d(12), d(10), d(12), d(10))
    e.isSingleLine = true
    return e
}

// ---- layout helpers ---------------------------------------------------------

fun vbox(padH: Int = 14, padV: Int = 12): LinearLayout {
    val l = LinearLayout(App.ctx)
    l.orientation = LinearLayout.VERTICAL
    l.setBackgroundColor(C.bg)
    l.setPadding(d(padH), d(padV), d(padH), d(padV))
    return l
}

fun hrow(): LinearLayout {
    val l = LinearLayout(App.ctx)
    l.orientation = LinearLayout.HORIZONTAL
    l.gravity = Gravity.CENTER_VERTICAL
    return l
}

fun cardBox(padH: Int = 14, padV: Int = 12): LinearLayout {
    val l = LinearLayout(App.ctx)
    l.orientation = LinearLayout.VERTICAL
    l.setBackground(roundedBg(C.card, 12f, C.line, 1.2f))
    l.setPadding(d(padH), d(padV), d(padH), d(padV))
    return l
}

fun panelBox(padH: Int = 14, padV: Int = 12): LinearLayout {
    val l = LinearLayout(App.ctx)
    l.orientation = LinearLayout.VERTICAL
    l.setBackground(roundedBg(C.panel, 12f, C.line, 1.2f))
    l.setPadding(d(padH), d(padV), d(padH), d(padV))
    return l
}

fun LinearLayout.add(
    v: View,
    weight: Float = 0f,
    top: Int = 0,
    start: Int = 0,
    end: Int = 0,
    bottom: Int = 0,
    w: Int = Int.MIN_VALUE,
    h: Int = ViewGroup.LayoutParams.WRAP_CONTENT
): View {
    // In a horizontal row a MATCH_PARENT child (especially with weight) steals the
    // whole row and pushes its siblings (inputs, titles, pills) off screen. Use
    // 0dp + weight for weighted horizontal children and WRAP_CONTENT otherwise;
    // in vertical containers the default stays MATCH_PARENT.
    val width = if (w != Int.MIN_VALUE) w else when {
        orientation == LinearLayout.HORIZONTAL && weight > 0f -> 0
        orientation == LinearLayout.HORIZONTAL -> ViewGroup.LayoutParams.WRAP_CONTENT
        else -> ViewGroup.LayoutParams.MATCH_PARENT
    }
    val lp = LinearLayout.LayoutParams(width, h)
    lp.weight = weight
    lp.setMargins(d(start), d(top), d(end), d(bottom))
    addView(v, lp)
    return v
}

fun LinearLayout.addW(
    v: View,
    weight: Float = 0f,
    top: Int = 0,
    start: Int = 0,
    end: Int = 0,
    bottom: Int = 0,
    w: Int = ViewGroup.LayoutParams.WRAP_CONTENT,
    h: Int = ViewGroup.LayoutParams.WRAP_CONTENT
): View {
    val lp = LinearLayout.LayoutParams(w, h)
    lp.weight = weight
    lp.setMargins(d(start), d(top), d(end), d(bottom))
    addView(v, lp)
    return v
}

fun LinearLayout.space(weight: Float = 1f): View {
    val v = View(App.ctx)
    val lp = LinearLayout.LayoutParams(0, 1)
    lp.weight = weight
    addView(v, lp)
    return v
}

fun LinearLayout.gap(h: Int) {
    val v = View(App.ctx)
    addView(v, LinearLayout.LayoutParams(1, d(h)))
}

fun scrollWrap(child: View): ScrollView {
    val sv = ScrollView(App.ctx)
    sv.isFillViewport = true
    sv.setBackgroundColor(C.bg)
    sv.overScrollMode = View.OVER_SCROLL_NEVER
    sv.addView(child, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
    return sv
}

fun chipRow(options: List<Pair<String, String>>, selected: String, onSelect: (String) -> Unit): HorizontalScrollView {
    val ctx = App.ctx
    val hs = HorizontalScrollView(ctx)
    hs.isHorizontalScrollBarEnabled = false
    val row = LinearLayout(ctx)
    row.orientation = LinearLayout.HORIZONTAL
    row.setPadding(0, 0, 0, 0)
    options.forEachIndexed { idx, (id, label) ->
        val active = id == selected
        val t = ctx.tv(label, 11.5f, if (active) C.accentInk else C.text, bold = true)
        t.gravity = Gravity.CENTER
        t.setBackground(if (active) roundedBg(C.accent, 20f) else roundedBg(0xFF261F19.toInt(), 20f, C.line, 1.2f))
        t.setPadding(d(13), d(8), d(13), d(8))
        t.isClickable = true
        t.setOnClickListener { onSelect(id) }
        val lp = LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT)
        lp.setMargins(if (idx == 0) 0 else d(7), 0, 0, 0)
        row.addView(t, lp)
    }
    hs.addView(row)
    return hs
}

fun Context.spinner(items: List<String>, selectedIndex: Int = 0): Spinner {
    val sp = Spinner(this)
    val adapter = ArrayAdapter(this, android.R.layout.simple_spinner_item, items)
    adapter.setDropDownViewResource(android.R.layout.simple_spinner_dropdown_item)
    sp.adapter = adapter
    if (items.isNotEmpty()) sp.setSelection(selectedIndex.coerceIn(0, items.size - 1))
    sp.setBackground(roundedBg(C.input, 8f, C.line, 1.2f))
    sp.setPadding(d(6), d(6), d(6), d(6))
    return sp
}

fun sectionTitle(text: String, count: Int? = null): LinearLayout {
    val ctx = App.ctx
    val row = LinearLayout(ctx)
    row.orientation = LinearLayout.HORIZONTAL
    row.gravity = Gravity.CENTER_VERTICAL
    row.setPadding(0, d(4), 0, d(4))
    val t = ctx.tv(text, 15f, C.text, bold = true)
    row.addView(t, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
    if (count != null) {
        row.addView(ctx.pill(count.toString()))
    }
    return row
}

fun emptyBox(text: String): TextView {
    val t = App.ctx.tv(text, 12f, C.muted)
    t.gravity = Gravity.CENTER
    t.setPadding(d(14), d(18), d(14), d(18))
    t.setBackground(roundedBg(0xFF201B16.toInt(), 12f, C.line, 1f))
    return t
}

fun errorBox(text: String): TextView {
    val t = App.ctx.tv(text, 12f, C.bad)
    t.gravity = Gravity.CENTER
    t.setPadding(d(14), d(14), d(14), d(14))
    t.setBackground(roundedBg(0xFF2A1C18.toInt(), 12f, 0xFF5A332A.toInt(), 1f))
    return t
}

fun avatarView(u: JSONObject?, sizeDp: Int = 40): FrameLayout {
    val ctx = App.ctx
    val size = d(sizeDp)
    val fl = FrameLayout(ctx)
    val hue = if (u != null) u.d("avatar_hue") else 20.0
    val bg = GradientDrawable()
    bg.shape = GradientDrawable.OVAL
    bg.setColor(hueColor(hue))
    fl.background = bg
    val name = ((u?.s("display_name") ?: "").ifEmpty { u?.s("username") ?: "?" }).trim()
    val init = ctx.tv(if (name.isEmpty()) "?" else name.substring(0, 1).uppercase(), (sizeDp * 0.42f).coerceAtLeast(10f), Color.WHITE, bold = true)
    init.gravity = Gravity.CENTER
    fl.addView(init, FrameLayout.LayoutParams(size, size))
    val iv = ImageView(ctx)
    iv.scaleType = ImageView.ScaleType.CENTER_CROP
    val url = Api.avatarUrl(u)
    if (url != null) {
        iv.load(url) {
            crossfade(true)
            transformations(CircleCropTransformation())
        }
        fl.addView(iv, FrameLayout.LayoutParams(size, size))
    }
    return fl
}

fun itemIconView(it: JSONObject, sizeDp: Int = 48): ImageView {
    val ctx = App.ctx
    val iv = ImageView(ctx)
    iv.layoutParams = LinearLayout.LayoutParams(d(sizeDp), d(sizeDp))
    iv.scaleType = ImageView.ScaleType.FIT_CENTER
    val url = Api.imageUrl(it)
    if (url.isNotEmpty()) {
        iv.load(url) { crossfade(true) }
    }
    return iv
}

fun ratingLine(it: JSONObject): String {
    val parts = ArrayList<String>()
    parts.add(kindRu(it.s("kind")))
    parts.add(rarityRu(it.s("rarity")))
    val meta = itemMetaLine(it)
    if (meta.isNotEmpty()) parts.add(meta)
    return parts.joinToString(" · ")
}

fun absDiff(a: Double, b: Double): Double = abs(a - b)
