package com.mannco.legacy

import android.os.Bundle
import android.text.InputType
import android.view.LayoutInflater
import android.view.View
import android.view.ViewGroup
import android.widget.EditText
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.SeekBar
import android.widget.TextView
import androidx.activity.result.contract.ActivityResultContracts
import androidx.fragment.app.Fragment
import androidx.lifecycle.lifecycleScope
import com.google.android.material.dialog.MaterialAlertDialogBuilder
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import org.json.JSONObject

class ProfileFragment : Fragment() {
    private var codeTicker: Job? = null

    private val pickAvatar = registerForActivityResult(ActivityResultContracts.GetContent()) { uri ->
        if (uri != null) uploadAvatar(uri)
    }

    override fun onCreateView(inflater: LayoutInflater, container: ViewGroup?, savedInstanceState: Bundle?): View {
        val root = vbox(14, 12)
        return scrollWrap(root)
    }

    override fun onViewCreated(view: View, savedInstanceState: Bundle?) {
        super.onViewCreated(view, savedInstanceState)
        load()
    }

    override fun onDestroyView() {
        codeTicker?.cancel()
        codeTicker = null
        super.onDestroyView()
    }

    private fun load() {
        codeTicker?.cancel()
        codeTicker = null
        val ctx = requireContext()
        val host = view as ViewGroup
        host.removeAllViews()
        val loading = vbox(14, 12)
        loading.add(ctx.tv("Загрузка профиля…", 12f, C.muted))
        host.addView(loading)
        viewLifecycleOwner.lifecycleScope.launch {
            try {
                val me = Api.getObj("/api/me")
                (activity as? MainActivity)?.applyMe(me)
                val stats = Api.getObj("/api/stats")
                val wallet = Api.getObj("/api/wallet")
                val tfa = Api.getObj("/api/me/2fa")
                host.removeAllViews()
                host.addView(render(me, stats, wallet, tfa))
            } catch (e: kotlinx.coroutines.CancellationException) { throw e }
            catch (e: Exception) {
                host.removeAllViews()
                val b = vbox(14, 12)
                b.add(errorBox(e.message ?: "Ошибка загрузки профиля"))
                b.add(ctx.btn("Повторить", 1) { load() }, top = 10, w = ViewGroup.LayoutParams.WRAP_CONTENT)
                host.addView(b)
            }
        }
    }

