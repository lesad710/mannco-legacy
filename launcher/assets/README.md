# Бинарные ресурсы лаунчера (не входят в репозиторий)

Положите сюда перед сборкой:

- `steam_api_goldberg.dll` — модифицированный Goldberg Steam API (Windows x86, файл кладётся в `bin/steam_api.dll`).
- `mcl_gc.dll` — GC-шим для TF2 (исходник в `tools/windows/mcl_gc.c`).
- `mcl_launch.exe` — лаунчер `hl2.exe` с нужными аргументами (исходник `tools/windows/mcl_launch.c`).
- `linux/libsteam_api.so` — Goldberg для Linux-клиента (наш форк).
- `linux/xwayland.zip` — встроенный Xwayland с библиотеками (Wayland без системного Xwayland).
- `linux/linux32_runtime.zip` — встроенный 32-битный runtime (glibc, X11, Mesa llvmpipe, звук).
- `app_icon.o` — иконка exe (собирается: `x86_64-w64-mingw32-windres assets/app.rc -O coff -o assets/app_icon.o`).

В репозитории уже есть: шрифты `Unbounded-*.ttf`, `app_icon.png`, `app.ico`, `app.rc`, `xinput1_4.dll` (Win7-заглушка).
