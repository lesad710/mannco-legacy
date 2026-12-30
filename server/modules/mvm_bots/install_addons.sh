#!/bin/bash
# Пример установки аддонов MvM-ботов в /opt/tf2srv/tf/addons.
# Использует уже скачанные архивы:
#   MM_S_TAR=/root/smtest/mm.tar.gz            (MetaMod:Source 1.10.7-git951)
#   SM_TAR=/root/smtest/sm5208.tar.gz           (SourceMod 1.7.2-git5208)
#   TFA_SMX=/root/tf2attributes_121.smx         (TF2Attributes 1.2.1)
#   SRC_DIR=/opt/mvm_plugin                     (этот каталог с mannco_mvm_bots.smx и tf2.attributes.txt)
set -e
TF_ROOT=${TF_ROOT:-/opt/tf2srv/tf}
STAGE=${STAGE:-/opt/mvm_prod_addons}
SRC_DIR=${SRC_DIR:-$(cd "$(dirname "$0")" && pwd)}
MM_S_TAR=${MM_S_TAR:-/root/smtest/mm.tar.gz}
SM_TAR=${SM_TAR:-/root/smtest/sm5208.tar.gz}
TFA_SMX=${TFA_SMX:-/root/tf2attributes_121.smx}

rm -rf "$STAGE" && mkdir -p "$STAGE"
tar xzf "$MM_S_TAR" -C "$STAGE"
tar xzf "$SM_TAR" -C "$STAGE"

SM="$STAGE/addons/sourcemod"
# Отключаем автообновление SourceMod (иначе gamedata перезапишется версиями для нового TF2).
python3 - "$SM/configs/core.cfg" <<'PY'
import re, sys
p = sys.argv[1]
s = open(p, encoding="utf-8", errors="replace").read()
s = re.sub(r'("DisableAutoUpdate"\s+)"no"', r'\1"yes"', s)
open(p, "w", encoding="utf-8").write(s)
PY
# Отключаем штатные плагины (nextmap и т.п. на билде 2015 сыплют ошибками).
mkdir -p "$SM/plugins/disabled"
mv "$SM/plugins/"*.smx "$SM/plugins/disabled/" 2>/dev/null || true

cp "$SRC_DIR/tf2.attributes.txt" "$SM/gamedata/tf2.attributes.txt"
cp "$TFA_SMX" "$SM/plugins/tf2attributes.smx"
cp "$SRC_DIR/mannco_mvm_bots.smx" "$SM/plugins/mannco_mvm_bots.smx"
rm -f "$SM/logs/"*

rm -rf "$TF_ROOT/addons"
cp -a "$STAGE/addons" "$TF_ROOT/addons"
if id tf2srv >/dev/null 2>&1; then
    chown -R tf2srv:tf2srv "$TF_ROOT/addons"
fi
chmod -R u+rwX,go+rX "$TF_ROOT/addons"
echo "Installed: $TF_ROOT/addons (SourceMod 1.7.2 + TF2Attributes 1.2.1 + mannco_mvm_bots)"