    private fun render(me: JSONObject, stats: JSONObject, wallet: JSONObject, tfa: JSONObject): View {
        val ctx = requireContext()
        val box = vbox(14, 12)
        box.add(sectionTitle("Профиль"))

        // --- header
        val head = cardBox()
        val hrow = hrow()
        hrow.add(avatarView(me, 76), w = d(76), h = d(76), end = 12)
        val hcol = LinearLayout(ctx)
        hcol.orientation = LinearLayout.VERTICAL
        hcol.addView(ctx.tv(me.s("display_name"), 18f, C.text, bold = true))
        hcol.addView(ctx.tv("@" + me.s("username"), 12f, C.muted))
        val pills = hrow()
        if (me.b("is_admin")) pills.add(ctx.pill("админ", C.accentInk, C.accent), end = 6)
        pills.add(ctx.pill("${me.i("tokens")} ж.", C.coin), end = 6)
        if (tfa.b("enabled")) pills.add(ctx.pill("2FA", C.ok), end = 6)
        hcol.addView(pills, LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = d(6) })
        hrow.addView(hcol, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        head.add(hrow)
        val avRow = hrow()
        avRow.add(ctx.btn("Сменить аватарку", 0) { pickAvatar.launch("image/*") }, end = 6, top = 10)
        if (me.l("avatar_updated") > 0) {
            avRow.add(ctx.btn("Сбросить аватарку", 1) { resetAvatar() }, top = 10)
        }
        head.add(avRow)
        if (me.s("bio").isNotEmpty()) head.add(ctx.tv(me.s("bio"), 12f, C.dim), top = 8)
        box.add(head)

        // --- edit profile
        val edit = cardBox()
        edit.add(ctx.tv("Редактирование профиля", 13.5f, C.text, bold = true))
        val nameEt = ctx.input("Ник в игре (1–24 символа)", me.s("display_name"))
        nameEt.filters = arrayOf(android.text.InputFilter.LengthFilter(24))
        val userEt = ctx.input("Логин для входа (3–20)", me.s("username"))
        userEt.filters = arrayOf(android.text.InputFilter.LengthFilter(20))
        val bioEt = ctx.input("О себе (до 300 символов)", me.s("bio"))
        bioEt.isSingleLine = false
        bioEt.inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_MULTI_LINE
        bioEt.minLines = 3
        bioEt.gravity = android.view.Gravity.TOP
        bioEt.filters = arrayOf(android.text.InputFilter.LengthFilter(300))
        edit.add(ctx.tv("Ник в игре", 11f, C.muted), top = 10)
        edit.add(nameEt, top = 4)
        edit.add(ctx.tv("Логин", 11f, C.muted), top = 8)
        edit.add(userEt, top = 4)
        edit.add(ctx.tv("О себе", 11f, C.muted), top = 8)
        edit.add(bioEt, top = 4)

        var hue = me.i("avatar_hue").coerceIn(0, 359)
        val hueLabel = ctx.tv("Цвет аватарки: $hue°", 11f, C.muted)
        val seek = SeekBar(ctx)
        seek.max = 359
        seek.progress = hue
        seek.setOnSeekBarChangeListener(object : SeekBar.OnSeekBarChangeListener {
            override fun onProgressChanged(sb: SeekBar?, progress: Int, fromUser: Boolean) {
                hue = progress
                hueLabel.text = "Цвет аватарки: $hue°"
            }
            override fun onStartTrackingTouch(sb: SeekBar?) {}
            override fun onStopTrackingTouch(sb: SeekBar?) {}
        })
        edit.add(hueLabel, top = 10)
        edit.add(seek, top = 2)
        edit.add(ctx.btn("Сохранить профиль", 0) {
            saveProfile(nameEt.text.toString().trim(), userEt.text.toString().trim(), bioEt.text.toString().trim(), hue)
        }, top = 12)
        box.add(edit, top = 6)

        // --- 2FA
        box.add(twoFaCard(me, tfa), top = 6)

        // --- password
        val pw = cardBox()
        pw.add(ctx.tv("Смена пароля", 13.5f, C.text, bold = true))
        val cur = ctx.input("Текущий пароль", inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_PASSWORD)
        val nw = ctx.input("Новый пароль", inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_PASSWORD)
        val nw2 = ctx.input("Повторите новый пароль", inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_PASSWORD)
        pw.add(cur, top = 8)
        pw.add(nw, top = 8)
        pw.add(nw2, top = 8)
        pw.add(ctx.btn("Сменить пароль", 1) {
            val a = cur.text.toString(); val b = nw.text.toString(); val c = nw2.text.toString()
            if (b.length < 4) { toast("Новый пароль минимум 4 символа"); return@btn }
            if (b != c) { toast("Пароли не совпадают"); return@btn }
            viewLifecycleOwner.lifecycleScope.launch {
                try {
                    Api.post("/api/me/password", JSONObject().put("current_password", a).put("new_password", b))
                    toast("Пароль изменён")
                    cur.setText(""); nw.setText(""); nw2.setText("")
                } catch (e: kotlinx.coroutines.CancellationException) { throw e }
                catch (e: Exception) {
                    toast(e.message ?: "Ошибка")
                }
            }
        }, top = 10)
        box.add(pw, top = 6)

        // --- stats
        val st = stats.o("stats") ?: JSONObject()
        val sc = cardBox()
        sc.add(ctx.tv("Статистика", 13.5f, C.text, bold = true))
        val pr1 = hrow()
        pr1.add(ctx.pill("Уровень ${st.i("level")}", C.text), end = 6)
        pr1.add(ctx.pill("В игре: ${fmtPlay(st.d("play_seconds"))}"), end = 6)
        pr1.add(ctx.pill("Предметов: ${st.i("items")}"), end = 6)
        sc.add(pr1, top = 8)
        val achievements = stats.a("achievements").objs()
        val unlockedCount = achievements.count { it.b("unlocked") }
        sc.add(ctx.tv("Достижения: $unlockedCount из ${achievements.size}", 11.5f, C.dim), top = 8)
        achievements.forEach { a ->
            val row = hrow()
            row.add(ctx.tv((if (a.b("unlocked")) "✓ " else "○ ") + a.s("title"), 12f, if (a.b("unlocked")) C.ok else C.dim), weight = 1f)
            row.add(ctx.tv("${a.d("current").toInt()}/${a.d("target").toInt()}", 10.5f, C.muted))
            sc.add(row, top = 5)
            if (!a.b("unlocked") && a.s("descr").isNotEmpty()) {
                sc.add(ctx.tv(a.s("descr"), 10.5f, C.muted), top = 1)
            }
        }
        box.add(sc, top = 6)

        // --- leaderboard
        val lb = stats.a("leaderboard").objs().take(10)
        if (lb.isNotEmpty()) {
            val lc = cardBox()
            lc.add(ctx.tv("Таблица лидеров", 13.5f, C.text, bold = true))
            lb.forEach { rowJ ->
                val u = rowJ.o("user") ?: JSONObject()
                val row = hrow()
                row.add(ctx.tv("#${rowJ.i("rank")}", 12f, if (rowJ.b("is_me")) C.accent else C.muted, bold = true), w = d(36))
                row.add(ctx.tv(u.s("display_name"), 12f, if (rowJ.b("is_me")) C.accent else C.text), weight = 1f)
                row.add(ctx.tv("${rowJ.i("score")} очк.", 11f, C.coin))
                lc.add(row, top = 6)
            }
            box.add(lc, top = 6)
        }

        // --- wallet
        val ledger = wallet.a("ledger").objs().take(15)
        if (ledger.isNotEmpty()) {
            val wc = cardBox()
            wc.add(ctx.tv("История жетонов", 13.5f, C.text, bold = true))
            ledger.forEach { l ->
                val dlt = l.i("delta")
                val row = hrow()
                row.add(ctx.tv(l.s("reason"), 11.5f, C.dim), weight = 1f)
                row.add(ctx.tv((if (dlt >= 0) "+" else "") + dlt, 12f, if (dlt >= 0) C.ok else C.bad, bold = true), end = 8)
                row.add(ctx.tv(ago(l.d("created_at")), 10f, C.muted))
                wc.add(row, top = 6)
            }
            box.add(wc, top = 6)
        }

        // --- actions
        if (me.b("is_admin")) {
            box.add(ctx.btn("Открыть админ-панель", 0) {
                (activity as? MainActivity)?.openTab(R.id.nav_admin)
            }, top = 10)
        }
        box.add(ctx.btn("Проверить обновление", 1) {
            (activity as? MainActivity)?.checkUpdates(true)
        }, top = 6)
        box.add(ctx.btn("Выйти из аккаунта", 2) { confirmLogout() }, top = 6)
        box.add(ctx.tv("MannCo Legacy для Android · v1.2.0", 10f, C.muted), top = 10)
        return box
    }

