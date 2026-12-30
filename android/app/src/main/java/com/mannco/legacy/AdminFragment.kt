package com.mannco.legacy

import android.os.Bundle
import android.text.Editable
import android.text.InputType
import android.text.TextWatcher
import android.view.Gravity
import android.view.LayoutInflater
import android.view.View
import android.view.ViewGroup
import android.widget.AdapterView
import android.widget.EditText
import android.widget.FrameLayout
import android.widget.LinearLayout
import androidx.fragment.app.Fragment
import androidx.lifecycle.lifecycleScope
import com.google.android.material.dialog.MaterialAlertDialogBuilder
import kotlinx.coroutines.launch
import org.json.JSONArray
import org.json.JSONObject

class AdminFragment : Fragment() {
    private lateinit var tabsHost: FrameLayout
    private lateinit var contentHost: FrameLayout
    private var section = "servers"

    // servers state
    private var serversList: List<JSONObject> = emptyList()
    private var options: JSONObject? = null
    private var limits: JSONObject? = null
    private var fName = ""
    private var fMode = "pub"
    private var fMap = ""
    private var fBots = 0
    private var fMax = ""
    private var fPrivacy = "public"
    private var fInvites = ""

    // users state
    private var usersList: List<JSONObject> = emptyList()
    private var adminStats: JSONObject? = null
    private var userQuery = ""

