package com.mannco.legacy

import android.content.Context
import android.view.ViewGroup
import android.widget.LinearLayout
import android.widget.ScrollView
import com.google.android.material.dialog.MaterialAlertDialogBuilder
import org.json.JSONObject

fun showUserDialog(ctx: Context, resp: JSONObject) {
    val u = resp.o("user") ?: JSONObject()
    val prof = resp.o("profile") ?: JSONObject()
    val items = resp.a("items").objs()
    val box = vbox(16, 14)

    val head = hrow()
    head.add(avatarView(u, 64), w = d(64), h = d(64), end = 12)
    val col = LinearLayout(ctx)
    col.orientation = LinearLayout.VERTICAL
    col.addView(ctx.tv(u.s("display_name"), 17f, C.text, bold = true))
    col.addView(ctx.tv("@" + u.s("username"), 11.5f, C.muted))
    val pr = hrow()
    pr.add(ctx.pill(if (u.b("online")) "онлайн" else "офлайн", if (u.b("online")) C.ok else C.muted))
    col.addView(pr, LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = d(4) })
    head.addView(col, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
    box.add(head)

    if (u.s("bio").isNotEmpty()) box.add(ctx.tv(u.s("bio"), 12f, C.dim), top = 8)

    val stats = hrow()
    stats.add(ctx.pill("Ур. ${prof.i("level")}", C.text), end = 6)
    stats.add(ctx.pill("Предметов: ${prof.i("items_count")}"), end = 6)
    stats.add(ctx.pill("Дропов: ${prof.i("drops_count")}"), end = 6)
    stats.add(ctx.pill("Обменов: ${prof.i("trades_count")}"), end = 6)
    stats.add(ctx.pill("В игре: ${fmtPlay(prof.d("play_seconds"))}"), end = 6)
    box.add(stats, top = 8)

    box.add(ctx.tv("Инвентарь (${items.size})", 13f, C.text, bold = true), top = 12)
    if (items.isEmpty()) {
        box.add(ctx.tv("Инвентарь пуст", 12f, C.muted), top = 4)
    } else {
        items.take(60).forEach { it ->
            val row = hrow()
            row.add(itemIconView(it, 32), w = d(32), h = d(32), end = 8)
            row.add(ctx.tv(it.s("name"), 12f, rarityColor(it.s("rarity"))), weight = 1f)
            box.add(row, top = 5)
        }
        if (items.size > 60) {
            box.add(ctx.tv("Показаны первые 60 из ${items.size} предметов", 10.5f, C.muted), top = 6)
        }
    }

    val scroll = ScrollView(ctx)
    scroll.setBackgroundColor(C.bg)
    scroll.addView(box, android.widget.FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
    val h = (ctx.resources.displayMetrics.heightPixels * 0.72).toInt()
    scroll.layoutParams = ViewGroup.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, h)

    MaterialAlertDialogBuilder(ctx)
        .setView(scroll)
        .setNegativeButton("Закрыть", null)
        .show()
}
