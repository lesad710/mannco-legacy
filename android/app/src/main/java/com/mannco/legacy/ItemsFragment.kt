package com.mannco.legacy

import android.os.Bundle
import android.text.InputType
import android.view.LayoutInflater
import android.view.View
import android.view.ViewGroup
import android.widget.AdapterView
import android.widget.EditText
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.TextView
import androidx.fragment.app.Fragment
import androidx.lifecycle.lifecycleScope
import androidx.recyclerview.widget.GridLayoutManager
import androidx.recyclerview.widget.RecyclerView
import com.google.android.material.dialog.MaterialAlertDialogBuilder
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import org.json.JSONObject
import kotlin.math.roundToInt

class ItemsFragment : Fragment() {
    private lateinit var tabsHost: FrameLayout
    private lateinit var contentHost: FrameLayout
    private var section = "inv"

    private var catalog: List<JSONObject>? = null
    private var invItems: List<JSONObject> = emptyList()
    private var invKind = "all"
    private var invSort = "default"
    private var invQuery = ""
    private var invAdapter: ItemCardAdapter? = null
    private var invCount: TextView? = null

    private var shopKind = "all"
    private var shopQuery = ""
    private var shopAdapter: ItemCardAdapter? = null
    private var shopCount: TextView? = null

    private var ticker: Job? = null
    private var content: View? = null

    companion object {
        val ITEM_KINDS = listOf(
            "all" to "Все", "weapon" to "Оружие", "cosmetic" to "Косметика", "hat" to "Шапки",
            "taunt" to "Насмешки", "tool" to "Инструменты", "other" to "Прочее"
        )
    }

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

    override fun onDestroyView() {
        ticker?.cancel()
        ticker = null
        invAdapter = null
        shopAdapter = null
        super.onDestroyView()
    }

