# MannCo Legacy

Проект приватного сервера **Team Fortress 2 (2015, build 2959078)**: собственный backend и сайт, лаунчер для Windows/Linux, нативное Android-приложение.

## Что внутри

- `backend/` — FastAPI-бэкенд и веб-сайт (аккаунты, инвентарь, магазин, дропы, контракты, обмены, маркет, друзья, лобби, матчмейкинг, **форум**, **личные чаты (ЛС)**, двухфакторная аутентификация TOTP, админка и **запуск/остановка серверов админами** с приглашениями).
- `launcher/` — лаунчер для ПК на Rust + egui (Windows и Linux): вход (включая код 2FA), серверы, лобби, инвентарь, магазин, дропы, обмены, маркет, друзья, **форум**, **чаты**, профиль, админка, запуск TF2. Windows-сборка совместима с Windows 7 SP1+ (Rust 1.77.2, без API Windows 8+/10, заглушка `xinput1_4.dll` для Goldberg). Linux-версия содержит встроенный Xwayland и 32-битный runtime.
- `android/` — нативное Android-приложение (Kotlin, Android 7.0+): серверы и приглашения, инвентарь, магазин, дропы, контракты, маркет, друзья, обмены, **форум**, **личные чаты**, профиль, 2FA (встроенный TOTP-аутентификатор и вход по коду), админка серверов и игроков.
- `tools/windows/` — исходники вспомогательных Windows-компонентов (GC-шим `mcl_gc.c`, `mcl_launch.c`, заглушка `xinput1_4.dll`).
- `server/modules/mvm_bots/` — серверный SourceMod-плагин `mannco_mvm_bots` для MvM-ботов (апгрейды, Скаут собирает деньги, Медик ставит Projectile Shield), gamedata TF2Attributes и скрипт установки аддонов (MetaMod:Source + SourceMod 1.7.2 + TF2Attributes 1.2.1).

## Возможности

- **Аккаунты и профиль:** регистрация/вход, био, аватарки (PNG/JPG/WebP → 256×256 PNG), цвет аватарки, смена пароля, статистика, достижения, таблица лидеров.
- **Двухфакторная аутентификация:** TOTP (RFC 6238, 6 цифр, 30 с) + 8 одноразовых кодов восстановления. Секрет хранится в Android-приложении, приложение показывает актуальный код для входа на сайте/в лаунчере/в приложении.
- **Экономика:** жетоны, дропы за активную игру, контракты, магазин, крафт 3→1, разбор предметов, маркет (комиссия 5%).
- **Сообщество:** друзья, обмены, **форум** (темы и ответы, удаление автором/админом), **личные чаты** (непрочитанные, превью диалогов).
- **Серверы:** публичный список через собственный Steam master server, приватные серверы по приглашениям, админ-панель запускает отдельные TF2-серверы на лету (режим, карта, боты, лимит игроков, публичный/приватный доступ, приглашения по логинам).
- **MvM-лобби и боты:** 5 операций (22 миссии), прохождение цепочки карт, награды всем участникам (включая золотые предметы с повышенной ценой в магазине), боты в лобби с выбором класса; серверный плагин `mannco_mvm_bots` (SourceMod 1.7.2 + TF2Attributes) даёт ботам MvM-апгрейды, сбор денег Скаутом и Projectile Shield Медика.
- **TF2-клиенты:** нативный Linux-клиент (x86, Goldberg + Xwayland) и Windows-клиент (Goldberg + `mcl_gc.dll`), синхронизация инвентаря и лодаута через фоновый watcher.

## Сборка

### Backend
```bash
pip install -r backend/requirements.txt
MANNCO_DB=/opt/mannco-legacy/mannco.db uvicorn app:app --host 0.0.0.0 --port 27900
```
Файлы `backend/app.py` и `backend/static/` рассчитаны на каталог `/opt/mannco-legacy/`. Для работы админ-серверов нужны `/opt/tf2srv` (TF2 dedicated server) и `/opt/tf2-steam/config.json` (master server).

### Лаунчер (Rust)
```bash
# Windows 7+ (GNU toolchain, рекомендуется Rust 1.77.2):
cargo build --release   # выдаёт target/release/mannco-launcher.exe
# Linux:
cargo build --release
```
Крупные бинарные ресурсы в репозиторий не включены (см. `launcher/assets/README.md`): `steam_api_goldberg.dll`, `linux/libsteam_api.so`, `linux/xwayland.zip`, `linux/linux32_runtime.zip`, `mcl_gc.dll`, `mcl_launch.exe`, `app_icon.o`. Их нужно собрать/положить в `launcher/assets/` перед сборкой. Для встраивания иконки exe: `windres assets/app.rc -O coff -o assets/app_icon.o`.

### Android
```bash
cd android
# ключ для подписи (файл в репозиторий не входит):
keytool -genkeypair -keystore app/mannco-release.jks -alias mannco -keyalg RSA -keysize 2048 -validity 10000 -storepass mannco123 -keypass mannco123 -dname "CN=MannCo Legacy"
gradle assembleRelease
```
Требуется Android SDK (platform 34, build-tools 34.0.0), JDK 17 и Gradle 8.7.

## Безопасность

В репозитории нет паролей серверов, ключей подписи, токенов и персональных данных. Перед развёртыванием замените `Api.BASE` (Android `Api.kt`, лаунчер `game.rs`/`api.rs`) на свой домен, настройте TLS и ограничьте доступ к админ-функциям.

## Лицензия

Проект распространяется под лицензией **GNU General Public License v3.0 (GPL-3.0-or-later)** — см. файл `LICENSE`.
Исходный код открыт: вы можете использовать, изменять и распространять его на условиях GPLv3 (с обязательным сохранением лицензии и предоставлением исходников производных работ).

Сторонние компоненты распространяются на своих лицензиях: Goldberg Emulator — LGPL-2.1, библиотеки AndroidX/Material/Coil — Apache-2.0, шрифт Unbounded — SIL OFL 1.1.

## Примечание про TF2 на Android

Нативного порта клиента TF2 2015 (build 2959078) на Android не существует: исходники игры 2015 года закрыты, клиент — x86. Открытые Android-порты Source (TF2 Classic / nillerusr source-engine) основаны на старых/утёкших исходниках и несовместимы с сервером 2015 года. Android-приложение в этом репозитории — нативный клиент лаунчера/сайта.