    override fun onCreateView(inflater: LayoutInflater, container: ViewGroup?, savedInstanceState: Bundle?): View {
        val ctx = App.ctx
        val root = LinearLayout(ctx)
        root.orientation = LinearLayout.VERTICAL
        root.setBackgroundColor(C.bg)
        val top = LinearLayout(ctx)
        top.orientation = LinearLayout.VERTICAL
        top.setPadding(d(14), d(10), d(14), d(6))
        tabsHost = FrameLayout(ctx)
        top.addView(tabsHost, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        root.addView(top, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        contentHost = FrameLayout(ctx)
        root.addView(contentHost, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f))
        return root
    }

    override fun onViewCreated(view: View, savedInstanceState: Bundle?) {
        super.onViewCreated(view, savedInstanceState)
        renderTabs()
        showSection()
    }

    private fun renderTabs() {
        tabsHost.removeAllViews()
        val row = chipRow(listOf("servers" to "Серверы", "users" to "Игроки"), section) { id ->
            if (id != section) {
                section = id
                renderTabs()
                showSection()
            }
        }
        tabsHost.addView(row, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
    }

    private fun setContent(v: View) {
        contentHost.removeAllViews()
        contentHost.addView(v, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
    }

    private fun showSection() {
        when (section) {
            "servers" -> {
                showServersPlaceholder()
                loadServers()
            }
            "users" -> {
                showUsersPlaceholder()
                loadUsers()
            }
        }
    }

    private fun placeholder(text: String): View {
        val b = vbox(14, 14)
        b.add(App.ctx.tv(text, 12f, C.muted))
        return scrollWrap(b)
    }

    // ============================================================ servers
    private fun showServersPlaceholder() {
        setContent(placeholder("Загрузка серверов…"))
    }

    private fun loadServers() {
        viewLifecycleOwner.lifecycleScope.launch {
            try {
                val d = Api.getObj("/api/admin/servers")
                serversList = d.a("servers").objs()
                options = d.o("options")
                limits = d.o("limits")
                if (section == "servers") renderServers()
            } catch (e: kotlinx.coroutines.CancellationException) { throw e }
            } catch (e: Exception) {
                if (section == "servers") {
                    val b = vbox(14, 14)
                    b.add(errorBox(e.message ?: "Ошибка загрузки серверов"))
                    b.add(App.ctx.btn("Повторить", 1) { loadServers() }, top = 10, w = ViewGroup.LayoutParams.WRAP_CONTENT)
                    setContent(scrollWrap(b))
                }
            }
        }
    }

    private fun modeConf(mode: String): JSONObject? {
        val modes = options?.a("modes") ?: return null
        for (m in modes.objs()) if (m.s("id") == mode) return m
        return null
    }

    private fun mapsFor(mode: String, bots: Int): List<String> {
        val opt = options ?: return emptyList()
        var maps = (opt.o("maps")?.a(mode) ?: JSONArray()).strs()
        if (mode != "mvm" && bots > 0) {
            val botMaps = opt.a("bot_maps").strs().toSet()
            maps = maps.filter { botMaps.contains(it) }
        }
        return maps
    }

    private fun syncMapSelection() {
        val maps = mapsFor(fMode, fBots)
        if (!maps.contains(fMap)) {
            val dm = modeConf(fMode)?.s("default_map") ?: ""
            fMap = if (maps.contains(dm)) dm else maps.firstOrNull() ?: ""
        }
    }

    private fun defaultMax(mode: String): Int {
        return modeConf(mode)?.i("default_players")?.takeIf { it > 0 } ?: 12
    }

    private fun renderServers() {
        val ctx = requireContext()
        val b = vbox(14, 10)
        val lim = limits ?: JSONObject()
        val opt = options
        if (opt == null) {
            b.add(ctx.tv("Загрузка…", 12f, C.muted))
            setContent(scrollWrap(b))
            return
        }
        val head = hrow()
        head.add(ctx.tv("Серверы", 18f, C.text, bold = true), weight = 1f)
        head.add(ctx.btn("Обновить", 1) { loadServers() })
        b.add(head)
        b.add(ctx.tv("Запущено: ${lim.i("active")}/${lim.i("max_total")} · до ${lim.i("max_per_owner")} серверов на админа", 11f, C.muted), top = 2)

        // ---------- create form
        val form = cardBox()
        form.add(ctx.tv("Новый сервер", 14f, C.text, bold = true), top = 0)

        val nameEt = ctx.input("Название сервера (например, Turbo MvM)", fName)
        nameEt.filters = arrayOf(android.text.InputFilter.LengthFilter(40))
        nameEt.addTextChangedListener(simpleWatcher { fName = it })
        form.add(nameEt, top = 10)

        form.add(ctx.tv("Режим", 11f, C.muted), top = 10)
        form.add(chipRow(listOf("pub" to "Паблик", "comp" to "6v6", "mvm" to "MvM"), fMode) { id ->
            if (id != fMode) {
                fMode = id
                fBots = 0
                fMax = ""
                val mc = modeConf(id)
                fMap = mc?.s("default_map") ?: ""
                syncMapSelection()
                renderServers()
            }
        }, top = 4)

        syncMapSelection()
        val maps = mapsFor(fMode, fBots)
        form.add(ctx.tv("Карта", 11f, C.muted), top = 10)
        if (maps.isEmpty()) {
            form.add(ctx.tv("Нет доступных карт", 12f, C.dim), top = 4)
        } else {
            val mapSp = ctx.spinner(maps, maps.indexOf(fMap).coerceAtLeast(0))
            mapSp.onItemSelectedListener = object : AdapterView.OnItemSelectedListener {
                override fun onItemSelected(parent: AdapterView<*>?, view: View?, position: Int, id: Long) {
                    val v = maps.getOrNull(position) ?: return
                    if (v != fMap) {
                        fMap = v
                        renderServers()
                    }
                }
                override fun onNothingSelected(parent: AdapterView<*>?) {}
            }
            form.add(mapSp, top = 4)
        }

        form.add(ctx.tv("Боты", 11f, C.muted), top = 10)
        if (fMode == "mvm") {
            form.add(ctx.tv("В MvM боты-роботы уже предусмотрены режимом", 12f, C.dim), top = 4)
        } else {
            val botOpts = listOf("нет") + (1..23).map { it.toString() }
            val botSp = ctx.spinner(botOpts, fBots.coerceIn(0, 23))
            botSp.onItemSelectedListener = object : AdapterView.OnItemSelectedListener {
                override fun onItemSelected(parent: AdapterView<*>?, view: View?, position: Int, id: Long) {
                    val prevZero = fBots == 0
                    if (fBots != position) {
                        fBots = position
                        if (prevZero != (fBots == 0)) {
                            syncMapSelection()
                            renderServers()
                        }
                    }
                }
                override fun onNothingSelected(parent: AdapterView<*>?) {}
            }
            form.add(botSp, top = 4)
        }

        val mc = modeConf(fMode)
        val minP = mc?.i("min_players")?.takeIf { it > 0 } ?: 1
        val maxP = mc?.i("max_players")?.takeIf { it > 0 } ?: 24
        form.add(ctx.tv("Лимит игроков ($minP–$maxP)", 11f, C.muted), top = 10)
        val maxEt = ctx.input("По умолчанию ${defaultMax(fMode)}", fMax, InputType.TYPE_CLASS_NUMBER)
        maxEt.addTextChangedListener(simpleWatcher { fMax = it })
        form.add(maxEt, top = 4)

        form.add(ctx.tv("Доступ", 11f, C.muted), top = 10)
        form.add(chipRow(listOf("public" to "Публичный", "invite" to "Приватный (по приглашениям)"), fPrivacy) { id ->
            if (id != fPrivacy) {
                fPrivacy = id
                renderServers()
            }
        }, top = 4)

        form.add(ctx.tv("Пригласить игроков (логины через запятую, необязательно)", 11f, C.muted), top = 10)
        val invEt = ctx.input("например, player1, player2", fInvites)
        invEt.addTextChangedListener(simpleWatcher { fInvites = it })
        form.add(invEt, top = 4)

        form.add(ctx.btn("Запустить сервер", 0) { createServer(nameEt, maxEt, invEt) }, top = 12)
        form.add(ctx.tv("Приватный сервер не показывается в общем списке — подключиться смогут только приглашённые игроки.", 10.5f, C.muted), top = 8)
        b.add(form, top = 6)

        // ---------- server list
        b.add(sectionTitle("Все серверы", serversList.size), top = 10)
        if (serversList.isEmpty()) b.add(emptyBox("Серверов пока нет. Создай первый!"))
        else serversList.forEach { s -> b.add(serverAdminCard(s, ctx), top = 6) }

        setContent(scrollWrap(b))
    }

    private fun simpleWatcher(cb: (String) -> Unit): TextWatcher {
        return object : TextWatcher {
            override fun beforeTextChanged(s: CharSequence?, start: Int, count: Int, after: Int) {}
            override fun onTextChanged(s: CharSequence?, start: Int, before: Int, count: Int) {}
            override fun afterTextChanged(s: Editable?) { cb(s?.toString() ?: "") }
        }
    }

    private fun serverAdminCard(s: JSONObject, ctx: android.content.Context): LinearLayout {
        val card = cardBox()
        val id = s.i("id")
        val st = s.s("status")
        val row = hrow()
        row.add(ctx.pill(statusLabel(st), if (st == "running") C.ok else if (st == "error") C.bad else C.dim), end = 6)
        row.add(ctx.pill(if (s.s("privacy") == "invite") "по приглашениям" else "публичный"), end = 6)
        row.add(ctx.pill(modeLabel(s.s("mode"))), end = 6)
        row.add(ctx.pill(s.s("map")))
        card.add(row)
        card.add(ctx.tv(s.s("name"), 15f, C.text, bold = true), top = 8)
        val meta = ArrayList<String>()
        meta.add("ID $id")
        if (s.s("mode") != "mvm") meta.add(if (s.i("bots") > 0) "${s.i("bots")} ботов" else "без ботов")
        if (s.b("online")) meta.add("${s.i("players")}/${s.i("max_online")} игроков")
        meta.add("до ${s.i("max_players")} игроков")
        val owner = s.o("owner")
        if (owner != null) meta.add("админ: ${owner.s("display_name")}")
        card.add(ctx.tv(meta.joinToString(" · "), 11.5f, C.dim), top = 4)
        if (st == "error" && s.s("error").isNotEmpty()) card.add(ctx.tv("Ошибка: ${s.s("error")}", 11f, C.bad), top = 4)
        if (s.b("online")) {
            val box = LinearLayout(ctx)
            box.orientation = LinearLayout.HORIZONTAL
            box.gravity = Gravity.CENTER_VERTICAL
            box.setBackground(roundedBg(C.input, 8f, C.line, 1.2f))
            box.setPadding(d(10), d(8), d(8), d(8))
            val cmd = s.s("connect")
            val t = ctx.tv(cmd, 11.5f, C.text)
            t.setTypeface(android.graphics.Typeface.MONOSPACE)
            box.addView(t, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            val cp = ctx.btn("Копировать", 0) { copyText(cmd) }
            cp.textSize = 11f
            cp.setPadding(d(10), d(6), d(10), d(6))
            box.addView(cp, LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT))
            card.add(box, top = 8)
        }

        val actions = hrow()
        if (st == "running" || st == "starting") {
            actions.add(ctx.btn("Остановить", 2) { serverAction(id, "stop") }, weight = 1f, end = 4, top = 10)
        } else {
            actions.add(ctx.btn("Запустить", 3) { serverAction(id, "start") }, weight = 1f, end = 4, top = 10)
        }
        val nextPriv = if (s.s("privacy") == "invite") "public" else "invite"
        actions.add(ctx.btn(if (nextPriv == "public") "В публичный" else "В приватный", 1) { setPrivacy(id, nextPriv) }, weight = 1f, start = 4, end = 4, top = 10)
        actions.add(ctx.btn("Удалить", 2) { deleteServer(id) }, w = ViewGroup.LayoutParams.WRAP_CONTENT, start = 4, top = 10)
        card.add(actions)

        val invRow = hrow()
        val invEt = ctx.input("Логины игроков через запятую")
        invRow.add(invEt, weight = 1f, end = 6)
        invRow.add(ctx.btn("Пригласить", 0) {
            val names = parseUsernames(invEt.text.toString())
            if (names.isEmpty()) { toast("Введи логин игрока"); return@btn }
            inviteUsers(id, names)
        })
        card.add(invRow, top = 10)

        val invs = s.a("invites").objs()
        if (invs.isNotEmpty()) {
            invs.forEach { i ->
                val u = i.o("user") ?: JSONObject()
                val r = hrow()
                r.add(ctx.tv("@${u.s("username")} · ${inviteStatusLabel(i.s("status"))}", 11.5f, if (i.s("status") == "accepted") C.ok else C.dim), weight = 1f, top = 6)
                r.add(ctx.btn("Отозвать", 1) { revokeInvite(id, i.i("id")) })
                card.add(r)
            }
        }
        return card
    }

    private fun parseUsernames(text: String): List<String> {
        return text.split(Regex("[\\s,;]+")).map { it.trim().trimStart('@') }.filter { it.isNotEmpty() }.distinct()
    }

    private fun createServer(nameEt: EditText, maxEt: EditText, invEt: EditText) {
        val name = nameEt.text.toString().trim()
        if (name.length < 2) { toast("Название сервера: минимум 2 символа"); return }
        syncMapSelection()
        if (fMap.isEmpty()) { toast("Выбери карту"); return }
        val mc = modeConf(fMode)
        val defaultP = mc?.i("default_players")?.takeIf { it > 0 } ?: 12
        val maxV = maxEt.text.toString().trim().toIntOrNull() ?: defaultP
        viewLifecycleOwner.lifecycleScope.launch {
            try {
                val body = JSONObject()
                    .put("name", name)
                    .put("mode", fMode)
                    .put("map", fMap)
                    .put("bots", if (fMode == "mvm") 0 else fBots)
                    .put("max_players", maxV)
                    .put("privacy", fPrivacy)
                    .put("invite_usernames", JSONArray(parseUsernames(invEt.text.toString())))
                val r = Api.post("/api/admin/servers", body)
                toast("Сервер «${r.s("name")}» запускается")
                fName = ""; fInvites = ""; fMax = ""; fBots = 0
                loadServers()
            } catch (e: kotlinx.coroutines.CancellationException) { throw e }
            } catch (e: Exception) {
                toast(e.message ?: "Ошибка создания сервера")
            }
        }
    }

    private fun serverAction(id: Int, action: String) {
        viewLifecycleOwner.lifecycleScope.launch {
            try {
                Api.post("/api/admin/servers/$id/$action")
                toast(if (action == "stop") "Сервер остановлен" else "Сервер запускается")
                loadServers()
            } catch (e: kotlinx.coroutines.CancellationException) { throw e }
            } catch (e: Exception) {
                toast(e.message ?: "Ошибка")
            }
        }
    }