    // ---------------------------------------------------------------- 2FA
    private fun twoFaCard(me: JSONObject, tfa: JSONObject): LinearLayout {
        val ctx = requireContext()
        val username = me.s("username")
        val card = cardBox()
        val head = hrow()
        head.add(ctx.tv("Двухфакторная аутентификация", 13.5f, C.text, bold = true), weight = 1f)
        head.add(if (tfa.b("enabled")) ctx.pill("включена", C.ok) else ctx.pill("выключена", C.muted))
        card.add(head)
        if (!tfa.b("enabled")) {
            card.add(ctx.tv("При входе нужно будет вводить 6-значный код из этого приложения (или код восстановления). Коды работают офлайн. Вход на сайте и в лаунчере тоже попросит код.", 11.5f, C.dim), top = 6)
            card.add(ctx.btn("Включить 2FA", 0) { startTwoFaSetup(username) }, top = 10)
        } else {
            card.add(ctx.tv("Кодов восстановления осталось: ${tfa.i("recovery_left")}", 11.5f, C.dim), top = 6)
            val secret = TwoFaStore.getSecret(username)
            if (secret != null) {
                val codeTv = ctx.tv(Totp.code(secret), 24f, C.accent, bold = true)
                card.add(codeTv, top = 8)
                val hint = ctx.tv("", 10.5f, C.muted)
                card.add(hint, top = 2)
                codeTicker = viewLifecycleOwner.lifecycleScope.launch {
                    while (isActive) {
                        if (codeTv.isAttachedToWindow) {
                            codeTv.text = Totp.code(secret)
                            hint.text = "Текущий код для входа · обновится через ${Totp.secondsLeft()} с"
                        }
                        delay(1000)
                    }
                }
            } else {
                card.add(ctx.tv("Секрет 2FA не сохранён на этом устройстве — для входа используй коды восстановления или заново включи 2FA после отключения.", 11f, C.muted), top = 6)
            }
            val row = hrow()
            row.add(ctx.btn("Перевыпустить коды", 1) { recoveryDialog(username) }, weight = 1f, end = 4, top = 10)
            row.add(ctx.btn("Отключить 2FA", 2) { disableTwoFaDialog(username) }, weight = 1f, start = 4, top = 10)
            card.add(row)
        }
        return card
    }