    private fun renderTabs() {
        tabsHost.removeAllViews()
        val row = chipRow(
            listOf("inv" to "Инвентарь", "shop" to "Магазин", "drops" to "Дропы", "market" to "Маркет"),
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
        ticker?.cancel()
        ticker = null
        content = v
        contentHost.removeAllViews()
        contentHost.addView(v, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
    }

    private fun showSection() {
        when (section) {
            "inv" -> showInventory()
            "shop" -> showShop()
            "drops" -> showDrops()
            "market" -> showMarket()
        }
    }

    // ------------------------------------------------------------- inventory
    private fun showInventory() {
        val ctx = requireContext()
        invAdapter = null
        invCount = null
        val box = vbox(14, 10)
        val searchRow = hrow()
        val search = ctx.input("Поиск по названию", invQuery)
        searchRow.add(search, weight = 1f, end = 6)
        searchRow.add(ctx.btn("Найти", 0) { invQuery = search.text.toString().trim(); applyInventoryFilter() })
        box.add(searchRow)
        box.add(chipRow(ITEM_KINDS, invKind) { invKind = it; showSection() }, top = 8)

        val sortKeys = listOf("default", "class_asc", "slot_asc", "kind_asc", "rarity_desc", "rarity_asc", "name_asc", "name_desc", "time_desc", "time_asc")
        val sortLabels = listOf("Сортировка: по умолчанию", "По классам", "По слотам", "По типу", "Редкие → обычные", "Обычные → редкие", "Название А–Я", "Название Я–А", "Сначала новые", "Сначала старые")
        val sp = ctx.spinner(sortLabels, sortKeys.indexOf(invSort).coerceAtLeast(0))
        sp.onItemSelectedListener = object : AdapterView.OnItemSelectedListener {
            override fun onItemSelected(parent: AdapterView<*>?, view: View?, position: Int, id: Long) {
                invSort = sortKeys[position]
                applyInventoryFilter()
            }
            override fun onNothingSelected(parent: AdapterView<*>?) {}
        }
        box.add(sp, top = 8)

        val count = ctx.tv("", 11f, C.muted)
        invCount = count
        box.add(count, top = 6)

        val rv = RecyclerView(ctx)
        rv.layoutManager = GridLayoutManager(ctx, 2)
        val ad = ItemCardAdapter(emptyList(), false, { showInventoryItemDialog(it) }, null)
        invAdapter = ad
        rv.adapter = ad
        box.add(rv, weight = 1f, top = 2, h = 0)
        setContent(box)
        if (invItems.isEmpty()) loadInventory() else applyInventoryFilter()
    }

    private fun loadInventory() {
        viewLifecycleOwner.lifecycleScope.launch {
            try {
                invItems = Api.getArr("/api/inventory").objs()
                applyInventoryFilter()
            } catch (e: kotlinx.coroutines.CancellationException) { throw e }
            } catch (e: Exception) {
                toast(e.message ?: "Ошибка загрузки инвентаря")
            }
        }
    }

    private fun applyInventoryFilter() {
        if (section != "inv") return
        val q = invQuery.lowercase()
        var list = invItems.filter { (invKind == "all" || it.s("kind") == invKind) }
        if (q.isNotEmpty()) list = list.filter { it.s("name").lowercase().contains(q) }
        list = sortItems(list, invSort)
        invAdapter?.submit(list)
        invCount?.text = "Найдено: ${list.size} из ${invItems.size}"
    }

    private fun sortItems(src: List<JSONObject>, mode: String): List<JSONObject> {
        val byName = Comparator<JSONObject> { a, b -> a.s("name").lowercase().compareTo(b.s("name").lowercase()) }
        val byClass = Comparator<JSONObject> { a, b ->
            val c = (CLASS_ORDER[itemClassKey(a)] ?: 99).compareTo(CLASS_ORDER[itemClassKey(b)] ?: 99)
            if (c != 0) c else {
                val s = (SLOT_ORDER[a.s("slot")] ?: 99).compareTo(SLOT_ORDER[b.s("slot")] ?: 99)
                if (s != 0) s else byName.compare(a, b)
            }
        }
        val kindRank = mapOf("weapon" to 1, "hat" to 2, "cosmetic" to 3, "taunt" to 4, "tool" to 5, "action" to 6, "other" to 7)
        val byRarity = Comparator<JSONObject> { a, b -> (RARITY_ORDER[a.s("rarity")] ?: 9).compareTo(RARITY_ORDER[b.s("rarity")] ?: 9) }
        return when (mode) {
            "class_asc" -> src.sortedWith(byClass)
            "slot_asc" -> src.sortedWith { a, b -> (SLOT_ORDER[a.s("slot")] ?: 99).compareTo(SLOT_ORDER[b.s("slot")] ?: 99) }
            "kind_asc" -> src.sortedWith { a, b -> (kindRank[a.s("kind")] ?: 9).compareTo(kindRank[b.s("kind")] ?: 9) }
            "rarity_desc", "rarity_asc" -> src.sortedWith(byRarity)
            "name_asc" -> src.sortedWith(byName)
            "name_desc" -> src.sortedWith { a, b -> byName.compare(b, a) }
            "time_desc" -> src.sortedWith { a, b -> b.d("acquired_at").compareTo(a.d("acquired_at")) }
            "time_asc" -> src.sortedWith { a, b -> a.d("acquired_at").compareTo(b.d("acquired_at")) }
            else -> src
        }
    }

    private fun showInventoryItemDialog(it: JSONObject) {
        val ctx = requireContext()
        val box = vbox(16, 14)
        val top = hrow()
        top.add(itemIconView(it, 62), w = d(62), h = d(62), end = 10)
        val col = LinearLayout(ctx)
        col.orientation = LinearLayout.VERTICAL
        col.addView(ctx.tv(it.s("name"), 15f, C.text, bold = true))
        col.addView(ctx.tv(ratingLine(it), 11f, rarityColor(it.s("rarity"))))
        col.addView(ctx.tv("${it.i("price_tokens")} ж. · получен ${fmtDate(it.d("acquired_at"))}", 11f, C.muted))
        top.addView(col, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        box.add(top)
        if (it.s("description").isNotEmpty()) box.add(ctx.tv(it.s("description"), 12f, C.dim), top = 8)
        val locked = it.b("listed") || it.b("in_trade") || it.b("locked")
        if (locked) {
            val why = when {
                it.b("listed") -> "Предмет выставлен на маркет"
                it.b("in_trade") -> "Предмет участвует в обмене"
                else -> "Предмет заблокирован"
            }
            box.add(ctx.tv(why, 11.5f, C.muted), top = 8)
        } else {
            val gain = maxOf(10, (it.i("price_tokens") * 0.35).roundToInt())
            val row = hrow()
            row.add(ctx.btn("Разобрать (+$gain ж.)", 1) { confirmDismantle(it, gain) }, weight = 1f, end = 4)
            row.add(ctx.btn("На маркет", 0) { sellDialog(it) }, weight = 1f, start = 4)
            box.add(row, top = 12)
        }
        MaterialAlertDialogBuilder(ctx).setView(box).setNegativeButton("Закрыть", null).show()
    }

    private fun confirmDismantle(it: JSONObject, gain: Int) {
        val ctx = requireContext()
        MaterialAlertDialogBuilder(ctx)
            .setTitle("Разобрать предмет?")
            .setMessage("«${it.s("name")}» будет разобран на $gain жетонов.")
            .setPositiveButton("Разобрать") { _, _ ->
                viewLifecycleOwner.lifecycleScope.launch {
                    try {
                        val r = Api.post("/api/inventory/${it.i("id")}/dismantle")
                        toast("Получено ${r.i("tokens_gained")} ж.")
                        (activity as? MainActivity)?.updateTokens(r.i("tokens"))
                        invItems = Api.getArr("/api/inventory").objs()
                        applyInventoryFilter()
                    } catch (e: kotlinx.coroutines.CancellationException) { throw e }
                    } catch (e: Exception) {
                        toast(e.message ?: "Ошибка")
                    }
                }
            }
            .setNegativeButton("Отмена", null)
            .show()
    }

    private fun sellDialog(it: JSONObject) {
        val ctx = requireContext()
        val input = ctx.input("Цена в жетонах (от 10)", it.i("price_tokens").toString(), InputType.TYPE_CLASS_NUMBER)
        val wrap = vbox(18, 12)
        wrap.add(ctx.tv("Выставить «${it.s("name")}» на маркет", 12f, C.dim))
        wrap.add(input, top = 8)
        MaterialAlertDialogBuilder(ctx)
            .setTitle("Продажа на маркете")
            .setView(wrap)
            .setPositiveButton("Выставить") { _, _ ->
                val price = input.text.toString().trim().toIntOrNull() ?: 0
                if (price < 10) { toast("Цена от 10 жетонов"); return@setPositiveButton }
                viewLifecycleOwner.lifecycleScope.launch {
                    try {
                        Api.post("/api/market/list", JSONObject().put("inv_id", it.i("id")).put("price", price))
                        toast("Лот выставлен за $price ж.")
                        invItems = Api.getArr("/api/inventory").objs()
                        applyInventoryFilter()
                    } catch (e: kotlinx.coroutines.CancellationException) { throw e }
                    } catch (e: Exception) {
                        toast(e.message ?: "Ошибка")
                    }
                }
            }
            .setNegativeButton("Отмена", null)
            .show()
    }