    private fun setPrivacy(id: Int, privacy: String) {
        viewLifecycleOwner.lifecycleScope.launch {
            try {
                Api.post("/api/admin/servers/$id/privacy", JSONObject().put("privacy", privacy))
                toast(if (privacy == "invite") "Сервер теперь приватный" else "Сервер теперь публичный")
                loadServers()
            } catch (e: kotlinx.coroutines.CancellationException) { throw e }
            } catch (e: Exception) {
                toast(e.message ?: "Ошибка")
            }
        }
    }

    private fun deleteServer(id: Int) {
        MaterialAlertDialogBuilder(requireContext())
            .setTitle("Удалить сервер?")
            .setMessage("Сервер будет остановлен и удалён вместе с приглашениями.")
            .setPositiveButton("Удалить") { _, _ ->
                viewLifecycleOwner.lifecycleScope.launch {
                    try {
                        Api.delete("/api/admin/servers/$id")
                        toast("Сервер удалён")
                        loadServers()
                    } catch (e: kotlinx.coroutines.CancellationException) { throw e }
                    } catch (e: Exception) {
                        toast(e.message ?: "Ошибка")
                    }
                }
            }
            .setNegativeButton("Отмена", null)
            .show()
    }

    private fun inviteUsers(id: Int, names: List<String>) {
        viewLifecycleOwner.lifecycleScope.launch {
            try {
                val r = Api.post("/api/admin/servers/$id/invites", JSONObject().put("usernames", JSONArray(names)))
                toast(r.s("invite_message").ifEmpty { "Приглашение отправлено" })
                loadServers()
            } catch (e: kotlinx.coroutines.CancellationException) { throw e }
            } catch (e: Exception) {
                toast(e.message ?: "Ошибка приглашения")
            }
        }
    }

    private fun revokeInvite(id: Int, invId: Int) {
        viewLifecycleOwner.lifecycleScope.launch {
            try {
                Api.delete("/api/admin/servers/$id/invites/$invId")
                toast("Приглашение отозвано")
                loadServers()
            } catch (e: kotlinx.coroutines.CancellationException) { throw e }
            } catch (e: Exception) {
                toast(e.message ?: "Ошибка")
            }
        }
    }

    // ============================================================ users
    private fun showUsersPlaceholder() {
        setContent(placeholder("Загрузка игроков…"))
    }

    private fun loadUsers() {
        viewLifecycleOwner.lifecycleScope.launch {
            try {
                val users = Api.getArr("/api/admin/users").objs()
                val st = Api.getObj("/api/admin/stats")
                usersList = users
                adminStats = st
                if (section == "users") renderUsers()
            } catch (e: kotlinx.coroutines.CancellationException) { throw e }
            } catch (e: Exception) {
                if (section == "users") {
                    val b = vbox(14, 14)
                    b.add(errorBox(e.message ?: "Ошибка загрузки игроков"))
                    b.add(App.ctx.btn("Повторить", 1) { loadUsers() }, top = 10, w = ViewGroup.LayoutParams.WRAP_CONTENT)
                    setContent(scrollWrap(b))
                }
            }
        }
    }

    private fun renderUsers() {
        val ctx = requireContext()
        val b = vbox(14, 10)
        val st = adminStats ?: JSONObject()
        b.add(sectionTitle("Игроки", usersList.size))
        val stats = hrow()
        stats.add(ctx.pill("Всего: ${st.i("users")}"), end = 6)
        stats.add(ctx.pill("Онлайн: ${st.i("online")}", C.ok), end = 6)
        stats.add(ctx.pill("Бан: ${st.i("banned")}", C.bad), end = 6)
        stats.add(ctx.pill("Админов: ${st.i("admins")}"), end = 6)
        stats.add(ctx.pill("Предметов: ${st.i("inventories")}"))
        b.add(stats, top = 4)

        val searchRow = hrow()
        val ed = ctx.input("Фильтр по логину или нику", userQuery)
        searchRow.add(ed, weight = 1f, end = 6)
        searchRow.add(ctx.btn("Обновить", 1) { userQuery = ed.text.toString().trim(); loadUsers() })
        b.add(searchRow, top = 8)

        val q = userQuery.lowercase()
        val filtered = usersList.filter {
            q.isEmpty() || it.s("username").lowercase().contains(q) || it.s("display_name").lowercase().contains(q)
        }.take(60)
        if (filtered.isEmpty()) b.add(emptyBox("Никого не найдено"))
        filtered.forEach { u -> b.add(userAdminCard(u, ctx), top = 6) }
        if (usersList.size > filtered.size) {
            b.add(ctx.tv("Показаны первые ${filtered.size} из ${usersList.size}. Уточни фильтр, чтобы найти нужного игрока.", 10.5f, C.muted), top = 6)
        }
        setContent(scrollWrap(b))
    }

    private fun userAdminCard(u: JSONObject, ctx: android.content.Context): LinearLayout {
        val card = cardBox()
        val id = u.i("id")
        val row = hrow()
        row.add(avatarView(u, 40), w = d(40), h = d(40), end = 10)
        val col = LinearLayout(ctx)
        col.orientation = LinearLayout.VERTICAL
        col.addView(ctx.tv("${u.s("display_name")} · @${u.s("username")} · id $id", 12.5f, C.text, bold = true))
        val pills = hrow()
        pills.add(ctx.pill("${u.i("tokens")} ж.", C.coin), end = 4)
        pills.add(ctx.pill("предм.: ${u.i("inv_count")}"), end = 4)
        if (u.b("is_admin")) pills.add(ctx.pill("админ", C.accentInk, C.accent), end = 4)
        if (u.b("banned")) pills.add(ctx.pill("забанен", C.bad), end = 4)
        col.addView(pills, LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = d(4) })
        row.addView(col, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        card.add(row)

        val r1 = hrow()
        r1.add(ctx.btn("Жетоны", 0) { tokensDialog(u) }, weight = 1f, end = 4, top = 8)
        if (u.b("banned")) {
            r1.add(ctx.btn("Разбанить", 3) { banUser(u, false, "") }, weight = 1f, start = 4, end = 4, top = 8)
        } else {
            r1.add(ctx.btn("Забанить", 2) { banDialog(u) }, weight = 1f, start = 4, end = 4, top = 8)
        }
        r1.add(ctx.btn(if (u.b("is_admin")) "Снять админа" else "Сделать админом", 1) {
            toggleAdmin(u)
        }, weight = 1f, start = 4, top = 8)
        card.add(r1)

        val r2 = hrow()
        r2.add(ctx.btn("Выдать все предметы", 1) { giveAll(u) }, weight = 1f, end = 4, top = 8)
        r2.add(ctx.btn("Очистить инвентарь", 1) { clearInv(u) }, weight = 1f, start = 4, top = 8)
        card.add(r2)
        return card
    }

    private fun tokensDialog(u: JSONObject) {
        val ctx = requireContext()
        val wrap = vbox(16, 12)
        wrap.add(ctx.tv("${u.s("display_name")} (@${u.s("username")}), сейчас ${u.i("tokens")} ж.", 12f, C.dim))
        val amt = ctx.input("Сумма жетонов", "100", InputType.TYPE_CLASS_NUMBER)
        wrap.add(amt, top = 8)
        val row = hrow()
        row.add(ctx.btn("Начислить", 3) { tokensOp(u, amt, "add") }, weight = 1f, end = 4, top = 6)
        row.add(ctx.btn("Списать", 1) { tokensOp(u, amt, "sub") }, weight = 1f, start = 4, end = 4, top = 6)
        row.add(ctx.btn("Установить", 0) { tokensOp(u, amt, "set") }, weight = 1f, start = 4, top = 6)
        wrap.add(row)
        MaterialAlertDialogBuilder(ctx).setTitle("Жетоны игрока").setView(wrap).setNegativeButton("Закрыть", null).show()
    }

    private fun tokensOp(u: JSONObject, amt: EditText, op: String) {
        val v = amt.text.toString().trim().toIntOrNull()
        if (v == null || v < 0) { toast("Введи сумму"); return }
        val id = u.i("id")
        viewLifecycleOwner.lifecycleScope.launch {
            try {
                when (op) {
                    "add" -> Api.post("/api/admin/users/$id/tokens", JSONObject().put("delta", v).put("reason", "Админ-панель Android: начисление"))
                    "sub" -> Api.post("/api/admin/users/$id/tokens", JSONObject().put("delta", -v).put("reason", "Админ-панель Android: списание"))
                    else -> Api.post("/api/admin/users/$id/tokens", JSONObject().put("set_tokens", v).put("reason", "Админ-панель Android: установка баланса"))
                }
                toast("Готово")
                loadUsers()
            } catch (e: kotlinx.coroutines.CancellationException) { throw e }
            } catch (e: Exception) {
                toast(e.message ?: "Ошибка")
            }
        }
    }

    private fun banDialog(u: JSONObject) {
        val ctx = requireContext()
        val wrap = vbox(16, 12)
        wrap.add(ctx.tv("Причина бана для @${u.s("username")}", 12f, C.dim))
        val reason = ctx.input("Причина", "Нарушение правил")
        wrap.add(reason, top = 6)
        MaterialAlertDialogBuilder(ctx)
            .setTitle("Забанить игрока?")
            .setView(wrap)
            .setPositiveButton("Забанить") { _, _ -> banUser(u, true, reason.text.toString().trim()) }
            .setNegativeButton("Отмена", null)
            .show()
    }

    private fun banUser(u: JSONObject, ban: Boolean, reason: String) {
        viewLifecycleOwner.lifecycleScope.launch {
            try {
                Api.post("/api/admin/users/${u.i("id")}/ban", JSONObject().put("banned", ban).put("reason", reason))
                toast(if (ban) "Игрок забанен" else "Игрок разбанен")
                loadUsers()
            } catch (e: kotlinx.coroutines.CancellationException) { throw e }
            } catch (e: Exception) {
                toast(e.message ?: "Ошибка")
            }
        }
    }

    private fun toggleAdmin(u: JSONObject) {
        val flag = !u.b("is_admin")
        MaterialAlertDialogBuilder(requireContext())
            .setTitle(if (flag) "Выдать права администратора?" else "Снять права администратора?")
            .setMessage("@${u.s("username")} (${u.s("display_name")})")
            .setPositiveButton("Да") { _, _ ->
                viewLifecycleOwner.lifecycleScope.launch {
                    try {
                        Api.post("/api/admin/users/${u.i("id")}/admin", JSONObject().put("is_admin", flag))
                        toast(if (flag) "Права администратора выданы" else "Права администратора сняты")
                        loadUsers()
                    } catch (e: kotlinx.coroutines.CancellationException) { throw e }
                    } catch (e: Exception) {
                        toast(e.message ?: "Ошибка")
                    }
                }
            }
            .setNegativeButton("Отмена", null)
            .show()
    }

    private fun giveAll(u: JSONObject) {
        MaterialAlertDialogBuilder(requireContext())
            .setTitle("Выдать все предметы?")
            .setMessage("@${u.s("username")} получит все предметы TF2, которых у него ещё нет.")
            .setPositiveButton("Выдать") { _, _ ->
                viewLifecycleOwner.lifecycleScope.launch {
                    try {
                        Api.post("/api/admin/users/${u.i("id")}/items/all")
                        toast("Все предметы выданы")
                        loadUsers()
                    } catch (e: kotlinx.coroutines.CancellationException) { throw e }
                    } catch (e: Exception) {
                        toast(e.message ?: "Ошибка")
                    }
                }
            }
            .setNegativeButton("Отмена", null)
            .show()
    }

    private fun clearInv(u: JSONObject) {
        MaterialAlertDialogBuilder(requireContext())
            .setTitle("Очистить инвентарь?")
            .setMessage("Инвентарь @${u.s("username")} будет полностью очищен.")
            .setPositiveButton("Очистить") { _, _ ->
                viewLifecycleOwner.lifecycleScope.launch {
                    try {
                        Api.post("/api/admin/users/${u.i("id")}/inventory/clear")
                        toast("Инвентарь очищен")
                        loadUsers()
                    } catch (e: kotlinx.coroutines.CancellationException) { throw e }
                    } catch (e: Exception) {
                        toast(e.message ?: "Ошибка")
                    }
                }
            }
            .setNegativeButton("Отмена", null)
            .show()
    }
}
