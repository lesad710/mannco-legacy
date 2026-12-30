# MvM-боты MannCo Legacy (SourceMod-плагин)

Плагин `mannco_mvm_bots.smx` добавляет MvM-поведение ботам лобби (TFBot на RED-команде в MvM):

- **Апгрейды (закупка):** при спавне и на старте каждой волны боты получают MvM-атрибуты:
  - здоровье (`max health additive bonus`), сопротивления пулям/взрыву/огню/критам, регенерацию, скорость;
  - оружие: урон, скорострельность, перезарядку, размер магазина, запас патронов;
  - Медик: `generate rage on heal`, усиление лечения и уберзаряда;
  - Инженер: прочность построек, скорострельность турели, запас металла, регенерацию металла.
- **Скаут собирает деньги:** находит ближайший `item_currencypack_*` (не распределённый), телепортируется к нему и вызывает игровую функцию `CCurrencyPack::DistributedBy`, начисляя деньги команде.
- **Медик использует Projectile Shield:** накапливает ярость, при 100% разворачивается к ближайшему врагу и вызывает `CWeaponMedigun::CreateMedigunShield`; щит живёт ~9 секунд, затем перезарядка ~6 секунд.

Плагин работает только в MvM (`m_bPlayingMannVsMachine` или карта `mvm_*`) и только для фейковых клиентов (ботов) на RED; на обычных картах и для людей он ничего не делает.

## Зависимости (проверено на TF2 build 2959078 / 2015)

- Metamod:Source **1.10.7-git951**
- SourceMod **1.7.2-git5208** (1.7.3 на этом билде зависал)
- [TF2Attributes](https://github.com/FlaminSarge/tf2attributes) **1.2.1** (`tf2attributes.smx` + `tf2.attributes.txt`)
- В `tf2.attributes.txt` добавлена сигнатура `CEconItem::SetCustomName` (символ `_ZN9CEconItem13SetCustomNameEPKc`), иначе 1.2.1 ругается при загрузке.

В `core.cfg` обязательно `"DisableAutoUpdate" "yes"`, иначе автообновление SourceMod перезапишет gamedata версиями для современного TF2. Штатные плагины SourceMod отключены.

## Состав

- `mannco_mvm_bots.sp` — исходник (компилируется `spcomp` из SourceMod 1.7.2).
- `mannco_mvm_bots.smx` — собранный плагин.
- `tf2.attributes.txt` — gamedata для TF2Attributes 1.2.1 с добавленной сигнатурой.
- `install_addons.sh` — пример сборки/установки аддонов в `/opt/tf2srv/tf/addons` (пути к архивам MM:S/SM и TF2Attributes задаются переменными).

## Серверные команды (RCON/консоль)

- `mvm_bots_status` — диагностика: боты, классы, здоровье, ярость, щиты, паки денег.
- `mvm_bots_test_shield` — принудительно активировать щит у ботов-медиков.
- `mvm_bots_test_upgrades` — повторно применить апгрейды.
- `mvm_bots_spawn_pack` — создать тестовый денежный пак рядом со Скаутом-ботом.

Конвары: `mcl_mvm_bots_enabled` (1), `mcl_mvm_bots_debug` (0).
