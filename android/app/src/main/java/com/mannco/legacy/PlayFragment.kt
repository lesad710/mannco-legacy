package com.mannco.legacy

import android.os.Bundle
import android.view.Gravity
import android.view.LayoutInflater
import android.view.View
import android.view.ViewGroup
import android.widget.LinearLayout
import android.widget.TextView
import androidx.fragment.app.Fragment
import androidx.lifecycle.lifecycleScope
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.launch
import org.json.JSONArray
import org.json.JSONObject

class PlayFragment : Fragment() {
    private lateinit var root: LinearLayout
    private var loading = false

    override fun onCreateView(inflater: LayoutInflater, container: ViewGroup?, savedInstanceState: Bundle?): View {
        root = vbox(14, 12)
        return scrollWrap(root)
    }

    override fun onViewCreated(view: View, savedInstanceState: Bundle?) {
        super.onViewCreated(view, savedInstanceState)
        load()
    }

    private fun load() {
        if (loading || !isAdded || view == null) return
        loading = true
        RemoteLog.log("Play", "load start")
        val owner = viewLifecycleOwner
        owner.lifecycleScope.launch {
            try {
                val me = Api.getObj("/api/me")
                RemoteLog.log("Play", "me ok id=${me.i("id")} admin=${me.b("is_admin")}")
                if (!isAdded || view == null) return@launch
                (activity as? MainActivity)?.applyMe(me)
                val servers = Api.getArr("/api/servers").objs()
                RemoteLog.log("Play", "servers=${servers.size}")
                val invites = Api.getObj("/api/invites").a("pending").objs()
                RemoteLog.log("Play", "invites=${invites.size}")
                val mine = Api.getArr("/api/my-servers").objs()
                RemoteLog.log("Play", "myServers=${mine.size}, render start")
                if (!isAdded || view == null) return@launch
                render(me, servers, invites, mine)
                RemoteLog.log("Play", "render done")
            } catch (e: CancellationException) {
                // Normal when the fragment/view is replaced — never treat as an error.
                RemoteLog.log("Play", "load cancelled")
                throw e
            } catch (e: Exception) {
                RemoteLog.log("Play", "load error: ${e.javaClass.name}: ${e.message}")
                if (isAdded && view != null) renderError(e.message ?: "Ошибка загрузки")
            } catch (t: Throwable) {
                if (t is CancellationException) throw t
                RemoteLog.log("Play", "load fatal: ${t.javaClass.name}: ${t.message}")
                if (isAdded && view != null) renderError(t.message ?: "Ошибка загрузки")
            } finally {
                loading = false
            }
        }
    }

    private fun renderError(msg: String) {
        if (!isAdded || view == null) return
        val ctx = context ?: return
        root.removeAllViews()
        root.add(sectionTitle("Играть"))
        root.add(errorBox(msg))
        val retry = ctx.btn("Обновить", 1) { load() }
        root.add(retry, top = 10, w = ViewGroup.LayoutParams.WRAP_CONTENT)
    }

    private fun render(me: JSONObject, servers: List<JSONObject>, invites: List<JSONObject>, mine: List<JSONObject>) {
        if (!isAdded || view == null) return
        val ctx = context ?: return
        root.removeAllViews()
        val head = hrow()
        head.add(ctx.tv("Играть", 19f, C.text, bold = true), weight = 1f)
        head.add(ctx.btn("Обновить", 1) { load() }, w = ViewGroup.LayoutParams.WRAP_CONTENT)
        root.add(head)

        // --- invites
        if (invites.isNotEmpty()) {
            root.add(sectionTitle("Приглашения на серверы", invites.size), top = 8)
            invites.forEach { p -> root.add(inviteCard(p)) }
        }

        // --- my servers
        if (mine.isNotEmpty()) {
            root.add(sectionTitle("Мои серверы", mine.size), top = 8)
            mine.forEach { s -> root.add(myServerCard(s)) }
        }

        // --- public servers
        root.add(sectionTitle("Публичные серверы", servers.size), top = 8)
        if (servers.isEmpty()) {
            root.add(emptyBox("Серверы временно недоступны"))
        } else {
            servers.forEach { s -> root.add(publicServerCard(s)) }
        }

        // --- help
        root.add(sectionTitle("Как подключиться"), top = 10)
        val help = panelBox()
        help.add(ctx.tv("1. Нажми «Копировать» у нужного сервера.", 12f, C.dim))
        help.add(ctx.tv("2. На ПК открой TF2, вызови консоль клавишей ~ и вставь команду connect.", 12f, C.dim), top = 4)
        help.add(ctx.tv("3. Приватные серверы и приглашения видны только тебе — приглашение появится здесь автоматически.", 12f, C.dim), top = 4)
        help.add(ctx.tv("Android-приложение — нативный клиент лаунчера: аккаунт, серверы, инвентарь, магазин, обмены, друзья и админка.", 11f, C.muted), top = 8)
        root.add(help, top = 4)
    }