    private fun startTwoFaSetup(username: String) {
        viewLifecycleOwner.lifecycleScope.launch {
            try {
                val r = Api.post("/api/me/2fa/setup")
                val secret = r.s("secret")
                if (secret.isEmpty()) { toast("Не удалось начать настройку 2FA"); return@launch }
                showEnableTwoFaDialog(username, secret)
            } catch (e: kotlinx.coroutines.CancellationException) { throw e }
            catch (e: Exception) {
                toast(e.message ?: "Ошибка")
            }
        }
    }

    private fun showEnableTwoFaDialog(username: String, secret: String) {
        val ctx = requireContext()
        val box = vbox(18, 14)
        box.add(ctx.tv("Секрет (для ручного добавления в приложение-аутентификатор):", 11f, C.muted))
        val secretTv = ctx.tv(secret.chunked(4).joinToString(" "), 14f, C.text, bold = true)
        secretTv.setTypeface(android.graphics.Typeface.MONOSPACE)
        secretTv.setTextIsSelectable(true)
        box.add(secretTv, top = 4)
        val codeTv = ctx.tv(Totp.code(secret), 26f, C.accent, bold = true)
        box.add(codeTv, top = 10)
        val hint = ctx.tv("", 11f, C.muted)
        box.add(hint, top = 2)
        box.add(ctx.tv("Введи код из приложения (или из этого окна), чтобы подтвердить:", 11.5f, C.dim), top = 10)
        val codeEt = ctx.input("6 цифр", inputType = InputType.TYPE_CLASS_NUMBER)
        box.add(codeEt, top = 4)
        val scroll = ScrollView(ctx)
        scroll.setBackgroundColor(C.bg)
        scroll.addView(box, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        var dialogRef: androidx.appcompat.app.AlertDialog? = null
        box.add(ctx.btn("Подтвердить и включить", 0) {
            val c = codeEt.text.toString().trim()
            if (c.length != 6) { toast("Код — 6 цифр"); return@btn }
            viewLifecycleOwner.lifecycleScope.launch {
                try {
                    val res = Api.post("/api/me/2fa/enable", JSONObject().put("code", c))
                    TwoFaStore.saveSecret(username, secret)
                    dialogRef?.dismiss()
                    showRecoveryCodes(res.a("recovery_codes").strs())
                    load()
                } catch (e: kotlinx.coroutines.CancellationException) { throw e }
                catch (e: Exception) {
                    toast(e.message ?: "Ошибка")
                }
            }
        }, top = 12)
        dialogRef = MaterialAlertDialogBuilder(ctx)
            .setTitle("Включение 2FA")
            .setView(scroll)
            .setNegativeButton("Отмена", null)
            .show()
        viewLifecycleOwner.lifecycleScope.launch {
            while (isActive) {
                if (dialogRef?.isShowing != true) break
                codeTv.text = Totp.code(secret)
                hint.text = "Код из этого приложения · обновится через ${Totp.secondsLeft()} с"
                delay(1000)
            }
        }
    }

    private fun recoveryDialog(username: String) {
        val ctx = requireContext()
        val box = vbox(18, 14)
        box.add(ctx.tv("Введи текущий код из приложения, чтобы перевыпустить коды восстановления (старые перестанут работать):", 12f, C.dim))
        val et = ctx.input("Код из приложения (6 цифр)", inputType = InputType.TYPE_CLASS_NUMBER)
        box.add(et, top = 8)
        box.add(ctx.btn("Перевыпустить коды", 0) {
            val c = et.text.toString().trim()
            if (c.length != 6) { toast("Код — 6 цифр"); return@btn }
            viewLifecycleOwner.lifecycleScope.launch {
                try {
                    val r = Api.post("/api/me/2fa/recovery", JSONObject().put("code", c))
                    showRecoveryCodes(r.a("recovery_codes").strs())
                    load()
                } catch (e: kotlinx.coroutines.CancellationException) { throw e }
                catch (e: Exception) {
                    toast(e.message ?: "Ошибка")
                }
            }
        }, top = 10)
        MaterialAlertDialogBuilder(ctx).setTitle("Коды восстановления").setView(box).setNegativeButton("Закрыть", null).show()
    }

    private fun disableTwoFaDialog(username: String) {
        val ctx = requireContext()
        val box = vbox(18, 14)
        box.add(ctx.tv("Введи код из приложения (или код восстановления), чтобы отключить 2FA:", 12f, C.dim))
        val et = ctx.input("Код 2FA или код восстановления")
        box.add(et, top = 8)
        box.add(ctx.btn("Отключить 2FA", 2) {
            val c = et.text.toString().trim()
            if (c.isEmpty()) { toast("Введи код"); return@btn }
            viewLifecycleOwner.lifecycleScope.launch {
                try {
                    Api.post("/api/me/2fa/disable", JSONObject().put("code", c))
                    TwoFaStore.removeSecret(username)
                    toast("Двухфакторная аутентификация отключена")
                    load()
                } catch (e: kotlinx.coroutines.CancellationException) { throw e }
                catch (e: Exception) {
                    toast(e.message ?: "Ошибка")
                }
            }
        }, top = 10)
        MaterialAlertDialogBuilder(ctx).setTitle("Отключение 2FA").setView(box).setNegativeButton("Закрыть", null).show()
    }

    private fun showRecoveryCodes(codes: List<String>) {
        val ctx = requireContext()
        val box = vbox(18, 14)
        box.add(ctx.tv("Коды восстановления (каждый работает один раз). Сохрани их — больше они не будут показаны:", 12f, C.dim))
        val all = codes.joinToString("\n")
        val list = ctx.tv(all, 17f, C.text, bold = true)
        list.setTypeface(android.graphics.Typeface.MONOSPACE)
        list.setTextIsSelectable(true)
        box.add(list, top = 10)
        val row = hrow()
        row.add(ctx.btn("Скопировать", 0) { copyText(all) }, weight = 1f, end = 4, top = 12)
        row.add(ctx.btn("Готово", 1) { }, weight = 1f, start = 4, top = 12)
        box.add(row)
        MaterialAlertDialogBuilder(ctx).setTitle("Коды восстановления").setView(box).setNegativeButton("Закрыть", null).show()
    }

    // ---------------------------------------------------------------- profile actions
    private fun saveProfile(displayName: String, username: String, bio: String, hue: Int) {
        if (displayName.length < 1) { toast("Введи ник"); return }
        if (username.length < 3) { toast("Логин минимум 3 символа"); return }
        viewLifecycleOwner.lifecycleScope.launch {
            try {
                val body = JSONObject()
                    .put("display_name", displayName)
                    .put("username", username)
                    .put("bio", bio)
                    .put("avatar_hue", hue)
                Api.post("/api/me/profile", body)
                toast("Профиль сохранён")
                load()
            } catch (e: kotlinx.coroutines.CancellationException) { throw e }
            catch (e: Exception) {
                toast(e.message ?: "Ошибка сохранения")
            }
        }
    }

    private fun uploadAvatar(uri: android.net.Uri) {
        viewLifecycleOwner.lifecycleScope.launch {
            try {
                val bytes = withContext(Dispatchers.IO) {
                    requireContext().contentResolver.openInputStream(uri)?.use { it.readBytes() }
                } ?: throw Exception("Не удалось прочитать файл")
                if (bytes.size > 12 * 1024 * 1024) { toast("Файл больше 12 МБ"); return@launch }
                val mime = requireContext().contentResolver.getType(uri) ?: "image/png"
                Api.uploadAvatar(bytes, mime)
                toast("Аватарка обновлена")
                (activity as? MainActivity)?.refreshMe()
                load()
            } catch (e: kotlinx.coroutines.CancellationException) { throw e }
            catch (e: Exception) {
                toast(e.message ?: "Ошибка загрузки аватарки")
            }
        }
    }

    private fun resetAvatar() {
        viewLifecycleOwner.lifecycleScope.launch {
            try {
                Api.delete("/api/me/avatar")
                toast("Аватарка сброшена")
                (activity as? MainActivity)?.refreshMe()
                load()
            } catch (e: kotlinx.coroutines.CancellationException) { throw e }
            catch (e: Exception) {
                toast(e.message ?: "Ошибка")
            }
        }
    }

    private fun confirmLogout() {
        MaterialAlertDialogBuilder(requireContext())
            .setTitle("Выйти из аккаунта?")
            .setPositiveButton("Выйти") { _, _ ->
                viewLifecycleOwner.lifecycleScope.launch {
                    try {
                        Api.post("/api/logout")
                    } catch (e: kotlinx.coroutines.CancellationException) { throw e }
                    catch (e: Exception) {
                    }
                    Api.saveToken(null)
                    activity?.recreate()
                }
            }
            .setNegativeButton("Отмена", null)
            .show()
    }
}