    // ------------------------------------------------------------- shop
    private fun showShop() {
        val ctx = requireContext()
        shopAdapter = null
        shopCount = null
        val box = vbox(14, 10)
        val searchRow = hrow()
        val search = ctx.input("Поиск по каталогу", shopQuery)
        searchRow.add(search, weight = 1f, end = 6)
        searchRow.add(ctx.btn("Найти", 0) { shopQuery = search.text.toString().trim(); applyShopFilter() })
        box.add(searchRow)
        box.add(chipRow(ITEM_KINDS, shopKind) { shopKind = it; showSection() }, top = 8)
        val count = ctx.tv("", 11f, C.muted)
        shopCount = count
        box.add(count, top = 6)
        val rv = RecyclerView(ctx)
        rv.layoutManager = GridLayoutManager(ctx, 2)
        val ad = ItemCardAdapter(emptyList(), true, { showShopItemDialog(it) }, { confirmBuy(it) })
        shopAdapter = ad
        rv.adapter = ad
        box.add(rv, weight = 1f, top = 2, h = 0)
        setContent(box)
        if (catalog == null) loadCatalog() else applyShopFilter()
    }

    private fun loadCatalog() {
        viewLifecycleOwner.lifecycleScope.launch {
            try {
                catalog = Api.getArr("/api/items").objs()
                applyShopFilter()
            } catch (e: kotlinx.coroutines.CancellationException) { throw e }
            } catch (e: Exception) {
                toast(e.message ?: "Ошибка загрузки каталога")
            }
        }
    }

    private fun applyShopFilter() {
        if (section != "shop") return
        val all = catalog ?: return
        val q = shopQuery.lowercase()
        var list = all.filter { shopKind == "all" || it.s("kind") == shopKind }
        if (q.isNotEmpty()) list = list.filter { it.s("name").lowercase().contains(q) || it.i("defindex").toString() == q }
        shopAdapter?.submit(list)
        shopCount?.text = "Товаров: ${list.size}"
    }

    private fun showShopItemDialog(it: JSONObject) {
        val ctx = requireContext()
        val box = vbox(16, 14)
        val top = hrow()
        top.add(itemIconView(it, 62), w = d(62), h = d(62), end = 10)
        val col = LinearLayout(ctx)
        col.orientation = LinearLayout.VERTICAL
        col.addView(ctx.tv(it.s("name"), 15f, C.text, bold = true))
        col.addView(ctx.tv(ratingLine(it), 11f, rarityColor(it.s("rarity"))))
        col.addView(ctx.tv("${it.i("price_tokens")} ж.", 13f, C.coin, bold = true))
        top.addView(col, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        box.add(top)
        if (it.s("description").isNotEmpty()) box.add(ctx.tv(it.s("description"), 12f, C.dim), top = 8)
        box.add(ctx.btn("Купить за ${it.i("price_tokens")} ж.", 0) { confirmBuy(it) }, top = 12)
        MaterialAlertDialogBuilder(ctx).setView(box).setNegativeButton("Закрыть", null).show()
    }

    private fun confirmBuy(it: JSONObject) {
        val ctx = requireContext()
        MaterialAlertDialogBuilder(ctx)
            .setTitle("Купить предмет?")
            .setMessage("«${it.s("name")}» за ${it.i("price_tokens")} жетонов.")
            .setPositiveButton("Купить") { _, _ ->
                viewLifecycleOwner.lifecycleScope.launch {
                    try {
                        val r = Api.post("/api/shop/buy", JSONObject().put("item_key", it.s("key")))
                        toast("Куплено: ${it.s("name")}")
                        (activity as? MainActivity)?.updateTokens(r.i("tokens"))
                        invItems = emptyList()
                    } catch (e: kotlinx.coroutines.CancellationException) { throw e }
                    } catch (e: Exception) {
                        toast(e.message ?: "Ошибка покупки")
                    }
                }
            }
            .setNegativeButton("Отмена", null)
            .show()
    }

    // ------------------------------------------------------------- drops
    private var nextDropAt = 0.0

    private fun showDrops() {
        val ctx = requireContext()
        val box = vbox(14, 10)
        box.add(ctx.tv("Загрузка…", 12f, C.muted))
        setContent(scrollWrap(box))
        viewLifecycleOwner.lifecycleScope.launch {
            try {
                val d = Api.getObj("/api/drops")
                val contracts: List<JSONObject> = try { Api.getObj("/api/contracts").a("contracts").objs() } catch (e2: Exception) { emptyList() }
                nextDropAt = d.d("next_drop_at")
                val box2 = vbox(14, 10)
                box2.add(sectionTitle("Дропы"))
                val hero = cardBox()
                hero.add(ctx.tv("Следующий дроп", 11f, C.muted))
                val timer = ctx.tv("--:--:--", 26f, C.accent, bold = true)
                hero.add(timer, top = 4)
                hero.add(ctx.tv("Каждый час активной игры в TF2: ${d.i("tokens_per_hour")} жетонов и случайный предмет. Всего наиграно: ${fmtPlay(d.d("play_seconds"))}", 11.5f, C.dim), top = 4)
                box2.add(hero)
                val chances = d.o("chances")
                if (chances != null && chances.length() > 0) {
                    val c = panelBox()
                    c.add(ctx.tv("Шансы по типу предметов", 12f, C.text, bold = true))
                    val line = chances.keys().asSequence().map { k -> "${kindRu(k)}: ${chances.optDouble(k, 0.0)}%" }.joinToString(" · ")
                    c.add(ctx.tv(line, 11.5f, C.dim), top = 4)
                    box2.add(c, top = 8)
                }
                if (contracts.isNotEmpty()) {
                    box2.add(sectionTitle("Контракты", contracts.size), top = 10)
                    contracts.take(8).forEach { c ->
                        val cc = cardBox()
                        val head = hrow()
                        head.add(ctx.tv(c.s("title"), 13f, C.text, bold = true), weight = 1f)
                        val st = c.s("status")
                        head.add(ctx.pill(
                            when (st) { "active" -> "активен"; "completed" -> "выполнен"; "claimed" -> "получен"; "expired" -> "истёк"; else -> st },
                            when (st) { "completed" -> C.ok; "active" -> C.accent; else -> C.muted }
                        ))
                        cc.add(head)
                        if (c.s("descr").isNotEmpty()) cc.add(ctx.tv(c.s("descr"), 11f, C.dim), top = 4)
                        val prog = "${c.d("progress").toInt()} / ${c.d("target").toInt()} с"
                        var info = "Прогресс: $prog"
                        if (st == "active" || st == "completed") {
                            info += " · награда: ${c.i("reward_tokens")} ж."
                            if (c.i("reward_items") > 0) info += " + ${c.i("reward_items")} предм."
                        }
                        cc.add(ctx.tv(info, 11f, C.muted), top = 4)
                        if (st == "completed") {
                            cc.add(ctx.btn("Получить награду", 0) {
                                viewLifecycleOwner.lifecycleScope.launch {
                                    try {
                                        val r = Api.post("/api/contracts/${c.i("id")}/claim")
                                        toast("Награда получена: ${r.i("reward_tokens")} ж.")
                                        (activity as? MainActivity)?.updateTokens(r.i("tokens"))
                                        showDrops()
                                    } catch (e: kotlinx.coroutines.CancellationException) { throw e }
                                    } catch (e: Exception) { toast(e.message ?: "Ошибка") }
                                }
                            }, top = 8, w = ViewGroup.LayoutParams.WRAP_CONTENT)
                        }
                        box2.add(cc, top = 6)
                    }
                }
                val hist = d.a("history").objs()
                box2.add(sectionTitle("Мои дропы", hist.size), top = 10)
                if (hist.isEmpty()) box2.add(emptyBox("Дропов пока нет"))
                else {
                    val c = cardBox()
                    hist.take(40).forEachIndexed { idx, it ->
                        val row = hrow()
                        row.add(itemIconView(it, 34), w = d(34), h = d(34), end = 8)
                        val nm = ctx.tv(it.s("name"), 12f, rarityColor(it.s("rarity")))
                        row.add(nm, weight = 1f)
                        row.add(ctx.tv(ago(it.d("dropped_at")), 10.5f, C.muted))
                        c.add(row, top = if (idx == 0) 0 else 6)
                    }
                    box2.add(c)
                }
                val recent = d.a("recent").objs()
                if (recent.isNotEmpty()) {
                    box2.add(sectionTitle("Последние дропы игроков", recent.size), top = 10)
                    val c = cardBox()
                    recent.take(15).forEachIndexed { idx, it ->
                        val row = hrow()
                        row.add(itemIconView(it, 30), w = d(30), h = d(30), end = 8)
                        row.add(ctx.tv("${it.s("display_name")} — ${it.s("name")}", 11.5f, C.dim), weight = 1f)
                        row.add(ctx.tv(ago(it.d("dropped_at")), 10f, C.muted))
                        c.add(row, top = if (idx == 0) 0 else 6)
                    }
                    box2.add(c)
                }
                setContent(scrollWrap(box2))
                ticker = viewLifecycleOwner.lifecycleScope.launch {
                    while (isActive) {
                        val left = (nextDropAt - System.currentTimeMillis() / 1000.0).toLong()
                        timer.text = if (left > 0) fmtHms(left) else "готово"
                        delay(1000)
                    }
                }
            } catch (e: kotlinx.coroutines.CancellationException) { throw e }
            } catch (e: Exception) {
                val b = vbox(14, 10)
                b.add(errorBox(e.message ?: "Ошибка загрузки дропов"))
                setContent(scrollWrap(b))
            }
        }
    }

    // ------------------------------------------------------------- market
    private fun showMarket() {
        val ctx = requireContext()
        val box = vbox(14, 10)
        box.add(ctx.tv("Загрузка…", 12f, C.muted))
        setContent(scrollWrap(box))
        viewLifecycleOwner.lifecycleScope.launch {
            try {
                val me = Api.getObj("/api/me")
                (activity as? MainActivity)?.applyMe(me)
                val myId = me.i("id")
                val m = Api.getObj("/api/market")
                val box2 = vbox(14, 10)
                box2.add(sectionTitle("Маркет"))
                box2.add(ctx.tv("Комиссия маркета: ${m.i("fee_percent")}%. Выставить свой предмет можно из инвентаря.", 11.5f, C.muted))

                val mine = m.a("mine").objs()
                box2.add(sectionTitle("Мои лоты", mine.size), top = 8)
                if (mine.isEmpty()) box2.add(emptyBox("У тебя нет активных лотов"))
                else {
                    val c = cardBox()
                    mine.forEachIndexed { idx, l ->
                        val row = hrow()
                        row.add(itemIconView(l, 38), w = d(38), h = d(38), end = 8)
                        val col = LinearLayout(ctx)
                        col.orientation = LinearLayout.VERTICAL
                        col.addView(ctx.tv(l.s("name"), 12f, rarityColor(l.s("rarity"))))
                        col.addView(ctx.tv("${l.i("price")} ж.", 11.5f, C.coin))
                        row.addView(col, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
                        row.addView(ctx.btn("Снять", 1) { marketCancel(l.i("id")) })
                        c.add(row, top = if (idx == 0) 0 else 8)
                    }
                    box2.add(c)
                }

                val active = m.a("active").objs()
                box2.add(sectionTitle("Активные лоты", active.size), top = 10)
                if (active.isEmpty()) box2.add(emptyBox("На маркете пока ничего нет"))
                else {
                    val c = cardBox()
                    val shown = active.filter { it.i("seller_id") != myId }.take(80)
                    if (shown.isEmpty()) c.add(ctx.tv("Все активные лоты — твои.", 11.5f, C.muted))
                    shown.forEachIndexed { idx, l ->
                        val row = hrow()
                        row.add(itemIconView(l, 38), w = d(38), h = d(38), end = 8)
                        val col = LinearLayout(ctx)
                        col.orientation = LinearLayout.VERTICAL
                        col.addView(ctx.tv(l.s("name"), 12f, rarityColor(l.s("rarity"))))
                        col.addView(ctx.tv("${l.i("price")} ж. · @${l.s("seller")}", 11f, C.coin))
                        row.addView(col, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
                        row.addView(ctx.btn("Купить", 0) { confirmMarketBuy(l) })
                        c.add(row, top = if (idx == 0) 0 else 8)
                    }
                    if (active.size > shown.size) {
                        c.add(ctx.tv("Показаны первые ${shown.size} из ${active.size} лотов.", 10.5f, C.muted), top = 8)
                    }
                    box2.add(c)
                }
                setContent(scrollWrap(box2))
            } catch (e: kotlinx.coroutines.CancellationException) { throw e }
            } catch (e: Exception) {
                val b = vbox(14, 10)
                b.add(errorBox(e.message ?: "Ошибка загрузки маркета"))
                setContent(scrollWrap(b))
            }
        }
    }

    private fun marketCancel(id: Int) {
        viewLifecycleOwner.lifecycleScope.launch {
            try {
                Api.post("/api/market/$id/cancel")
                toast("Лот снят")
                showMarket()
            } catch (e: kotlinx.coroutines.CancellationException) { throw e }
            } catch (e: Exception) {
                toast(e.message ?: "Ошибка")
            }
        }
    }

    private fun confirmMarketBuy(l: JSONObject) {
        val ctx = requireContext()
        MaterialAlertDialogBuilder(ctx)
            .setTitle("Купить лот?")
            .setMessage("«${l.s("name")}» у @${l.s("seller")} за ${l.i("price")} жетонов.")
            .setPositiveButton("Купить") { _, _ ->
                viewLifecycleOwner.lifecycleScope.launch {
                    try {
                        val r = Api.post("/api/market/${l.i("id")}/buy")
                        toast("Куплено за ${r.i("paid")} ж.")
                        (activity as? MainActivity)?.updateTokens(r.i("tokens"))
                        invItems = emptyList()
                        showMarket()
                    } catch (e: kotlinx.coroutines.CancellationException) { throw e }
                    } catch (e: Exception) {
                        toast(e.message ?: "Ошибка покупки")
                    }
                }
            }
            .setNegativeButton("Отмена", null)
            .show()
    }
}
