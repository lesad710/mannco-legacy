package com.mannco.legacy

import android.graphics.Typeface
import android.os.Bundle
import android.text.InputType
import android.view.Gravity
import android.view.LayoutInflater
import android.view.View
import android.view.ViewGroup
import android.widget.EditText
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import androidx.fragment.app.Fragment
import androidx.lifecycle.lifecycleScope
import com.google.android.material.dialog.MaterialAlertDialogBuilder
import kotlinx.coroutines.launch
import org.json.JSONObject
import java.net.URLEncoder

class SocialFragment : Fragment() {
    private lateinit var tabsHost: FrameLayout
    private lateinit var contentHost: FrameLayout
    private var section = "friends"
    private var searchQuery = ""

    // chats
    private var chatWith = -1
    private var chatOther: JSONObject? = null
    private var chatMessages: List<JSONObject> = emptyList()
    private var chatDraft = ""

    // forum
    private var forumOpenId = -1
    private var forumThread: JSONObject? = null
    private var forumDraftTitle = ""
    private var forumDraftBody = ""
    private var forumDraftReply = ""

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
        val row = chipRow(
            listOf("friends" to "Друзья", "trades" to "Обмены", "chats" to "Чаты", "forum" to "Форум"),
            section
        ) { id ->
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

    private fun loadingView(text: String): View {
        val b = vbox(14, 10)
        b.add(App.ctx.tv(text, 12f, C.muted))
        return scrollWrap(b)
    }

    private fun showSection() {
        when (section) {
            "friends" -> showFriends()
            "trades" -> showTrades()
            "chats" -> showChats()
            "forum" -> showForum()
        }
    }

    private fun mainActivity(): MainActivity? = activity as? MainActivity

    // ------------------------------------------------------------- friends
    private fun showFriends() {
        val ctx = requireContext()
        setContent(loadingView("Загрузка…"))
        viewLifecycleOwner.lifecycleScope.launch {
            try {
                val fr = Api.getObj("/api/friends")
                val search = if (searchQuery.isNotEmpty())
                    Api.getArr("/api/users/search?q=" + URLEncoder.encode(searchQuery, "UTF-8")).objs()
                else emptyList()

                val b = vbox(14, 10)
                b.add(sectionTitle("Друзья", fr.a("friends").length()))
                val searchRow = hrow()
                val ed = ctx.input("Найти игрока по логину или нику", searchQuery)
                searchRow.add(ed, weight = 1f, end = 6)
                searchRow.add(ctx.btn("Найти", 0) {
                    searchQuery = ed.text.toString().trim()
                    showFriends()
                })
                b.add(searchRow)

                val incoming = fr.a("incoming").objs()
                if (incoming.isNotEmpty()) {
                    b.add(sectionTitle("Заявки в друзья", incoming.size), top = 8)
                    incoming.forEach { e ->
                        val u = e.o("user") ?: JSONObject()
                        val card = cardBox()
                        val row = hrow()
                        row.add(avatarView(u, 44), w = d(44), h = d(44), end = 10)
                        val col = LinearLayout(ctx)
                        col.orientation = LinearLayout.VERTICAL
                        col.addView(ctx.tv(u.s("display_name"), 13.5f, C.text, bold = true))
                        col.addView(ctx.tv("@" + u.s("username"), 11f, C.muted))
                        row.addView(col, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
                        card.add(row)
                        val btns = hrow()
                        btns.add(ctx.btn("Принять", 0) { respondFriend(e.i("link_id"), true) }, weight = 1f, end = 4, top = 10)
                        btns.add(ctx.btn("Отклонить", 1) { respondFriend(e.i("link_id"), false) }, weight = 1f, start = 4, top = 10)
                        card.add(btns)
                        card.setOnClickListener { mainActivity()?.openUserProfile(u.i("id"), u) }
                        b.add(card, top = 6)
                    }
                }

                val outgoing = fr.a("outgoing").objs()
                if (outgoing.isNotEmpty()) {
                    b.add(sectionTitle("Исходящие заявки", outgoing.size), top = 8)
                    val card = cardBox()
                    outgoing.forEachIndexed { idx, e ->
                        val u = e.o("user") ?: JSONObject()
                        val row = hrow()
                        row.add(avatarView(u, 36), w = d(36), h = d(36), end = 8)
                        row.add(ctx.tv("${u.s("display_name")} @${u.s("username")}", 12.5f, C.dim), weight = 1f)
                        row.add(ctx.btn("Отменить", 1) { removeFriend(e.i("link_id"), "Отменить заявку?") })
                        card.add(row, top = if (idx == 0) 0 else 8)
                    }
                    b.add(card, top = 6)
                }

                val friends = fr.a("friends").objs()
                b.add(sectionTitle("Мои друзья", friends.size), top = 8)
                if (friends.isEmpty()) b.add(emptyBox("Пока нет друзей — найди игрока через поиск"))
                else {
                    val card = cardBox()
                    friends.forEachIndexed { idx, e ->
                        val u = e.o("user") ?: JSONObject()
                        val row = hrow()
                        row.add(avatarView(u, 40), w = d(40), h = d(40), end = 10)
                        val col = LinearLayout(ctx)
                        col.orientation = LinearLayout.VERTICAL
                        col.addView(ctx.tv(u.s("display_name"), 13f, C.text, bold = true))
                        col.addView(ctx.tv(if (u.b("online")) "● онлайн" else "○ офлайн", 10.5f, if (u.b("online")) C.ok else C.muted))
                        row.addView(col, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
                        row.addView(ctx.btn("Чат", 1) { startChat(u.i("id"), u) })
                        row.addView(ctx.btn("Профиль", 1) { mainActivity()?.openUserProfile(u.i("id"), u) })
                        card.add(row, top = if (idx == 0) 0 else 8)
                        row.setOnLongClickListener {
                            removeFriend(e.i("link_id"), "Удалить ${u.s("display_name")} из друзей?")
                            true
                        }
                    }
                    b.add(card, top = 6)
                    b.add(ctx.tv("Долгое нажатие на друга — удалить из друзей.", 10.5f, C.muted), top = 4)
                }

                if (searchQuery.isNotEmpty()) {
                    b.add(sectionTitle("Поиск: $searchQuery", search.size), top = 10)
                    if (search.isEmpty()) b.add(emptyBox("Никого не найдено"))
                    else {
                        val card = cardBox()
                        search.take(50).forEachIndexed { idx, u ->
                            val row = hrow()
                            row.add(avatarView(u, 40), w = d(40), h = d(40), end = 10)
                            val col = LinearLayout(ctx)
                            col.orientation = LinearLayout.VERTICAL
                            col.addView(ctx.tv(u.s("display_name"), 13f, C.text, bold = true))
                            col.addView(ctx.tv("@" + u.s("username"), 11f, C.muted))
                            row.addView(col, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
                            when (u.s("relation")) {
                                "friends" -> row.addView(ctx.pill("в друзьях", C.ok))
                                "outgoing" -> row.addView(ctx.pill("заявка отправлена"))
                                "incoming" -> row.addView(ctx.pill("хочет добавить", C.accent))
                                else -> row.addView(ctx.btn("Добавить", 0) { addFriend(u.s("username")) })
                            }
                            row.setOnClickListener { mainActivity()?.openUserProfile(u.i("id"), u) }
                            card.add(row, top = if (idx == 0) 0 else 8)
                        }
                        b.add(card, top = 6)
                    }
                }
                setContent(scrollWrap(b))
            } catch (e: kotlinx.coroutines.CancellationException) { throw e }
            } catch (e: Exception) {
                setContent(errorView("Ошибка загрузки: ${e.message}", "Повторить") { showFriends() })
            }
        }
    }

    private fun errorView(msg: String, btnText: String, retry: () -> Unit): View {
        val ctx = App.ctx
        val b = vbox(14, 10)
        b.add(errorBox(msg))
        b.add(ctx.btn(btnText, 1) { retry() }, top = 10, w = ViewGroup.LayoutParams.WRAP_CONTENT)
        return scrollWrap(b)
    }

    private fun addFriend(username: String) {
        viewLifecycleOwner.lifecycleScope.launch {
            try {
                val r = Api.post("/api/friends/request", JSONObject().put("username", username))
                toast(if (r.s("status") == "accepted") "Теперь вы друзья" else "Заявка отправлена")
                showFriends()
            } catch (e: kotlinx.coroutines.CancellationException) { throw e }
            } catch (e: Exception) {
                toast(e.message ?: "Ошибка")
            }
        }
    }

    private fun respondFriend(linkId: Int, accept: Boolean) {
        viewLifecycleOwner.lifecycleScope.launch {
            try {
                Api.post("/api/friends/respond", JSONObject().put("link_id", linkId).put("accept", accept))
                toast(if (accept) "Заявка принята" else "Заявка отклонена")
                showFriends()
            } catch (e: kotlinx.coroutines.CancellationException) { throw e }
            } catch (e: Exception) {
                toast(e.message ?: "Ошибка")
            }
        }
    }

    private fun removeFriend(linkId: Int, question: String) {
        MaterialAlertDialogBuilder(requireContext())
            .setTitle(question)
            .setPositiveButton("Да") { _, _ ->
                viewLifecycleOwner.lifecycleScope.launch {
                    try {
                        Api.delete("/api/friends/$linkId")
                        toast("Готово")
                        showFriends()
                    } catch (e: kotlinx.coroutines.CancellationException) { throw e }
                    } catch (e: Exception) {
                        toast(e.message ?: "Ошибка")
                    }
                }
            }
            .setNegativeButton("Отмена", null)
            .show()
    }

