package com.mannco.legacy

import android.content.ClipData
import android.content.Intent
import android.graphics.Typeface
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.provider.Settings
import android.text.InputType
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.EditText
import android.widget.FrameLayout
import android.widget.ImageView
import android.widget.ProgressBar
import android.widget.ScrollView
import android.widget.TextView
import androidx.appcompat.app.AlertDialog
import androidx.appcompat.app.AppCompatActivity
import androidx.core.content.FileProvider
import androidx.fragment.app.Fragment
import androidx.lifecycle.lifecycleScope
import com.google.android.material.bottomnavigation.BottomNavigationView
import com.google.android.material.dialog.MaterialAlertDialogBuilder
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.launch
import org.json.JSONObject
import java.io.File

class MainActivity : AppCompatActivity() {
    private var tokenChip: TextView? = null
    private var bottomNav: BottomNavigationView? = null
    private var isAdmin = false
    private val uiHandler = Handler(Looper.getMainLooper())
    private var authTicker: Runnable? = null

    // auto-update state
    private var updateChecking = false
    private var skippedUpdateVersion: String? = null
    private var progressDialog: AlertDialog? = null
    private var pendingInstall: File? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        Api.init(this)
        Api.onUnauthorized = {
            runOnUiThread {
                if (!isFinishing && !isDestroyed) showAuth()
            }
        }
        RemoteLog.log("Main", "onCreate token=${Api.isLoggedIn()}")
        if (Api.isLoggedIn()) showMain() else showAuth()
        window.decorView.post {
            if (!checkCrashReport()) checkUpdates(false)
        }
    }

    override fun onResume() {
        super.onResume()
        val pending = pendingInstall
        if (pending != null && (Build.VERSION.SDK_INT < 26 || packageManager.canRequestPackageInstalls())) {
            pendingInstall = null
            window.decorView.postDelayed({ launchInstaller(pending) }, 250)
        }
    }

    override fun onDestroy() {
        progressDialog?.dismiss()
        progressDialog = null
        super.onDestroy()
    }

    // ---------------------------------------------------------------- auth
    private fun stopAuthTicker() {
        authTicker?.let { uiHandler.removeCallbacks(it) }
        authTicker = null
    }

    private fun showAuth() {
        RemoteLog.log("Main", "showAuth")
        stopAuthTicker()
        tokenChip = null
        bottomNav = null
        isAdmin = false
        val scroll = ScrollView(this)
        scroll.setBackgroundColor(C.bg)
        scroll.isFillViewport = true
        val root = vbox(22, 24)
        root.gravity = Gravity.CENTER_HORIZONTAL
        scroll.addView(root, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))

        val logo = ImageView(this)
        logo.setImageResource(R.mipmap.ic_launcher)
        logo.scaleType = ImageView.ScaleType.FIT_CENTER
        root.add(logo, w = d(96), h = d(96), top = 18)
        root.add(tv("MannCo Legacy", 21f, C.text, bold = true), w = ViewGroup.LayoutParams.WRAP_CONTENT, top = 12)
        root.add(tv("Свой Steam для Team Fortress 2 · 2015", 11.5f, C.muted), w = ViewGroup.LayoutParams.WRAP_CONTENT, top = 4)

        var isLogin = true
        val tabLogin = tv("Вход", 12.5f, C.accentInk, bold = true)
        val tabReg = tv("Регистрация", 12.5f, C.text, bold = true)
        for (t in listOf(tabLogin, tabReg)) {
            t.gravity = Gravity.CENTER
            t.setPadding(d(10), d(11), d(10), d(11))
        }
        val tabs = hrow()
        tabs.gravity = Gravity.CENTER
        tabs.add(tabLogin, weight = 1f, end = 4)
        tabs.add(tabReg, weight = 1f, start = 4)
        root.add(tabs, top = 20)

        val user = input("Логин", inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_VISIBLE_PASSWORD)
        user.isSingleLine = true
        val display = input("Ник в игре (как звать в TF2)")
        val pass = input("Пароль", inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_PASSWORD)
        val code = input("Код 2FA (6 цифр или код восстановления)")
        val codeHint = tv("", 11f, C.accent)
        codeHint.visibility = View.GONE
        val msg = tv("", 11.5f, C.bad)
        msg.gravity = Gravity.CENTER
        val submit = btn("Войти", 0) {}
        submit.textSize = 13.5f
        submit.setPadding(d(14), d(13), d(14), d(13))

        root.add(user, top = 18)
        root.add(display, top = 10)
        root.add(pass, top = 10)
        root.add(code, top = 10)
        root.add(codeHint, top = 6)
        root.add(msg, top = 8)
        root.add(submit, top = 6)

        var needs2fa = false
        code.visibility = View.GONE

        fun applyMode() {
            tabLogin.background = if (isLogin) roundedBg(C.accent, 8f) else roundedBg(0xFF261F19.toInt(), 8f, C.line, 1.2f)
            tabReg.background = if (!isLogin) roundedBg(C.accent, 8f) else roundedBg(0xFF261F19.toInt(), 8f, C.line, 1.2f)
            tabLogin.setTextColor(if (isLogin) C.accentInk else C.text)
            tabReg.setTextColor(if (!isLogin) C.accentInk else C.text)
            display.visibility = if (isLogin) View.GONE else View.VISIBLE
            submit.text = if (isLogin) "Войти" else "Создать аккаунт"
            msg.text = ""
        }

        fun startAuthTicker(username: String) {
            stopAuthTicker()
            val secret = TwoFaStore.getSecret(username)
            if (secret == null) {
                codeHint.text = "Введи 6-значный код из приложения MannCo Legacy (Профиль → Двухфакторная аутентификация) или код восстановления"
                return
            }
            val r = object : Runnable {
                override fun run() {
                    val c = Totp.code(secret)
                    code.setText(c)
                    codeHint.text = "Код из приложения: $c · обновится через ${Totp.secondsLeft()} с"
                    uiHandler.postDelayed(this, 1000)
                }
            }
            authTicker = r
            uiHandler.post(r)
        }

        applyMode()
        tabLogin.setOnClickListener { isLogin = true; applyMode() }
        tabReg.setOnClickListener { isLogin = false; applyMode() }
        submit.setOnClickListener {
            lifecycleScope.launch {
                try {
                    val u = user.text.toString().trim()
                    val p = pass.text.toString()
                    if (u.length < 3) { msg.setTextColor(C.bad); msg.text = "Логин минимум 3 символа"; return@launch }
                    if (p.length < 4) { msg.setTextColor(C.bad); msg.text = "Пароль минимум 4 символа"; return@launch }
                    val body = JSONObject().put("username", u).put("password", p)
                    if (!isLogin) {
                        val dn = display.text.toString().trim()
                        if (dn.isNotEmpty()) body.put("display_name", dn)
                    }
                    val codeVal = code.text.toString().trim()
                    if (needs2fa && codeVal.isEmpty()) {
                        msg.setTextColor(C.bad)
                        msg.text = "Введи код двухфакторной аутентификации"
                        return@launch
                    }
                    if (codeVal.isNotEmpty()) body.put("code", codeVal)
                    msg.text = ""
                    submit.isEnabled = false
                    RemoteLog.log("Auth", "submit login=$isLogin user=$u")
                    val res = Api.post(if (isLogin) "/api/login" else "/api/register", body, auth = false)
                    RemoteLog.log("Auth", "response twofa=${res.b("twofa_required")} hasToken=${res.s("token").isNotEmpty()}")
                    if (res.b("twofa_required")) {
                        needs2fa = true
                        code.visibility = View.VISIBLE
                        codeHint.visibility = View.VISIBLE
                        msg.setTextColor(C.accent)
                        msg.text = "Нужен код двухфакторной аутентификации"
                        submit.isEnabled = true
                        startAuthTicker(u)
                        return@launch
                    }
                    val tk = res.s("token")
                    if (tk.isEmpty()) {
                        msg.setTextColor(C.bad)
                        msg.text = "Не удалось войти"
                        submit.isEnabled = true
                        return@launch
                    }
                    val me = res.o("user")
                    if (me != null && me.b("twofa_enabled")) {
                        // keep the secret already stored locally; nothing else to do
                    }
                    Api.saveToken(tk)
                    RemoteLog.log("Auth", "token saved, entering main")
                    showMain()
                    val w = res.o("welcome_drop")
                    if (w != null) toast("Первый дроп: ${w.s("name")}")
                } catch (e: kotlinx.coroutines.CancellationException) { throw e }
                catch (e: Exception) {
                    RemoteLog.log("Auth", "login error: ${e.javaClass.name}: ${e.message}")
                    msg.setTextColor(C.bad)
                    msg.text = e.message ?: "Ошибка входа"
                    submit.isEnabled = true
                }
            }
        }

        root.add(tv("MannCo Legacy · Team Fortress 2 (build 2959078)", 10.5f, C.muted), w = ViewGroup.LayoutParams.WRAP_CONTENT, top = 26)
        setContentView(scroll)
    }

    // ---------------------------------------------------------------- main shell
    private fun showMain() {
        RemoteLog.log("Main", "showMain start")
        stopAuthTicker()
        setContentView(R.layout.activity_main)
        RemoteLog.log("Main", "showMain setContentView ok")
        tokenChip = findViewById(R.id.tokenChip)
        bottomNav = findViewById(R.id.bottomNav)
        val logout = findViewById<TextView>(R.id.logoutBtn)
        logout.setOnClickListener { doLogout() }
        val nav = bottomNav
        // Attach the listener only after the initial tab is set up, otherwise
        // setSelectedItemId fires the listener and PlayFragment is added twice.
        nav?.setOnItemSelectedListener(null)
        nav?.selectedItemId = R.id.nav_play
        if (supportFragmentManager.findFragmentById(R.id.content) == null) {
            supportFragmentManager.beginTransaction()
                .replace(R.id.content, PlayFragment())
                .commitNow()
        }
        nav?.setOnItemSelectedListener { item ->
            when (item.itemId) {
                R.id.nav_play -> { showFragment(PlayFragment()); true }
                R.id.nav_items -> { showFragment(ItemsFragment()); true }
                R.id.nav_social -> { showFragment(SocialFragment()); true }
                R.id.nav_profile -> { showFragment(ProfileFragment()); true }
                R.id.nav_admin -> { showFragment(AdminFragment()); true }
                else -> false
            }
        }
        refreshMe()
        RemoteLog.log("Main", "showMain done")
    }

    private fun showFragment(f: Fragment) {
        RemoteLog.log("Main", "showFragment ${f.javaClass.simpleName}")
        supportFragmentManager.beginTransaction().replace(R.id.content, f).commitAllowingStateLoss()
    }

    fun openTab(itemId: Int) {
        val nav = bottomNav ?: return
        if (nav.selectedItemId == itemId) {
            when (itemId) {
                R.id.nav_play -> showFragment(PlayFragment())
                R.id.nav_items -> showFragment(ItemsFragment())
                R.id.nav_social -> showFragment(SocialFragment())
                R.id.nav_profile -> showFragment(ProfileFragment())
                R.id.nav_admin -> showFragment(AdminFragment())
            }
        } else {
            nav.selectedItemId = itemId
        }
    }

    fun refreshMe() {
        lifecycleScope.launch {
            try {
                applyMe(Api.getObj("/api/me"))
            } catch (e: kotlinx.coroutines.CancellationException) { throw e }
            catch (e: Exception) {
                // ignore (401 handled by Api.onUnauthorized)
            }
        }
    }

    fun applyMe(me: JSONObject) {
        tokenChip?.text = "${me.i("tokens")} ж."
        isAdmin = me.b("is_admin")
        val item = bottomNav?.menu?.findItem(R.id.nav_admin)
        if (item != null) item.isVisible = isAdmin
        if (!isAdmin && bottomNav?.selectedItemId == R.id.nav_admin) {
            bottomNav?.selectedItemId = R.id.nav_play
        }
    }

    fun updateTokens(n: Int) {
        tokenChip?.text = "$n ж."
    }

    private fun doLogout() {
        lifecycleScope.launch {
            try {
                Api.post("/api/logout")
            } catch (e: kotlinx.coroutines.CancellationException) { throw e }
            catch (e: Exception) {
                // ignore
            }
            Api.saveToken(null)
            showAuth()
        }
    }

    fun openUserProfile(userId: Int, fallback: JSONObject?) {
        lifecycleScope.launch {
            try {
                val resp = Api.getObj("/api/users/$userId/inventory")
                showUserDialog(this@MainActivity, resp)
            } catch (e: kotlinx.coroutines.CancellationException) { throw e }
            catch (e: Exception) {
                toast(e.message ?: "Не удалось загрузить профиль")
            }
        }
    }

    // ---------------------------------------------------------------- auto-update
    /** Checks /api/launcher/version?platform=android; downloads and opens the system installer. */
    fun checkUpdates(manual: Boolean = false) {
        if (updateChecking) {
            if (manual) toast("Проверка обновлений уже идёт…")
            return
        }
        updateChecking = true
        lifecycleScope.launch {
            try {
                val info = Updater.fetchUpdate(this@MainActivity)
                val cur = Updater.currentVersion(this@MainActivity)
                RemoteLog.log("Update", "check manual=$manual current=$cur remote=${info?.version ?: "none"}")
                if (info == null) {
                    if (manual) toast("Установлена последняя версия ($cur)")
                } else if (manual || skippedUpdateVersion != info.version) {
                    showUpdateDialog(info, cur)
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                RemoteLog.log("Update", "check failed: ${e.javaClass.name}: ${e.message}")
                if (manual) toast("Не удалось проверить обновления: ${e.message ?: "нет связи"}")
            } finally {
                updateChecking = false
            }
        }
    }

    private fun showUpdateDialog(info: UpdateInfo, current: String) {
        if (isFinishing || isDestroyed) return
        val notes = info.notes.trim().take(1500)
        val msg = buildString {
            append("Текущая версия: $current\n")
            append("Новая версия: ${info.version}\n")
            if (info.size > 0) append("Размер: ${String.format(java.util.Locale.US, "%.1f", info.size / 1048576.0)} МБ\n")
            if (notes.isNotEmpty()) {
                append("\n")
                append(notes)
            }
        }
        MaterialAlertDialogBuilder(this)
            .setTitle("Доступно обновление ${info.version}")
            .setMessage(msg)
            .setPositiveButton("Обновить") { _, _ -> startUpdateDownload(info) }
            .setNegativeButton("Позже") { _, _ -> skippedUpdateVersion = info.version }
            .setOnCancelListener { skippedUpdateVersion = info.version }
            .show()
    }

    private fun startUpdateDownload(info: UpdateInfo) {
        if (progressDialog != null || isFinishing || isDestroyed) return
        val box = vbox(18, 14)
        val label = tv("Загрузка… 0%", 12f, C.dim)
        val bar = ProgressBar(this, null, android.R.attr.progressBarStyleHorizontal)
        bar.max = 100
        bar.progress = 0
        box.add(label)
        box.add(bar, top = 8)
        val dlg = MaterialAlertDialogBuilder(this)
            .setTitle("Загрузка обновления ${info.version}")
            .setView(box)
            .setCancelable(false)
            .show()
        progressDialog = dlg
        RemoteLog.log("Update", "download start ${info.version}")
        lifecycleScope.launch {
            try {
                val file = Updater.download(this@MainActivity, info) { pct ->
                    runOnUiThread {
                        if (progressDialog === dlg && !isFinishing && !isDestroyed) {
                            bar.progress = pct
                            label.text = if (pct >= 100) "Готово, открываем установщик…" else "Загрузка… $pct%"
                        }
                    }
                }
                if (progressDialog === dlg) {
                    dlg.dismiss()
                    progressDialog = null
                }
                if (isFinishing || isDestroyed) return@launch
                RemoteLog.log("Update", "downloaded ${file.name} ${file.length()} bytes")
                installApk(file)
            } catch (e: CancellationException) {
                if (progressDialog === dlg) {
                    dlg.dismiss()
                    progressDialog = null
                }
                throw e
            } catch (e: Exception) {
                if (progressDialog === dlg) {
                    dlg.dismiss()
                    progressDialog = null
                }
                RemoteLog.log("Update", "download failed: ${e.javaClass.name}: ${e.message}")
                if (isFinishing || isDestroyed) return@launch
                MaterialAlertDialogBuilder(this@MainActivity)
                    .setTitle("Не удалось скачать обновление")
                    .setMessage(e.message ?: "Проверь подключение к интернету и попробуй ещё раз.")
                    .setPositiveButton("Повторить") { _, _ -> startUpdateDownload(info) }
                    .setNegativeButton("Закрыть", null)
                    .show()
            }
        }
    }

    private fun installApk(file: File) {
        if (Build.VERSION.SDK_INT >= 26 && !packageManager.canRequestPackageInstalls()) {
            pendingInstall = file
            MaterialAlertDialogBuilder(this)
                .setTitle("Разрешите установку обновления")
                .setMessage("Android требует разрешить установку приложений из этого источника. Откроются настройки — включи «Разрешить установку из этого источника» и вернись в приложение, установка начнётся автоматически.")
                .setPositiveButton("Открыть настройки") { _, _ ->
                    try {
                        startActivity(Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, Uri.parse("package:$packageName")))
                    } catch (e: Exception) {
                        pendingInstall = null
                        toast("Не удалось открыть настройки: ${e.message}")
                    }
                }
                .setNegativeButton("Отмена") { _, _ -> pendingInstall = null }
                .show()
            return
        }
        launchInstaller(file)
    }

    private fun launchInstaller(file: File) {
        try {
            val uri = FileProvider.getUriForFile(this, "$packageName.fileprovider", file)
            val intent = Intent(Intent.ACTION_VIEW)
                .setDataAndType(uri, "application/vnd.android.package-archive")
                .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_ACTIVITY_NEW_TASK)
            intent.clipData = ClipData.newRawUri("apk", uri)
            startActivity(intent)
            RemoteLog.log("Update", "installer opened ${file.name}")
        } catch (e: Exception) {
            RemoteLog.log("Update", "installer error: ${e.javaClass.name}: ${e.message}")
            toast("Не удалось открыть установщик: ${e.message}")
        }
    }

    // ---------------------------------------------------------------- crash report
    private fun checkCrashReport(): Boolean {
        try {
            val f = File(filesDir, "last_crash.txt")
            if (!f.exists()) return false
            val text = f.readText().take(6000)
            f.delete()
            val tv = tv(text, 10f, C.dim)
            tv.setTypeface(Typeface.MONOSPACE)
            tv.setTextIsSelectable(true)
            val box = vbox(14, 12)
            box.add(tv)
            val scroll = ScrollView(this)
            scroll.setBackgroundColor(C.bg)
            scroll.addView(box, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
            val h = (resources.displayMetrics.heightPixels * 0.55).toInt()
            scroll.layoutParams = ViewGroup.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, h)
            MaterialAlertDialogBuilder(this)
                .setTitle("Прошлый запуск завершился ошибкой")
                .setView(scroll)
                .setPositiveButton("Скопировать") { _, _ -> copyText(text) }
                .setNegativeButton("Закрыть", null)
                .show()
            return true
        } catch (e: kotlinx.coroutines.CancellationException) { throw e }
        catch (e: Exception) {
            return false
        }
    }
}