    private fun inviteCard(p: JSONObject): LinearLayout {
        val ctx = requireContext()
        val card = cardBox()
        val row = hrow()
        row.add(ctx.pill("приглашение", C.accentInk, C.accent), end = 6)
        row.add(ctx.pill(statusLabel(p.s("status")), if (p.b("online")) C.ok else C.dim), end = 6)
        row.add(ctx.pill(modeLabel(p.s("mode"))), end = 6)
        row.add(ctx.pill(p.s("map")))
        card.add(row)
        card.add(ctx.tv(p.s("name"), 15f, C.text, bold = true), top = 8)
        val inviter = p.o("inviter")
        val meta = ArrayList<String>()
        if (inviter != null) meta.add("Пригласил: ${inviter.s("display_name")} (@${inviter.s("username")})")
        if (p.s("mode") != "mvm") meta.add(if (p.i("bots") > 0) "${p.i("bots")} ботов" else "без ботов")
        meta.add(if (p.s("privacy") == "invite") "по приглашениям" else "публичный")
        if (p.b("online")) meta.add("${p.i("players")}/${p.i("max_online")} игроков")
        card.add(ctx.tv(meta.joinToString(" · "), 11.5f, C.dim), top = 4)
        if (!p.b("online")) card.add(ctx.tv("Сервер сейчас " + statusLabel(p.s("status")).lowercase(), 11.5f, C.muted), top = 4)
        val btnRow = hrow()
        val id = p.i("invite_id")
        btnRow.add(ctx.btn("Принять", 0) { acceptInvite(id) }, weight = 1f, end = 6)
        btnRow.add(ctx.btn("Отклонить", 1) { declineInvite(id) }, weight = 1f, start = 6)
        card.add(btnRow, top = 10)
        return card
    }

    private fun myServerCard(s: JSONObject): LinearLayout {
        val ctx = requireContext()
        val card = cardBox()
        val row = hrow()
        val st = s.s("status")
        row.add(ctx.pill(statusLabel(st), if (st == "running") C.ok else if (st == "error") C.bad else C.dim), end = 6)
        row.add(ctx.pill(if (s.s("privacy") == "invite") "по приглашениям" else "публичный"), end = 6)
        row.add(ctx.pill(modeLabel(s.s("mode"))), end = 6)
        row.add(ctx.pill(s.s("map")))
        card.add(row)
        card.add(ctx.tv(s.s("name"), 15f, C.text, bold = true), top = 8)
        val meta = ArrayList<String>()
        if (s.s("mode") != "mvm") meta.add(if (s.i("bots") > 0) "${s.i("bots")} ботов" else "без ботов")
        if (s.b("online")) meta.add("${s.i("players")}/${s.i("max_online")} игроков")
        meta.add("до ${s.i("max_players")} игроков")
        card.add(ctx.tv(meta.joinToString(" · "), 11.5f, C.dim), top = 4)
        if (st == "error" && s.s("error").isNotEmpty()) card.add(ctx.tv("Ошибка: ${s.s("error")}", 11f, C.bad), top = 4)
        if (s.b("online")) {
            card.add(connectBox(s.s("connect")), top = 8)
        } else {
            card.add(ctx.tv(if (st == "starting") "Сервер запускается…" else if (st == "error") "Сервер не запустился" else "Сервер остановлен", 11.5f, C.muted), top = 6)
        }
        return card
    }

    private fun publicServerCard(s: JSONObject): LinearLayout {
        val ctx = requireContext()
        val card = cardBox()
        if (s.b("online")) {
            val row = hrow()
            row.add(ctx.pill("онлайн", C.ok), end = 6)
            if (s.s("map").isNotEmpty()) row.add(ctx.pill(s.s("map")), end = 6)
            row.add(ctx.pill("${s.i("players")}/${s.i("max_players")} игроков"), end = 6)
            if (s.s("version").isNotEmpty()) row.add(ctx.pill("v" + s.s("version")))
            card.add(row)
            card.add(ctx.tv(s.s("name").ifEmpty { s.s("title") }, 14f, C.text, bold = true), top = 8)
            if (s.s("note").isNotEmpty()) card.add(ctx.tv(s.s("note"), 11.5f, C.dim), top = 4)
            val cmd = "connect " + s.s("addr")
            card.add(connectBox(cmd), top = 8)
            val players = s.a("players_list").objs()
            if (players.isNotEmpty()) {
                card.add(ctx.tv("Сейчас играют: " + players.joinToString(", ") { it.s("name") }, 11f, C.muted), top = 6)
            }
        } else {
            val row = hrow()
            row.add(ctx.pill("офлайн"), end = 6)
            row.add(ctx.pill(s.s("addr"), C.muted))
            card.add(row)
            card.add(ctx.tv(s.s("title").ifEmpty { "Сервер" }, 14f, C.text, bold = true), top = 8)
            if (s.s("note").isNotEmpty()) card.add(ctx.tv(s.s("note"), 11.5f, C.dim), top = 4)
        }
        return card
    }

    private fun connectBox(cmd: String): LinearLayout {
        val ctx = requireContext()
        val box = LinearLayout(App.ctx)
        box.orientation = LinearLayout.HORIZONTAL
        box.gravity = Gravity.CENTER_VERTICAL
        box.setBackground(roundedBg(C.input, 8f, C.line, 1.2f))
        box.setPadding(d(10), d(8), d(8), d(8))
        val t = ctx.tv(cmd, 11.5f, C.text)
        t.setTypeface(android.graphics.Typeface.MONOSPACE)
        box.addView(t, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        val b = ctx.btn("Копировать", 0) { copyText(cmd) }
        b.textSize = 11f
        b.setPadding(d(10), d(6), d(10), d(6))
        box.addView(b, LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        return box
    }

    private fun acceptInvite(id: Int) {
        viewLifecycleOwner.lifecycleScope.launch {
            try {
                Api.post("/api/invites/$id/accept")
                toast("Приглашение принято")
                load()
            } catch (e: kotlinx.coroutines.CancellationException) { throw e }
            } catch (e: Exception) {
                toast(e.message ?: "Ошибка")
            }
        }
    }

    private fun declineInvite(id: Int) {
        viewLifecycleOwner.lifecycleScope.launch {
            try {
                Api.post("/api/invites/$id/decline")
                toast("Приглашение отклонено")
                load()
            } catch (e: kotlinx.coroutines.CancellationException) { throw e }
            } catch (e: Exception) {
                toast(e.message ?: "Ошибка")
            }
        }
    }
}