    // ------------------------------------------------------------- trades
    private fun showTrades() {
        val ctx = requireContext()
        setContent(loadingView("Загрузка…"))
        viewLifecycleOwner.lifecycleScope.launch {
            try {
                val t = Api.getObj("/api/trades")
                val b = vbox(14, 10)
                b.add(sectionTitle("Обмены"))
                val incoming = t.a("incoming").objs()
                val outgoing = t.a("outgoing").objs()
                val history = t.a("history").objs()

                b.add(sectionTitle("Входящие", incoming.size), top = 6)
                if (incoming.isEmpty()) b.add(emptyBox("Нет входящих предложений обмена"))
                else incoming.forEach { e -> b.add(tradeCard(e, true, ctx), top = 6) }

                b.add(sectionTitle("Исходящие", outgoing.size), top = 8)
                if (outgoing.isEmpty()) b.add(emptyBox("Ты не отправлял предложений обмена"))
                else outgoing.forEach { e -> b.add(tradeCard(e, false, ctx), top = 6) }

                b.add(sectionTitle("История", history.size), top = 8)
                if (history.isEmpty()) b.add(emptyBox("Обменов пока не было"))
                else {
                    val card = cardBox()
                    history.take(30).forEachIndexed { idx, e ->
                        val row = hrow()
                        val frm = e.o("from"); val to = e.o("to")
                        val st = e.s("status")
                        row.add(ctx.tv("#${e.i("id")} ${frm?.s("username") ?: "?"} → ${to?.s("username") ?: "?"}", 12f, C.dim), weight = 1f)
                        row.add(ctx.pill(tradeStatusLabel(st), if (st == "accepted") C.ok else C.muted))
                        card.add(row, top = if (idx == 0) 0 else 8)
                    }
                    b.add(card, top = 6)
                }
                b.add(ctx.tv("Новые обмены создаются на сайте; здесь можно принять, отклонить или отменить предложение.", 10.5f, C.muted), top = 8)
                setContent(scrollWrap(b))
            } catch (e: kotlinx.coroutines.CancellationException) { throw e }
            } catch (e: Exception) {
                setContent(errorView("Ошибка загрузки обменов: ${e.message}", "Повторить") { showTrades() })
            }
        }
    }

    private fun tradeCard(e: JSONObject, incoming: Boolean, ctx: android.content.Context): LinearLayout {
        val card = cardBox()
        val frm = e.o("from") ?: JSONObject()
        val to = e.o("to") ?: JSONObject()
        val head = hrow()
        val other = if (incoming) frm else to
        head.add(avatarView(other, 36), w = d(36), h = d(36), end = 8)
        val who = if (incoming) "От: ${frm.s("display_name")} (@${frm.s("username")})" else "Кому: ${to.s("display_name")} (@${to.s("username")})"
        head.add(ctx.tv(who, 13f, C.text, bold = true), weight = 1f)
        card.add(head)
        if (e.s("message").isNotEmpty()) card.add(ctx.tv("«${e.s("message")}»", 11.5f, C.dim), top = 6)

        val give = e.a("give").objs()
        val want = e.a("want").objs()
        addTradeItems(card, give, if (incoming) "Отдаёт тебе:" else "Ты отдаёшь:")
        addTradeItems(card, want, if (incoming) "Просит у тебя:" else "Ты просишь:")
        val gTok = e.i("give_tokens")
        val wTok = e.i("want_tokens")
        if (gTok > 0 || wTok > 0) {
            val parts = ArrayList<String>()
            if (gTok > 0) parts.add("${if (incoming) "Получаешь" else "Отдаёшь"} $gTok ж.")
            if (wTok > 0) parts.add("${if (incoming) "Отдаёшь" else "Получаешь"} $wTok ж.")
            card.add(ctx.tv(parts.joinToString(" · "), 11.5f, C.coin), top = 6)
        }
        card.add(ctx.tv("Создан: ${fmtDate(e.d("created_at"))}", 10.5f, C.muted), top = 6)

        val btns = hrow()
        val id = e.i("id")
        if (incoming) {
            btns.add(ctx.btn("Принять", 0) { tradeAction(id, "accept") }, weight = 1f, end = 4, top = 10)
            btns.add(ctx.btn("Отклонить", 1) { tradeAction(id, "decline") }, weight = 1f, start = 4, top = 10)
        } else {
            btns.add(ctx.btn("Отменить обмен", 1) { tradeAction(id, "cancel") }, weight = 1f, top = 10)
        }
        card.add(btns)
        return card
    }

    private fun addTradeItems(card: LinearLayout, list: List<JSONObject>, label: String) {
        if (list.isEmpty()) return
        val ctx = App.ctx
        card.add(ctx.tv(label, 11f, C.muted), top = 8)
        list.forEach { it ->
            val row = hrow()
            row.add(itemIconView(it, 30), w = d(30), h = d(30), end = 8)
            row.add(ctx.tv(it.s("name"), 12f, rarityColor(it.s("rarity"))), weight = 1f)
            card.add(row, top = 4)
        }
    }

    private fun tradeAction(id: Int, action: String) {
        val run = {
            viewLifecycleOwner.lifecycleScope.launch {
                try {
                    Api.post("/api/trades/$id/$action")
                    toast(
                        when (action) {
                            "accept" -> "Обмен принят"
                            "decline" -> "Обмен отклонён"
                            else -> "Обмен отменён"
                        }
                    )
                    mainActivity()?.refreshMe()
                    showTrades()
                } catch (e: kotlinx.coroutines.CancellationException) { throw e }
                } catch (e: Exception) {
                    toast(e.message ?: "Ошибка")
                }
            }
        }
        if (action == "accept") {
            MaterialAlertDialogBuilder(requireContext())
                .setTitle("Принять обмен?")
                .setMessage("Предметы и жетоны будут переданы сразу после подтверждения.")
                .setPositiveButton("Принять") { _, _ -> run() }
                .setNegativeButton("Отмена", null)
                .show()
        } else {
            run()
        }
    }

    // ------------------------------------------------------------- chats (ЛС)
    private fun startChat(userId: Int, user: JSONObject?) {
        chatWith = userId
        chatOther = user
        chatMessages = emptyList()
        section = "chats"
        renderTabs()
        showChats()
    }

    private fun showChats() {
        val ctx = requireContext()
        setContent(loadingView("Загрузка чатов…"))
        viewLifecycleOwner.lifecycleScope.launch {
            try {
                val list = Api.getObj("/api/chats")
                val convs = list.a("conversations").objs()
                if (chatWith > 0) {
                    val th = Api.getObj("/api/chats/$chatWith/messages")
                    chatOther = th.o("user") ?: chatOther
                    chatMessages = th.a("messages").objs()
                }
                val b = vbox(14, 10)
                if (chatWith > 0) {
                    val top = hrow()
                    top.add(ctx.btn("← Все чаты", 1) { chatWith = -1; chatOther = null; chatMessages = emptyList(); chatDraft = ""; showChats() }, end = 8)
                    val other = chatOther
                    if (other != null) {
                        top.add(avatarView(other, 32), w = d(32), h = d(32), end = 8)
                        val col = LinearLayout(ctx)
                        col.orientation = LinearLayout.VERTICAL
                        col.addView(ctx.tv(other.s("display_name"), 13f, C.text, bold = true))
                        col.addView(ctx.tv("@" + other.s("username"), 10.5f, C.muted))
                        top.addView(col, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
                    }
                    b.add(top)
                    if (chatMessages.isEmpty()) {
                        b.add(emptyBox("Сообщений пока нет — напиши первым!"), top = 6)
                    } else {
                        chatMessages.forEach { m ->
                            b.add(chatBubble(m), top = 6)
                        }
                    }
                    val inputRow = hrow()
                    val ed = ctx.input("Сообщение…", chatDraft)
                    ed.addTextChangedListener(simpleWatcher { chatDraft = it })
                    inputRow.add(ed, weight = 1f, end = 6)
                    inputRow.add(ctx.btn("Отправить", 0) {
                        val textBody = ed.text.toString().trim()
                        if (textBody.isEmpty()) return@btn
                        chatDraft = ""
                        viewLifecycleOwner.lifecycleScope.launch {
                            try {
                                Api.post("/api/chats/$chatWith/messages", JSONObject().put("body", textBody))
                                showChats()
                            } catch (e: kotlinx.coroutines.CancellationException) { throw e }
                            } catch (e: Exception) {
                                toast(e.message ?: "Ошибка отправки")
                            }
                        }
                    })
                    b.add(inputRow, top = 10)
                    val sc = scrollWrap(b)
                    setContent(sc)
                    sc.post { sc.fullScroll(View.FOCUS_DOWN) }
                } else {
                    b.add(sectionTitle("Чаты", convs.size))
                    val newRow = hrow()
                    val ed = ctx.input("Логин игрока, чтобы начать чат")
                    newRow.add(ed, weight = 1f, end = 6)
                    newRow.add(ctx.btn("Написать", 0) {
                        val q = ed.text.toString().trim()
                        if (q.isEmpty()) { toast("Введи логин игрока"); return@btn }
                        viewLifecycleOwner.lifecycleScope.launch {
                            try {
                                val res = Api.getArr("/api/users/search?q=" + URLEncoder.encode(q, "UTF-8")).objs()
                                val found = res.firstOrNull { it.s("username").equals(q, true) } ?: res.firstOrNull()
                                if (found == null) toast("Игрок не найден")
                                else startChat(found.i("id"), found)
                            } catch (e: kotlinx.coroutines.CancellationException) { throw e }
                            } catch (e: Exception) {
                                toast(e.message ?: "Ошибка поиска")
                            }
                        }
                    })
                    b.add(newRow, top = 4)
                    if (convs.isEmpty()) {
                        b.add(emptyBox("Диалогов пока нет — найди игрока по логину и напиши первым."), top = 8)
                    } else {
                        val card = cardBox()
                        convs.forEachIndexed { idx, c ->
                            val u = c.o("user") ?: JSONObject()
                            val last = c.o("last_message") ?: JSONObject()
                            val row = hrow()
                            row.add(avatarView(u, 40), w = d(40), h = d(40), end = 10)
                            val col = LinearLayout(ctx)
                            col.orientation = LinearLayout.VERTICAL
                            col.addView(ctx.tv(u.s("display_name"), 13f, C.text, bold = true))
                            val preview = (if (last.b("from_me")) "Ты: " else "") + last.s("body")
                            val pv = ctx.tv(preview, 11f, C.muted)
                            pv.maxLines = 1
                            col.addView(pv)
                            row.addView(col, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
                            if (c.i("unread") > 0) row.addView(ctx.pill(c.i("unread").toString(), C.accent))
                            row.setOnClickListener {
                                chatWith = c.i("user_id")
                                chatOther = u
                                chatMessages = emptyList()
                                showChats()
                            }
                            card.add(row, top = if (idx == 0) 0 else 10)
                        }
                        b.add(card, top = 8)
                    }
                    setContent(scrollWrap(b))
                }
            } catch (e: kotlinx.coroutines.CancellationException) { throw e }
            } catch (e: Exception) {
                setContent(errorView("Ошибка загрузки чатов: ${e.message}", "Повторить") { showChats() })
            }
        }
    }

    private fun chatBubble(m: JSONObject): View {
        val ctx = App.ctx
        val mine = m.b("from_me")
        val col = LinearLayout(ctx)
        col.orientation = LinearLayout.VERTICAL
        col.gravity = if (mine) Gravity.END else Gravity.START
        val bubble = ctx.tv(m.s("body"), 12.5f, if (mine) 0xFFFBF3E2.toInt() else C.text)
        bubble.maxWidth = (resources.displayMetrics.widthPixels * 0.78).toInt()
        bubble.setBackground(roundedBg(if (mine) 0xFFB8552B.toInt() else 0xFF2E2720.toInt(), 12f, if (mine) null else C.line, 1.2f))
        bubble.setPadding(d(11), d(8), d(11), d(8))
        col.addView(bubble, LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        val time = ctx.tv(fmtDate(m.d("created_at")) + (if (mine && m.b("read")) " · прочитано" else ""), 9.5f, C.muted)
        col.addView(time)
        val row = hrow()
        row.gravity = if (mine) Gravity.END else Gravity.START
        row.add(col, w = ViewGroup.LayoutParams.WRAP_CONTENT)
        return row
    }

    private fun simpleWatcher(cb: (String) -> Unit): android.text.TextWatcher {
        return object : android.text.TextWatcher {
            override fun beforeTextChanged(s: CharSequence?, start: Int, count: Int, after: Int) {}
            override fun onTextChanged(s: CharSequence?, start: Int, before: Int, count: Int) {}
            override fun afterTextChanged(s: android.text.Editable?) { cb(s?.toString() ?: "") }
        }
    }

    // ------------------------------------------------------------- forum
    private fun showForum() {
        val ctx = requireContext()
        setContent(loadingView("Загрузка форума…"))
        viewLifecycleOwner.lifecycleScope.launch {
            try {
                val list = Api.getObj("/api/forum/threads?limit=100")
                val threads = list.a("threads").objs()
                if (forumOpenId > 0) {
                    val th = Api.getObj("/api/forum/threads/$forumOpenId")
                    forumThread = th
                    if (section != "forum") return@launch
                    setContent(scrollWrap(forumThreadView(th, ctx)))
                } else {
                    forumThread = null
                    if (section != "forum") return@launch
                    setContent(scrollWrap(forumListView(list, threads, ctx)))
                }
            } catch (e: kotlinx.coroutines.CancellationException) { throw e }
            } catch (e: Exception) {
                if (forumOpenId > 0) { forumOpenId = -1; forumThread = null }
                setContent(errorView("Ошибка загрузки форума: ${e.message}", "Повторить") { showForum() })
            }
        }
    }

    private fun forumListView(list: JSONObject, threads: List<JSONObject>, ctx: android.content.Context): View {
        val b = vbox(14, 10)
        b.add(sectionTitle("Форум", list.i("total")))
        val form = cardBox()
        form.add(ctx.tv("Новая тема", 14f, C.text, bold = true))
        val titleEt = ctx.input("Заголовок темы", forumDraftTitle)
        titleEt.addTextChangedListener(simpleWatcher { forumDraftTitle = it })
        val bodyEt = ctx.input("О чём хочешь рассказать или спросить?", forumDraftBody)
        bodyEt.isSingleLine = false
        bodyEt.inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_MULTI_LINE
        bodyEt.minLines = 3
        bodyEt.gravity = Gravity.TOP
        bodyEt.addTextChangedListener(simpleWatcher { forumDraftBody = it })
        form.add(titleEt, top = 10)
        form.add(bodyEt, top = 8)
        form.add(ctx.btn("Создать тему", 0) {
            val title = titleEt.text.toString().trim()
            val text = bodyEt.text.toString().trim()
            if (title.length < 3) { toast("Заголовок темы: минимум 3 символа"); return@btn }
            if (text.isEmpty()) { toast("Напиши текст темы"); return@btn }
            viewLifecycleOwner.lifecycleScope.launch {
                try {
                    val r = Api.post("/api/forum/threads", JSONObject().put("title", title).put("body", text))
                    forumDraftTitle = ""; forumDraftBody = ""
                    forumOpenId = r.i("id")
                    forumThread = r
                    forumDraftReply = ""
                    toast("Тема создана")
                    showForum()
                } catch (e: kotlinx.coroutines.CancellationException) { throw e }
                } catch (e: Exception) {
                    toast(e.message ?: "Ошибка")
                }
            }
        }, top = 10)
        b.add(form, top = 4)

        b.add(sectionTitle("Темы", list.i("total")), top = 10)
        if (threads.isEmpty()) b.add(emptyBox("Тем пока нет. Создай первую!"))
        else threads.forEach { t ->
            val card = cardBox()
            val row = hrow()
            row.add(ctx.tv(t.s("title"), 14f, C.text, bold = true), weight = 1f)
            row.add(ctx.pill("${t.i("replies_count")} отв."))
            card.add(row)
            val preview = t.s("body").replace(Regex("\\s+"), " ").take(140)
            card.add(ctx.tv(preview + if (t.s("body").length > 140) "…" else "", 11.5f, C.dim), top = 4)
            val author = t.o("author")
            val meta = hrow()
            if (author != null) {
                meta.add(avatarView(author, 22), w = d(22), h = d(22), end = 6)
                meta.add(ctx.tv(author.s("display_name"), 11f, C.dim), end = 8)
            }
            meta.add(ctx.tv(ago(t.d("updated_at").takeIf { it > 0.0 } ?: t.d("created_at")), 10.5f, C.muted))
            card.add(meta, top = 6)
            card.setOnClickListener {
                forumOpenId = t.i("id")
                forumThread = null
                forumDraftReply = ""
                showForum()
            }
            b.add(card, top = 6)
        }
        return b
    }

    private fun forumThreadView(t: JSONObject, ctx: android.content.Context): View {
        val b = vbox(14, 10)
        b.add(ctx.btn("← К списку тем", 1) {
            forumOpenId = -1
            forumThread = null
            forumDraftReply = ""
            showForum()
        }, w = ViewGroup.LayoutParams.WRAP_CONTENT)
        val headCard = cardBox()
        val topRow = hrow()
        topRow.add(ctx.tv(t.s("title"), 16f, C.text, bold = true), weight = 1f)
        if (t.b("can_delete")) {
            topRow.add(ctx.btn("Удалить", 2) { confirmDeleteThread(t.i("id")) })
        }
        headCard.add(topRow)
        val author = t.o("author")
        val meta = hrow()
        if (author != null) {
            meta.add(avatarView(author, 26), w = d(26), h = d(26), end = 6)
            meta.add(ctx.tv("${author.s("display_name")} · @${author.s("username")}", 11.5f, C.dim), end = 8)
        }
        meta.add(ctx.tv(fmtDate(t.d("created_at")), 10.5f, C.muted))
        headCard.add(meta, top = 8)
        headCard.add(ctx.tv(t.s("body"), 12.5f, C.text), top = 8)
        b.add(headCard, top = 4)

        val replies = t.a("replies").objs()
        b.add(sectionTitle("Ответы", replies.size), top = 8)
        if (replies.isEmpty()) b.add(emptyBox("Ответов пока нет — будь первым!"))
        else replies.forEach { r ->
            val card = cardBox()
            val ra = r.o("author")
            val row = hrow()
            if (ra != null) {
                row.add(avatarView(ra, 24), w = d(24), h = d(24), end = 6)
                row.add(ctx.tv(ra.s("display_name"), 12f, C.text, bold = true), end = 8)
            }
            row.add(ctx.tv(fmtDate(r.d("created_at")), 10.5f, C.muted), weight = 1f)
            if (r.b("can_delete")) row.add(ctx.btn("Удалить", 1) { confirmDeleteReply(r.i("id")) })
            card.add(row)
            card.add(ctx.tv(r.s("body"), 12.5f, C.text), top = 6)
            b.add(card, top = 6)
        }
        val replyCard = cardBox()
        val replyEt = ctx.input("Текст ответа…", forumDraftReply)
        replyEt.isSingleLine = false
        replyEt.inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_MULTI_LINE
        replyEt.minLines = 2
        replyEt.gravity = Gravity.TOP
        replyEt.addTextChangedListener(simpleWatcher { forumDraftReply = it })
        replyCard.add(replyEt, top = 2)
        replyCard.add(ctx.btn("Ответить", 0) {
            val text = replyEt.text.toString().trim()
            if (text.isEmpty()) { toast("Напиши текст ответа"); return@btn }
            forumDraftReply = ""
            viewLifecycleOwner.lifecycleScope.launch {
                try {
                    Api.post("/api/forum/threads/${t.i("id")}/replies", JSONObject().put("body", text))
                    showForum()
                } catch (e: kotlinx.coroutines.CancellationException) { throw e }
                } catch (e: Exception) {
                    toast(e.message ?: "Ошибка")
                }
            }
        }, top = 8)
        b.add(replyCard, top = 8)
        return b
    }

    private fun confirmDeleteThread(id: Int) {
        MaterialAlertDialogBuilder(requireContext())
            .setTitle("Удалить тему?")
            .setMessage("Тема и все ответы будут удалены.")
            .setPositiveButton("Удалить") { _, _ ->
                viewLifecycleOwner.lifecycleScope.launch {
                    try {
                        Api.delete("/api/forum/threads/$id")
                        forumOpenId = -1; forumThread = null
                        toast("Тема удалена")
                        showForum()
                    } catch (e: kotlinx.coroutines.CancellationException) { throw e }
                    } catch (e: Exception) {
                        toast(e.message ?: "Ошибка")
                    }
                }
            }
            .setNegativeButton("Отмена", null)
            .show()
    }

    private fun confirmDeleteReply(id: Int) {
        MaterialAlertDialogBuilder(requireContext())
            .setTitle("Удалить ответ?")
            .setPositiveButton("Удалить") { _, _ ->
                viewLifecycleOwner.lifecycleScope.launch {
                    try {
                        Api.delete("/api/forum/replies/$id")
                        toast("Ответ удалён")
                        showForum()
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
