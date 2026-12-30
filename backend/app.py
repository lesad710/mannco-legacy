#!/usr/bin/env python3
"""MannCo Legacy — backend (аккаунты, жетоны, инвентарь, дропы, магазин, друзья, трейды, маркет)."""
import base64
import fcntl
import hashlib
import hmac
import io
import json
import os
import random
import re
import secrets
import socket
import sqlite3
import struct
import subprocess
import threading
import time
import urllib.parse
import urllib.request
from typing import List, Optional

from fastapi import Depends, FastAPI, Header, HTTPException, Request
from fastapi.middleware.cors import CORSMiddleware
from fastapi.responses import FileResponse
from fastapi.staticfiles import StaticFiles
from pydantic import BaseModel

BASE = os.path.dirname(os.path.abspath(__file__))
DB_PATH = os.environ.get("MANNCO_DB", os.path.join(BASE, "mannco.db"))
STATIC_DIR = os.path.join(BASE, "static")
GC_USERS_DIR = os.environ.get("MANNCO_GC_USERS_DIR", "/opt/tf2srv/bin/gc_users")
STEAM_ID_BASE = 76561197960265728
STEAM_ACCOUNT_BASE = 9000000
DROP_INTERVAL = int(os.environ.get("MANNCO_DROP_INTERVAL", "3600"))
TOKENS_PER_HOUR = int(os.environ.get("MANNCO_TOKENS_PER_HOUR", "10"))
MARKET_FEE = 0.05
START_TOKENS = 500
CATALOG_PATH = os.path.join(BASE, "tf2_catalog.json")
AVATAR_DIR = os.environ.get("MANNCO_AVATAR_DIR", os.path.join(BASE, "avatars"))
MAX_AVATAR_BYTES = 12 * 1024 * 1024

# defindex in items_game.txt for the original curated seed items (stable keys).
SEED_DEFINDEX = {
    "force-a-nature": 45, "direct-hit": 127, "backburner": 40, "natascha": 41,
    "scottish-resistance": 130, "huntsman": 56, "kritzkrieg": 35, "ambassador": 61,
    "frontier-justice": 141, "degreaser": 215, "market-gardener": 416, "axtinguisher": 38,
    "ubersaw": 37, "black-box": 228, "reserve-shooter": 415, "tomislav": 424,
    "soda-popper": 448, "shortstop": 220, "widowmaker": 527, "loose-cannon": 996,
    "iron-bomber": 1151, "holiday-punch": 656, "mann-co-cap": 261, "ghastly-gibus": 116,
    "pyrovision-goggles": 744, "googly-gazer": 389, "tough-guys-toque": 97, "ebenezer": 675,
    "alien-swarm-parasite": 189, "camera-beard": 103, "physicians-procedure-mask": 144,
    "professors-peculiarity": 384, "team-captain": 378, "bills-hat": 126, "killers-kabuto": 359,
    "modest-pile-of-hat": 139, "soldiers-stash": 54, "hound-dog": 145, "officers-ushanka": 96,
    "prussian-pickelhaube": 50, "vintage-tyrolean": 101, "masters-yellow-belt": 110,
}
MASTER_STATUS_URL = os.environ.get("MANNCO_MASTER_URL", "http://127.0.0.1:27888/api/status")
ONLINE_WINDOW = 90

app = FastAPI(title="MannCo Legacy", version="0.1.0")
app.add_middleware(
    CORSMiddleware,
    allow_origins=["*"],
    allow_methods=["*"],
    allow_headers=["*"],
)

# key, name, kind, rarity, price_tokens, drop_weight, icon, description
ITEMS = [
    ("force-a-nature", "Force-A-Nature", "weapon", "common", 60, 100, "🔫", "Обрез разведчика: два выстрела, которые отбрасывают и тебя, и врага."),
    ("direct-hit", "Direct Hit", "weapon", "common", 70, 100, "🚀", "Ракетница солдата с мини-критами по воздушным целям."),
    ("backburner", "Backburner", "weapon", "common", 80, 100, "🔥", "Огнемёт поджигателя: криты в спину."),
    ("natascha", "Natascha", "weapon", "common", 90, 100, "🔩", "Пулемёт, замедляющий врагов под огнём."),
    ("scottish-resistance", "Scottish Resistance", "weapon", "common", 80, 100, "💣", "Липучки подрывника с ручным подрывом."),
    ("huntsman", "Huntsman", "weapon", "common", 75, 100, "🏹", "Лук снайпера: стрелы летят по дуге."),
    ("kritzkrieg", "Kritzkrieg", "weapon", "common", 85, 100, "⚡", "Медиган с крит-ударом вместо ульты."),
    ("ambassador", "Ambassador", "weapon", "common", 70, 100, "🔫", "Револьвер шпиона с критами в голову."),
    ("frontier-justice", "Frontier Justice", "weapon", "common", 65, 100, "🔧", "Дробовик инженера с критами за турели."),
    ("degreaser", "Degreaser", "weapon", "common", 75, 100, "🔥", "Огнемёт с быстрым переключением."),
    ("market-gardener", "Market Gardener", "weapon", "common", 70, 100, "🪓", "Лопата солдата с критами в прыжке."),
    ("axtinguisher", "Axtinguisher", "weapon", "common", 70, 100, "🪓", "Топор поджигателя с критами по горящим."),
    ("ubersaw", "Ubersaw", "weapon", "common", 75, 100, "🪚", "Пила медика, заряжающая ульту."),
    ("black-box", "Black Box", "weapon", "common", 70, 100, "🚀", "Ракетница солдата, лечащая при попадании."),
    ("reserve-shooter", "Reserve Shooter", "weapon", "common", 65, 100, "🔫", "Дробовик с мини-критами по подброшенным."),
    ("tomislav", "Tomislav", "weapon", "common", 85, 100, "🔩", "Пулемёт с бесшумной раскруткой."),
    ("soda-popper", "Soda Popper", "weapon", "common", 65, 100, "🥤", "Дробовик разведчика с прыжками в воздухе."),
    ("shortstop", "Shortstop", "weapon", "common", 65, 100, "🔫", "Дробовик разведчика с быстрой перезарядкой."),
    ("widowmaker", "Widowmaker", "weapon", "common", 70, 100, "🔧", "Дробовик инженера, возвращающий металл."),
    ("loose-cannon", "Loose Cannon", "weapon", "common", 80, 100, "💣", "Пушка подрывника с ядрами."),
    ("iron-bomber", "Iron Bomber", "weapon", "common", 70, 100, "💣", "Гранатомёт с почти не катящимися гранатами."),
    ("holiday-punch", "Holiday Punch", "weapon", "common", 70, 100, "🥊", "Кулаки хеви, заставляющие врагов смеяться."),
    ("mann-co-cap", "Mann Co. Cap", "cosmetic", "uncommon", 250, 22, "🧢", "Фирменная кепка Mann Co. — для тех, кто работает на совесть."),
    ("ghastly-gibus", "Ghastly Gibus", "cosmetic", "uncommon", 220, 24, "👒", "Праздничный цилиндр с призрачным очарованием."),
    ("pyrovision-goggles", "Pyrovision Goggles", "cosmetic", "uncommon", 240, 22, "🥽", "Очки, в которых мир становится радужнее."),
    ("googly-gazer", "Googly Gazer", "cosmetic", "uncommon", 300, 18, "👁️", "Механический глаз с бегающими зрачками."),
    ("tough-guys-toque", "Tough Guy's Toque", "cosmetic", "uncommon", 280, 18, "🧶", "Тёплая шапка с помпоном."),
    ("ebenezer", "Ebenezer", "cosmetic", "rare", 450, 10, "🎅", "Праздничный колпак с бородой."),
    ("alien-swarm-parasite", "Alien Swarm Parasite", "cosmetic", "rare", 500, 9, "👾", "Инопланетный паразит, прижившийся на голове."),
    ("camera-beard", "Camera Beard", "cosmetic", "rare", 420, 10, "🧔", "Борода из... фотоаппаратов? Шпион одобряет."),
    ("physicians-procedure-mask", "Physician's Procedure Mask", "cosmetic", "rare", 480, 9, "😷", "Медицинская маска, стильная и в 2015-м."),
    ("professors-peculiarity", "Professor's Peculiarity", "cosmetic", "rare", 460, 9, "🤓", "Очки профессора с очень умным видом."),
    ("team-captain", "Team Captain", "hat", "legendary", 2500, 2, "🎩", "Легендарная фуражка капитана команды."),
    ("bills-hat", "Bill's Hat", "hat", "legendary", 2200, 2.5, "🎩", "Классическая шляпа Билла."),
    ("killers-kabuto", "Killer's Kabuto", "hat", "rare", 1500, 3, "⛑️", "Самурайский шлем, внушающий уважение."),
    ("modest-pile-of-hat", "Modest Pile of Hat", "hat", "rare", 1300, 3, "🎩", "Скромная стопка шляп. Ничего лишнего."),
    ("soldiers-stash", "Soldier's Stash", "hat", "rare", 1200, 3, "🎖️", "Фуражка солдата."),
    ("hound-dog", "Hound Dog", "hat", "rare", 1250, 3, "🕶️", "Причёска Элвиса для хеви."),
    ("officers-ushanka", "Officer's Ushanka", "hat", "rare", 1350, 3, "🧢", "Ушанка с кокардой."),
    ("prussian-pickelhaube", "Prussian Pickelhaube", "hat", "rare", 1300, 3, "🪖", "Пикельхаубе с остриём."),
    ("vintage-tyrolean", "Vintage Tyrolean", "hat", "rare", 1400, 3, "🎩", "Старинная тирольская шляпа."),
    ("masters-yellow-belt", "Master's Yellow Belt", "hat", "rare", 1200, 3, "🥋", "Жёлтый пояс мастера боевых искусств."),
]

SCHEMA = """
CREATE TABLE IF NOT EXISTS users(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  username TEXT UNIQUE NOT NULL,
  display_name TEXT NOT NULL,
  password_hash TEXT NOT NULL,
  salt TEXT NOT NULL,
  avatar_hue INTEGER NOT NULL DEFAULT 20,
  bio TEXT NOT NULL DEFAULT '',
  tokens INTEGER NOT NULL DEFAULT 0,
  last_drop_at REAL NOT NULL DEFAULT 0,
  created_at REAL NOT NULL,
  last_seen_at REAL NOT NULL DEFAULT 0,
  is_admin INTEGER NOT NULL DEFAULT 0,
  banned INTEGER NOT NULL DEFAULT 0,
  ban_reason TEXT NOT NULL DEFAULT '',
  banned_at REAL NOT NULL DEFAULT 0
);
CREATE TABLE IF NOT EXISTS sessions(
  token TEXT PRIMARY KEY,
  user_id INTEGER NOT NULL,
  created_at REAL NOT NULL,
  expires_at REAL NOT NULL
);
CREATE TABLE IF NOT EXISTS items(
  key TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  kind TEXT NOT NULL,
  rarity TEXT NOT NULL,
  price_tokens INTEGER NOT NULL,
  drop_weight REAL NOT NULL,
  icon TEXT NOT NULL,
  description TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS inventories(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  user_id INTEGER NOT NULL,
  item_key TEXT NOT NULL,
  acquired_at REAL NOT NULL,
  source TEXT NOT NULL DEFAULT 'drop'
);
CREATE INDEX IF NOT EXISTS idx_inv_user ON inventories(user_id);
CREATE TABLE IF NOT EXISTS drops(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  user_id INTEGER NOT NULL,
  item_key TEXT NOT NULL,
  dropped_at REAL NOT NULL
);
CREATE TABLE IF NOT EXISTS friend_links(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  user_a INTEGER NOT NULL,
  user_b INTEGER NOT NULL,
  requester INTEGER NOT NULL,
  status TEXT NOT NULL,
  created_at REAL NOT NULL,
  UNIQUE(user_a, user_b)
);
CREATE TABLE IF NOT EXISTS trades(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  from_user INTEGER NOT NULL,
  to_user INTEGER NOT NULL,
  status TEXT NOT NULL,
  message TEXT NOT NULL DEFAULT '',
  created_at REAL NOT NULL,
  resolved_at REAL,
  give_tokens INTEGER NOT NULL DEFAULT 0,
  want_tokens INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE IF NOT EXISTS trade_items(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  trade_id INTEGER NOT NULL,
  side TEXT NOT NULL,
  inv_id INTEGER NOT NULL,
  item_key TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS listings(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  seller_id INTEGER NOT NULL,
  inv_id INTEGER NOT NULL,
  item_key TEXT NOT NULL,
  price INTEGER NOT NULL,
  status TEXT NOT NULL,
  created_at REAL NOT NULL,
  sold_at REAL,
  buyer_id INTEGER
);
CREATE TABLE IF NOT EXISTS token_ledger(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  user_id INTEGER NOT NULL,
  delta INTEGER NOT NULL,
  reason TEXT NOT NULL,
  created_at REAL NOT NULL
);
CREATE TABLE IF NOT EXISTS mm_queue(
  user_id INTEGER PRIMARY KEY,
  mode TEXT NOT NULL,
  joined_at REAL NOT NULL
);
CREATE TABLE IF NOT EXISTS mm_lobbies(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  mode TEXT NOT NULL,
  server_addr TEXT NOT NULL,
  created_at REAL NOT NULL
);
CREATE TABLE IF NOT EXISTS mm_members(
  lobby_id INTEGER NOT NULL,
  user_id INTEGER NOT NULL,
  PRIMARY KEY (lobby_id, user_id)
);
CREATE TABLE IF NOT EXISTS contracts(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  user_id INTEGER NOT NULL,
  kind TEXT NOT NULL,
  title TEXT NOT NULL,
  descr TEXT NOT NULL,
  target REAL NOT NULL,
  progress REAL NOT NULL DEFAULT 0,
  reward_tokens INTEGER NOT NULL DEFAULT 0,
  reward_items INTEGER NOT NULL DEFAULT 0,
  status TEXT NOT NULL DEFAULT 'active',
  created_at REAL NOT NULL,
  completed_at REAL,
  claimed_at REAL,
  expires_at REAL NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_contracts_user ON contracts(user_id);
CREATE TABLE IF NOT EXISTS achievements(
  user_id INTEGER NOT NULL,
  code TEXT NOT NULL,
  unlocked_at REAL NOT NULL,
  PRIMARY KEY (user_id, code)
);
CREATE TABLE IF NOT EXISTS custom_lobbies(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  owner_id INTEGER NOT NULL,
  name TEXT NOT NULL,
  mode TEXT NOT NULL DEFAULT 'pub',
  server_addr TEXT NOT NULL,
  operation TEXT NOT NULL DEFAULT '',
  admin_server_id INTEGER NOT NULL DEFAULT 0,
  max_players INTEGER NOT NULL DEFAULT 12,
  created_at REAL NOT NULL,
  status TEXT NOT NULL DEFAULT 'open'
);
CREATE TABLE IF NOT EXISTS mvm_rewards(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  lobby_id INTEGER NOT NULL,
  user_id INTEGER NOT NULL,
  tokens INTEGER NOT NULL,
  cosmetic_key TEXT NOT NULL,
  weapon_key TEXT NOT NULL,
  mission TEXT NOT NULL DEFAULT '',
  golden INTEGER NOT NULL DEFAULT 0,
  claimed_at REAL NOT NULL,
  UNIQUE(lobby_id, user_id)
);
CREATE TABLE IF NOT EXISTS mvm_lobby_bots(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  lobby_id INTEGER NOT NULL,
  class TEXT NOT NULL DEFAULT 'scout',
  name TEXT NOT NULL DEFAULT '',
  created_at REAL NOT NULL
);
CREATE TABLE IF NOT EXISTS custom_lobby_members(
  lobby_id INTEGER NOT NULL,
  user_id INTEGER NOT NULL,
  joined_at REAL NOT NULL,
  PRIMARY KEY (lobby_id, user_id)
);
CREATE TABLE IF NOT EXISTS admin_servers(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  owner_id INTEGER NOT NULL,
  name TEXT NOT NULL,
  mode TEXT NOT NULL DEFAULT 'pub',
  map TEXT NOT NULL,
  bots INTEGER NOT NULL DEFAULT 0,
  max_players INTEGER NOT NULL DEFAULT 24,
  privacy TEXT NOT NULL DEFAULT 'public',
  game_port INTEGER NOT NULL,
  relay_port INTEGER NOT NULL,
  rcon_password TEXT NOT NULL DEFAULT '',
  status TEXT NOT NULL DEFAULT 'stopped',
  error TEXT NOT NULL DEFAULT '',
  created_at REAL NOT NULL,
  started_at REAL NOT NULL DEFAULT 0,
  stopped_at REAL NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS idx_admin_srv_owner ON admin_servers(owner_id);
CREATE TABLE IF NOT EXISTS server_invites(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  server_id INTEGER NOT NULL,
  inviter_id INTEGER NOT NULL,
  invitee_id INTEGER NOT NULL,
  status TEXT NOT NULL DEFAULT 'pending',
  created_at REAL NOT NULL,
  responded_at REAL NOT NULL DEFAULT 0,
  UNIQUE(server_id, invitee_id)
);
CREATE INDEX IF NOT EXISTS idx_srv_inv_invitee ON server_invites(invitee_id);
CREATE TABLE IF NOT EXISTS forum_threads(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  user_id INTEGER NOT NULL,
  title TEXT NOT NULL,
  body TEXT NOT NULL,
  created_at REAL NOT NULL,
  updated_at REAL NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_forum_threads_updated ON forum_threads(updated_at);
CREATE TABLE IF NOT EXISTS forum_replies(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  thread_id INTEGER NOT NULL,
  user_id INTEGER NOT NULL,
  body TEXT NOT NULL,
  created_at REAL NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_forum_replies_thread ON forum_replies(thread_id);
CREATE TABLE IF NOT EXISTS chat_messages(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  from_user INTEGER NOT NULL,
  to_user INTEGER NOT NULL,
  body TEXT NOT NULL,
  created_at REAL NOT NULL,
  read_at REAL NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS idx_chat_pair ON chat_messages(from_user, to_user, id);
CREATE TABLE IF NOT EXISTS client_logs(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  created_at REAL NOT NULL,
  platform TEXT NOT NULL DEFAULT '',
  app_version TEXT NOT NULL DEFAULT '',
  kind TEXT NOT NULL DEFAULT 'log',
  message TEXT NOT NULL DEFAULT '',
  device TEXT NOT NULL DEFAULT '',
  user_id INTEGER NOT NULL DEFAULT 0,
  username TEXT NOT NULL DEFAULT '',
  ip TEXT NOT NULL DEFAULT ''
);
CREATE INDEX IF NOT EXISTS idx_client_logs_created ON client_logs(created_at);
"""

MM_WAIT = float(os.environ.get("MANNCO_MM_WAIT", "5"))
MM_MODES = {
    "casual": {
        "name": "Быстрая игра: Паблик #1",
        "desc": "Casual-матч на cp_badlands, ротация карт, до 24 игроков.",
        "needed": 24,
        "server": "178.20.46.39:27117",
    },
    "casual2": {
        "name": "Быстрая игра: Паблик #2",
        "desc": "Casual-матч на pl_upward (Payload), до 24 игроков.",
        "needed": 24,
        "server": "178.20.46.39:27130",
    },
    "mvm": {
        "name": "MvM: Mannworks",
        "desc": "Кооператив против роботов: mvm_mannworks, 6 игроков.",
        "needed": 6,
        "server": "178.20.46.39:27118",
    },
    "mvm2": {
        "name": "MvM: Coal Town",
        "desc": "Кооператив против роботов: mvm_coaltown, 6 игроков.",
        "needed": 6,
        "server": "178.20.46.39:27131",
    },
    "mvm3": {
        "name": "MvM: Mannhattan",
        "desc": "Кооператив против роботов: mvm_mannhattan, 6 игроков.",
        "needed": 6,
        "server": "178.20.46.39:27132",
    },
    "comp": {
        "name": "Соревновательный 6v6: Badlands",
        "desc": "Турнирный режим 6 на 6, cp_badlands, до 5 побед.",
        "needed": 12,
        "server": "178.20.46.39:27119",
    },
    "comp2": {
        "name": "Соревновательный 6v6: Process",
        "desc": "Турнирный режим 6 на 6, cp_process_final, до 5 побед.",
        "needed": 12,
        "server": "178.20.46.39:27133",
    },
}
MM_LOBBY_TTL = 900
LOBBY_TTL = 6 * 3600
LOBBY_MODES = {"pub": "Паблик", "mvm": "MvM", "comp": "6v6"}
LOBBY_DEFAULT_SERVER = {"pub": "178.20.46.39:27117", "mvm": "178.20.46.39:27118", "comp": "178.20.46.39:27119"}


def db():
    conn = sqlite3.connect(DB_PATH, timeout=20)
    conn.row_factory = sqlite3.Row
    conn.execute("PRAGMA journal_mode=WAL")
    conn.execute("PRAGMA foreign_keys=ON")
    return conn


def _ensure_col(conn, table: str, col: str, decl: str):
    cols = {r[1] for r in conn.execute(f"PRAGMA table_info({table})").fetchall()}
    if col not in cols:
        conn.execute(f"ALTER TABLE {table} ADD COLUMN {col} {decl}")


def _load_catalog() -> list:
    try:
        with open(CATALOG_PATH, "r", encoding="utf-8") as f:
            data = json.load(f)
        return data if isinstance(data, list) else []
    except Exception as e:  # noqa
        print("catalog load error:", e, flush=True)
        return []


GOLD_PRICE_MULT = 3


def apply_gold_price_migration(conn):
    """Raise shop prices for golden items (multiply once)."""
    conn.execute("CREATE TABLE IF NOT EXISTS meta(key TEXT PRIMARY KEY, value TEXT NOT NULL DEFAULT '')")
    row = conn.execute("SELECT value FROM meta WHERE key='gold_price_mult'").fetchone()
    if row and str(row["value"]) == str(GOLD_PRICE_MULT):
        return
    rows = conn.execute("SELECT key, price_tokens FROM items WHERE lower(name) LIKE '%золот%' OR lower(image_inventory) LIKE '%gold%'").fetchall()
    for r in rows:
        oldp = int(r["price_tokens"] or 0)
        newp = max(10, int(round(oldp * GOLD_PRICE_MULT / 10.0) * 10))
        conn.execute("UPDATE items SET price_tokens=? WHERE key=?", (newp, r["key"]))
    conn.execute("INSERT OR REPLACE INTO meta(key, value) VALUES('gold_price_mult', ?)", (str(GOLD_PRICE_MULT),))
    conn.commit()


def init_db():
    conn = db()
    conn.executescript(SCHEMA)
    _ensure_col(conn, "users", "play_seconds", "REAL NOT NULL DEFAULT 0")
    _ensure_col(conn, "users", "active_total", "REAL NOT NULL DEFAULT 0")
    _ensure_col(conn, "users", "last_heartbeat_at", "REAL NOT NULL DEFAULT 0")
    _ensure_col(conn, "users", "banned", "INTEGER NOT NULL DEFAULT 0")
    _ensure_col(conn, "users", "ban_reason", "TEXT NOT NULL DEFAULT ''")
    _ensure_col(conn, "users", "banned_at", "REAL NOT NULL DEFAULT 0")
    _ensure_col(conn, "users", "steam_id", "TEXT NOT NULL DEFAULT ''")
    _ensure_col(conn, "users", "equip_json", "TEXT NOT NULL DEFAULT '{}'")
    _ensure_col(conn, "users", "gc_hash", "TEXT NOT NULL DEFAULT ''")
    _ensure_col(conn, "users", "avatar_updated", "INTEGER NOT NULL DEFAULT 0")
    _ensure_col(conn, "users", "bio", "TEXT NOT NULL DEFAULT ''")
    _ensure_col(conn, "users", "totp_secret", "TEXT NOT NULL DEFAULT ''")
    _ensure_col(conn, "users", "totp_enabled", "INTEGER NOT NULL DEFAULT 0")
    _ensure_col(conn, "users", "totp_pending", "TEXT NOT NULL DEFAULT ''")
    _ensure_col(conn, "users", "totp_recovery", "TEXT NOT NULL DEFAULT '[]'")
    for _u in conn.execute("SELECT id, steam_id FROM users").fetchall():
        if not _u["steam_id"]:
            conn.execute("UPDATE users SET steam_id=? WHERE id=?", (steam_steamid(_u["id"]), _u["id"]))
    conn.execute("UPDATE users SET gc_hash=''")
    _ensure_col(conn, "items", "defindex", "INTEGER")
    _ensure_col(conn, "custom_lobbies", "operation", "TEXT NOT NULL DEFAULT ''")
    _ensure_col(conn, "custom_lobbies", "admin_server_id", "INTEGER NOT NULL DEFAULT 0")
    _ensure_col(conn, "custom_lobbies", "mission", "TEXT NOT NULL DEFAULT ''")
    _ensure_col(conn, "custom_lobbies", "progress", "INTEGER NOT NULL DEFAULT 0")
    _ensure_col(conn, "custom_lobbies", "total_maps", "INTEGER NOT NULL DEFAULT 0")
    _ensure_col(conn, "mvm_rewards", "golden", "INTEGER NOT NULL DEFAULT 0")
    _ensure_col(conn, "items", "image_inventory", "TEXT NOT NULL DEFAULT ''")
    _ensure_col(conn, "items", "item_class", "TEXT NOT NULL DEFAULT ''")
    _ensure_col(conn, "items", "slot", "TEXT NOT NULL DEFAULT ''")
    _ensure_col(conn, "items", "classes", "TEXT NOT NULL DEFAULT ''")
    _ensure_col(conn, "trades", "give_tokens", "INTEGER NOT NULL DEFAULT 0")
    _ensure_col(conn, "trades", "want_tokens", "INTEGER NOT NULL DEFAULT 0")
    for it in ITEMS:
        conn.execute(
            "INSERT OR IGNORE INTO items(key,name,kind,rarity,price_tokens,drop_weight,icon,description) VALUES(?,?,?,?,?,?,?,?)",
            it,
        )
    for key, d in SEED_DEFINDEX.items():
        conn.execute("UPDATE items SET defindex=? WHERE key=? AND (defindex IS NULL OR defindex=0)", (d, key))
    # Full TF2 2015 catalog generated from items_game.txt (all inventory items).
    catalog = _load_catalog()
    for c in catalog:
        if not c.get("seed"):
            conn.execute(
                """INSERT OR IGNORE INTO items
                   (key,name,kind,rarity,price_tokens,drop_weight,icon,description,defindex,image_inventory,item_class)
                   VALUES(?,?,?,?,?,?,?,?,?,?,?)""",
                (
                    c["key"], c["name"], c["kind"], c["rarity"], int(c["price_tokens"]),
                    float(c["drop_weight"]), c.get("icon", ""), c.get("description", ""),
                    int(c["defindex"]), c.get("image_inventory", ""), c.get("item_class", ""),
                ),
            )
        slot = str(c.get("slot") or "")
        classes = ",".join(c.get("classes") or []) if isinstance(c.get("classes"), list) else str(c.get("classes") or "")
        conn.execute("UPDATE items SET slot=?, classes=? WHERE key=?", (slot, classes, c["key"]))
    conn.execute("CREATE INDEX IF NOT EXISTS idx_items_defindex ON items(defindex)")
    conn.execute("UPDATE users SET is_admin=1 WHERE lower(username)='lesad'")
    apply_gold_price_migration(conn)
    conn.commit()
    conn.close()


# ---------------------------------------------------------------------------
# helpers
# ---------------------------------------------------------------------------

def hash_password(password: str, salt: str) -> str:
    return hashlib.pbkdf2_hmac("sha256", password.encode("utf-8"), bytes.fromhex(salt), 120_000).hex()


def make_salt() -> str:
    return secrets.token_hex(16)


def _avatar_updated(row) -> int:
    try:
        return int(row["avatar_updated"] or 0)
    except Exception:
        return 0


def _bio(row) -> str:
    try:
        return str(row["bio"] or "")
    except Exception:
        return ""


def public_user(row) -> dict:
    now = time.time()
    return {
        "id": row["id"],
        "username": row["username"],
        "display_name": row["display_name"],
        "avatar_hue": row["avatar_hue"],
        "avatar_updated": _avatar_updated(row),
        "bio": _bio(row),
        "online": (now - (row["last_seen_at"] or 0)) < ONLINE_WINDOW,
        "last_seen_at": row["last_seen_at"],
    }


def me_dict(row) -> dict:
    r = dict(row)
    d = public_user(r)
    play = float(r.get("play_seconds") or 0)
    remaining = max(0.0, float(DROP_INTERVAL) - play)
    d.update({
        "tokens": r["tokens"],
        "created_at": r["created_at"],
        "last_drop_at": r["last_drop_at"],
        "next_drop_at": time.time() + remaining,
        "drop_interval": DROP_INTERVAL,
        "play_seconds": play,
        "active_total": float(r.get("active_total") or 0),
        "tokens_per_hour": TOKENS_PER_HOUR,
        "is_admin": bool(r["is_admin"]),
        "twofa_enabled": bool(r.get("totp_enabled") or 0),
        "steam_id": r.get("steam_id") or steam_steamid(r["id"]),
    })
    return d


def steam_steamid(uid: int) -> str:
    return str(STEAM_ID_BASE + STEAM_ACCOUNT_BASE + int(uid))


_GC_KIND_RANK = {"weapon": 0, "taunt": 1, "tool": 2, "hat": 3, "other": 4, "cosmetic": 5}


def _gc_items_for_user(conn, urow: dict) -> dict:
    equip = {}
    try:
        eq = json.loads(urow.get("equip_json") or "{}")
        if isinstance(eq, dict):
            equip = eq
    except Exception:
        pass
    rows = conn.execute(
        """SELECT inv.id, inv.item_key, it.kind, it.defindex
           FROM inventories inv JOIN items it ON it.key=inv.item_key
           WHERE inv.user_id=?""",
        (urow["id"],),
    ).fetchall()
    rows = sorted(rows, key=lambda r: (_GC_KIND_RANK.get(r["kind"], 6), r["id"]))
    out = {}
    pos = 0
    for r in rows:
        defidx = int(r["defindex"] or 0)
        if defidx <= 0:
            continue
        pos += 1
        entry = {
            "definition": defidx, "level": 1, "quality": 6, "inventory_pos": pos,
            "quantity": 1, "flags": 0, "origin": 0, "original_id": 0, "style": 0,
            "custom_name": "", "custom_desc": "",
        }
        st = equip.get(str(r["id"]))
        if isinstance(st, list) and st:
            clean_st = []
            for x in st:
                if not isinstance(x, dict):
                    continue
                try:
                    clean_st.append({"class": int(x.get("class", 0)), "slot": int(x.get("slot", 0))})
                except Exception:
                    pass
            if clean_st:
                entry["equip_states"] = clean_st
        out[str(r["id"])] = entry
    return out


def write_gc_file(conn, user_id: int, force: bool = False) -> None:
    row = conn.execute("SELECT * FROM users WHERE id=?", (user_id,)).fetchone()
    if not row:
        return
    urow = dict(row)
    sid = urow.get("steam_id") or steam_steamid(urow["id"])
    path = os.path.join(GC_USERS_DIR, f"{sid}.json")
    items = _gc_items_for_user(conn, urow)
    data = json.dumps(items, ensure_ascii=False, separators=(",", ":"))
    h = hashlib.sha256((sid + "|" + (urow.get("equip_json") or "") + "|" + data).encode("utf-8")).hexdigest()
    if not force and h == (urow.get("gc_hash") or "") and os.path.exists(path):
        return
    try:
        os.makedirs(GC_USERS_DIR, exist_ok=True)
        try:
            os.chmod(GC_USERS_DIR, 0o755)
        except Exception:
            pass
        tmp = path + ".tmp"
        with open(tmp, "w", encoding="utf-8") as f:
            f.write(data)
        os.chmod(tmp, 0o644)
        os.replace(tmp, path)
        conn.execute("UPDATE users SET gc_hash=? WHERE id=?", (h, user_id))
        conn.commit()
    except Exception as e:
        print("gc file write error:", e, flush=True)


def gc_sync_loop():
    while True:
        try:
            conn = db()
            for r in conn.execute("SELECT id FROM users").fetchall():
                write_gc_file(conn, r["id"])
            conn.close()
        except Exception as e:
            print("gc sync loop error:", e, flush=True)
        time.sleep(0.4)


_ICON_KEYS = None

def img_for(key: str) -> str:
    return f"/static/icons/{key}.png"


def _defindex(row) -> int:
    try:
        v = row["defindex"]
    except Exception:
        v = None
    return int(v or 0)


def _classes_list(r) -> list:
    try:
        raw = r["classes"] or ""
    except Exception:
        raw = ""
    return [c for c in str(raw).split(",") if c]


def _row_slot(r) -> str:
    try:
        return str(r["slot"] or "")
    except Exception:
        return ""


def row_item(r) -> dict:
    return {
        "key": r["key"], "name": r["name"], "kind": r["kind"], "rarity": r["rarity"],
        "price_tokens": r["price_tokens"], "icon": r["icon"], "description": r["description"],
        "image": img_for(r["key"]), "defindex": _defindex(r),
        "slot": _row_slot(r), "classes": _classes_list(r),
    }


def inv_list(conn, user_id: int, only_free: bool = False) -> list:
    rows = conn.execute(
        """SELECT inv.id, inv.item_key, inv.acquired_at, inv.source, it.name, it.kind, it.rarity, it.icon,
                  it.description, it.price_tokens, it.defindex, it.slot, it.classes,
                  (SELECT COUNT(*) FROM listings l WHERE l.inv_id=inv.id AND l.status='active') AS listed,
                  (SELECT COUNT(*) FROM trade_items ti JOIN trades t ON t.id=ti.trade_id
                     WHERE ti.inv_id=inv.id AND t.status='pending') AS in_trade
           FROM inventories inv JOIN items it ON it.key=inv.item_key
           WHERE inv.user_id=? ORDER BY inv.id DESC""",
        (user_id,),
    ).fetchall()
    out = []
    for r in rows:
        d = {
            "id": r["id"], "item_key": r["item_key"], "name": r["name"], "kind": r["kind"],
            "rarity": r["rarity"], "icon": r["icon"], "description": r["description"],
            "price_tokens": r["price_tokens"], "acquired_at": r["acquired_at"], "source": r["source"],
            "listed": bool(r["listed"]), "in_trade": bool(r["in_trade"]), "image": img_for(r["item_key"]),
            "defindex": int(r["defindex"] or 0) if "defindex" in r.keys() else 0,
            "slot": _row_slot(r), "classes": _classes_list(r),
        }
        d["locked"] = d["listed"] or d["in_trade"]
        if only_free and d["locked"]:
            continue
        out.append(d)
    return out


def pick_drop(conn) -> dict:
    rows = conn.execute("SELECT key, name, kind, rarity, icon, description, price_tokens, drop_weight, defindex FROM items").fetchall()
    total = sum(r["drop_weight"] for r in rows)
    x = random.uniform(0, total)
    acc = 0.0
    for r in rows:
        acc += r["drop_weight"]
        if x <= acc:
            return dict(r)
    return dict(rows[-1])


CONTRACT_TEMPLATES = [
    {"kind": "daily_warmup", "title": "Контракт: Разминка", "descr": "Проведи 15 минут в активной игре на серверах MannCo.", "target": 900.0, "reward_tokens": 100, "reward_items": 0, "ttl": 86400.0},
    {"kind": "daily_combat", "title": "Контракт: Боевая смена", "descr": "Проведи 45 минут в активной игре. Награда: предмет.", "target": 2700.0, "reward_tokens": 250, "reward_items": 1, "ttl": 86400.0},
    {"kind": "weekly_campaign", "title": "Кампания MannCo: неделя", "descr": "Проведи 3 часа в активной игре за неделю. Награда: 2 предмета.", "target": 10800.0, "reward_tokens": 1000, "reward_items": 2, "ttl": 7 * 86400.0},
]


ACHIEVEMENTS = [
    {"code": "first_item", "title": "Первая добыча", "descr": "Получи первый предмет (дроп, покупка или награда).", "metric": "drops", "target": 1, "reward": 50},
    {"code": "ten_items", "title": "Десяток предметов", "descr": "Собери 10 предметов.", "metric": "items", "target": 10, "reward": 100},
    {"code": "hundred_items", "title": "Сотня предметов", "descr": "Собери 100 предметов.", "metric": "items", "target": 100, "reward": 500},
    {"code": "collector", "title": "Коллекционер", "descr": "Собери 500 предметов.", "metric": "items", "target": 500, "reward": 1000},
    {"code": "full_collection", "title": "Полная коллекция", "descr": "Собери 1990 предметов каталога.", "metric": "items", "target": 1990, "reward": 2500},
    {"code": "first_hour", "title": "Первый час", "descr": "Наиграй 1 час активной игры.", "metric": "play_seconds", "target": 3600, "reward": 100},
    {"code": "ten_hours", "title": "Десять часов", "descr": "Наиграй 10 часов активной игры.", "metric": "play_seconds", "target": 36000, "reward": 500},
    {"code": "first_trade", "title": "Первый обмен", "descr": "Заверши первый обмен с игроком.", "metric": "trades", "target": 1, "reward": 100},
    {"code": "trader", "title": "Опытный торговец", "descr": "Заверши 5 обменов.", "metric": "trades", "target": 5, "reward": 250},
    {"code": "first_sale", "title": "Первая продажа", "descr": "Продай предмет на маркете.", "metric": "sales", "target": 1, "reward": 100},
    {"code": "first_contract", "title": "Контракт выполнен", "descr": "Получи награду за первый контракт.", "metric": "contracts_claimed", "target": 1, "reward": 100},
    {"code": "rich", "title": "Богач", "descr": "Накопи 10 000 жетонов.", "metric": "tokens", "target": 10000, "reward": 500},
]


def contract_row(c) -> dict:
    d = dict(c)
    tgt = float(d.get("target") or 1.0)
    d["pct"] = round(min(100.0, 100.0 * float(d.get("progress") or 0.0) / tgt), 1)
    return d


def ensure_contracts(conn, user_id: int, now: float):
    conn.execute(
        "UPDATE contracts SET status='expired' WHERE user_id=? AND status='active' AND expires_at <= ?",
        (user_id, now),
    )
    seen = {}
    for r in conn.execute("SELECT kind, MAX(created_at) AS last_at FROM contracts WHERE user_id=? GROUP BY kind", (user_id,)).fetchall():
        seen[r["kind"]] = float(r["last_at"] or 0.0)
    for t in CONTRACT_TEMPLATES:
        last = seen.get(t["kind"])
        if last is not None and last + t["ttl"] > now:
            continue
        conn.execute(
            """INSERT INTO contracts(user_id, kind, title, descr, target, progress, reward_tokens, reward_items, status, created_at, expires_at)
               VALUES(?,?,?,?,?,0,?,?,'active',?,?)""",
            (user_id, t["kind"], t["title"], t["descr"], t["target"], t["reward_tokens"], t["reward_items"], now, now + t["ttl"]),
        )


def grant_drop(conn, user_id: int, now: Optional[float] = None):
    now = now or time.time()
    item = pick_drop(conn)
    cur = conn.execute(
        "INSERT INTO inventories(user_id, item_key, acquired_at, source) VALUES(?,?,?, 'drop')",
        (user_id, item["key"], now),
    )
    conn.execute("INSERT INTO drops(user_id, item_key, dropped_at) VALUES(?,?,?)", (user_id, item["key"], now))
    conn.execute("UPDATE users SET last_drop_at=? WHERE id=?", (now, user_id))
    return item, cur.lastrowid


def ledger(conn, user_id: int, delta: int, reason: str, now: Optional[float] = None):
    conn.execute(
        "INSERT INTO token_ledger(user_id, delta, reason, created_at) VALUES(?,?,?,?)",
        (user_id, delta, reason, now or time.time()),
    )


def player_metrics(conn, user_id: int) -> dict:
    u = get_user(conn, user_id)
    items = conn.execute("SELECT COUNT(*) AS c FROM inventories WHERE user_id=?", (user_id,)).fetchone()["c"]
    drops = conn.execute("SELECT COUNT(*) AS c FROM drops WHERE user_id=?", (user_id,)).fetchone()["c"]
    trades = conn.execute(
        "SELECT COUNT(*) AS c FROM trades WHERE (from_user=? OR to_user=?) AND status='accepted'", (user_id, user_id)
    ).fetchone()["c"]
    sales = conn.execute("SELECT COUNT(*) AS c FROM listings WHERE seller_id=? AND status='sold'", (user_id,)).fetchone()["c"]
    contracts_claimed = conn.execute("SELECT COUNT(*) AS c FROM contracts WHERE user_id=? AND status='claimed'", (user_id,)).fetchone()["c"]
    return {
        "items": int(items), "drops": int(drops), "trades": int(trades), "sales": int(sales),
        "contracts_claimed": int(contracts_claimed),
        "play_seconds": float(u["play_seconds"] or 0), "tokens": int(u["tokens"] or 0),
    }


def evaluate_achievements(conn, user_id: int, now: float):
    m = player_metrics(conn, user_id)
    have = {r["code"] for r in conn.execute("SELECT code FROM achievements WHERE user_id=?", (user_id,)).fetchall()}
    newly = []
    for a in ACHIEVEMENTS:
        if a["code"] in have:
            continue
        if float(m.get(a["metric"], 0)) >= float(a["target"]):
            conn.execute("INSERT OR IGNORE INTO achievements(user_id, code, unlocked_at) VALUES(?,?,?)", (user_id, a["code"], now))
            if a["reward"]:
                conn.execute("UPDATE users SET tokens=tokens+? WHERE id=?", (a["reward"], user_id))
                ledger(conn, user_id, a["reward"], f"Достижение: {a['title']}", now)
            newly.append(a["code"])
    if newly:
        conn.commit()
    return m, newly


def get_user_by_username(conn, username: str):
    return conn.execute("SELECT * FROM users WHERE lower(username)=lower(?)", (username.strip(),)).fetchone()


def get_user(conn, user_id: int):
    return conn.execute("SELECT * FROM users WHERE id=?", (user_id,)).fetchone()


def current_user(authorization: str = Header(default=None)) -> dict:
    if not authorization or not authorization.lower().startswith("bearer "):
        raise HTTPException(401, "Требуется вход")
    token = authorization.split(" ", 1)[1].strip()
    conn = db()
    try:
        row = conn.execute(
            "SELECT u.* FROM sessions s JOIN users u ON u.id=s.user_id WHERE s.token=? AND s.expires_at>?",
            (token, time.time()),
        ).fetchone()
        if not row:
            raise HTTPException(401, "Сессия истекла, войди заново")
        if row["banned"]:
            raise HTTPException(403, "Аккаунт заблокирован" + (f": {row['ban_reason']}" if row["ban_reason"] else ""))
        conn.execute("UPDATE users SET last_seen_at=? WHERE id=?", (time.time(), row["id"]))
        conn.commit()
        return dict(row)
    finally:
        conn.close()


def current_admin(user: dict = Depends(current_user)) -> dict:
    if not user.get("is_admin"):
        raise HTTPException(403, "Недостаточно прав")
    return user


# ---------------------------------------------------------------------------
# pydantic models
# ---------------------------------------------------------------------------

class RegisterIn(BaseModel):
    username: str
    password: str
    display_name: Optional[str] = None


class LoginIn(BaseModel):
    username: str
    password: str
    code: Optional[str] = None


class TwoFaCodeIn(BaseModel):
    code: str = ""


class FriendReqIn(BaseModel):
    username: str


class FriendRespIn(BaseModel):
    link_id: int
    accept: bool


class ShopBuyIn(BaseModel):
    item_key: str


class TradeIn(BaseModel):
    to: str
    give: List[int] = []
    want: List[int] = []
    message: str = ""
    give_tokens: int = 0
    want_tokens: int = 0


class MarketListIn(BaseModel):
    inv_id: int
    price: int


MVM_OPERATIONS = [
    {"id": "gear_grinder", "title": "Шлифовка шестерёнок", "note": "Операция «Шлифовка шестерёнок»", "missions": [
        {"id": "gg_decoy_shrink", "map": "mvm_decoy", "map_title": "Decoy", "title": "Умаление"},
        {"id": "gg_coaltown_cataclysm", "map": "mvm_coaltown", "map_title": "Coal Town", "title": "Катаклизм"},
        {"id": "gg_mannworks_machineslaughter", "map": "mvm_mannworks", "map_title": "Mannworks", "title": "Машиноубойня"},
    ]},
    {"id": "two_cities", "title": "Два города", "note": "Операция «Два города»", "missions": [
        {"id": "tc_mannhattan_rise", "map": "mvm_mannhattan", "map_title": "Mannhattan", "title": "Возвышение власти"},
        {"id": "tc_mannhattan_cityanger", "map": "mvm_mannhattan", "map_title": "Mannhattan", "title": "Гнев города"},
        {"id": "tc_rottenburg_rustic", "map": "mvm_rottenburg", "map_title": "Rottenburg", "title": "Сельский сволочизм"},
        {"id": "tc_rottenburg_barbaric", "map": "mvm_rottenburg", "map_title": "Rottenburg", "title": "Варварские ботогуляния"},
    ]},
    {"id": "mecha_engine", "title": "Инже-мех", "note": "Операция «Инже-мех»", "missions": [
        {"id": "me_bigrock_defective", "map": "mvm_bigrock", "map_title": "Big Rock", "title": "Бракованные детали"},
        {"id": "me_bigrock_shake", "map": "mvm_bigrock", "map_title": "Big Rock", "title": "Бодрящая встряска"},
        {"id": "me_decoy_disintegration", "map": "mvm_decoy", "map_title": "Decoy", "title": "Дезинтеграция"},
    ]},
    {"id": "steel_trap", "title": "Стальной капкан", "note": "Операция «Стальной капкан»", "missions": [
        {"id": "st_decoy_disk", "map": "mvm_decoy", "map_title": "Decoy", "title": "Удаление диска"},
        {"id": "st_decoy_data", "map": "mvm_decoy", "map_title": "Decoy", "title": "Уничтожение данных"},
        {"id": "st_coaltown_ctrl", "map": "mvm_coaltown", "map_title": "Coal Town", "title": "Контрол + Альт + Демонтаж"},
        {"id": "st_coaltown_cpu", "map": "mvm_coaltown", "map_title": "Coal Town", "title": "Крошево из процессоров"},
        {"id": "st_mannworks_murder", "map": "mvm_mannworks", "map_title": "Mannworks", "title": "Машиноубийство"},
        {"id": "st_mannworks_mechanicide", "map": "mvm_mannworks", "map_title": "Mannworks", "title": "Механицид"},
    ]},
    {"id": "oil_spill", "title": "Разлив нефти", "note": "Операция «Разлив нефти»", "missions": [
        {"id": "os_decoy_dow", "map": "mvm_decoy", "map_title": "Decoy", "title": "Удел Доу"},
        {"id": "os_decoy_day", "map": "mvm_decoy", "map_title": "Decoy", "title": "Уничтожение за день"},
        {"id": "os_coaltown_rockslide", "map": "mvm_coaltown", "map_title": "Coal Town", "title": "Камнепад"},
        {"id": "os_coaltown_quarry", "map": "mvm_coaltown", "map_title": "Coal Town", "title": "Карьер"},
        {"id": "os_mannworks_nasty", "map": "mvm_mannworks", "map_title": "Mannworks", "title": "Мерзкие машины"},
        {"id": "os_mannworks_mannipulation", "map": "mvm_mannworks", "map_title": "Mannworks", "title": "Маннипуляции"},
    ]},
]

MVM_REWARD_TOKENS = 1000
MVM_GOLDEN_CHANCE = 0.07
MVM_COSMETIC_KEYS = [
    "tf2-30143", "tf2-30144", "tf2-30145", "tf2-30146", "tf2-30147", "tf2-30148",
    "tf2-30149", "tf2-30150", "tf2-30151", "tf2-30152", "tf2-30153", "tf2-30154",
    "tf2-30155", "tf2-30156", "tf2-30157", "tf2-30158", "tf2-30159", "tf2-30160",
    "tf2-1057", "tf2-1058", "tf2-1059", "tf2-1060", "tf2-1061", "tf2-1062", "tf2-1063", "tf2-1064", "tf2-1065",
    "tf2-1087", "tf2-30004", "tf2-30011", "tf2-30017", "tf2-30028", "tf2-30031", "tf2-30046",
    "tf2-30048", "tf2-30057", "tf2-30062", "tf2-30097", "tf2-30223", "tf2-30224", "tf2-30295",
    "tf2-30470", "tf2-30488", "tf2-30519", "tf2-30527", "tf2-842", "tf2-847",
    "tf2-726", "tf2-871", "tf2-975",
]


MVM_CLASSES = {
    "scout": "Разведчик", "soldier": "Солдат", "pyro": "Поджигатель", "demoman": "Подрывник",
    "heavy": "Пулемётчик", "engineer": "Инженер", "medic": "Медик", "sniper": "Снайпер", "spy": "Шпион",
}


class MvmBotIn(BaseModel):
    class_name: str = "scout"
    name: str = ""


class MvmLobbyIn(BaseModel):
    name: str
    operation: str = ""
    mission: str = ""
    max_players: int = 6


class LobbyCreateIn(BaseModel):
    name: str
    mode: str = "pub"
    server_addr: str = ""
    max_players: int = 12


class HeartbeatIn(BaseModel):
    seconds: float = 30.0


class AdminTokensIn(BaseModel):
    delta: Optional[int] = None
    set_tokens: Optional[int] = None
    reason: str = "Админ-панель"


class AdminBanIn(BaseModel):
    banned: bool = True
    reason: str = ""


class AdminItemsIn(BaseModel):
    item_key: str
    quantity: int = 1


class AdminFlagIn(BaseModel):
    is_admin: bool


class LoadoutSyncIn(BaseModel):
    equip: dict = {}


class CraftIn(BaseModel):
    inv_ids: List[int] = []


class ProfileUpdateIn(BaseModel):
    display_name: Optional[str] = None
    username: Optional[str] = None
    avatar_hue: Optional[int] = None
    bio: Optional[str] = None


class PasswordChangeIn(BaseModel):
    current_password: str
    new_password: str


# ---------------------------------------------------------------------------
# background drops
# ---------------------------------------------------------------------------

def drop_loop():
    # Drops and tokens are now granted strictly for active play time via
    # POST /api/play/heartbeat (launcher sends a heartbeat while the game runs).
    while True:
        time.sleep(3600)


# ---------------------------------------------------------------------------
# auth
# ---------------------------------------------------------------------------

@app.post("/api/register")
def register(body: RegisterIn):
    username = body.username.strip()
    if not re.match(r"^[A-Za-z0-9_]{3,20}$", username):
        raise HTTPException(400, "Логин: 3–20 символов, латиница, цифры, _")
    if len(body.password) < 4:
        raise HTTPException(400, "Пароль минимум 4 символа")
    display = (body.display_name or username).strip()[:24] or username
    conn = db()
    try:
        if get_user_by_username(conn, username):
            raise HTTPException(400, "Такой логин уже занят")
        salt = make_salt()
        now = time.time()
        cur = conn.execute(
            """INSERT INTO users(username, display_name, password_hash, salt, avatar_hue, tokens, last_drop_at, created_at, last_seen_at)
               VALUES(?,?,?,?,?,?,?,?,?)""",
            (username, display, hash_password(body.password, salt), salt, random.randint(0, 359), START_TOKENS, now, now, now),
        )
        uid = cur.lastrowid
        conn.execute("UPDATE users SET steam_id=? WHERE id=?", (steam_steamid(uid), uid))
        ensure_contracts(conn, uid, now)
        ledger(conn, uid, START_TOKENS, "Стартовый бонус", now)
        item, _ = grant_drop(conn, uid, now)  # первый дроп сразу
        token = secrets.token_urlsafe(32)
        conn.execute("INSERT INTO sessions(token, user_id, created_at, expires_at) VALUES(?,?,?,?)",
                     (token, uid, now, now + 30 * 86400))
        conn.commit()
        user = dict(get_user(conn, uid))
        return {"token": token, "user": me_dict(user), "welcome_drop": row_item(item)}
    finally:
        conn.close()


@app.post("/api/login")
def login(body: LoginIn):
    conn = db()
    try:
        row = get_user_by_username(conn, body.username)
        if not row or hash_password(body.password, row["salt"]) != row["password_hash"]:
            raise HTTPException(400, "Неверный логин или пароль")
        if row["banned"]:
            raise HTTPException(403, "Аккаунт заблокирован" + (f": {row['ban_reason']}" if row["ban_reason"] else ""))
        if int(row["totp_enabled"] or 0):
            code = (body.code or "").strip()
            if not code:
                return {"twofa_required": True}
            if not _totp_verify(row["totp_secret"] or "", code):
                if not _use_recovery_code(conn, row["id"], code):
                    raise HTTPException(400, "Неверный код двухфакторной аутентификации")
        now = time.time()
        token = secrets.token_urlsafe(32)
        conn.execute("INSERT INTO sessions(token, user_id, created_at, expires_at) VALUES(?,?,?,?)",
                     (token, row["id"], now, now + 30 * 86400))
        conn.execute("UPDATE users SET last_seen_at=? WHERE id=?", (now, row["id"]))
        conn.commit()
        return {"token": token, "user": me_dict(dict(get_user(conn, row["id"])))}
    finally:
        conn.close()


@app.post("/api/logout")
def logout(user: dict = Depends(current_user), authorization: str = Header(default=None)):
    conn = db()
    try:
        token = authorization.split(" ", 1)[1].strip()
        conn.execute("DELETE FROM sessions WHERE token=?", (token,))
        conn.commit()
        return {"ok": True}
    finally:
        conn.close()


@app.get("/api/me")
def me(user: dict = Depends(current_user)):
    return me_dict(user)


@app.post("/api/me/profile")
def update_profile(body: ProfileUpdateIn, user: dict = Depends(current_user)):
    """Редактирование профиля: отображаемое имя, логин, цвет аватара."""
    conn = db()
    try:
        row = get_user(conn, user["id"])
        if not row:
            raise HTTPException(404, "Аккаунт не найден")
        display = row["display_name"]
        if body.display_name is not None:
            dn = " ".join(body.display_name.split())
            if not (1 <= len(dn) <= 24):
                raise HTTPException(400, "Имя: от 1 до 24 символов")
            if any(ord(c) < 32 for c in dn):
                raise HTTPException(400, "Недопустимые символы в имени")
            display = dn
        username = row["username"]
        if body.username is not None:
            un = body.username.strip()
            if un.lower() != row["username"].lower():
                if not re.match(r"^[A-Za-z0-9_]{3,20}$", un):
                    raise HTTPException(400, "Логин: 3–20 символов, латиница, цифры, _")
                other = get_user_by_username(conn, un)
                if other and other["id"] != user["id"]:
                    raise HTTPException(400, "Такой логин уже занят")
                username = un
        hue = int(row["avatar_hue"])
        if body.avatar_hue is not None:
            hue = int(body.avatar_hue) % 360
        bio = str(row["bio"] or "")
        if body.bio is not None:
            raw = body.bio.replace("\r\n", "\n").replace("\r", "\n").strip()
            raw = "".join(ch for ch in raw if ch == "\n" or ch == "\t" or ord(ch) >= 32)
            if len(raw) > 300:
                raise HTTPException(400, "Описание: максимум 300 символов")
            bio = raw
        conn.execute(
            "UPDATE users SET display_name=?, username=?, avatar_hue=?, bio=? WHERE id=?",
            (display, username, hue, bio, user["id"]),
        )
        conn.commit()
        return me_dict(dict(get_user(conn, user["id"])))
    finally:
        conn.close()


@app.post("/api/me/password")
def change_password(body: PasswordChangeIn, user: dict = Depends(current_user)):
    if len(body.new_password) < 4:
        raise HTTPException(400, "Новый пароль минимум 4 символа")
    if len(body.new_password) > 128:
        raise HTTPException(400, "Слишком длинный пароль")
    conn = db()
    try:
        row = get_user(conn, user["id"])
        if not row or hash_password(body.current_password, row["salt"]) != row["password_hash"]:
            raise HTTPException(400, "Текущий пароль неверный")
        salt = make_salt()
        conn.execute(
            "UPDATE users SET password_hash=?, salt=? WHERE id=?",
            (hash_password(body.new_password, salt), salt, user["id"]),
        )
        conn.commit()
        return {"ok": True}
    finally:
        conn.close()


@app.get("/api/avatar/{user_id}")
def get_avatar(user_id: int):
    """Отдаёт загруженную кастомную аватарку (PNG 256x256)."""
    path = os.path.join(AVATAR_DIR, f"{int(user_id)}.png")
    if not os.path.isfile(path):
        raise HTTPException(404, "Аватар не установлен")
    return FileResponse(path, media_type="image/png", headers={"Cache-Control": "public, max-age=31536000, immutable"})


@app.get("/api/avatars")
def avatars_manifest():
    """Список кастомных аватарок для лаунчера (синк в игру): user_id, steam_id, версия."""
    conn = db()
    try:
        rows = conn.execute("SELECT id, steam_id, avatar_updated FROM users WHERE avatar_updated>0 AND banned=0 ORDER BY id").fetchall()
        return {"avatars": [
            {"user_id": r["id"], "steam_id": r["steam_id"], "avatar_updated": r["avatar_updated"]}
            for r in rows if r["steam_id"] and str(r["steam_id"]).isdigit()
        ]}
    finally:
        conn.close()


@app.post("/api/me/avatar")
async def upload_avatar(request: Request, user: dict = Depends(current_user)):
    """Загрузка кастомной аватарки: тело запроса — сама картинка (PNG/JPG/WebP)."""
    data = await request.body()
    if not data:
        raise HTTPException(400, "Пустой файл")
    if len(data) > MAX_AVATAR_BYTES:
        raise HTTPException(413, "Файл слишком большой (максимум 12 МБ)")
    try:
        from PIL import Image, ImageOps
        im = Image.open(io.BytesIO(data))
        im.load()
        im = ImageOps.exif_transpose(im)
        if im.mode in ("RGBA", "LA", "P"):
            im = im.convert("RGBA")
        else:
            im = im.convert("RGB")
    except Exception:
        raise HTTPException(400, "Не удалось прочитать картинку (поддерживаются PNG, JPG, WebP)")
    w, h = im.size
    if w < 8 or h < 8:
        raise HTTPException(400, "Слишком маленькое изображение")
    side = min(w, h)
    left = (w - side) // 2
    top = (h - side) // 2
    resample = getattr(Image, "Resampling", Image).LANCZOS
    im = im.crop((left, top, left + side, top + side)).resize((256, 256), resample)
    try:
        os.makedirs(AVATAR_DIR, exist_ok=True)
        out_path = os.path.join(AVATAR_DIR, f"{int(user['id'])}.png")
        tmp = out_path + ".tmp"
        im.save(tmp, format="PNG", optimize=True)
        os.chmod(tmp, 0o644)
        os.replace(tmp, out_path)
    except Exception as e:
        print("avatar save error:", e, flush=True)
        raise HTTPException(500, "Не удалось сохранить аватарку")
    ts = int(time.time() * 1000)
    conn = db()
    try:
        conn.execute("UPDATE users SET avatar_updated=? WHERE id=?", (ts, user["id"]))
        conn.commit()
        return me_dict(dict(get_user(conn, user["id"])))
    finally:
        conn.close()


@app.delete("/api/me/avatar")
def delete_avatar(user: dict = Depends(current_user)):
    """Сброс кастомной аватарки обратно к цветной с инициалом."""
    try:
        os.remove(os.path.join(AVATAR_DIR, f"{int(user['id'])}.png"))
    except Exception:
        pass
    conn = db()
    try:
        conn.execute("UPDATE users SET avatar_updated=0 WHERE id=?", (user["id"],))
        conn.commit()
        return me_dict(dict(get_user(conn, user["id"])))
    finally:
        conn.close()


@app.post("/api/loadout/sync")
def loadout_sync(body: LoadoutSyncIn, user: dict = Depends(current_user)):
    """Синхронизация экипировки из клиента (items.json) в серверный GC-кэш."""
    conn = db()
    try:
        valid = {str(r["id"]) for r in conn.execute("SELECT id FROM inventories WHERE user_id=?", (user["id"],)).fetchall()}
        clean = {}
        for k, v in (body.equip or {}).items():
            ks = str(k)
            if ks not in valid or not isinstance(v, list):
                continue
            lst = []
            for st in v:
                if not isinstance(st, dict):
                    continue
                try:
                    c = int(st.get("class", 0))
                    s = int(st.get("slot", 0))
                except Exception:
                    continue
                if 0 <= c <= 20 and 0 <= s <= 30:
                    lst.append({"class": c, "slot": s})
            if lst:
                clean[ks] = lst
        conn.execute("UPDATE users SET equip_json=? WHERE id=?", (json.dumps(clean, separators=(",", ":")), user["id"]))
        conn.commit()
        write_gc_file(conn, user["id"], force=True)
        return {"ok": True, "equipped_items": len(clean), "equipped_entries": sum(len(v) for v in clean.values())}
    finally:
        conn.close()


@app.get("/api/loadout/sync")
def loadout_get(user: dict = Depends(current_user)):
    conn = db()
    try:
        row = get_user(conn, user["id"])
        try:
            equip = json.loads(row["equip_json"] or "{}")
        except Exception:
            equip = {}
        return {"equip": equip, "steam_id": row["steam_id"]}
    finally:
        conn.close()


# ---------------------------------------------------------------------------
# catalog / inventory / shop / drops
# ---------------------------------------------------------------------------

@app.get("/api/items")
def items():
    conn = db()
    try:
        return [row_item(r) for r in conn.execute("SELECT * FROM items ORDER BY kind, price_tokens").fetchall()]
    finally:
        conn.close()


@app.get("/api/inventory")
def inventory(user: dict = Depends(current_user)):
    conn = db()
    try:
        return inv_list(conn, user["id"])
    finally:
        conn.close()


@app.get("/api/users/{user_id}/inventory")
def user_inventory(user_id: int, user: dict = Depends(current_user)):
    conn = db()
    try:
        target = get_user(conn, user_id)
        if not target:
            raise HTTPException(404, "Игрок не найден")
        items = inv_list(conn, user_id)
        play = float(target["play_seconds"] or 0)
        drops = conn.execute("SELECT COUNT(*) AS c FROM drops WHERE user_id=?", (user_id,)).fetchone()["c"]
        trades = conn.execute(
            "SELECT COUNT(*) AS c FROM trades WHERE (from_user=? OR to_user=?) AND status='accepted'",
            (user_id, user_id),
        ).fetchone()["c"]
        profile = {
            "created_at": target["created_at"],
            "play_seconds": play,
            "items_count": len(items),
            "drops_count": int(drops or 0),
            "trades_count": int(trades or 0),
            "level": 1 + int(play // 3600) + int(len(items) // 100),
        }
        return {"user": public_user(target), "profile": profile, "items": items}
    finally:
        conn.close()


@app.post("/api/shop/buy")
def shop_buy(body: ShopBuyIn, user: dict = Depends(current_user)):
    conn = db()
    try:
        it = conn.execute("SELECT * FROM items WHERE key=?", (body.item_key,)).fetchone()
        if not it:
            raise HTTPException(404, "Товар не найден")
        cur_user = get_user(conn, user["id"])
        if cur_user["tokens"] < it["price_tokens"]:
            raise HTTPException(400, "Недостаточно жетонов")
        now = time.time()
        conn.execute("UPDATE users SET tokens=tokens-? WHERE id=?", (it["price_tokens"], user["id"]))
        ledger(conn, user["id"], -it["price_tokens"], f"Покупка: {it['name']}", now)
        cur = conn.execute("INSERT INTO inventories(user_id, item_key, acquired_at, source) VALUES(?,?,?, 'shop')",
                           (user["id"], it["key"], now))
        conn.commit()
        return {"ok": True, "inv_id": cur.lastrowid, "tokens": cur_user["tokens"] - it["price_tokens"]}
    finally:
        conn.close()


CRAFT_RARITY = ["common", "uncommon", "rare", "legendary"]


def _inv_item(conn, user_id: int, inv_id: int):
    r = conn.execute(
        """SELECT inv.id, inv.item_key, inv.acquired_at, inv.source, it.name, it.kind, it.rarity, it.icon,
                  it.description, it.price_tokens, it.defindex
           FROM inventories inv JOIN items it ON it.key=inv.item_key WHERE inv.id=? AND inv.user_id=?""",
        (inv_id, user_id),
    ).fetchone()
    if not r:
        return None
    d = dict(r)
    d["image"] = img_for(d["item_key"])
    d["defindex"] = int(d.get("defindex") or 0)
    d["listed"] = False
    d["in_trade"] = False
    d["locked"] = False
    return d


def _inv_locked(conn, inv_id: int) -> bool:
    a = conn.execute("SELECT COUNT(*) AS c FROM listings WHERE inv_id=? AND status='active'", (inv_id,)).fetchone()["c"]
    b = conn.execute(
        "SELECT COUNT(*) AS c FROM trade_items ti JOIN trades t ON t.id=ti.trade_id WHERE ti.inv_id=? AND t.status='pending'",
        (inv_id,),
    ).fetchone()["c"]
    return bool((a or 0) + (b or 0))


@app.post("/api/craft")
def craft(body: CraftIn, user: dict = Depends(current_user)):
    """Крафт: 3 свободных предмета → 1 случайный предмет следующего уровня редкости."""
    ids = list(dict.fromkeys(int(x) for x in (body.inv_ids or [])))
    if len(ids) != 3:
        raise HTTPException(400, "Для крафта нужно выбрать ровно 3 предмета")
    conn = db()
    try:
        now = time.time()
        rows = []
        for iid in ids:
            r = conn.execute(
                """SELECT inv.id, it.name, it.rarity FROM inventories inv JOIN items it ON it.key=inv.item_key
                   WHERE inv.id=? AND inv.user_id=?""",
                (iid, user["id"]),
            ).fetchone()
            if not r:
                raise HTTPException(400, "Предмет не найден в инвентаре")
            if _inv_locked(conn, iid):
                raise HTTPException(400, f"Предмет «{r['name']}» участвует в обмене или на маркете")
            rows.append(r)
        max_rank = max(CRAFT_RARITY.index(r["rarity"]) if r["rarity"] in CRAFT_RARITY else 0 for r in rows)
        next_rank = min(max_rank + 1, len(CRAFT_RARITY) - 1)
        cand_rarities = [CRAFT_RARITY[next_rank]]
        ph = ",".join("?" for _ in cand_rarities)
        cands = conn.execute(f"SELECT * FROM items WHERE rarity IN ({ph})", cand_rarities).fetchall()
        if not cands:
            cands = conn.execute("SELECT * FROM items WHERE rarity='legendary'").fetchall()
        total = sum(float(c["drop_weight"] or 0) for c in cands) or 1.0
        x = random.uniform(0, total)
        acc = 0.0
        chosen = cands[-1]
        for c in cands:
            acc += float(c["drop_weight"] or 0)
            if x <= acc:
                chosen = c
                break
        for iid in ids:
            conn.execute("DELETE FROM inventories WHERE id=? AND user_id=?", (iid, user["id"]))
        cur = conn.execute(
            "INSERT INTO inventories(user_id, item_key, acquired_at, source) VALUES(?,?,?, 'craft')",
            (user["id"], chosen["key"], now),
        )
        new_id = cur.lastrowid
        conn.commit()
        return {"ok": True, "crafted": _inv_item(conn, user["id"], new_id), "consumed": ids, "rarity": CRAFT_RARITY[next_rank]}
    finally:
        conn.close()


@app.post("/api/inventory/{inv_id}/dismantle")
def dismantle(inv_id: int, user: dict = Depends(current_user)):
    """Разбор предмета на жетоны (35% стоимости)."""
    conn = db()
    try:
        now = time.time()
        r = conn.execute(
            """SELECT inv.id, it.name, it.price_tokens FROM inventories inv JOIN items it ON it.key=inv.item_key
               WHERE inv.id=? AND inv.user_id=?""",
            (inv_id, user["id"]),
        ).fetchone()
        if not r:
            raise HTTPException(404, "Предмет не найден")
        if _inv_locked(conn, inv_id):
            raise HTTPException(400, "Предмет участвует в обмене или на маркете")
        gain = max(10, int(round(int(r["price_tokens"] or 0) * 0.35)))
        conn.execute("DELETE FROM inventories WHERE id=? AND user_id=?", (inv_id, user["id"]))
        conn.execute("UPDATE users SET tokens=tokens+? WHERE id=?", (gain, user["id"]))
        ledger(conn, user["id"], gain, f"Разбор: {r['name']}", now)
        conn.commit()
        cur = get_user(conn, user["id"])
        return {"ok": True, "tokens_gained": gain, "tokens": cur["tokens"], "item_name": r["name"]}
    finally:
        conn.close()


@app.post("/api/play/heartbeat")
def play_heartbeat(body: HeartbeatIn, user: dict = Depends(current_user)):
    """Accumulates active play time. Every DROP_INTERVAL of active play grants
    TOKENS_PER_HOUR tokens and one random item drop."""
    sec = max(0.0, min(float(body.seconds or 0.0), 120.0))
    now = time.time()
    conn = db()
    try:
        u = get_user(conn, user["id"])
        play = float(u["play_seconds"] or 0) + sec
        total = float(u["active_total"] or 0) + sec
        rewards = []
        tokens_gained = 0
        while play >= DROP_INTERVAL:
            play -= DROP_INTERVAL
            tokens_gained += TOKENS_PER_HOUR
            ledger(conn, user["id"], TOKENS_PER_HOUR, "Активная игра: 1 час", now)
            item, inv_id = grant_drop(conn, user["id"], now)
            rewards.append({
                "key": item["key"], "name": item["name"], "kind": item["kind"],
                "rarity": item["rarity"], "image": img_for(item["key"]),
                "defindex": int(item.get("defindex") or 0),
            })
        if tokens_gained:
            conn.execute("UPDATE users SET tokens=tokens+? WHERE id=?", (tokens_gained, user["id"]))
        ensure_contracts(conn, user["id"], now)
        contract_completed = []
        for c in conn.execute("SELECT id, title, target, progress FROM contracts WHERE user_id=? AND status='active'", (user["id"],)).fetchall():
            np = min(float(c["target"]), float(c["progress"] or 0.0) + sec)
            ns = "completed" if np >= float(c["target"]) else "active"
            if ns == "completed":
                contract_completed.append(c["title"])
            conn.execute(
                "UPDATE contracts SET progress=?, status=?, completed_at=CASE WHEN ?='completed' THEN ? ELSE completed_at END WHERE id=?",
                (np, ns, ns, now, c["id"]),
            )
        conn.execute(
            "UPDATE users SET play_seconds=?, active_total=?, last_heartbeat_at=? WHERE id=?",
            (play, total, now, user["id"]),
        )
        conn.commit()
        cur = get_user(conn, user["id"])
        return {
            "ok": True, "play_seconds": play, "active_total": total,
            "tokens": cur["tokens"], "tokens_gained": tokens_gained,
            "rewards": rewards, "interval": DROP_INTERVAL,
            "next_drop_at": time.time() + max(0.0, float(DROP_INTERVAL) - play),
        }
    finally:
        conn.close()


@app.get("/api/contracts")
def contracts_list(user: dict = Depends(current_user)):
    conn = db()
    try:
        now = time.time()
        ensure_contracts(conn, user["id"], now)
        conn.commit()
        rows = conn.execute("SELECT * FROM contracts WHERE user_id=? ORDER BY id DESC LIMIT 20", (user["id"],)).fetchall()
        return {"contracts": [contract_row(r) for r in rows], "server_time": now}
    finally:
        conn.close()


@app.post("/api/contracts/{contract_id}/claim")
def contract_claim(contract_id: int, user: dict = Depends(current_user)):
    conn = db()
    try:
        now = time.time()
        row = conn.execute("SELECT * FROM contracts WHERE id=? AND user_id=?", (contract_id, user["id"])).fetchone()
        if not row:
            raise HTTPException(404, "Контракт не найден")
        if row["status"] == "claimed":
            raise HTTPException(400, "Награда уже получена")
        if row["status"] not in ("completed",) and float(row["progress"] or 0) < float(row["target"]):
            raise HTTPException(400, "Контракт ещё не выполнен")
        tokens = int(row["reward_tokens"] or 0)
        items_n = int(row["reward_items"] or 0)
        if tokens:
            conn.execute("UPDATE users SET tokens=tokens+? WHERE id=?", (tokens, user["id"]))
            ledger(conn, user["id"], tokens, f"Контракт: {row['title']}", now)
        rewards = []
        for _ in range(items_n):
            item = pick_drop(conn)
            conn.execute(
                "INSERT INTO inventories(user_id, item_key, acquired_at, source) VALUES(?,?,?, 'contract')",
                (user["id"], item["key"], now),
            )
            rewards.append({"key": item["key"], "name": item["name"], "kind": item["kind"], "image": img_for(item["key"])})
        conn.execute("UPDATE contracts SET status='claimed', progress=target, claimed_at=? WHERE id=?", (now, contract_id))
        ensure_contracts(conn, user["id"], now)
        conn.commit()
        cur = get_user(conn, user["id"])
        rows = conn.execute("SELECT * FROM contracts WHERE user_id=? ORDER BY id DESC LIMIT 20", (user["id"],)).fetchall()
        return {
            "ok": True, "tokens": cur["tokens"], "reward_tokens": tokens, "rewards": rewards,
            "contracts": [contract_row(r) for r in rows], "server_time": now,
        }
    finally:
        conn.close()


@app.get("/api/drops")
def drops(user: dict = Depends(current_user)):
    conn = db()
    try:
        mine = [dict(r) for r in conn.execute(
            """SELECT d.dropped_at, it.* FROM drops d JOIN items it ON it.key=d.item_key
               WHERE d.user_id=? ORDER BY d.dropped_at DESC LIMIT 50""",
            (user["id"],),
        ).fetchall()]
        for m in mine:
            m["image"] = img_for(m["key"])
            m["defindex"] = int(m.get("defindex") or 0)
        recent = conn.execute(
            """SELECT d.dropped_at, u.username, u.display_name, it.key AS item_key, it.name, it.kind, it.rarity, it.icon
               FROM drops d JOIN items it ON it.key=d.item_key JOIN users u ON u.id=d.user_id
               ORDER BY d.dropped_at DESC LIMIT 25"""
        ).fetchall()
        recent_l = []
        for r in recent:
            rd = dict(r)
            rd["image"] = img_for(rd["item_key"])
            recent_l.append(rd)
        upl = get_user(conn, user["id"])
        wrows = conn.execute("SELECT kind, SUM(drop_weight) AS w FROM items GROUP BY kind").fetchall()
        total_w = sum(r["w"] for r in wrows) or 1
        chances = {r["kind"]: round(100.0 * r["w"] / total_w, 1) for r in wrows}
        play = float(upl["play_seconds"] or 0)
        return {
            "next_drop_at": time.time() + max(0.0, float(DROP_INTERVAL) - play),
            "interval": DROP_INTERVAL,
            "play_seconds": play,
            "active_total": float(upl["active_total"] or 0),
            "tokens_per_hour": TOKENS_PER_HOUR,
            "chances": chances,
            "history": mine,
            "recent": recent_l,
        }
    finally:
        conn.close()


@app.get("/api/stats")
def stats(user: dict = Depends(current_user)):
    conn = db()
    try:
        now = time.time()
        m, newly = evaluate_achievements(conn, user["id"], now)
        conn.commit()
        have = {r["code"]: r["unlocked_at"] for r in conn.execute("SELECT code, unlocked_at FROM achievements WHERE user_id=?", (user["id"],)).fetchall()}
        ach = []
        for a in ACHIEVEMENTS:
            cur = float(m.get(a["metric"], 0))
            ach.append({
                "code": a["code"], "title": a["title"], "descr": a["descr"], "metric": a["metric"],
                "target": a["target"], "current": min(cur, float(a["target"])),
                "reward_tokens": a["reward"], "unlocked": a["code"] in have,
                "unlocked_at": have.get(a["code"]),
            })
        rows = conn.execute(
            """SELECT u.id, u.username, u.display_name, u.avatar_hue, u.avatar_updated, u.bio, u.last_seen_at, u.tokens, u.play_seconds,
                      (SELECT COUNT(*) FROM inventories i WHERE i.user_id=u.id) AS items_count,
                      (SELECT COUNT(*) FROM drops d WHERE d.user_id=u.id) AS drops_count,
                      (SELECT COUNT(*) FROM trades t WHERE (t.from_user=u.id OR t.to_user=u.id) AND t.status='accepted') AS trades_count,
                      (SELECT COUNT(*) FROM contracts c WHERE c.user_id=u.id AND c.status='claimed') AS contracts_count
               FROM users u WHERE u.banned=0"""
        ).fetchall()
        lb = []
        for r in rows:
            score = int(r["items_count"] * 10 + float(r["play_seconds"] or 0) / 60.0 + r["trades_count"] * 25 + r["contracts_count"] * 50)
            lb.append({
                "user": public_user(r), "score": score, "items_count": int(r["items_count"]),
                "drops_count": int(r["drops_count"]), "trades_count": int(r["trades_count"]),
                "contracts_count": int(r["contracts_count"]), "play_seconds": float(r["play_seconds"] or 0),
                "tokens": int(r["tokens"] or 0), "is_me": r["id"] == user["id"],
            })
        lb.sort(key=lambda x: (-x["score"], x["user"]["id"]))
        for i, x in enumerate(lb, 1):
            x["rank"] = i
        u = get_user(conn, user["id"])
        play = float(u["play_seconds"] or 0)
        st = {
            "play_seconds": play, "active_total": float(u["active_total"] or 0),
            "items": m["items"], "drops": m["drops"], "trades": m["trades"], "sales": m["sales"],
            "contracts_claimed": m["contracts_claimed"], "tokens": int(u["tokens"] or 0),
            "level": 1 + int(play // 3600) + int(m["items"] // 100),
            "achievements_unlocked": sum(1 for a in ach if a["unlocked"]), "achievements_total": len(ach),
        }
        return {"stats": st, "achievements": ach, "leaderboard": lb[:25], "newly_unlocked": newly}
    finally:
        conn.close()


@app.get("/api/wallet")
def wallet(user: dict = Depends(current_user)):
    conn = db()
    try:
        rows = conn.execute("SELECT delta, reason, created_at FROM token_ledger WHERE user_id=? ORDER BY id DESC LIMIT 60",
                            (user["id"],)).fetchall()
        cur_user = get_user(conn, user["id"])
        return {"tokens": cur_user["tokens"], "ledger": [dict(r) for r in rows]}
    finally:
        conn.close()


# ---------------------------------------------------------------------------
# admin
# ---------------------------------------------------------------------------

def _admin_cleanup_inventory(conn, inv_ids):
    if not inv_ids:
        return
    q = ",".join("?" for _ in inv_ids)
    conn.execute(f"DELETE FROM listings WHERE inv_id IN ({q})", inv_ids)
    conn.execute(f"DELETE FROM trade_items WHERE inv_id IN ({q})", inv_ids)


def _admin_delete_user(conn, uid: int):
    inv_ids = [r["id"] for r in conn.execute("SELECT id FROM inventories WHERE user_id=?", (uid,)).fetchall()]
    _admin_cleanup_inventory(conn, inv_ids)
    tids = [r["id"] for r in conn.execute("SELECT id FROM trades WHERE from_user=? OR to_user=?", (uid, uid)).fetchall()]
    for tid in tids:
        conn.execute("DELETE FROM trade_items WHERE trade_id=?", (tid,))
    conn.execute("DELETE FROM trades WHERE from_user=? OR to_user=?", (uid, uid))
    conn.execute("DELETE FROM listings WHERE seller_id=? OR buyer_id=?", (uid, uid))
    conn.execute("DELETE FROM inventories WHERE user_id=?", (uid,))
    conn.execute("DELETE FROM drops WHERE user_id=?", (uid,))
    conn.execute("DELETE FROM token_ledger WHERE user_id=?", (uid,))
    conn.execute("DELETE FROM sessions WHERE user_id=?", (uid,))
    conn.execute("DELETE FROM friend_links WHERE user_a=? OR user_b=? OR requester=?", (uid, uid, uid))
    conn.execute("DELETE FROM mm_queue WHERE user_id=?", (uid,))
    conn.execute("DELETE FROM mm_members WHERE user_id=?", (uid,))
    owned = [r["id"] for r in conn.execute("SELECT id FROM custom_lobbies WHERE owner_id=?", (uid,)).fetchall()]
    for lid in owned:
        conn.execute("DELETE FROM custom_lobby_members WHERE lobby_id=?", (lid,))
        conn.execute("DELETE FROM custom_lobbies WHERE id=?", (lid,))
    conn.execute("DELETE FROM custom_lobby_members WHERE user_id=?", (uid,))
    for srow in conn.execute("SELECT * FROM admin_servers WHERE owner_id=?", (uid,)).fetchall():
        _srv_stop_process(dict(srow))
    conn.execute("DELETE FROM server_invites WHERE inviter_id=? OR invitee_id=? OR server_id IN (SELECT id FROM admin_servers WHERE owner_id=?)", (uid, uid, uid))
    conn.execute("DELETE FROM admin_servers WHERE owner_id=?", (uid,))
    conn.execute("DELETE FROM forum_replies WHERE user_id=? OR thread_id IN (SELECT id FROM forum_threads WHERE user_id=?)", (uid, uid))
    conn.execute("DELETE FROM forum_threads WHERE user_id=?", (uid,))
    conn.execute("DELETE FROM chat_messages WHERE from_user=? OR to_user=?", (uid, uid))
    conn.execute("DELETE FROM users WHERE id=?", (uid,))


@app.get("/api/admin/stats")
def admin_stats(admin: dict = Depends(current_admin)):
    conn = db()
    try:
        def one(sql, args=()):
            return conn.execute(sql, args).fetchone()[0]
        return {
            "users": one("SELECT COUNT(*) FROM users"),
            "online": one("SELECT COUNT(*) FROM users WHERE last_seen_at > ?", (time.time() - ONLINE_WINDOW,)),
            "banned": one("SELECT COUNT(*) FROM users WHERE banned=1"),
            "admins": one("SELECT COUNT(*) FROM users WHERE is_admin=1"),
            "items": one("SELECT COUNT(*) FROM items"),
            "inventories": one("SELECT COUNT(*) FROM inventories"),
            "drops": one("SELECT COUNT(*) FROM drops"),
            "trades": one("SELECT COUNT(*) FROM trades"),
            "listings": one("SELECT COUNT(*) FROM listings WHERE status='active'"),
            "tokens_total": int(one("SELECT COALESCE(SUM(tokens),0) FROM users") or 0),
        }
    finally:
        conn.close()


@app.get("/api/admin/users")
def admin_users(q: str = "", admin: dict = Depends(current_admin)):
    conn = db()
    now = time.time()
    try:
        base = """SELECT u.*,
                    (SELECT COUNT(*) FROM inventories i WHERE i.user_id=u.id) AS inv_count,
                    (SELECT COUNT(*) FROM drops d WHERE d.user_id=u.id) AS drops_count,
                    (SELECT COUNT(*) FROM sessions s WHERE s.user_id=u.id AND s.expires_at>?) AS sessions_count
                  FROM users u """
        if q.strip():
            like = f"%{q.strip().lower()}%"
            rows = conn.execute(base + "WHERE lower(u.username) LIKE ? OR lower(u.display_name) LIKE ? ORDER BY u.id", (now, like, like)).fetchall()
        else:
            rows = conn.execute(base + "ORDER BY u.id", (now,)).fetchall()
        out = []
        for r in rows:
            d = dict(r)
            d.pop("password_hash", None)
            d.pop("salt", None)
            d["online"] = (now - (d.get("last_seen_at") or 0)) < ONLINE_WINDOW
            d["is_admin"] = bool(d.get("is_admin"))
            d["banned"] = bool(d.get("banned"))
            out.append(d)
        return out
    finally:
        conn.close()


@app.post("/api/admin/users/{uid}/tokens")
def admin_tokens(uid: int, body: AdminTokensIn, admin: dict = Depends(current_admin)):
    conn = db()
    try:
        u = get_user(conn, uid)
        if not u:
            raise HTTPException(404, "Игрок не найден")
        old = int(u["tokens"] or 0)
        if body.set_tokens is not None:
            new = max(0, min(int(body.set_tokens), 10**12))
        elif body.delta is not None:
            new = max(0, min(old + int(body.delta), 10**12))
        else:
            raise HTTPException(400, "Укажите delta или set_tokens")
        diff = new - old
        if diff:
            conn.execute("UPDATE users SET tokens=? WHERE id=?", (new, uid))
            ledger(conn, uid, diff, (body.reason or "Админ-панель").strip()[:120], time.time())
            conn.commit()
        return {"ok": True, "tokens": new, "delta": diff}
    finally:
        conn.close()


@app.post("/api/admin/users/{uid}/ban")
def admin_ban(uid: int, body: AdminBanIn, admin: dict = Depends(current_admin)):
    conn = db()
    try:
        u = get_user(conn, uid)
        if not u:
            raise HTTPException(404, "Игрок не найден")
        if body.banned and uid == admin["id"]:
            raise HTTPException(400, "Нельзя забанить самого себя")
        if body.banned:
            reason = (body.reason or "").strip()[:200]
            conn.execute("UPDATE users SET banned=1, ban_reason=?, banned_at=? WHERE id=?", (reason, time.time(), uid))
            conn.execute("DELETE FROM sessions WHERE user_id=?", (uid,))
        else:
            conn.execute("UPDATE users SET banned=0, ban_reason='', banned_at=0 WHERE id=?", (uid,))
        conn.commit()
        return {"ok": True, "banned": bool(body.banned)}
    finally:
        conn.close()


@app.post("/api/admin/users/{uid}/admin")
def admin_set_flag(uid: int, body: AdminFlagIn, admin: dict = Depends(current_admin)):
    conn = db()
    try:
        u = get_user(conn, uid)
        if not u:
            raise HTTPException(404, "Игрок не найден")
        if uid == admin["id"] and not body.is_admin:
            raise HTTPException(400, "Нельзя снять права администратора с себя")
        conn.execute("UPDATE users SET is_admin=? WHERE id=?", (1 if body.is_admin else 0, uid))
        conn.commit()
        return {"ok": True, "is_admin": bool(body.is_admin)}
    finally:
        conn.close()


@app.post("/api/admin/users/{uid}/items")
def admin_give_item(uid: int, body: AdminItemsIn, admin: dict = Depends(current_admin)):
    conn = db()
    try:
        u = get_user(conn, uid)
        if not u:
            raise HTTPException(404, "Игрок не найден")
        it = conn.execute("SELECT key FROM items WHERE key=?", (body.item_key,)).fetchone()
        if not it:
            raise HTTPException(404, "Предмет не найден")
        qty = max(1, min(int(body.quantity or 1), 1000))
        now = time.time()
        for i in range(qty):
            conn.execute("INSERT INTO inventories(user_id, item_key, acquired_at, source) VALUES(?,?,?, 'admin')",
                         (uid, it["key"], now + i * 0.0001))
        conn.commit()
        cnt = conn.execute("SELECT COUNT(*) FROM inventories WHERE user_id=?", (uid,)).fetchone()[0]
        return {"ok": True, "added": qty, "inv_count": cnt}
    finally:
        conn.close()


@app.post("/api/admin/users/{uid}/items/all")
def admin_give_all(uid: int, admin: dict = Depends(current_admin)):
    conn = db()
    try:
        u = get_user(conn, uid)
        if not u:
            raise HTTPException(404, "Игрок не найден")
        have = {r["item_key"] for r in conn.execute("SELECT item_key FROM inventories WHERE user_id=?", (uid,)).fetchall()}
        keys = [r["key"] for r in conn.execute("SELECT key FROM items ORDER BY kind, price_tokens").fetchall()]
        now = time.time()
        added = 0
        for k in keys:
            if k in have:
                continue
            conn.execute("INSERT INTO inventories(user_id, item_key, acquired_at, source) VALUES(?,?,?, 'admin')", (uid, k, now + added * 0.0001))
            added += 1
        conn.commit()
        return {"ok": True, "added": added, "inv_count": len(have) + added}
    finally:
        conn.close()


@app.post("/api/admin/users/{uid}/inventory/clear")
def admin_clear_inventory(uid: int, admin: dict = Depends(current_admin)):
    conn = db()
    try:
        u = get_user(conn, uid)
        if not u:
            raise HTTPException(404, "Игрок не найден")
        inv_ids = [r["id"] for r in conn.execute("SELECT id FROM inventories WHERE user_id=?", (uid,)).fetchall()]
        _admin_cleanup_inventory(conn, inv_ids)
        conn.execute("DELETE FROM inventories WHERE user_id=?", (uid,))
        conn.commit()
        return {"ok": True, "removed": len(inv_ids)}
    finally:
        conn.close()


@app.delete("/api/admin/inventory/{inv_id}")
def admin_delete_item(inv_id: int, admin: dict = Depends(current_admin)):
    conn = db()
    try:
        r = conn.execute("SELECT id FROM inventories WHERE id=?", (inv_id,)).fetchone()
        if not r:
            raise HTTPException(404, "Предмет не найден")
        _admin_cleanup_inventory(conn, [inv_id])
        conn.execute("DELETE FROM inventories WHERE id=?", (inv_id,))
        conn.commit()
        return {"ok": True}
    finally:
        conn.close()


@app.delete("/api/admin/users/{uid}")
def admin_delete_user(uid: int, admin: dict = Depends(current_admin)):
    conn = db()
    try:
        u = get_user(conn, uid)
        if not u:
            raise HTTPException(404, "Игрок не найден")
        if uid == admin["id"]:
            raise HTTPException(400, "Нельзя удалить самого себя")
        if u["is_admin"]:
            raise HTTPException(400, "Сначала снимите права администратора")
        _admin_delete_user(conn, uid)
        conn.commit()
        _srv_master_sync()
        return {"ok": True}
    finally:
        conn.close()


# ---------------------------------------------------------------------------
# friends
# ---------------------------------------------------------------------------

@app.get("/api/users")
def users_directory(q: str = "", user: dict = Depends(current_user)):
    q = q.strip().lower()
    conn = db()
    try:
        if q:
            like = f"%{q}%"
            rows = conn.execute(
                """SELECT u.*, (SELECT COUNT(*) FROM inventories i WHERE i.user_id=u.id) AS inv_count
                   FROM users u WHERE u.banned=0 AND (lower(u.username) LIKE ? OR lower(u.display_name) LIKE ?)
                   ORDER BY u.last_seen_at DESC, lower(u.username) LIMIT 200""",
                (like, like),
            ).fetchall()
        else:
            rows = conn.execute(
                """SELECT u.*, (SELECT COUNT(*) FROM inventories i WHERE i.user_id=u.id) AS inv_count
                   FROM users u WHERE u.banned=0 ORDER BY u.last_seen_at DESC, lower(u.username) LIMIT 200"""
            ).fetchall()
        out = []
        for r in rows:
            a, b = sorted((user["id"], r["id"]))
            link = conn.execute("SELECT * FROM friend_links WHERE user_a=? AND user_b=?", (a, b)).fetchone()
            rel = "none"
            if link:
                if link["status"] == "accepted": rel = "friends"
                elif link["requester"] == user["id"]: rel = "outgoing"
                else: rel = "incoming"
            d = public_user(r)
            d["relation"] = rel
            d["is_admin"] = bool(r["is_admin"])
            d["inv_count"] = int(r["inv_count"] or 0)
            d["is_self"] = r["id"] == user["id"]
            out.append(d)
        return out
    finally:
        conn.close()


@app.get("/api/users/search")
def users_search(q: str = "", user: dict = Depends(current_user)):
    q = q.strip()
    if len(q) < 1:
        return []
    conn = db()
    try:
        rows = conn.execute(
            "SELECT * FROM users WHERE (lower(username) LIKE ? OR lower(display_name) LIKE ?) AND id != ? AND banned=0 LIMIT 50",
            (f"%{q.lower()}%", f"%{q.lower()}%", user["id"]),
        ).fetchall()
        out = []
        for r in rows:
            a, b = sorted((user["id"], r["id"]))
            link = conn.execute("SELECT * FROM friend_links WHERE user_a=? AND user_b=?", (a, b)).fetchone()
            rel = "none"
            if link:
                if link["status"] == "accepted":
                    rel = "friends"
                elif link["requester"] == user["id"]:
                    rel = "outgoing"
                else:
                    rel = "incoming"
            d = public_user(r)
            d["relation"] = rel
            out.append(d)
        return out
    finally:
        conn.close()


@app.get("/api/friends")
def friends(user: dict = Depends(current_user)):
    conn = db()

    def other(link, me):
        oid = link["user_b"] if link["user_a"] == me else link["user_a"]
        return get_user(conn, oid)

    try:
        links = conn.execute("SELECT * FROM friend_links WHERE user_a=? OR user_b=? ORDER BY id DESC",
                             (user["id"], user["id"])).fetchall()
        out = {"friends": [], "incoming": [], "outgoing": []}
        for l in links:
            o = other(l, user["id"])
            entry = {"link_id": l["id"], "user": public_user(o), "created_at": l["created_at"]}
            if l["status"] == "accepted":
                out["friends"].append(entry)
            elif l["requester"] == user["id"]:
                out["outgoing"].append(entry)
            else:
                out["incoming"].append(entry)
        out["friends"].sort(key=lambda x: (not x["user"]["online"], x["user"]["username"].lower()))
        return out
    finally:
        conn.close()


@app.post("/api/friends/request")
def friend_request(body: FriendReqIn, user: dict = Depends(current_user)):
    conn = db()
    try:
        target = get_user_by_username(conn, body.username)
        if not target:
            raise HTTPException(404, "Игрок не найден")
        if target["id"] == user["id"]:
            raise HTTPException(400, "Нельзя добавить себя")
        a, b = sorted((user["id"], target["id"]))
        link = conn.execute("SELECT * FROM friend_links WHERE user_a=? AND user_b=?", (a, b)).fetchone()
        now = time.time()
        if link:
            if link["status"] == "accepted":
                raise HTTPException(400, "Уже в друзьях")
            if link["requester"] == user["id"]:
                raise HTTPException(400, "Заявка уже отправлена")
            conn.execute("UPDATE friend_links SET status='accepted' WHERE id=?", (link["id"],))
            conn.commit()
            return {"ok": True, "status": "accepted"}
        cur = conn.execute("INSERT INTO friend_links(user_a, user_b, requester, status, created_at) VALUES(?,?,?,?,?)",
                           (a, b, user["id"], "pending", now))
        conn.commit()
        return {"ok": True, "status": "pending", "link_id": cur.lastrowid}
    finally:
        conn.close()


@app.post("/api/friends/respond")
def friend_respond(body: FriendRespIn, user: dict = Depends(current_user)):
    conn = db()
    try:
        link = conn.execute("SELECT * FROM friend_links WHERE id=?", (body.link_id,)).fetchone()
        if not link or link["status"] != "pending" or user["id"] not in (link["user_a"], link["user_b"]):
            raise HTTPException(404, "Заявка не найдена")
        if link["requester"] == user["id"]:
            raise HTTPException(400, "Это твоя заявка")
        if body.accept:
            conn.execute("UPDATE friend_links SET status='accepted' WHERE id=?", (link["id"],))
            conn.commit()
            return {"ok": True, "status": "accepted"}
        conn.execute("DELETE FROM friend_links WHERE id=?", (link["id"],))
        conn.commit()
        return {"ok": True, "status": "declined"}
    finally:
        conn.close()


@app.delete("/api/friends/{link_id}")
def friend_remove(link_id: int, user: dict = Depends(current_user)):
    conn = db()
    try:
        link = conn.execute("SELECT * FROM friend_links WHERE id=?", (link_id,)).fetchone()
        if not link or user["id"] not in (link["user_a"], link["user_b"]):
            raise HTTPException(404, "Не найдено")
        conn.execute("DELETE FROM friend_links WHERE id=?", (link_id,))
        conn.commit()
        return {"ok": True}
    finally:
        conn.close()


# ---------------------------------------------------------------------------
# trading
# ---------------------------------------------------------------------------

def trade_rows(conn, trade_id: int):
    rows = conn.execute(
        """SELECT ti.side, ti.inv_id, ti.item_key, it.name, it.kind, it.rarity, it.icon, it.description, it.price_tokens
           FROM trade_items ti JOIN items it ON it.key=ti.item_key WHERE ti.trade_id=? ORDER BY ti.id""",
        (trade_id,),
    ).fetchall()
    give = [dict(r) for r in rows if r["side"] == "give"]
    want = [dict(r) for r in rows if r["side"] == "want"]
    for x in give + want:
        x["image"] = img_for(x["item_key"])
    return give, want


@app.get("/api/trades")
def trades_list(user: dict = Depends(current_user)):
    conn = db()
    try:
        rows = conn.execute("SELECT * FROM trades WHERE from_user=? OR to_user=? ORDER BY id DESC LIMIT 100",
                            (user["id"], user["id"])).fetchall()
        incoming, outgoing, history = [], [], []
        for t in rows:
            give, want = trade_rows(conn, t["id"])
            frm = public_user(get_user(conn, t["from_user"]))
            to = public_user(get_user(conn, t["to_user"]))
            entry = {"id": t["id"], "from": frm, "to": to, "status": t["status"], "message": t["message"],
                     "created_at": t["created_at"], "resolved_at": t["resolved_at"], "give": give, "want": want,
                     "give_tokens": int(t["give_tokens"] or 0), "want_tokens": int(t["want_tokens"] or 0)}
            if t["status"] == "pending":
                (incoming if t["to_user"] == user["id"] else outgoing).append(entry)
            else:
                history.append(entry)
        return {"incoming": incoming, "outgoing": outgoing, "history": history[:40]}
    finally:
        conn.close()


def _ensure_items_free(conn, inv_ids: List[int], owner_id: int):
    if not inv_ids:
        return
    q = ",".join("?" for _ in inv_ids)
    rows = conn.execute(f"SELECT id, user_id FROM inventories WHERE id IN ({q})", inv_ids).fetchall()
    if len(rows) != len(set(inv_ids)):
        raise HTTPException(400, "Один из предметов не найден")
    for r in rows:
        if r["user_id"] != owner_id:
            raise HTTPException(400, "Предмет принадлежит не тому игроку")
    locked = conn.execute(
        f"""SELECT COUNT(*) AS c FROM inventories inv WHERE inv.id IN ({q}) AND (
              EXISTS(SELECT 1 FROM listings l WHERE l.inv_id=inv.id AND l.status='active')
              OR EXISTS(SELECT 1 FROM trade_items ti JOIN trades t ON t.id=ti.trade_id WHERE ti.inv_id=inv.id AND t.status='pending')
            )""",
        inv_ids,
    ).fetchone()["c"]
    if locked:
        raise HTTPException(400, "Предмет уже участвует в обмене или выставлен на маркет")


@app.post("/api/trades")
def trade_create(body: TradeIn, user: dict = Depends(current_user)):
    conn = db()
    try:
        target = get_user_by_username(conn, body.to)
        if not target:
            raise HTTPException(404, "Игрок не найден")
        if target["id"] == user["id"]:
            raise HTTPException(400, "Нельзя обменяться с самим собой")
        give, want = list(dict.fromkeys(body.give)), list(dict.fromkeys(body.want))
        give_tokens = max(0, min(int(body.give_tokens or 0), 100_000_000))
        want_tokens = max(0, min(int(body.want_tokens or 0), 100_000_000))
        if not give and not want and give_tokens == 0 and want_tokens == 0:
            raise HTTPException(400, "Выберите предметы или укажите жетоны")
        if int(user.get("tokens") or 0) < give_tokens:
            raise HTTPException(400, "Недостаточно жетонов для передачи")
        if int(target["tokens"] or 0) < want_tokens:
            raise HTTPException(400, "У получателя недостаточно жетонов")
        _ensure_items_free(conn, give, user["id"])
        _ensure_items_free(conn, want, target["id"])
        now = time.time()
        cur = conn.execute(
            "INSERT INTO trades(from_user, to_user, status, message, created_at, give_tokens, want_tokens) VALUES(?,?,?,?,?,?,?)",
            (user["id"], target["id"], "pending", body.message.strip()[:200], now, give_tokens, want_tokens),
        )
        tid = cur.lastrowid
        for inv_id in give:
            ik = conn.execute("SELECT item_key FROM inventories WHERE id=?", (inv_id,)).fetchone()["item_key"]
            conn.execute("INSERT INTO trade_items(trade_id, side, inv_id, item_key) VALUES(?,?,?,?)", (tid, "give", inv_id, ik))
        for inv_id in want:
            ik = conn.execute("SELECT item_key FROM inventories WHERE id=?", (inv_id,)).fetchone()["item_key"]
            conn.execute("INSERT INTO trade_items(trade_id, side, inv_id, item_key) VALUES(?,?,?,?)", (tid, "want", inv_id, ik))
        conn.commit()
        return {"ok": True, "trade_id": tid}
    finally:
        conn.close()


@app.post("/api/trades/{trade_id}/accept")
def trade_accept(trade_id: int, user: dict = Depends(current_user)):
    conn = db()
    try:
        t = conn.execute("SELECT * FROM trades WHERE id=?", (trade_id,)).fetchone()
        if not t or t["status"] != "pending":
            raise HTTPException(404, "Обмен не найден или уже закрыт")
        if t["to_user"] != user["id"]:
            raise HTTPException(403, "Принять обмен может только получатель")
        give, want = trade_rows(conn, trade_id)
        give_ids = [g["inv_id"] for g in give]
        want_ids = [w["inv_id"] for w in want]
        # проверить, что предметы всё ещё у владельцев и не заблокированы (кроме этого обмена)
        q = ",".join("?" for _ in give_ids + want_ids) or "NULL"
        for inv_id, owner in [(g["inv_id"], t["from_user"]) for g in give] + [(w["inv_id"], t["to_user"]) for w in want]:
            r = conn.execute("SELECT user_id FROM inventories WHERE id=?", (inv_id,)).fetchone()
            if not r or r["user_id"] != owner:
                raise HTTPException(400, "Предмет больше не у владельца — обмен невозможен")
            listed = conn.execute("SELECT 1 FROM listings WHERE inv_id=? AND status='active'", (inv_id,)).fetchone()
            other_trade = conn.execute(
                """SELECT 1 FROM trade_items ti JOIN trades tt ON tt.id=ti.trade_id
                   WHERE ti.inv_id=? AND tt.status='pending' AND tt.id != ?""", (inv_id, trade_id)).fetchone()
            if listed or other_trade:
                raise HTTPException(400, "Предмет уже участвует в другом обмене или на маркете")
        for inv_id in give_ids:
            conn.execute("UPDATE inventories SET user_id=? WHERE id=?", (t["to_user"], inv_id))
        for inv_id in want_ids:
            conn.execute("UPDATE inventories SET user_id=? WHERE id=?", (t["from_user"], inv_id))
        now = time.time()
        gt = int(t["give_tokens"] or 0)
        wt = int(t["want_tokens"] or 0)
        if gt or wt:
            from_u = get_user(conn, t["from_user"])
            to_u = get_user(conn, t["to_user"])
            if int(from_u["tokens"] or 0) < gt:
                raise HTTPException(400, "У отправителя недостаточно жетонов для обмена")
            if int(to_u["tokens"] or 0) < wt:
                raise HTTPException(400, "У тебя недостаточно жетонов для этого обмена")
            conn.execute("UPDATE users SET tokens = tokens - ? + ? WHERE id=?", (gt, wt, t["from_user"]))
            conn.execute("UPDATE users SET tokens = tokens + ? - ? WHERE id=?", (gt, wt, t["to_user"]))
            if gt > 0:
                ledger(conn, t["from_user"], -gt, f"Обмен: передано {gt} жетонов", now)
                ledger(conn, t["to_user"], gt, f"Обмен: получено {gt} жетонов от @{from_u['username']}", now)
            if wt > 0:
                ledger(conn, t["to_user"], -wt, f"Обмен: передано {wt} жетонов", now)
                ledger(conn, t["from_user"], wt, f"Обмен: получено {wt} жетонов от @{to_u['username']}", now)
        conn.execute("UPDATE trades SET status='accepted', resolved_at=? WHERE id=?", (now, trade_id))
        conn.commit()
        return {"ok": True}
    finally:
        conn.close()


@app.post("/api/trades/{trade_id}/{action}")
def trade_action(trade_id: int, action: str, user: dict = Depends(current_user)):
    if action not in ("decline", "cancel"):
        raise HTTPException(404, "Неизвестное действие")
    conn = db()
    try:
        t = conn.execute("SELECT * FROM trades WHERE id=?", (trade_id,)).fetchone()
        if not t or t["status"] != "pending":
            raise HTTPException(404, "Обмен не найден или уже закрыт")
        if action == "decline" and t["to_user"] != user["id"]:
            raise HTTPException(403, "Отклонить может только получатель")
        if action == "cancel" and t["from_user"] != user["id"]:
            raise HTTPException(403, "Отменить может только отправитель")
        conn.execute("UPDATE trades SET status=?, resolved_at=? WHERE id=?",
                     ("declined" if action == "decline" else "cancelled", time.time(), trade_id))
        conn.commit()
        return {"ok": True}
    finally:
        conn.close()


# ---------------------------------------------------------------------------
# marketplace
# ---------------------------------------------------------------------------

def listing_dict(r) -> dict:
    return {
        "id": r["id"], "seller_id": r["seller_id"], "seller": r["seller"], "inv_id": r["inv_id"],
        "item_key": r["item_key"], "name": r["name"], "kind": r["kind"], "rarity": r["rarity"],
        "icon": r["icon"], "description": r["description"], "price": r["price"],
        "status": r["status"], "created_at": r["created_at"], "sold_at": r["sold_at"],
        "image": img_for(r["item_key"]),
    }


LISTING_SQL = """SELECT l.*, u.username AS seller, u.display_name AS seller_name, it.name, it.kind, it.rarity,
                        it.icon, it.description
                 FROM listings l JOIN users u ON u.id=l.seller_id JOIN items it ON it.key=l.item_key"""


@app.get("/api/market")
def market_list(user: dict = Depends(current_user)):
    conn = db()
    try:
        active = conn.execute(LISTING_SQL + " WHERE l.status='active' ORDER BY l.id DESC LIMIT 200").fetchall()
        mine = conn.execute(LISTING_SQL + " WHERE l.seller_id=? AND l.status='active' ORDER BY l.id DESC",
                            (user["id"],)).fetchall()
        sold = conn.execute(LISTING_SQL + " WHERE l.seller_id=? AND l.status='sold' ORDER BY l.sold_at DESC LIMIT 20",
                            (user["id"],)).fetchall()
        bought = conn.execute(LISTING_SQL + " WHERE l.buyer_id=? AND l.status='sold' ORDER BY l.sold_at DESC LIMIT 20",
                              (user["id"],)).fetchall()
        return {
            "active": [listing_dict(r) for r in active],
            "mine": [listing_dict(r) for r in mine],
            "sold": [listing_dict(r) for r in sold],
            "bought": [listing_dict(r) for r in bought],
            "fee_percent": int(MARKET_FEE * 100),
        }
    finally:
        conn.close()


@app.post("/api/market/list")
def market_create(body: MarketListIn, user: dict = Depends(current_user)):
    if body.price < 10 or body.price > 10_000_000:
        raise HTTPException(400, "Цена: от 10 до 10 000 000 жетонов")
    conn = db()
    try:
        inv = conn.execute("SELECT * FROM inventories WHERE id=?", (body.inv_id,)).fetchone()
        if not inv or inv["user_id"] != user["id"]:
            raise HTTPException(404, "Предмет не найден в твоём инвентаре")
        if conn.execute("SELECT 1 FROM listings WHERE inv_id=? AND status='active'", (body.inv_id,)).fetchone():
            raise HTTPException(400, "Предмет уже выставлен")
        if conn.execute("""SELECT 1 FROM trade_items ti JOIN trades t ON t.id=ti.trade_id
                           WHERE ti.inv_id=? AND t.status='pending'""", (body.inv_id,)).fetchone():
            raise HTTPException(400, "Предмет участвует в обмене")
        cur = conn.execute(
            "INSERT INTO listings(seller_id, inv_id, item_key, price, status, created_at) VALUES(?,?,?,?, 'active', ?)",
            (user["id"], body.inv_id, inv["item_key"], body.price, time.time()),
        )
        conn.commit()
        return {"ok": True, "listing_id": cur.lastrowid}
    finally:
        conn.close()


@app.post("/api/market/{listing_id}/cancel")
def market_cancel(listing_id: int, user: dict = Depends(current_user)):
    conn = db()
    try:
        l = conn.execute("SELECT * FROM listings WHERE id=?", (listing_id,)).fetchone()
        if not l or l["status"] != "active":
            raise HTTPException(404, "Лот не найден")
        if l["seller_id"] != user["id"]:
            raise HTTPException(403, "Это не твой лот")
        conn.execute("UPDATE listings SET status='cancelled' WHERE id=?", (listing_id,))
        conn.commit()
        return {"ok": True}
    finally:
        conn.close()


@app.post("/api/market/{listing_id}/buy")
def market_buy(listing_id: int, user: dict = Depends(current_user)):
    conn = db()
    try:
        l = conn.execute("SELECT * FROM listings WHERE id=?", (listing_id,)).fetchone()
        if not l or l["status"] != "active":
            raise HTTPException(404, "Лот уже продан или снят")
        if l["seller_id"] == user["id"]:
            raise HTTPException(400, "Нельзя купить свой лот")
        inv = conn.execute("SELECT * FROM inventories WHERE id=?", (l["inv_id"],)).fetchone()
        if not inv or inv["user_id"] != l["seller_id"]:
            raise HTTPException(400, "Предмет больше не у продавца")
        buyer = get_user(conn, user["id"])
        if buyer["tokens"] < l["price"]:
            raise HTTPException(400, "Недостаточно жетонов")
        seller_gets = int(l["price"] * (1 - MARKET_FEE))
        fee = l["price"] - seller_gets
        now = time.time()
        conn.execute("UPDATE users SET tokens=tokens-? WHERE id=?", (l["price"], user["id"]))
        conn.execute("UPDATE users SET tokens=tokens+? WHERE id=?", (seller_gets, l["seller_id"]))
        ledger(conn, user["id"], -l["price"], f"Маркет: покупка «{l['item_key']}» (лот #{listing_id})", now)
        ledger(conn, l["seller_id"], seller_gets, f"Маркет: продажа «{l['item_key']}» (лот #{listing_id}, комиссия {fee})", now)
        conn.execute("UPDATE inventories SET user_id=?, source='market' WHERE id=?", (user["id"], l["inv_id"]))
        conn.execute("UPDATE listings SET status='sold', sold_at=?, buyer_id=? WHERE id=?", (now, user["id"], listing_id))
        conn.commit()
        return {"ok": True, "paid": l["price"], "tokens": buyer["tokens"] - l["price"]}
    finally:
        conn.close()


# ---------------------------------------------------------------------------
# source RCON (for admin servers) + automatic bot ready in comp mode
# ---------------------------------------------------------------------------

def _rcon_packet(rid: int, ptype: int, body: str) -> bytes:
    b = body.encode("utf-8") + b"\x00\x00"
    return struct.pack("<iii", len(b) + 8, rid, ptype) + b


def _rcon_read_packet(sock):
    def recvn(n):
        data = b""
        while len(data) < n:
            c = sock.recv(n - len(data))
            if not c:
                raise EOFError("rcon closed")
            data += c
        return data
    n = struct.unpack("<i", recvn(4))[0]
    data = recvn(n)
    rid, typ = struct.unpack("<ii", data[:8])
    body = data[8:-2].decode("utf-8", "replace") if len(data) >= 10 else ""
    return rid, typ, body


def _rcon_exec(port: int, password: str, commands, timeout: float = 1.2) -> bool:
    """Executes console commands on an admin server via Source RCON (TCP, -usercon)."""
    if not password or not commands:
        return False
    last_err = None
    for host in (ADMIN_SRV_HOST, "127.0.0.1"):
        s = None
        try:
            s = socket.create_connection((host, int(port)), timeout=timeout)
            s.settimeout(timeout)
            s.sendall(_rcon_packet(1, 3, password))
            authed = False
            deadline = time.time() + timeout + 0.6
            while time.time() < deadline:
                try:
                    rid, typ, _ = _rcon_read_packet(s)
                except socket.timeout:
                    break
                if rid == -1:
                    return False
                if typ == 2 and rid == 1:
                    authed = True
                    break
            if not authed:
                return False
            for i, cmd in enumerate(commands, 10):
                s.sendall(_rcon_packet(i, 2, cmd))
                time.sleep(0.12)
                # drain what is already available, do not wait long
                dead = time.time() + 0.15
                while time.time() < dead:
                    try:
                        s.settimeout(0.05)
                        _rcon_read_packet(s)
                    except Exception:
                        break
                s.settimeout(timeout)
            return True
        except Exception as e:
            last_err = e
        finally:
            try:
                if s:
                    s.close()
            except Exception:
                pass
    return False


def comp_bot_ready_loop():
    """When at least one human is on an admin comp server, mark all bots ready whenever the player readies up."""
    time.sleep(4.0)
    while True:
        try:
            conn = db()
            try:
                rows = conn.execute(
                    "SELECT id, game_port, rcon_password FROM admin_servers WHERE mode='comp' AND bots>0 AND status IN ('running','starting')"
                ).fetchall()
            finally:
                conn.close()
            for r in rows:
                port = int(r["game_port"] or 0)
                if not port:
                    continue
                info = _a2s_info(ADMIN_SRV_HOST, port, 0.3) or _a2s_info("127.0.0.1", port, 0.25)
                if not info:
                    continue
                humans = max(0, int(info.get("players") or 0) - int(info.get("bots") or 0))
                if humans < 1:
                    continue
                _rcon_exec(port, r["rcon_password"], [
                    "sv_cheats 1",
                    "bot_command all tournament_player_readystate 1",
                    "sv_cheats 0",
                ], timeout=0.8)
        except Exception:
            pass
        time.sleep(2.0)


# ---------------------------------------------------------------------------
# servers + activity
# ---------------------------------------------------------------------------

def _relay_addr(addr: str) -> str:
    m = re.match(r"^(.*):(\d+)$", addr or "")
    if not m:
        return addr or ""
    port = int(m.group(2))
    if 27015 <= port <= 27099:
        port += 100
    return f"{m.group(1)}:{port}"


def _master_servers_raw():
    try:
        with urllib.request.urlopen(MASTER_STATUS_URL, timeout=3) as r:
            return json.loads(r.read().decode("utf-8")).get("servers", [])
    except Exception:
        return []


@app.get("/api/servers")
def servers(user: dict = Depends(current_user)):
    try:
        data = {"servers": _master_servers_raw()}
        if not data.get("servers"):
            return []
        out = []
        for s in data.get("servers", []):
            addr = _relay_addr(s.get("addr") or "")
            out.append({
                "addr": addr, "title": s.get("title") or "Сервер MannCo Legacy",
                "note": s.get("note", ""), "online": s.get("online", False),
                "name": s.get("name", ""), "map": s.get("map", ""),
                "players": s.get("players", 0), "max_players": s.get("max_players", 0),
                "bots": s.get("bots", 0), "version": s.get("version", ""),
                "players_list": s.get("players_list", []),
            })
        return out
    except Exception:
        return []


@app.get("/api/lobbies")
def lobbies_list(user: dict = Depends(current_user)):
    conn = db()
    try:
        now = time.time()
        conn.execute("UPDATE custom_lobbies SET status='closed' WHERE status='open' AND created_at < ?", (now - LOBBY_TTL,))
        conn.execute("DELETE FROM custom_lobby_members WHERE lobby_id IN (SELECT id FROM custom_lobbies WHERE status!='open')")
        conn.commit()
        smap = _lobby_server_map()
        rows = conn.execute("SELECT * FROM custom_lobbies WHERE status='open' ORDER BY created_at DESC LIMIT 100").fetchall()
        return [_lobby_dict(conn, r, user["id"], smap) for r in rows]
    finally:
        conn.close()


@app.post("/api/lobbies")
def lobby_create(body: LobbyCreateIn, user: dict = Depends(current_user)):
    name = (body.name or "").strip()[:40]
    if len(name) < 2:
        raise HTTPException(400, "Название лобби: минимум 2 символа")
    mode = (body.mode or "pub").strip().lower()
    if mode not in LOBBY_MODES:
        raise HTTPException(400, "Неизвестный режим")
    maxp = max(2, min(int(body.max_players or 12), 32))
    smap = _lobby_server_map()
    allowed = set(smap.keys()) | set(LOBBY_DEFAULT_SERVER.values())
    addr = (body.server_addr or "").strip() or LOBBY_DEFAULT_SERVER[mode]
    if addr not in allowed:
        raise HTTPException(400, "Неизвестный сервер")
    conn = db()
    try:
        now = time.time()
        old = [r["id"] for r in conn.execute("SELECT id FROM custom_lobbies WHERE owner_id=? AND status='open'", (user["id"],)).fetchall()]
        if old:
            q = ",".join("?" for _ in old)
            conn.execute(f"DELETE FROM custom_lobby_members WHERE lobby_id IN ({q})", old)
            conn.execute(f"UPDATE custom_lobbies SET status='closed' WHERE id IN ({q})", old)
        cur = conn.execute(
            "INSERT INTO custom_lobbies(owner_id, name, mode, server_addr, max_players, created_at, status) VALUES(?,?,?,?,?,?, 'open')",
            (user["id"], name, mode, addr, maxp, now),
        )
        lid = cur.lastrowid
        conn.execute("INSERT INTO custom_lobby_members(lobby_id, user_id, joined_at) VALUES(?,?,?)", (lid, user["id"], now))
        conn.commit()
        row = conn.execute("SELECT * FROM custom_lobbies WHERE id=?", (lid,)).fetchone()
        return _lobby_dict(conn, row, user["id"], smap)
    finally:
        conn.close()


@app.post("/api/lobbies/{lobby_id}/join")
def lobby_join(lobby_id: int, user: dict = Depends(current_user)):
    conn = db()
    try:
        row = conn.execute("SELECT * FROM custom_lobbies WHERE id=?", (lobby_id,)).fetchone()
        if not row or row["status"] != "open":
            raise HTTPException(404, "Лобби не найдено или уже закрыто")
        members = conn.execute("SELECT user_id FROM custom_lobby_members WHERE lobby_id=? ORDER BY joined_at", (lobby_id,)).fetchall()
        ids = [r["user_id"] for r in members]
        bot_count = conn.execute("SELECT COUNT(*) AS c FROM mvm_lobby_bots WHERE lobby_id=?", (lobby_id,)).fetchone()["c"] or 0
        if user["id"] not in ids and len(ids) + int(bot_count) >= row["max_players"]:
            raise HTTPException(400, "Лобби заполнено")
        now = time.time()
        # leave other open lobbies first
        others = [r["lobby_id"] for r in conn.execute(
            "SELECT m.lobby_id FROM custom_lobby_members m JOIN custom_lobbies l ON l.id=m.lobby_id WHERE m.user_id=? AND l.status='open' AND m.lobby_id != ?",
            (user["id"], lobby_id)).fetchall()]
        for oid in others:
            _lobby_remove_member(conn, oid, user["id"])
        if user["id"] not in ids:
            conn.execute("INSERT INTO custom_lobby_members(lobby_id, user_id, joined_at) VALUES(?,?,?)", (lobby_id, user["id"], now))
        conn.commit()
        smap = _lobby_server_map()
        row = conn.execute("SELECT * FROM custom_lobbies WHERE id=?", (lobby_id,)).fetchone()
        return _lobby_dict(conn, row, user["id"], smap)
    finally:
        conn.close()


def _lobby_remove_member(conn, lobby_id: int, user_id: int):
    conn.execute("DELETE FROM custom_lobby_members WHERE lobby_id=? AND user_id=?", (lobby_id, user_id))
    row = conn.execute("SELECT * FROM custom_lobbies WHERE id=?", (lobby_id,)).fetchone()
    if not row or row["status"] != "open":
        return
    if row["owner_id"] == user_id:
        nxt = conn.execute("SELECT user_id FROM custom_lobby_members WHERE lobby_id=? ORDER BY joined_at, user_id LIMIT 1", (lobby_id,)).fetchone()
        if nxt:
            conn.execute("UPDATE custom_lobbies SET owner_id=? WHERE id=?", (nxt["user_id"], lobby_id))
        else:
            conn.execute("UPDATE custom_lobbies SET status='closed' WHERE id=?", (lobby_id,))
            _release_lobby_server(conn, row)


@app.post("/api/lobbies/{lobby_id}/leave")
def lobby_leave(lobby_id: int, user: dict = Depends(current_user)):
    conn = db()
    try:
        row = conn.execute("SELECT * FROM custom_lobbies WHERE id=?", (lobby_id,)).fetchone()
        if not row or row["status"] != "open":
            raise HTTPException(404, "Лобби не найдено или уже закрыто")
        _lobby_remove_member(conn, lobby_id, user["id"])
        conn.commit()
        return {"ok": True}
    finally:
        conn.close()


@app.post("/api/lobbies/{lobby_id}/close")
def lobby_close(lobby_id: int, user: dict = Depends(current_user)):
    conn = db()
    try:
        row = conn.execute("SELECT * FROM custom_lobbies WHERE id=?", (lobby_id,)).fetchone()
        if not row or row["status"] != "open":
            raise HTTPException(404, "Лобби не найдено или уже закрыто")
        if row["owner_id"] != user["id"]:
            raise HTTPException(403, "Закрыть лобби может только владелец")
        conn.execute("UPDATE custom_lobbies SET status='closed' WHERE id=?", (lobby_id,))
        conn.execute("DELETE FROM custom_lobby_members WHERE lobby_id=?", (lobby_id,))
        _release_lobby_server(conn, row)
        conn.commit()
        return {"ok": True}
    finally:
        conn.close()


def _release_lobby_server(conn, row):
    try:
        conn.execute("DELETE FROM mvm_lobby_bots WHERE lobby_id=?", (row["id"],))
    except Exception:
        pass
    try:
        sid = int(row["admin_server_id"] or 0)
    except Exception:
        sid = 0
    if sid <= 0 or row["mode"] != "mvm":
        return
    try:
        srow = conn.execute("SELECT * FROM admin_servers WHERE id=?", (sid,)).fetchone()
        if srow and srow["status"] in ("starting", "running"):
            _srv_stop_process(dict(srow))
            conn.execute("UPDATE admin_servers SET status='stopped', error='', stopped_at=? WHERE id=?", (time.time(), sid))
            conn.commit()
    except Exception:
        pass


def _mvm_find(operation_id: str = "", mission_id: str = ""):
    """Returns (group, mission) by mission id, or by operation/map fallback."""
    operation_id = (operation_id or "").strip().lower()
    mission_id = (mission_id or "").strip().lower()
    if mission_id:
        for g in MVM_OPERATIONS:
            for m in g["missions"]:
                if m["id"] == mission_id:
                    return g, m
        # direct mission title or map fallback
        for g in MVM_OPERATIONS:
            for m in g["missions"]:
                if m["id"] == mission_id or m["map"] == mission_id:
                    return g, m
    if operation_id:
        for g in MVM_OPERATIONS:
            if g["id"] == operation_id:
                return g, g["missions"][0]
        for g in MVM_OPERATIONS:
            for m in g["missions"]:
                if m["id"] == operation_id or m["map"] == operation_id:
                    return g, m
    return None, None


def _mvm_op(op_id: str):
    g, m = _mvm_find(mission_id=op_id)
    return m


def _mvm_fixed_addr(map_name: str) -> str:
    for s in _master_servers_raw():
        mapname = (s.get("map") or "").strip().lower()
        text = ((s.get("title") or "") + " " + (s.get("note") or "")).lower()
        if mapname == map_name or map_name in text:
            addr = _relay_addr(s.get("addr") or "")
            if addr:
                return addr
    return ""


def _mvm_operation_maps(group):
    """Unique maps of an operation in display order, one representative mission per map."""
    out = []
    seen = set()
    for m in group["missions"]:
        if m["map"] in seen:
            continue
        seen.add(m["map"])
        out.append(m)
    return out


def _is_gold_row(r) -> bool:
    text = ((r["name"] or "") + " " + (r["image_inventory"] or "")).lower()
    return ("золот" in text) or ("gold" in text)


def _mvm_item_public(r) -> dict:
    d = row_item(r)
    d["golden"] = _is_gold_row(r)
    return d


def _mvm_grant_reward(conn, lobby_id: int, user: dict, mission_title: str, now: float):
    old = conn.execute("SELECT * FROM mvm_rewards WHERE lobby_id=? AND user_id=?", (lobby_id, user["id"])).fetchone()
    if old:
        cos_r = conn.execute("SELECT * FROM items WHERE key=?", (old["cosmetic_key"],)).fetchone()
        wp_r = conn.execute("SELECT * FROM items WHERE key=?", (old["weapon_key"],)).fetchone()
        return {"user": public_user(user), "tokens": old["tokens"], "cosmetic": _mvm_item_public(cos_r) if cos_r else None,
                "weapon": _mvm_item_public(wp_r) if wp_r else None, "golden": bool(old["golden"]) if "golden" in old.keys() else False,
                "tokens_balance": int(get_user(conn, user["id"])["tokens"] or 0)}
    ph = ",".join("?" for _ in MVM_COSMETIC_KEYS)
    cos_rows = conn.execute(f"SELECT * FROM items WHERE key IN ({ph})", MVM_COSMETIC_KEYS).fetchall()
    wp_rows = conn.execute("SELECT * FROM items WHERE kind='weapon'").fetchall()
    if not cos_rows or not wp_rows:
        raise HTTPException(500, "Каталог предметов недоступен")
    cos = random.choice(cos_rows)
    wp = random.choice(wp_rows)
    golden = False
    if random.random() < MVM_GOLDEN_CHANCE:
        gold_rows = conn.execute("SELECT * FROM items WHERE lower(name) LIKE '%золот%' OR lower(image_inventory) LIKE '%gold%'").fetchall()
        if gold_rows:
            g = random.choice(gold_rows)
            if g["kind"] == "weapon":
                wp = g
            else:
                cos = g
            golden = True
    conn.execute("UPDATE users SET tokens=tokens+? WHERE id=?", (MVM_REWARD_TOKENS, user["id"]))
    conn.execute("INSERT INTO token_ledger(user_id, delta, reason, created_at) VALUES(?,?,?,?)",
                 (user["id"], MVM_REWARD_TOKENS, f"Награда за MvM: {mission_title}", now))
    conn.execute("INSERT INTO inventories(user_id, item_key, acquired_at, source) VALUES(?,?,?, 'mvm')", (user["id"], cos["key"], now))
    conn.execute("INSERT INTO inventories(user_id, item_key, acquired_at, source) VALUES(?,?,?, 'mvm')", (user["id"], wp["key"], now))
    conn.execute("INSERT INTO mvm_rewards(lobby_id, user_id, tokens, cosmetic_key, weapon_key, mission, golden, claimed_at) VALUES(?,?,?,?,?,?,?,?)",
                 (lobby_id, user["id"], MVM_REWARD_TOKENS, cos["key"], wp["key"], mission_title, 1 if golden else 0, now))
    return {"user": public_user(user), "tokens": MVM_REWARD_TOKENS, "cosmetic": _mvm_item_public(cos),
            "weapon": _mvm_item_public(wp), "golden": golden,
            "tokens_balance": int(get_user(conn, user["id"])["tokens"] or 0)}


_MVM_SYNC_LOCK = threading.Lock()
_MVM_SYNC_STATE = {}


def _mvm_sync_bots_async(lobby_id: int, expected_map: str = ""):
    """Waits for the admin MvM server to be ready, then syncs lobby bots (one worker per lobby)."""
    with _MVM_SYNC_LOCK:
        st = _MVM_SYNC_STATE.get(lobby_id)
        if st and st.get("running"):
            st["gen"] = int(st.get("gen", 0)) + 1
            if expected_map:
                st["map"] = expected_map
            return
        _MVM_SYNC_STATE[lobby_id] = {"gen": 1, "map": expected_map or "", "running": True}

    def run():
        try:
            for _attempt in range(45):
                time.sleep(1.5)
                with _MVM_SYNC_LOCK:
                    st = _MVM_SYNC_STATE.get(lobby_id)
                    if not st:
                        return
                    gen = int(st.get("gen", 0))
                    exp = st.get("map", "")
                conn = db()
                try:
                    row = conn.execute("SELECT * FROM custom_lobbies WHERE id=?", (lobby_id,)).fetchone()
                    if not row or row["status"] != "open" or row["mode"] != "mvm":
                        return
                    bots = conn.execute("SELECT * FROM mvm_lobby_bots WHERE lobby_id=? ORDER BY id", (lobby_id,)).fetchall()
                    sid = int(row["admin_server_id"] or 0)
                    srow = conn.execute("SELECT game_port, rcon_password, status FROM admin_servers WHERE id=?", (sid,)).fetchone() if sid > 0 else None
                finally:
                    conn.close()
                if not srow:
                    return
                port = int(srow["game_port"] or 0)
                info = _a2s_info(ADMIN_SRV_HOST, port, 0.4) or _a2s_info("127.0.0.1", port, 0.3)
                if not info:
                    continue
                if exp and (info.get("map") or "") != exp:
                    continue
                # Bot commands need sv_cheats; noquota keeps exactly one bot per command.
                # tf_bot_add uses "heavyweapons" for Heavy (not "heavy", which falls back to a random class).
                tf_cls_map = {"heavy": "heavyweapons"}
                cmds = ["sv_cheats 1", "bot_kick all", "sv_cheats 0", "tf_bot_quota 0"]
                for b in bots:
                    cls = b["class"] if b["class"] in MVM_CLASSES else "scout"
                    tf_cls = tf_cls_map.get(cls, cls)
                    nm = re.sub(r"[^A-Za-z0-9_-]", "", b["name"] or "")[:20] or ("MvMBot" + str(b["id"]))
                    cmds.append(f"tf_bot_add {tf_cls} red {nm} noquota")
                _rcon_exec(port, srow["rcon_password"], cmds, timeout=1.2)
                with _MVM_SYNC_LOCK:
                    st2 = _MVM_SYNC_STATE.get(lobby_id)
                    if not st2:
                        return
                    if int(st2.get("gen", 0)) == gen:
                        st2["running"] = False
                        return
                    # a newer bot list/map arrived while syncing; loop again
        except Exception:
            pass
        finally:
            with _MVM_SYNC_LOCK:
                st3 = _MVM_SYNC_STATE.get(lobby_id)
                if st3:
                    st3["running"] = False

    threading.Thread(target=run, daemon=True).start()


@app.post("/api/mvm/lobbies/{lobby_id}/bots")
def mvm_lobby_add_bot(lobby_id: int, body: MvmBotIn, user: dict = Depends(current_user)):
    conn = db()
    try:
        row = conn.execute("SELECT * FROM custom_lobbies WHERE id=? AND mode='mvm'", (lobby_id,)).fetchone()
        if not row or row["status"] != "open":
            raise HTTPException(404, "MvM-лобби не найдено или закрыто")
        if row["owner_id"] != user["id"]:
            raise HTTPException(403, "Добавлять ботов может только владелец лобби")
        cls = (body.class_name or "").strip().lower()
        if cls not in MVM_CLASSES:
            raise HTTPException(400, "Неизвестный класс бота")
        members = conn.execute("SELECT COUNT(*) AS c FROM custom_lobby_members WHERE lobby_id=?", (lobby_id,)).fetchone()["c"] or 0
        bots = conn.execute("SELECT COUNT(*) AS c FROM mvm_lobby_bots WHERE lobby_id=?", (lobby_id,)).fetchone()["c"] or 0
        if int(members) + int(bots) >= int(row["max_players"] or 6):
            raise HTTPException(400, "В лобби нет свободных мест для бота")
        raw_name = re.sub(r"[^A-Za-z0-9_-]", "", (body.name or ""))[:20]
        if raw_name:
            name = raw_name
        else:
            name = f"Bot-{cls.capitalize()}-{int(bots) + 1}"
            # ensure unique within lobby
            used = {r["name"] for r in conn.execute("SELECT name FROM mvm_lobby_bots WHERE lobby_id=?", (lobby_id,)).fetchall()}
            n = int(bots) + 1
            while name in used:
                n += 1
                name = f"Bot-{cls.capitalize()}-{n}"
        cur = conn.execute("INSERT INTO mvm_lobby_bots(lobby_id, class, name, created_at) VALUES(?,?,?,?)", (lobby_id, cls, name, time.time()))
        conn.commit()
        bot_id = cur.lastrowid
        row2 = conn.execute("SELECT * FROM custom_lobbies WHERE id=?", (lobby_id,)).fetchone()
        _mvm_sync_bots_async(lobby_id)
        out = _lobby_dict(conn, row2, user["id"], _lobby_server_map())
        out["bot_id"] = bot_id
        return out
    finally:
        conn.close()


@app.post("/api/mvm/lobbies/{lobby_id}/bots/{bot_id}/delete")
def mvm_lobby_remove_bot(lobby_id: int, bot_id: int, user: dict = Depends(current_user)):
    conn = db()
    try:
        row = conn.execute("SELECT * FROM custom_lobbies WHERE id=? AND mode='mvm'", (lobby_id,)).fetchone()
        if not row or row["status"] != "open":
            raise HTTPException(404, "MvM-лобби не найдено или закрыто")
        if row["owner_id"] != user["id"]:
            raise HTTPException(403, "Удалять ботов может только владелец лобби")
        br = conn.execute("SELECT * FROM mvm_lobby_bots WHERE id=? AND lobby_id=?", (bot_id, lobby_id)).fetchone()
        if not br:
            raise HTTPException(404, "Бот не найден")
        conn.execute("DELETE FROM mvm_lobby_bots WHERE id=?", (bot_id,))
        conn.commit()
        sid = int(row["admin_server_id"] or 0)
        if sid > 0:
            srow = conn.execute("SELECT game_port, rcon_password FROM admin_servers WHERE id=?", (sid,)).fetchone()
            if srow and br["name"]:
                _rcon_exec(int(srow["game_port"]), srow["rcon_password"], [f"bot_kick {br['name']}"], timeout=1.0)
        row2 = conn.execute("SELECT * FROM custom_lobbies WHERE id=?", (lobby_id,)).fetchone()
        return _lobby_dict(conn, row2, user["id"], _lobby_server_map())
    finally:
        conn.close()


@app.get("/api/mvm/lobbies")
def mvm_lobbies(user: dict = Depends(current_user)):
    conn = db()
    try:
        now = time.time()
        expired = conn.execute("SELECT * FROM custom_lobbies WHERE status='open' AND mode='mvm' AND created_at < ?", (now - LOBBY_TTL,)).fetchall()
        for r in expired:
            _release_lobby_server(conn, r)
        conn.execute("UPDATE custom_lobbies SET status='closed' WHERE status='open' AND created_at < ?", (now - LOBBY_TTL,))
        conn.execute("DELETE FROM custom_lobby_members WHERE lobby_id IN (SELECT id FROM custom_lobbies WHERE status!='open')")
        conn.commit()
        smap = _lobby_server_map()
        rows = conn.execute("SELECT * FROM custom_lobbies WHERE status='open' AND mode='mvm' ORDER BY created_at DESC LIMIT 60").fetchall()
        ops = [{"id": g["id"], "title": g["title"], "note": g.get("note", ""), "missions": g["missions"],
                "maps": _mvm_operation_maps(g)} for g in MVM_OPERATIONS]
        recent = []
        for r in conn.execute("SELECT * FROM mvm_rewards WHERE user_id=? ORDER BY id DESC LIMIT 8", (user["id"],)).fetchall():
            cr = conn.execute("SELECT * FROM items WHERE key=?", (r["cosmetic_key"],)).fetchone()
            wr = conn.execute("SELECT * FROM items WHERE key=?", (r["weapon_key"],)).fetchone()
            recent.append({"tokens": r["tokens"], "mission": r["mission"], "golden": bool(r["golden"]) if "golden" in r.keys() else False,
                           "claimed_at": r["claimed_at"], "cosmetic": _mvm_item_public(cr) if cr else None,
                           "weapon": _mvm_item_public(wr) if wr else None})
        return {"operations": ops, "missions": [dict(m, operation=g["id"], operation_title=g["title"]) for g in MVM_OPERATIONS for m in g["missions"]],
                "lobbies": [_lobby_dict(conn, r, user["id"], smap) for r in rows], "reward_tokens": MVM_REWARD_TOKENS,
                "golden_chance": MVM_GOLDEN_CHANCE, "my_rewards": recent}
    finally:
        conn.close()


@app.post("/api/mvm/lobbies")
def mvm_lobby_create(body: MvmLobbyIn, user: dict = Depends(current_user)):
    name = re.sub(r'[\x00-\x1f"]', "", (body.name or "")).strip()[:40]
    if len(name) < 2:
        raise HTTPException(400, "Название лобби: минимум 2 символа")
    if not user.get("is_admin"):
        raise HTTPException(403, "MvM-лобби создаёт админ: он запускает сервер под операцию. Присоединяйся к открытому лобби.")
    op_id = (body.operation or "").strip().lower()
    group = next((g for g in MVM_OPERATIONS if g["id"] == op_id), None)
    if not group:
        raise HTTPException(400, "Неизвестная MvM-операция")
    seq = _mvm_operation_maps(group)
    if not seq:
        raise HTTPException(400, "У операции нет карт")
    maxp = max(1, min(int(body.max_players or 6), 6))
    first = seq[0]
    srv = admin_server_create(AdminServerIn(name=name, mode="mvm", map=first["map"], bots=0, max_players=maxp, privacy="public"), user)
    sid = int(srv.get("id") or 0)
    addr = srv.get("addr") or ""
    if not addr:
        raise HTTPException(400, "Не удалось определить адрес сервера")
    conn = db()
    try:
        now = time.time()
        old = conn.execute("SELECT * FROM custom_lobbies WHERE owner_id=? AND status='open'", (user["id"],)).fetchall()
        for r in old:
            _release_lobby_server(conn, r)
        if old:
            q = ",".join("?" for _ in old)
            ids = [r["id"] for r in old]
            conn.execute(f"DELETE FROM custom_lobby_members WHERE lobby_id IN ({q})", ids)
            conn.execute(f"UPDATE custom_lobbies SET status='closed' WHERE id IN ({q})", ids)
        cur = conn.execute(
            "INSERT INTO custom_lobbies(owner_id, name, mode, server_addr, operation, mission, progress, total_maps, admin_server_id, max_players, created_at, status) VALUES(?,?,?,?,?,?,?,?,?,?,?, 'open')",
            (user["id"], name, "mvm", addr, group["id"], first["id"], 0, len(seq), sid, maxp, now),
        )
        lid = cur.lastrowid
        conn.execute("INSERT INTO custom_lobby_members(lobby_id, user_id, joined_at) VALUES(?,?,?)", (lid, user["id"], now))
        conn.commit()
        row = conn.execute("SELECT * FROM custom_lobbies WHERE id=?", (lid,)).fetchone()
        return _lobby_dict(conn, row, user["id"], _lobby_server_map())
    finally:
        conn.close()


@app.post("/api/mvm/lobbies/{lobby_id}/advance")
def mvm_lobby_advance(lobby_id: int, user: dict = Depends(current_user)):
    conn = db()
    try:
        row = conn.execute("SELECT * FROM custom_lobbies WHERE id=? AND mode='mvm'", (lobby_id,)).fetchone()
        if not row:
            raise HTTPException(404, "MvM-лобби не найдено")
        if row["status"] != "open":
            raise HTTPException(400, "Лобби уже закрыто или операция завершена")
        if row["owner_id"] != user["id"]:
            raise HTTPException(403, "Переключать карты может только владелец лобби")
        group = next((g for g in MVM_OPERATIONS if g["id"] == row["operation"]), None)
        if not group:
            raise HTTPException(400, "Операция не найдена")
        seq = _mvm_operation_maps(group)
        progress = int(row["progress"] or 0)
        now = time.time()
        if progress + 1 < len(seq):
            nxt = seq[progress + 1]
            conn.execute("UPDATE custom_lobbies SET progress=?, mission=?, total_maps=? WHERE id=?", (progress + 1, nxt["id"], len(seq), lobby_id))
            conn.commit()
            sid = int(row["admin_server_id"] or 0)
            if sid > 0:
                srow = conn.execute("SELECT game_port, rcon_password FROM admin_servers WHERE id=?", (sid,)).fetchone()
                if srow:
                    _rcon_exec(int(srow["game_port"]), srow["rcon_password"], [f"changelevel {nxt['map']}"], timeout=1.0)
                    _mvm_sync_bots_async(lobby_id, nxt["map"])
            row2 = conn.execute("SELECT * FROM custom_lobbies WHERE id=?", (lobby_id,)).fetchone()
            out = _lobby_dict(conn, row2, user["id"], _lobby_server_map())
            out["advanced"] = True
            out["finished"] = False
            return out
        # final map completed -> reward every lobby member once
        members = conn.execute("SELECT u.* FROM custom_lobby_members m JOIN users u ON u.id=m.user_id WHERE m.lobby_id=? ORDER BY m.joined_at, u.id", (lobby_id,)).fetchall()
        reqs = []
        for mrow in members:
            reqs.append(_mvm_grant_reward(conn, lobby_id, dict(mrow), f"{group['title']} · {seq[-1]['map_title']} — {seq[-1]['title']}", now))
        conn.execute("UPDATE custom_lobbies SET status='completed', progress=?, total_maps=? WHERE id=?", (len(seq), len(seq), lobby_id))
        _release_lobby_server(conn, row)
        conn.commit()
        my = next((r for r in reqs if r["user"]["id"] == user["id"]), None)
        return {"finished": True, "advanced": False, "lobby_id": lobby_id, "operation": group["title"], "maps_passed": len(seq), "rewards": reqs, "my_reward": my}
    finally:
        conn.close()


def _lobby_server_map():
    mp = {}
    for s in _master_servers_raw():
        addr = _relay_addr(s.get("addr") or "")
        if addr:
            mp[addr] = s
    return mp


def _lobby_members(conn, lobby_id: int):
    rows = conn.execute(
        """SELECT u.* FROM custom_lobby_members m JOIN users u ON u.id=m.user_id
           WHERE m.lobby_id=? ORDER BY m.joined_at, u.id""",
        (lobby_id,),
    ).fetchall()
    return [public_user(r) for r in rows]


def _lobby_dict(conn, row, viewer_id: int, smap: dict):
    owner = get_user(conn, row["owner_id"])
    members = _lobby_members(conn, row["id"])
    sm = smap.get(row["server_addr"], {})
    server = {
        "addr": row["server_addr"], "title": sm.get("title") or "",
        "name": sm.get("name") or "", "map": sm.get("map") or "",
        "players": sm.get("players", 0), "max_players": sm.get("max_players", 0),
        "online": bool(sm.get("online", False)),
    }
    _bots = []
    try:
        for b in conn.execute("SELECT * FROM mvm_lobby_bots WHERE lobby_id=? ORDER BY id", (row["id"],)).fetchall():
            _bots.append({"id": b["id"], "class": b["class"], "class_label": MVM_CLASSES.get(b["class"], b["class"]), "name": b["name"]})
    except Exception:
        pass
    _grp = next((g for g in MVM_OPERATIONS if g["id"] == (row["operation"] if "operation" in row.keys() else "")), None)
    _seq = _mvm_operation_maps(_grp) if _grp else []
    _prog = int(row["progress"] or 0) if "progress" in row.keys() else 0
    _cur = _seq[_prog] if _seq and 0 <= _prog < len(_seq) else None
    return {
        "id": row["id"], "name": row["name"], "mode": row["mode"],
        "map_sequence": [{"map": m["map"], "map_title": m["map_title"], "mission": m["id"], "mission_title": m["title"], "done": i < _prog} for i, m in enumerate(_seq)],
        "current_map": _cur["map"] if _cur else "",
        "current_map_title": _cur["map_title"] if _cur else "",
        "current_mission_title": _cur["title"] if _cur else "",
        "bots": _bots, "bots_count": len(_bots),
        "total_used": len(members) + len(_bots),
        "classes": [{"id": k, "label": v} for k, v in MVM_CLASSES.items()],
        "mode_label": LOBBY_MODES.get(row["mode"], row["mode"]),
        "operation": (row["operation"] if "operation" in row.keys() else ""),
        "mission": (row["mission"] if "mission" in row.keys() else ""),
        "operation_label": ((_mvm_find(row["operation"] if "operation" in row.keys() else "", row["mission"] if "mission" in row.keys() else "")[0] or {}).get("title", "")),
        "mission_label": ((_mvm_find(row["operation"] if "operation" in row.keys() else "", row["mission"] if "mission" in row.keys() else "")[1] or {}).get("title", "")),
        "progress": int(row["progress"] or 0) if "progress" in row.keys() else 0,
        "total_maps": int(row["total_maps"] or 0) if "total_maps" in row.keys() else 0,
        "can_advance": bool(row["owner_id"] == viewer_id and row["mode"] == "mvm" and row["status"] == "open"),
        "server_addr": row["server_addr"], "server": server,
        "max_players": row["max_players"], "created_at": row["created_at"],
        "owner": public_user(owner) if owner else None, "members": members,
        "member_count": len(members), "is_member": any(m["id"] == viewer_id for m in members),
        "is_owner": row["owner_id"] == viewer_id, "status": row["status"],
    }


@app.get("/api/activity")
def activity(user: dict = Depends(current_user)):
    conn = db()
    try:
        out = []
        for r in conn.execute(
            """SELECT d.dropped_at AS ts, 'drop' AS event, u.username, u.display_name, it.key AS item_key,
                      it.name, it.rarity, it.icon
               FROM drops d JOIN items it ON it.key=d.item_key JOIN users u ON u.id=d.user_id
               ORDER BY d.dropped_at DESC LIMIT 15"""):
            d = dict(r); d["kind"] = "drop"; d.pop("event", None); d["image"] = img_for(d["item_key"]); out.append(d)
        for r in conn.execute(
            """SELECT t.resolved_at AS ts, 'trade' AS kind, uf.username AS username, uf.display_name AS display_name,
                      ut.username AS partner, COUNT(ti.id) AS items_count
               FROM trades t JOIN users uf ON uf.id=t.from_user JOIN users ut ON ut.id=t.to_user
               LEFT JOIN trade_items ti ON ti.trade_id=t.id
               WHERE t.status='accepted' GROUP BY t.id ORDER BY t.resolved_at DESC LIMIT 10"""):
            out.append(dict(r))
        for r in conn.execute(
            """SELECT l.sold_at AS ts, 'market' AS event, u.username AS username, u.display_name AS display_name,
                      it.key AS item_key, it.name, it.rarity, it.icon, l.price
               FROM listings l JOIN users u ON u.id=l.buyer_id JOIN items it ON it.key=l.item_key
               WHERE l.status='sold' ORDER BY l.sold_at DESC LIMIT 10"""):
            d = dict(r); d["kind"] = "market"; d.pop("event", None); d["image"] = img_for(d["item_key"]); out.append(d)
        out.sort(key=lambda x: x.get("ts") or 0, reverse=True)
        return out[:25]
    finally:
        conn.close()


# ---------------------------------------------------------------------------
# admin servers (on-demand TF2 servers) + invitations
# ---------------------------------------------------------------------------

ADMIN_SRV_ROOT = os.environ.get("MANNCO_TF2_ROOT", "/opt/tf2srv")
ADMIN_SRV_CFG_DIR = os.path.join(ADMIN_SRV_ROOT, "tf", "cfg")
ADMIN_SRV_MAP_DIR = os.path.join(ADMIN_SRV_ROOT, "tf", "maps")
ADMIN_SRV_LOG_DIR = os.environ.get("MANNCO_ADMIN_SRV_LOG_DIR", "/opt/tf2srv/mcl_srv/logs")
MASTER_CONFIG_PATH = os.environ.get("MANNCO_MASTER_CONFIG", "/opt/tf2-steam/config.json")
ADMIN_SRV_HOST = os.environ.get("MANNCO_PUBLIC_HOST", "178.20.46.39")
ADMIN_SRV_PORT_MIN = 27040
ADMIN_SRV_PORT_MAX = 27090
ADMIN_SRV_MAX_TOTAL = int(os.environ.get("MANNCO_ADMIN_SRV_MAX", "3"))
ADMIN_SRV_MAX_PER_OWNER = int(os.environ.get("MANNCO_ADMIN_SRV_MAX_OWNER", "2"))
ADMIN_SRV_MODES = {
    "pub": {"label": "Паблик", "default_map": "cp_process_final", "default_players": 24, "min_players": 2, "max_players": 24, "bots": True},
    "comp": {"label": "6v6", "default_map": "cp_process_final", "default_players": 12, "min_players": 2, "max_players": 24, "bots": True},
    "mvm": {"label": "MvM", "default_map": "mvm_mannworks", "default_players": 6, "min_players": 1, "max_players": 6, "bots": False},
}
_ADMIN_SRV_LOCK = threading.Lock()
_ADMIN_SRV_PREFIXES = ("cp_", "pl_", "plr_", "ctf_", "koth_", "arena_", "sd_", "rd_", "tc_")


class AdminServerIn(BaseModel):
    name: str
    mode: str = "pub"
    map: str = ""
    bots: int = 0
    max_players: Optional[int] = None
    privacy: str = "public"
    invite_usernames: List[str] = []


class ServerInvitesIn(BaseModel):
    usernames: List[str] = []


class ServerPrivacyIn(BaseModel):
    privacy: str


def _srv_unit(sid: int) -> str:
    return f"mcl-srv-{int(sid)}"


def _srv_udp_free(port: int) -> bool:
    s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    try:
        s.bind(("0.0.0.0", port))
        return True
    except OSError:
        return False
    finally:
        s.close()


def _srv_maps_all():
    try:
        names = sorted(os.path.splitext(f)[0] for f in os.listdir(ADMIN_SRV_MAP_DIR) if f.endswith(".bsp"))
    except OSError:
        names = []
    mvm = [n for n in names if n.startswith("mvm_")]
    normal = [n for n in names if not n.startswith("mvm_") and n.startswith(_ADMIN_SRV_PREFIXES)]
    with_nav = {n for n in names if os.path.isfile(os.path.join(ADMIN_SRV_MAP_DIR, n + ".nav"))}
    bot_maps = [n for n in normal if n in with_nav]
    return {"pub": normal, "comp": normal, "mvm": mvm, "with_nav": sorted(with_nav), "bot_maps": bot_maps}


def _srv_options():
    maps = _srv_maps_all()
    modes = []
    for mid, m in ADMIN_SRV_MODES.items():
        avail = maps[mid]
        dmap = m["default_map"] if m["default_map"] in avail else (avail[0] if avail else "")
        modes.append({
            "id": mid, "label": m["label"], "default_map": dmap,
            "default_players": m["default_players"], "min_players": m["min_players"],
            "max_players": m["max_players"], "bots": m["bots"],
        })
    return {"modes": modes, "maps": {k: maps[k] for k in ADMIN_SRV_MODES}, "bot_maps": maps["bot_maps"]}


def _a2s_info(host: str, port: int, timeout: float = 0.5):
    payload = b"\xff\xff\xff\xffTSource Engine Query\x00"
    try:
        s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
        s.settimeout(timeout)
        try:
            s.sendto(payload, (host, port))
            data, _ = s.recvfrom(4096)
            if len(data) >= 9 and data[:5] == b"\xff\xff\xff\xffA":
                s.sendto(payload + data[5:9], (host, port))
                data, _ = s.recvfrom(4096)
        finally:
            s.close()
    except OSError:
        return None
    if len(data) < 6 or data[:5] != b"\xff\xff\xff\xffI":
        return None
    p = data[4:]
    try:
        i = 2

        def rs():
            nonlocal i
            j = p.index(b"\x00", i)
            r = p[i:j].decode("utf-8", "replace")
            i = j + 1
            return r

        info = {"protocol": p[5], "name": rs(), "map": rs(), "folder": rs(), "game": rs()}
        i += 2
        info["players"] = p[i]
        info["max_players"] = p[i + 1]
        info["bots"] = p[i + 2]
        i += 3
        info["server_type"] = chr(p[i])
        info["os"] = chr(p[i + 1])
        info["password"] = bool(p[i + 2])
        return info
    except Exception:
        return None


def _srv_unit_active(sid: int) -> bool:
    try:
        r = subprocess.run(["systemctl", "is-active", _srv_unit(sid)], capture_output=True, text=True, timeout=5)
        return r.stdout.strip() in ("active", "activating", "reloading")
    except Exception:
        return False


def _srv_log_tail(sid: int, n: int = 5) -> str:
    path = os.path.join(ADMIN_SRV_LOG_DIR, f"srv_{sid}.log")
    try:
        with open(path, "rb") as f:
            f.seek(0, 2)
            size = f.tell()
            f.seek(max(0, size - 3000))
            txt = f.read().decode("utf-8", "replace")
        lines = [l.strip() for l in txt.splitlines() if l.strip()]
        return " | ".join(lines[-n:])[:400]
    except OSError:
        return ""


def _srv_refresh(conn, row):
    d = dict(row)
    st = d.get("status") or "stopped"
    d["live"] = None
    if st not in ("starting", "running"):
        return d
    info = _a2s_info(ADMIN_SRV_HOST, int(d["game_port"]), 0.5) or _a2s_info("127.0.0.1", int(d["game_port"]), 0.3)
    active = _srv_unit_active(d["id"])
    if info:
        if st != "running":
            conn.execute("UPDATE admin_servers SET status='running', error='' WHERE id=?", (d["id"],))
            conn.commit()
            d["status"] = "running"
            d["error"] = ""
        d["live"] = info
    elif active or (time.time() - float(d.get("started_at") or 0) < 10):
        d["live"] = None
    else:
        err = _srv_log_tail(d["id"]) or "Процесс сервера не запущен"
        conn.execute("UPDATE admin_servers SET status='error', error=? WHERE id=?", (err, d["id"]))
        conn.commit()
        d["status"] = "error"
        d["error"] = err
        d["live"] = None
    return d


def _srv_public_info(d):
    info = d.get("live") or {}
    return {
        "id": d["id"], "name": d["name"], "mode": d["mode"],
        "mode_label": ADMIN_SRV_MODES.get(d["mode"], {}).get("label", d["mode"]),
        "map": info.get("map") or d["map"],
        "configured_map": d["map"],
        "bots": int(d["bots"] or 0), "max_players": d["max_players"],
        "privacy": d["privacy"], "status": d["status"], "error": d.get("error") or "",
        "online": bool(info), "players": info.get("players", 0),
        "max_online": info.get("max_players", d["max_players"]),
        "bots_online": info.get("bots", 0), "live_name": info.get("name", ""),
        "addr": f"{ADMIN_SRV_HOST}:{d['relay_port']}",
        "game_addr": f"{ADMIN_SRV_HOST}:{d['game_port']}",
        "connect": f"connect {ADMIN_SRV_HOST}:{d['relay_port']}",
        "port": d["relay_port"],
        "owner_id": d["owner_id"], "created_at": d["created_at"], "started_at": d["started_at"],
    }


def _srv_dict(conn, row, viewer_id: int):
    d = _srv_refresh(conn, row)
    out = _srv_public_info(d)
    owner = get_user(conn, d["owner_id"])
    out["owner"] = public_user(owner) if owner else None
    out["is_owner"] = d["owner_id"] == viewer_id
    invs = []
    for ir in conn.execute("SELECT * FROM server_invites WHERE server_id=? ORDER BY created_at", (d["id"],)).fetchall():
        u = get_user(conn, ir["invitee_id"])
        if not u:
            continue
        invs.append({
            "id": ir["id"], "user": public_user(u), "status": ir["status"],
            "created_at": ir["created_at"], "responded_at": ir["responded_at"],
        })
    out["invites"] = invs
    return out


def _srv_addr_is_admin(addr: str) -> bool:
    m = re.match(r"^.*:(\d+)$", addr or "")
    if not m:
        return False
    return ADMIN_SRV_PORT_MIN <= int(m.group(1)) < ADMIN_SRV_PORT_MAX


def _srv_master_sync():
    """Rewrites admin-server entries in the master config (public active servers only)."""
    lf = None
    try:
        os.makedirs(os.path.dirname(MASTER_CONFIG_PATH), exist_ok=True)
        lf = open(MASTER_CONFIG_PATH + ".lock", "w")
        fcntl.flock(lf, fcntl.LOCK_EX)
        try:
            with open(MASTER_CONFIG_PATH, "r", encoding="utf-8") as f:
                cfg = json.load(f)
        except Exception:
            cfg = {"servers": []}
        servers = [s for s in (cfg.get("servers") or []) if not _srv_addr_is_admin(s.get("addr", ""))]
        conn = db()
        try:
            q = """SELECT s.*, u.display_name AS owner_name, u.username AS owner_username
                   FROM admin_servers s LEFT JOIN users u ON u.id=s.owner_id"""
            for r in conn.execute(q).fetchall():
                if r["status"] in ("starting", "running") and r["privacy"] == "public":
                    mode_label = ADMIN_SRV_MODES.get(r["mode"], {}).get("label", r["mode"])
                    note = f"Сервер админа {r['owner_name'] or r['owner_username'] or '?'} · {mode_label} · {r['map']}"
                    if r["mode"] != "mvm" and int(r["bots"] or 0) > 0:
                        note += f" · {int(r['bots'])} ботов"
                    servers.append({
                        "addr": f"{ADMIN_SRV_HOST}:{r['game_port']}",
                        "title": f"MannCo Legacy · {r['name']}",
                        "note": note[:120],
                    })
        finally:
            conn.close()
        cfg["servers"] = servers
        tmp = MASTER_CONFIG_PATH + ".tmp"
        with open(tmp, "w", encoding="utf-8") as f:
            json.dump(cfg, f, ensure_ascii=False, indent=2)
        os.replace(tmp, MASTER_CONFIG_PATH)
    except Exception as e:
        print("master sync error:", e, flush=True)
    finally:
        if lf:
            try:
                fcntl.flock(lf, fcntl.LOCK_UN)
                lf.close()
            except Exception:
                pass


def _srv_write_cfg(row):
    sid = int(row["id"])
    safe = re.sub(r'["\r\n;]', "", str(row["name"])).strip()[:44]
    rcon_pw = re.sub(r"[^A-Za-z0-9]", "", str(row.get("rcon_password") or "")) or secrets.token_hex(8)
    mode = row["mode"]
    bots = 0 if mode == "mvm" else max(0, min(23, int(row["bots"] or 0)))
    if mode == "mvm":
        # Keep MvM config identical to the proven fixed MvM servers; extra generic
        # comp/pub convars (mapcyclefile, mp_winlimit, sv_alltalk, etc.) make the
        # 2015 MvM server exit during startup.
        lines = [
            f"// MannCo Legacy — MvM сервер админа #{sid}",
            f'hostname "MannCo Legacy · {safe}"',
            "sv_pure 0",
            "sv_lan 0",
            'sv_password ""',
            "sv_voiceenable 1",
            "sv_cheats 0",
            f'rcon_password "{rcon_pw}"',
            "",
            "mp_timelimit 0",
            "tf_mvm_min_players_to_start 2",
            "tf_mvm_respec_enabled 1",
            "tf_mvm_respec_limit 0",
            "tf_mvm_buybacks_method 0",
            "tf_mvm_buybacks_per_wave 3",
            "tf_mvm_skill 1",
            "",
            "log on",
            "sv_logbans 1",
            "sv_logecho 1",
            "sv_logfile 1",
            "sv_log_onefile 0",
        ]
        cfg_path = os.path.join(ADMIN_SRV_CFG_DIR, f"mcl_srv_{sid}.cfg")
        try:
            os.chmod(ADMIN_SRV_CFG_DIR, 0o755)
        except OSError:
            pass
        with open(cfg_path, "w", encoding="utf-8") as f:
            f.write("\n".join(lines) + "\n")
        os.chmod(cfg_path, 0o644)
        return cfg_path
    lines = [
        f"// MannCo Legacy — сервер админа #{sid}",
        f'hostname "MannCo Legacy · {safe}"',
        "sv_pure 0",
        "sv_lan 0",
        'sv_password ""',
        "sv_allowdownload 1",
        "sv_allowupload 0",
        "sv_voiceenable 1",
        "sv_alltalk 0",
        "sv_cheats 0",
        f'rcon_password "{rcon_pw}"',
        f'mapcyclefile "mcl_srv_{sid}_mapcycle.txt"',
        "log on",
        "sv_logbans 1",
        "sv_logfile 1",
        "sv_log_onefile 0",
    ]
    if mode == "comp":
        lines += [
            "mp_tournament 1", "mp_tournament_restart 0", "mp_winlimit 5", "mp_timelimit 30", "mp_maxrounds 0",
            "mp_autoteambalance 0", "mp_teams_unbalance_limit 0",
            "mp_tournament_readymode 1", "mp_tournament_readymode_min 1",
            "mp_tournament_readymode_team_size 1", "mp_tournament_readymode_countdown 5",
            "tf_damage_disablespread 1", "tf_weapon_criticals 1", "tf_weapon_criticals_melee 1",
        ]
    else:
        lines += [
            "mp_timelimit 30", "mp_winlimit 0", "mp_maxrounds 0",
            "mp_autoteambalance 0", "mp_teams_unbalance_limit 0",
            "tf_damage_disablespread 1", "tf_weapon_criticals 1", "tf_weapon_criticals_melee 1",
        ]
    if mode != "mvm":
        # MvM uses its own population manager; tf_bot_* lines break MvM map startup on 2015 build.
        lines += [
            f"tf_bot_quota {bots}",
            "tf_bot_quota_mode normal",
            "tf_bot_join_after_player 0",
            "tf_bot_auto_vacate 0",
            "tf_bot_difficulty 2",
        ]
    cfg_path = os.path.join(ADMIN_SRV_CFG_DIR, f"mcl_srv_{sid}.cfg")
    cyc_path = os.path.join(ADMIN_SRV_CFG_DIR, f"mcl_srv_{sid}_mapcycle.txt")
    try:
        os.chmod(ADMIN_SRV_CFG_DIR, 0o755)
    except OSError:
        pass
    with open(cfg_path, "w", encoding="utf-8") as f:
        f.write("\n".join(lines) + "\n")
    os.chmod(cfg_path, 0o644)
    with open(cyc_path, "w", encoding="utf-8") as f:
        f.write(str(row["map"]) + "\n")
    os.chmod(cyc_path, 0o644)
    return cfg_path


def _srv_start_process(d):
    try:
        os.makedirs(ADMIN_SRV_LOG_DIR, exist_ok=True)
    except OSError:
        pass
    log_path = os.path.join(ADMIN_SRV_LOG_DIR, f"srv_{d['id']}.log")
    try:
        with open(log_path, "w"):
            pass
        os.chmod(log_path, 0o644)
    except OSError:
        pass
    cmd = [
        "systemd-run", f"--unit={_srv_unit(d['id'])}", "--collect", "--quiet",
        "--property=User=tf2srv", "--property=Group=tf2srv",
        f"--property=WorkingDirectory={ADMIN_SRV_ROOT}",
        "--property=LimitNOFILE=65536", "--property=TimeoutStopSec=10",
        f"--property=StandardOutput=append:{log_path}",
        f"--property=StandardError=append:{log_path}",
        "--property=Environment=HOME=/opt/tf2srv",
        os.path.join(ADMIN_SRV_ROOT, "srcds_run"),
        "-game", "tf", "-console", "-insecure", "-usercon",
        "-port", str(d["game_port"]), "+maxplayers", ("32" if d.get("mode") == "mvm" else str(d["max_players"])),
        "+exec", f"mcl_srv_{d['id']}.cfg", "+map", d["map"], "+log", "on",
    ]
    try:
        r = subprocess.run(cmd, capture_output=True, text=True, timeout=40)
    except Exception as e:
        return False, str(e)
    out = ((r.stderr or "") + " " + (r.stdout or "")).strip()
    return r.returncode == 0, out[:400]


def _srv_stop_process(d):
    unit = _srv_unit(d["id"])
    try:
        subprocess.run(["systemctl", "stop", unit], capture_output=True, text=True, timeout=30)
    except Exception:
        pass
    try:
        subprocess.run(["systemctl", "reset-failed", unit], capture_output=True, text=True, timeout=10)
    except Exception:
        pass


def _srv_active_rows(conn):
    rows = conn.execute("SELECT * FROM admin_servers WHERE status IN ('starting','running')").fetchall()
    return [_srv_refresh(conn, r) for r in rows]


def _srv_wait_ready(sid: int):
    deadline = time.time() + 70
    while time.time() < deadline:
        time.sleep(2.0)
        conn = db()
        try:
            row = conn.execute("SELECT * FROM admin_servers WHERE id=?", (sid,)).fetchone()
            if not row or row["status"] not in ("starting", "running"):
                return
            d = _srv_refresh(conn, row)
            if d["status"] in ("running", "error"):
                _srv_master_sync()
                return
        except Exception:
            pass
        finally:
            conn.close()


def _srv_cleanup_files(sid: int):
    for f in (os.path.join(ADMIN_SRV_CFG_DIR, f"mcl_srv_{sid}.cfg"),
              os.path.join(ADMIN_SRV_CFG_DIR, f"mcl_srv_{sid}_mapcycle.txt"),
              os.path.join(ADMIN_SRV_LOG_DIR, f"srv_{sid}.log")):
        try:
            os.remove(f)
        except OSError:
            pass


@app.get("/api/admin/servers")
def admin_servers(admin: dict = Depends(current_admin)):
    conn = db()
    try:
        rows = conn.execute("SELECT * FROM admin_servers ORDER BY id DESC LIMIT 60").fetchall()
        out = [_srv_dict(conn, r, admin["id"]) for r in rows]
        active = [r for r in out if r["status"] in ("starting", "running")]
        return {
            "servers": out,
            "options": _srv_options(),
            "limits": {"max_total": ADMIN_SRV_MAX_TOTAL, "max_per_owner": ADMIN_SRV_MAX_PER_OWNER, "active": len(active)},
        }
    finally:
        conn.close()


@app.post("/api/admin/servers")
def admin_server_create(body: AdminServerIn, admin: dict = Depends(current_admin)):
    name = re.sub(r'[\x00-\x1f"]', "", (body.name or "")).strip()[:40]
    if len(name) < 2:
        raise HTTPException(400, "Название сервера: минимум 2 символа")
    mode = (body.mode or "pub").strip().lower()
    if mode not in ADMIN_SRV_MODES:
        raise HTTPException(400, "Неизвестный режим")
    mconf = ADMIN_SRV_MODES[mode]
    maps = _srv_maps_all()
    mp = (body.map or "").strip().lower()
    if not mp:
        mp = mconf["default_map"] if mconf["default_map"] in maps[mode] else (maps[mode][0] if maps[mode] else "")
    if mp not in maps[mode]:
        raise HTTPException(400, "Эта карта не подходит для выбранного режима")
    maxp = body.max_players if body.max_players is not None else mconf["default_players"]
    try:
        maxp = int(maxp)
    except Exception:
        raise HTTPException(400, "Неверный лимит игроков")
    if maxp < mconf["min_players"] or maxp > mconf["max_players"]:
        raise HTTPException(400, f"Лимит игроков для режима «{mconf['label']}»: от {mconf['min_players']} до {mconf['max_players']}")
    bots = int(body.bots or 0)
    if mode == "mvm":
        bots = 0
    else:
        if bots < 0:
            bots = 0
        if bots > 23:
            raise HTTPException(400, "Ботов максимум 23")
        if bots >= maxp:
            raise HTTPException(400, "Ботов должно быть меньше лимита игроков")
        if bots > 0 and mp not in maps["bot_maps"]:
            raise HTTPException(400, "Для ботов нужна карта с навигацией: " + ", ".join(maps["bot_maps"][:8]))
    privacy = (body.privacy or "public").strip().lower()
    if privacy not in ("public", "invite"):
        raise HTTPException(400, "Неверный тип доступа")
    invite_ids = []
    conn = db()
    try:
        for un in (body.invite_usernames or []):
            un = (un or "").strip().lstrip("@")
            if not un:
                continue
            u = get_user_by_username(conn, un)
            if not u:
                raise HTTPException(400, f"Игрок @{un} не найден")
            if u["id"] != admin["id"] and u["id"] not in invite_ids:
                invite_ids.append(u["id"])
    finally:
        conn.close()
    with _ADMIN_SRV_LOCK:
        conn = db()
        try:
            active = _srv_active_rows(conn)
            if len(active) >= ADMIN_SRV_MAX_TOTAL:
                raise HTTPException(400, f"Уже запущено максимум серверов ({ADMIN_SRV_MAX_TOTAL}). Останови другой сервер.")
            if sum(1 for r in active if r["owner_id"] == admin["id"]) >= ADMIN_SRV_MAX_PER_OWNER:
                raise HTTPException(400, f"Одновременно можно запускать не больше {ADMIN_SRV_MAX_PER_OWNER} серверов на админа")
            used = {int(r["game_port"]) for r in active}
            port = None
            for p in range(ADMIN_SRV_PORT_MIN, ADMIN_SRV_PORT_MAX):
                if p in used:
                    continue
                if _srv_udp_free(p):
                    port = p
                    break
            if port is None:
                raise HTTPException(400, "Нет свободных портов для сервера")
            now = time.time()
            cur = conn.execute(
                "INSERT INTO admin_servers(owner_id,name,mode,map,bots,max_players,privacy,game_port,relay_port,rcon_password,status,created_at,started_at) VALUES(?,?,?,?,?,?,?,?,?,?,?,?,?)",
                (admin["id"], name, mode, mp, bots, maxp, privacy, port, port + 100, secrets.token_hex(12), "starting", now, now),
            )
            sid = cur.lastrowid
            for iid in invite_ids:
                conn.execute(
                    "INSERT OR REPLACE INTO server_invites(server_id, inviter_id, invitee_id, status, created_at, responded_at) VALUES(?,?,?,?,?,0)",
                    (sid, admin["id"], iid, "pending", now),
                )
            conn.commit()
            d = dict(conn.execute("SELECT * FROM admin_servers WHERE id=?", (sid,)).fetchone())
            _srv_write_cfg(d)
            ok, err = _srv_start_process(d)
            if not ok:
                conn.execute("UPDATE admin_servers SET status='error', error=? WHERE id=?", ((err or "systemd-run failed")[:400], sid))
                conn.commit()
            _srv_master_sync()
            out = _srv_dict(conn, conn.execute("SELECT * FROM admin_servers WHERE id=?", (sid,)).fetchone(), admin["id"])
            if ok:
                threading.Thread(target=_srv_wait_ready, args=(sid,), daemon=True).start()
            return out
        finally:
            conn.close()


@app.post("/api/admin/servers/{sid}/stop")
def admin_server_stop(sid: int, admin: dict = Depends(current_admin)):
    with _ADMIN_SRV_LOCK:
        conn = db()
        try:
            row = conn.execute("SELECT * FROM admin_servers WHERE id=?", (sid,)).fetchone()
            if not row:
                raise HTTPException(404, "Сервер не найден")
            _srv_stop_process(dict(row))
            conn.execute("UPDATE admin_servers SET status='stopped', error='', stopped_at=? WHERE id=?", (time.time(), sid))
            conn.commit()
            _srv_master_sync()
            return _srv_dict(conn, conn.execute("SELECT * FROM admin_servers WHERE id=?", (sid,)).fetchone(), admin["id"])
        finally:
            conn.close()


@app.post("/api/admin/servers/{sid}/start")
def admin_server_start(sid: int, admin: dict = Depends(current_admin)):
    with _ADMIN_SRV_LOCK:
        conn = db()
        try:
            row = conn.execute("SELECT * FROM admin_servers WHERE id=?", (sid,)).fetchone()
            if not row:
                raise HTTPException(404, "Сервер не найден")
            d0 = _srv_refresh(conn, row)
            if d0["status"] in ("starting", "running"):
                return _srv_dict(conn, conn.execute("SELECT * FROM admin_servers WHERE id=?", (sid,)).fetchone(), admin["id"])
            active = _srv_active_rows(conn)
            if len(active) >= ADMIN_SRV_MAX_TOTAL:
                raise HTTPException(400, f"Уже запущено максимум серверов ({ADMIN_SRV_MAX_TOTAL}). Останови другой сервер.")
            if sum(1 for r in active if r["owner_id"] == row["owner_id"]) >= ADMIN_SRV_MAX_PER_OWNER:
                raise HTTPException(400, f"Одновременно можно запускать не больше {ADMIN_SRV_MAX_PER_OWNER} серверов на админа")
            used = {int(r["game_port"]) for r in active}
            port = int(row["game_port"])
            if port in used or not _srv_udp_free(port):
                port = None
                for p in range(ADMIN_SRV_PORT_MIN, ADMIN_SRV_PORT_MAX):
                    if p in used:
                        continue
                    if _srv_udp_free(p):
                        port = p
                        break
                if port is None:
                    raise HTTPException(400, "Нет свободных портов для сервера")
            now = time.time()
            conn.execute(
                "UPDATE admin_servers SET game_port=?, relay_port=?, status='starting', error='', started_at=?, stopped_at=0 WHERE id=?",
                (port, port + 100, now, sid),
            )
            conn.commit()
            d = dict(conn.execute("SELECT * FROM admin_servers WHERE id=?", (sid,)).fetchone())
            _srv_write_cfg(d)
            ok, err = _srv_start_process(d)
            if not ok:
                conn.execute("UPDATE admin_servers SET status='error', error=? WHERE id=?", ((err or "systemd-run failed")[:400], sid))
                conn.commit()
            _srv_master_sync()
            out = _srv_dict(conn, conn.execute("SELECT * FROM admin_servers WHERE id=?", (sid,)).fetchone(), admin["id"])
            if ok:
                threading.Thread(target=_srv_wait_ready, args=(sid,), daemon=True).start()
            return out
        finally:
            conn.close()


@app.delete("/api/admin/servers/{sid}")
def admin_server_delete(sid: int, admin: dict = Depends(current_admin)):
    with _ADMIN_SRV_LOCK:
        conn = db()
        try:
            row = conn.execute("SELECT * FROM admin_servers WHERE id=?", (sid,)).fetchone()
            if not row:
                raise HTTPException(404, "Сервер не найден")
            _srv_stop_process(dict(row))
            conn.execute("DELETE FROM server_invites WHERE server_id=?", (sid,))
            conn.execute("DELETE FROM admin_servers WHERE id=?", (sid,))
            conn.commit()
            _srv_cleanup_files(sid)
            _srv_master_sync()
            return {"ok": True}
        finally:
            conn.close()


@app.post("/api/admin/servers/{sid}/privacy")
def admin_server_privacy(sid: int, body: ServerPrivacyIn, admin: dict = Depends(current_admin)):
    privacy = (body.privacy or "").strip().lower()
    if privacy not in ("public", "invite"):
        raise HTTPException(400, "Неверный тип доступа")
    with _ADMIN_SRV_LOCK:
        conn = db()
        try:
            row = conn.execute("SELECT * FROM admin_servers WHERE id=?", (sid,)).fetchone()
            if not row:
                raise HTTPException(404, "Сервер не найден")
            conn.execute("UPDATE admin_servers SET privacy=? WHERE id=?", (privacy, sid))
            conn.commit()
            _srv_master_sync()
            return _srv_dict(conn, conn.execute("SELECT * FROM admin_servers WHERE id=?", (sid,)).fetchone(), admin["id"])
        finally:
            conn.close()


@app.post("/api/admin/servers/{sid}/invites")
def admin_server_invites(sid: int, body: ServerInvitesIn, admin: dict = Depends(current_admin)):
    names = []
    for raw in (body.usernames or []):
        for part in re.split(r"[,\s;]+", raw or ""):
            part = part.strip().lstrip("@")
            if part and part.lower() not in [x.lower() for x in names]:
                names.append(part)
    if not names:
        raise HTTPException(400, "Укажи логин игрока (через запятую)")
    conn = db()
    try:
        row = conn.execute("SELECT * FROM admin_servers WHERE id=?", (sid,)).fetchone()
        if not row:
            raise HTTPException(404, "Сервер не найден")
        now = time.time()
        added = 0
        errors = []
        for un in names:
            u = get_user_by_username(conn, un)
            if not u:
                errors.append(f"@{un} не найден")
                continue
            if u["id"] == row["owner_id"]:
                errors.append(f"@{un} — владелец сервера")
                continue
            ex = conn.execute("SELECT * FROM server_invites WHERE server_id=? AND invitee_id=?", (sid, u["id"])).fetchone()
            if ex:
                if ex["status"] == "accepted":
                    errors.append(f"@{un} уже принял приглашение")
                    continue
                conn.execute("UPDATE server_invites SET status='pending', inviter_id=?, created_at=?, responded_at=0 WHERE id=?", (admin["id"], now, ex["id"]))
            else:
                conn.execute("INSERT INTO server_invites(server_id, inviter_id, invitee_id, status, created_at) VALUES(?,?,?,?,?)", (sid, admin["id"], u["id"], "pending", now))
            added += 1
        conn.commit()
        if not added and errors:
            raise HTTPException(400, "; ".join(errors))
        out = _srv_dict(conn, conn.execute("SELECT * FROM admin_servers WHERE id=?", (sid,)).fetchone(), admin["id"])
        out["invite_message"] = f"Приглашено: {added}" + (("; " + "; ".join(errors)) if errors else "")
        return out
    finally:
        conn.close()


@app.delete("/api/admin/servers/{sid}/invites/{inv_id}")
def admin_server_invite_revoke(sid: int, inv_id: int, admin: dict = Depends(current_admin)):
    conn = db()
    try:
        row = conn.execute("SELECT * FROM admin_servers WHERE id=?", (sid,)).fetchone()
        if not row:
            raise HTTPException(404, "Сервер не найден")
        cur = conn.execute("DELETE FROM server_invites WHERE id=? AND server_id=?", (inv_id, sid))
        conn.commit()
        if cur.rowcount == 0:
            raise HTTPException(404, "Приглашение не найдено")
        return _srv_dict(conn, conn.execute("SELECT * FROM admin_servers WHERE id=?", (sid,)).fetchone(), admin["id"])
    finally:
        conn.close()


def _srv_invite_dict(conn, inv, server_row):
    d = _srv_refresh(conn, server_row)
    pub = _srv_public_info(d)
    pub["is_owner"] = d["owner_id"] == inv["invitee_id"]
    owner = get_user(conn, d["owner_id"])
    pub["owner"] = public_user(owner) if owner else None
    inviter = get_user(conn, inv["inviter_id"])
    pub["inviter"] = public_user(inviter) if inviter else None
    pub["invite_id"] = inv["id"]
    pub["invite_status"] = inv["status"]
    pub["invited_at"] = inv["created_at"]
    return pub


@app.get("/api/invites")
def my_invites(user: dict = Depends(current_user)):
    conn = db()
    try:
        rows = conn.execute(
            """SELECT i.* FROM server_invites i JOIN admin_servers s ON s.id=i.server_id
               WHERE i.invitee_id=? AND i.status='pending' ORDER BY i.created_at DESC LIMIT 50""",
            (user["id"],),
        ).fetchall()
        pending = []
        for inv in rows:
            srow = conn.execute("SELECT * FROM admin_servers WHERE id=?", (inv["server_id"],)).fetchone()
            if not srow:
                continue
            pending.append(_srv_invite_dict(conn, inv, srow))
        return {"pending": pending}
    finally:
        conn.close()


@app.post("/api/invites/{inv_id}/accept")
def invite_accept(inv_id: int, user: dict = Depends(current_user)):
    conn = db()
    try:
        inv = conn.execute("SELECT * FROM server_invites WHERE id=?", (inv_id,)).fetchone()
        if not inv or inv["invitee_id"] != user["id"]:
            raise HTTPException(404, "Приглашение не найдено")
        if inv["status"] != "pending":
            raise HTTPException(400, "Приглашение уже обработано")
        srow = conn.execute("SELECT * FROM admin_servers WHERE id=?", (inv["server_id"],)).fetchone()
        if not srow:
            raise HTTPException(404, "Сервер уже удалён")
        conn.execute("UPDATE server_invites SET status='accepted', responded_at=? WHERE id=?", (time.time(), inv_id))
        conn.commit()
        return _srv_invite_dict(conn, conn.execute("SELECT * FROM server_invites WHERE id=?", (inv_id,)).fetchone(), srow)
    finally:
        conn.close()


@app.post("/api/invites/{inv_id}/decline")
def invite_decline(inv_id: int, user: dict = Depends(current_user)):
    conn = db()
    try:
        inv = conn.execute("SELECT * FROM server_invites WHERE id=?", (inv_id,)).fetchone()
        if not inv or inv["invitee_id"] != user["id"]:
            raise HTTPException(404, "Приглашение не найдено")
        if inv["status"] != "pending":
            raise HTTPException(400, "Приглашение уже обработано")
        conn.execute("UPDATE server_invites SET status='declined', responded_at=? WHERE id=?", (time.time(), inv_id))
        conn.commit()
        return {"ok": True}
    finally:
        conn.close()


@app.get("/api/my-servers")
def my_servers(user: dict = Depends(current_user)):
    conn = db()
    try:
        rows = conn.execute(
            """SELECT DISTINCT s.* FROM admin_servers s
               LEFT JOIN server_invites i ON i.server_id=s.id AND i.status='accepted'
               WHERE s.owner_id=? OR i.invitee_id=? ORDER BY s.id DESC LIMIT 50""",
            (user["id"], user["id"]),
        ).fetchall()
        out = []
        for r in rows:
            d = _srv_refresh(conn, r)
            pub = _srv_public_info(d)
            owner = get_user(conn, d["owner_id"])
            pub["owner"] = public_user(owner) if owner else None
            pub["is_owner"] = d["owner_id"] == user["id"]
            out.append(pub)
        return out
    finally:
        conn.close()


def _admin_srv_boot_sync():
    try:
        conn = db()
        try:
            for r in conn.execute("SELECT * FROM admin_servers WHERE status IN ('starting','running','error')").fetchall():
                if _srv_unit_active(r["id"]):
                    conn.execute("UPDATE admin_servers SET status='starting' WHERE id=?", (r["id"],))
                else:
                    conn.execute("UPDATE admin_servers SET status='stopped', error='' WHERE id=?", (r["id"],))
            conn.commit()
            for r in conn.execute("SELECT * FROM admin_servers WHERE status='starting'").fetchall():
                threading.Thread(target=_srv_wait_ready, args=(r["id"],), daemon=True).start()
        finally:
            conn.close()
        _srv_master_sync()
    except Exception as e:
        print("admin srv boot sync error:", e, flush=True)


# ---------------------------------------------------------------------------
# matchmaking
# ---------------------------------------------------------------------------

class MMJoinIn(BaseModel):
    mode: str


def mm_cleanup(conn, now: float):
    conn.execute("DELETE FROM mm_queue WHERE user_id IN (SELECT id FROM users WHERE last_seen_at < ?)", (now - 120,))
    conn.execute("DELETE FROM mm_lobbies WHERE created_at < ?", (now - MM_LOBBY_TTL,))
    conn.execute("DELETE FROM mm_members WHERE lobby_id NOT IN (SELECT id FROM mm_lobbies)")
    conn.execute("DELETE FROM mm_members WHERE user_id IN (SELECT id FROM users WHERE last_seen_at < ?)", (now - 180,))
    conn.execute("DELETE FROM mm_lobbies WHERE id NOT IN (SELECT DISTINCT lobby_id FROM mm_members)")


def mm_tick(conn, now: float):
    """Valve-style quick matchmaking: players wait MM_WAIT seconds, then everyone
    queued for the same mode (up to the mode capacity) is placed into one lobby."""
    mm_cleanup(conn, now)
    for mid, m in MM_MODES.items():
        rows = conn.execute(
            "SELECT user_id FROM mm_queue WHERE mode=? AND joined_at <= ? ORDER BY joined_at ASC LIMIT ?",
            (mid, now - MM_WAIT, int(m["needed"])),
        ).fetchall()
        if not rows:
            continue
        cur = conn.execute(
            "INSERT INTO mm_lobbies(mode, server_addr, created_at) VALUES(?,?,?)", (mid, m["server"], now)
        )
        lid = cur.lastrowid
        for r in rows:
            conn.execute("INSERT OR IGNORE INTO mm_members(lobby_id, user_id) VALUES(?,?)", (lid, r["user_id"]))
        conn.execute(
            "DELETE FROM mm_queue WHERE mode=? AND user_id IN (SELECT user_id FROM mm_members WHERE lobby_id=?)",
            (mid, lid),
        )


def mm_status(conn, user_id: int, now: float):
    mm_tick(conn, now)
    modes = []
    for mid, m in MM_MODES.items():
        inq = conn.execute("SELECT COUNT(*) AS c FROM mm_queue WHERE mode=?", (mid,)).fetchone()["c"]
        inl = conn.execute(
            "SELECT COUNT(DISTINCT mm.user_id) AS c FROM mm_members mm JOIN mm_lobbies l ON l.id=mm.lobby_id WHERE l.mode=?",
            (mid,),
        ).fetchone()["c"]
        modes.append({
            "id": mid, "name": m["name"], "desc": m["desc"], "needed": m["needed"], "server": m["server"],
            "in_queue": inq, "in_lobby": inl, "wait": MM_WAIT,
        })
    my = None
    q = conn.execute("SELECT mode, joined_at FROM mm_queue WHERE user_id=?", (user_id,)).fetchone()
    if q:
        pos = conn.execute(
            "SELECT COUNT(*) AS c FROM mm_queue WHERE mode=? AND joined_at <= ?", (q["mode"], q["joined_at"])
        ).fetchone()["c"]
        total = conn.execute("SELECT COUNT(*) AS c FROM mm_queue WHERE mode=?", (q["mode"],)).fetchone()["c"]
        my = {
            "state": "queued", "mode": q["mode"], "joined_at": q["joined_at"],
            "position": pos, "in_queue": total, "needed": MM_MODES[q["mode"]]["needed"],
            "wait": MM_WAIT, "ready_at": q["joined_at"] + MM_WAIT,
        }
    else:
        row = conn.execute(
            """SELECT l.id AS lobby_id, l.mode, l.server_addr, l.created_at
               FROM mm_members mm JOIN mm_lobbies l ON l.id=mm.lobby_id
               WHERE mm.user_id=? ORDER BY l.id DESC LIMIT 1""",
            (user_id,),
        ).fetchone()
        if row:
            mem = conn.execute(
                "SELECT u.* FROM mm_members mm JOIN users u ON u.id=mm.user_id WHERE mm.lobby_id=? ORDER BY u.id",
                (row["lobby_id"],),
            ).fetchall()
            my = {
                "state": "matched", "mode": row["mode"], "lobby_id": row["lobby_id"],
                "server_addr": row["server_addr"], "created_at": row["created_at"],
                "needed": MM_MODES[row["mode"]]["needed"], "members": [public_user(u) for u in mem],
            }
    return {"modes": modes, "my": my}


@app.get("/api/matchmaking")
def matchmaking_status(user: dict = Depends(current_user)):
    conn = db()
    try:
        st = mm_status(conn, user["id"], time.time())
        conn.commit()
        return st
    finally:
        conn.close()


@app.post("/api/matchmaking/join")
def matchmaking_join(body: MMJoinIn, user: dict = Depends(current_user)):
    if body.mode not in MM_MODES:
        raise HTTPException(400, "Неизвестный режим")
    conn = db()
    try:
        now = time.time()
        mm_cleanup(conn, now)
        conn.execute("DELETE FROM mm_queue WHERE user_id=?", (user["id"],))
        conn.execute("DELETE FROM mm_members WHERE user_id=?", (user["id"],))
        conn.execute("INSERT INTO mm_queue(user_id, mode, joined_at) VALUES(?,?,?)", (user["id"], body.mode, now))
        mm_tick(conn, now)
        st = mm_status(conn, user["id"], now)
        conn.commit()
        return st
    finally:
        conn.close()


@app.post("/api/matchmaking/leave")
def matchmaking_leave(user: dict = Depends(current_user)):
    conn = db()
    try:
        now = time.time()
        conn.execute("DELETE FROM mm_queue WHERE user_id=?", (user["id"],))
        conn.execute("DELETE FROM mm_members WHERE user_id=?", (user["id"],))
        st = mm_status(conn, user["id"], now)
        conn.commit()
        return st
    finally:
        conn.close()


# ---------------------------------------------------------------------------
# two-factor authentication (TOTP + recovery codes)
# ---------------------------------------------------------------------------

def _totp_new_secret() -> str:
    return base64.b32encode(secrets.token_bytes(20)).decode("ascii").rstrip("=")


def _totp_code(secret: str, counter: int) -> str:
    s = (secret or "").strip().upper().replace(" ", "")
    key = base64.b32decode(s + "=" * ((8 - len(s) % 8) % 8))
    digest = hmac.new(key, struct.pack(">Q", int(counter)), hashlib.sha1).digest()
    off = digest[-1] & 0x0F
    num = (struct.unpack(">I", digest[off:off + 4])[0] & 0x7FFFFFFF) % 1000000
    return f"{num:06d}"


def _totp_verify(secret: str, code: str) -> bool:
    c = re.sub(r"\D", "", code or "")
    if len(c) != 6 or not secret:
        return False
    step = int(time.time() // 30)
    for d in (-1, 0, 1):
        try:
            if hmac.compare_digest(_totp_code(secret, step + d), c):
                return True
        except Exception:
            return False
    return False


def _norm_recovery(code: str) -> str:
    return re.sub(r"[^0-9A-Fa-f]", "", code or "").upper()


def _new_recovery_codes(n: int = 8):
    codes, hashed = [], []
    for _ in range(n):
        raw = secrets.token_hex(4).upper()
        codes.append(raw[:4] + "-" + raw[4:])
        hashed.append(hashlib.sha256(raw.encode("utf-8")).hexdigest())
    return codes, hashed


def _use_recovery_code(conn, uid: int, code: str) -> bool:
    norm = _norm_recovery(code)
    if len(norm) != 8:
        return False
    row = conn.execute("SELECT totp_recovery FROM users WHERE id=?", (uid,)).fetchone()
    if not row:
        return False
    try:
        arr = json.loads(row["totp_recovery"] or "[]")
    except Exception:
        arr = []
    h = hashlib.sha256(norm.encode("utf-8")).hexdigest()
    if h in arr:
        arr.remove(h)
        conn.execute("UPDATE users SET totp_recovery=? WHERE id=?", (json.dumps(arr), uid))
        conn.commit()
        return True
    return False


@app.get("/api/me/2fa")
def twofa_status(user: dict = Depends(current_user)):
    conn = db()
    try:
        row = get_user(conn, user["id"])
        try:
            rec_left = len(json.loads(row["totp_recovery"] or "[]"))
        except Exception:
            rec_left = 0
        return {
            "enabled": bool(row["totp_enabled"]),
            "pending": bool(row["totp_pending"]),
            "recovery_left": rec_left,
        }
    finally:
        conn.close()


@app.post("/api/me/2fa/setup")
def twofa_setup(user: dict = Depends(current_user)):
    conn = db()
    try:
        row = get_user(conn, user["id"])
        if row["totp_enabled"]:
            raise HTTPException(400, "Двухфакторная аутентификация уже включена")
        secret = _totp_new_secret()
        conn.execute("UPDATE users SET totp_pending=? WHERE id=?", (secret, user["id"]))
        conn.commit()
        label = urllib.parse.quote(f"MannCo Legacy:{row['username']}")
        uri = f"otpauth://totp/{label}?secret={secret}&issuer=MannCo%20Legacy&algorithm=SHA1&digits=6&period=30"
        return {"secret": secret, "otpauth": uri}
    finally:
        conn.close()


@app.post("/api/me/2fa/enable")
def twofa_enable(body: TwoFaCodeIn, user: dict = Depends(current_user)):
    conn = db()
    try:
        row = get_user(conn, user["id"])
        if row["totp_enabled"]:
            raise HTTPException(400, "Двухфакторная аутентификация уже включена")
        secret = row["totp_pending"] or ""
        if not secret:
            raise HTTPException(400, "Сначала начни настройку 2FA")
        if not _totp_verify(secret, body.code):
            raise HTTPException(400, "Неверный код — проверь время на устройстве и попробуй ещё раз")
        codes, hashed = _new_recovery_codes()
        conn.execute(
            "UPDATE users SET totp_secret=?, totp_pending='', totp_enabled=1, totp_recovery=? WHERE id=?",
            (secret, json.dumps(hashed), user["id"]),
        )
        conn.commit()
        return {"ok": True, "recovery_codes": codes}
    finally:
        conn.close()


@app.post("/api/me/2fa/disable")
def twofa_disable(body: TwoFaCodeIn, user: dict = Depends(current_user)):
    conn = db()
    try:
        row = get_user(conn, user["id"])
        if not row["totp_enabled"]:
            raise HTTPException(400, "Двухфакторная аутентификация не включена")
        code = (body.code or "").strip()
        ok = _totp_verify(row["totp_secret"] or "", code) or _use_recovery_code(conn, user["id"], code)
        if not ok:
            raise HTTPException(400, "Неверный код")
        conn.execute("UPDATE users SET totp_enabled=0, totp_secret='', totp_pending='', totp_recovery='[]' WHERE id=?", (user["id"],))
        conn.commit()
        return {"ok": True}
    finally:
        conn.close()


@app.post("/api/me/2fa/recovery")
def twofa_recovery(body: TwoFaCodeIn, user: dict = Depends(current_user)):
    conn = db()
    try:
        row = get_user(conn, user["id"])
        if not row["totp_enabled"]:
            raise HTTPException(400, "Сначала включи 2FA")
        if not _totp_verify(row["totp_secret"] or "", body.code):
            raise HTTPException(400, "Неверный код")
        codes, hashed = _new_recovery_codes()
        conn.execute("UPDATE users SET totp_recovery=? WHERE id=?", (json.dumps(hashed), user["id"]))
        conn.commit()
        return {"ok": True, "recovery_codes": codes}
    finally:
        conn.close()


# ---------------------------------------------------------------------------
# forum + private chats
# ---------------------------------------------------------------------------

class ForumThreadIn(BaseModel):
    title: str
    body: str


class ForumReplyIn(BaseModel):
    body: str


class ChatMessageIn(BaseModel):
    body: str


def _clean_text(s: str, max_len: int) -> str:
    s = (s or "").replace("\r\n", "\n").replace("\r", "\n")
    s = "".join(ch for ch in s if ch == "\n" or ch == "\t" or ord(ch) >= 32)
    return s.strip()[:max_len]


def _forum_thread_dict(conn, r, viewer_id: int, viewer_admin: bool):
    u = get_user(conn, r["user_id"])
    cnt = conn.execute("SELECT COUNT(*) FROM forum_replies WHERE thread_id=?", (r["id"],)).fetchone()[0]
    last = conn.execute("SELECT MAX(created_at) FROM forum_replies WHERE thread_id=?", (r["id"],)).fetchone()[0]
    return {
        "id": r["id"], "title": r["title"], "body": r["body"],
        "created_at": r["created_at"], "updated_at": r["updated_at"],
        "replies_count": int(cnt or 0), "last_reply_at": last,
        "author": public_user(u) if u else None,
        "can_delete": bool(viewer_admin or viewer_id == r["user_id"]),
    }


def _forum_reply_dict(conn, r, viewer_id: int, viewer_admin: bool):
    u = get_user(conn, r["user_id"])
    return {
        "id": r["id"], "thread_id": r["thread_id"], "body": r["body"], "created_at": r["created_at"],
        "author": public_user(u) if u else None,
        "can_delete": bool(viewer_admin or viewer_id == r["user_id"]),
    }


@app.get("/api/forum/threads")
def forum_threads(limit: int = 50, offset: int = 0, user: dict = Depends(current_user)):
    limit = max(1, min(int(limit or 50), 100))
    offset = max(0, int(offset or 0))
    conn = db()
    try:
        total = conn.execute("SELECT COUNT(*) FROM forum_threads").fetchone()[0]
        rows = conn.execute(
            "SELECT * FROM forum_threads ORDER BY updated_at DESC, id DESC LIMIT ? OFFSET ?",
            (limit, offset),
        ).fetchall()
        return {
            "threads": [_forum_thread_dict(conn, r, user["id"], bool(user["is_admin"])) for r in rows],
            "total": int(total or 0),
        }
    finally:
        conn.close()


@app.post("/api/forum/threads")
def forum_thread_create(body: ForumThreadIn, user: dict = Depends(current_user)):
    title = _clean_text(body.title, 200)
    text = _clean_text(body.body, 5000)
    if len(title) < 3:
        raise HTTPException(400, "Заголовок темы: минимум 3 символа")
    if len(title) > 120:
        raise HTTPException(400, "Заголовок темы: максимум 120 символов")
    if len(text) < 1:
        raise HTTPException(400, "Напиши текст темы")
    conn = db()
    try:
        now = time.time()
        cur = conn.execute(
            "INSERT INTO forum_threads(user_id, title, body, created_at, updated_at) VALUES(?,?,?,?,?)",
            (user["id"], title, text, now, now),
        )
        conn.commit()
        r = conn.execute("SELECT * FROM forum_threads WHERE id=?", (cur.lastrowid,)).fetchone()
        return _forum_thread_dict(conn, r, user["id"], bool(user["is_admin"]))
    finally:
        conn.close()


@app.get("/api/forum/threads/{thread_id}")
def forum_thread_get(thread_id: int, user: dict = Depends(current_user)):
    conn = db()
    try:
        r = conn.execute("SELECT * FROM forum_threads WHERE id=?", (thread_id,)).fetchone()
        if not r:
            raise HTTPException(404, "Тема не найдена")
        replies = conn.execute(
            "SELECT * FROM forum_replies WHERE thread_id=? ORDER BY created_at ASC, id ASC", (thread_id,)
        ).fetchall()
        d = _forum_thread_dict(conn, r, user["id"], bool(user["is_admin"]))
        d["replies"] = [_forum_reply_dict(conn, x, user["id"], bool(user["is_admin"])) for x in replies]
        return d
    finally:
        conn.close()


@app.post("/api/forum/threads/{thread_id}/replies")
def forum_reply_create(thread_id: int, body: ForumReplyIn, user: dict = Depends(current_user)):
    text = _clean_text(body.body, 5000)
    if len(text) < 1:
        raise HTTPException(400, "Напиши текст ответа")
    conn = db()
    try:
        r = conn.execute("SELECT * FROM forum_threads WHERE id=?", (thread_id,)).fetchone()
        if not r:
            raise HTTPException(404, "Тема не найдена")
        now = time.time()
        cur = conn.execute(
            "INSERT INTO forum_replies(thread_id, user_id, body, created_at) VALUES(?,?,?,?)",
            (thread_id, user["id"], text, now),
        )
        conn.execute("UPDATE forum_threads SET updated_at=? WHERE id=?", (now, thread_id))
        conn.commit()
        rr = conn.execute("SELECT * FROM forum_replies WHERE id=?", (cur.lastrowid,)).fetchone()
        return _forum_reply_dict(conn, rr, user["id"], bool(user["is_admin"]))
    finally:
        conn.close()


@app.delete("/api/forum/threads/{thread_id}")
def forum_thread_delete(thread_id: int, user: dict = Depends(current_user)):
    conn = db()
    try:
        r = conn.execute("SELECT * FROM forum_threads WHERE id=?", (thread_id,)).fetchone()
        if not r:
            raise HTTPException(404, "Тема не найдена")
        if r["user_id"] != user["id"] and not user["is_admin"]:
            raise HTTPException(403, "Удалить тему может только автор или админ")
        conn.execute("DELETE FROM forum_replies WHERE thread_id=?", (thread_id,))
        conn.execute("DELETE FROM forum_threads WHERE id=?", (thread_id,))
        conn.commit()
        return {"ok": True}
    finally:
        conn.close()


@app.delete("/api/forum/replies/{reply_id}")
def forum_reply_delete(reply_id: int, user: dict = Depends(current_user)):
    conn = db()
    try:
        r = conn.execute("SELECT * FROM forum_replies WHERE id=?", (reply_id,)).fetchone()
        if not r:
            raise HTTPException(404, "Ответ не найден")
        if r["user_id"] != user["id"] and not user["is_admin"]:
            raise HTTPException(403, "Удалить ответ может только автор или админ")
        conn.execute("DELETE FROM forum_replies WHERE id=?", (reply_id,))
        conn.commit()
        return {"ok": True}
    finally:
        conn.close()


def _chat_message_dict(r, viewer_id: int) -> dict:
    return {
        "id": r["id"], "from_user": r["from_user"], "to_user": r["to_user"],
        "body": r["body"], "created_at": r["created_at"], "read": bool(r["read_at"]),
        "from_me": r["from_user"] == viewer_id,
    }


@app.get("/api/chats")
def chats_list(user: dict = Depends(current_user)):
    uid = user["id"]
    conn = db()
    try:
        rows = conn.execute(
            "SELECT * FROM chat_messages WHERE from_user=? OR to_user=? ORDER BY id DESC",
            (uid, uid),
        ).fetchall()
        conv = {}
        order = []
        unread_total = 0
        for r in rows:
            other = r["to_user"] if r["from_user"] == uid else r["from_user"]
            if other not in conv:
                ou = get_user(conn, other)
                conv[other] = {
                    "user_id": other,
                    "user": public_user(ou) if ou else None,
                    "last_message": {
                        "id": r["id"], "body": r["body"], "created_at": r["created_at"],
                        "from_me": r["from_user"] == uid, "read": bool(r["read_at"]),
                    },
                    "unread": 0,
                }
                order.append(other)
            if r["to_user"] == uid and not r["read_at"]:
                conv[other]["unread"] += 1
                unread_total += 1
        return {"conversations": [conv[o] for o in order], "unread_total": unread_total}
    finally:
        conn.close()


@app.get("/api/chats/unread")
def chats_unread(user: dict = Depends(current_user)):
    conn = db()
    try:
        n = conn.execute(
            "SELECT COUNT(*) FROM chat_messages WHERE to_user=? AND read_at=0", (user["id"],)
        ).fetchone()[0]
        last = conn.execute(
            "SELECT COALESCE(MAX(id), 0) FROM chat_messages WHERE from_user=? OR to_user=?", (user["id"], user["id"])
        ).fetchone()[0]
        return {"unread": int(n or 0), "last_id": int(last or 0)}
    finally:
        conn.close()


@app.get("/api/chats/{other_id}/messages")
def chat_messages_get(other_id: int, after_id: int = 0, user: dict = Depends(current_user)):
    if other_id == user["id"]:
        raise HTTPException(400, "Нельзя писать самому себе")
    conn = db()
    try:
        other = get_user(conn, other_id)
        if not other:
            raise HTTPException(404, "Игрок не найден")
        now = time.time()
        conn.execute(
            "UPDATE chat_messages SET read_at=? WHERE from_user=? AND to_user=? AND read_at=0",
            (now, other_id, user["id"]),
        )
        conn.commit()
        if after_id and after_id > 0:
            rows = conn.execute(
                "SELECT * FROM chat_messages WHERE ((from_user=? AND to_user=?) OR (from_user=? AND to_user=?)) AND id>? ORDER BY id ASC LIMIT 200",
                (user["id"], other_id, other_id, user["id"], after_id),
            ).fetchall()
            has_more = False
        else:
            rows = conn.execute(
                "SELECT * FROM chat_messages WHERE (from_user=? AND to_user=?) OR (from_user=? AND to_user=?) ORDER BY id DESC LIMIT 200",
                (user["id"], other_id, other_id, user["id"]),
            ).fetchall()
            rows = list(reversed(rows))
            has_more = False
        return {
            "user": public_user(other),
            "messages": [_chat_message_dict(r, user["id"]) for r in rows],
            "has_more": has_more,
        }
    finally:
        conn.close()


@app.post("/api/chats/{other_id}/messages")
def chat_message_send(other_id: int, body: ChatMessageIn, user: dict = Depends(current_user)):
    if other_id == user["id"]:
        raise HTTPException(400, "Нельзя писать самому себе")
    text = _clean_text(body.body, 2000)
    if len(text) < 1:
        raise HTTPException(400, "Пустое сообщение")
    conn = db()
    try:
        other = get_user(conn, other_id)
        if not other:
            raise HTTPException(404, "Игрок не найден")
        now = time.time()
        cur = conn.execute(
            "INSERT INTO chat_messages(from_user, to_user, body, created_at) VALUES(?,?,?,?)",
            (user["id"], other_id, text, now),
        )
        conn.commit()
        r = conn.execute("SELECT * FROM chat_messages WHERE id=?", (cur.lastrowid,)).fetchone()
        return _chat_message_dict(r, user["id"])
    finally:
        conn.close()


# ---------------------------------------------------------------------------
# client logs (Android / launcher diagnostics — uploaded immediately)
# ---------------------------------------------------------------------------

CLIENT_LOG_DIR = os.environ.get("MANNCO_CLIENT_LOG_DIR", os.path.join(BASE, "client_logs"))


class ClientLogIn(BaseModel):
    platform: str = "android"
    app_version: str = ""
    kind: str = "log"
    message: str = ""
    device: str = ""
    client_ts: Optional[float] = None


@app.post("/api/client-log")
def client_log(body: ClientLogIn, request: Request, authorization: str = Header(default=None)):
    """Принимает логи и краш-репорты клиентов (Android/лаунчер). Не требует входа."""
    platform = _clean_text(body.platform, 24) or "unknown"
    app_version = _clean_text(body.app_version, 32)
    kind = _clean_text(body.kind, 16) or "log"
    message = (body.message or "").replace("\r\n", "\n").replace("\r", "\n")[:20000]
    device = _clean_text(body.device, 200)
    uid = 0
    uname = ""
    if authorization and authorization.lower().startswith("bearer "):
        try:
            token = authorization.split(" ", 1)[1].strip()
            conn0 = db()
            try:
                u = conn0.execute(
                    "SELECT u.id, u.username FROM sessions s JOIN users u ON u.id=s.user_id WHERE s.token=? AND s.expires_at>?",
                    (token, time.time()),
                ).fetchone()
                if u:
                    uid, uname = int(u["id"]), str(u["username"])
            finally:
                conn0.close()
        except Exception:
            pass
    ip = ""
    try:
        ip = (request.client.host if request.client else "") or ""
    except Exception:
        pass
    now = time.time()
    conn = db()
    try:
        cur = conn.execute(
            "INSERT INTO client_logs(created_at, platform, app_version, kind, message, device, user_id, username, ip) VALUES(?,?,?,?,?,?,?,?,?)",
            (now, platform, app_version, kind, message, device, uid, uname, ip),
        )
        conn.commit()
        log_id = cur.lastrowid
    finally:
        conn.close()
    try:
        os.makedirs(CLIENT_LOG_DIR, exist_ok=True)
        path = os.path.join(CLIENT_LOG_DIR, f"{platform}.log")
        with open(path, "a", encoding="utf-8") as f:
            f.write(f"===== {time.strftime('%Y-%m-%d %H:%M:%S')} #{log_id} kind={kind} v={app_version} user={uname or '-'} ip={ip} device={device} =====\n")
            f.write(message + "\n")
        print(f"[CLIENT-LOG] {platform} {kind} v{app_version} user={uname or '-'} device={device}: {message[:300].replace(chr(10), ' | ')}", flush=True)
    except Exception:
        pass
    return {"ok": True, "id": int(log_id or 0)}


@app.get("/api/admin/client-logs")
def admin_client_logs(limit: int = 100, kind: str = "", platform: str = "", admin: dict = Depends(current_admin)):
    limit = max(1, min(int(limit or 100), 500))
    conn = db()
    try:
        q = "SELECT * FROM client_logs WHERE 1=1"
        args = []
        if kind.strip():
            q += " AND kind=?"
            args.append(kind.strip())
        if platform.strip():
            q += " AND platform=?"
            args.append(platform.strip())
        q += " ORDER BY id DESC LIMIT ?"
        args.append(limit)
        rows = conn.execute(q, args).fetchall()
        return {"logs": [dict(r) for r in rows]}
    finally:
        conn.close()


# ---------------------------------------------------------------------------
# static frontend
# ---------------------------------------------------------------------------

if os.path.isdir(STATIC_DIR):
    app.mount("/static", StaticFiles(directory=STATIC_DIR), name="static")


@app.get("/")
def index():
    return FileResponse(os.path.join(STATIC_DIR, "index.html"))


LAUNCHER_EXE_FILE = os.environ.get("MANNCO_LAUNCHER_EXE", "/opt/gateway/site/files/mannco/launcher/MannCoLegacy.exe")
LAUNCHER_LINUX_FILE = os.environ.get("MANNCO_LAUNCHER_LINUX", "/opt/gateway/site/files/mannco/launcher/MannCoLegacy-linux-x86_64.tar.gz")
LAUNCHER_ANDROID_FILE = os.environ.get("MANNCO_LAUNCHER_ANDROID", "/opt/gateway/site/files/mannco/android/MannCoLegacy.apk")
_launcher_hash_cache = {"key": None, "sha256": ""}
_launcher_linux_hash_cache = {"key": None, "sha256": ""}
_launcher_android_hash_cache = {"key": None, "sha256": ""}


def _launcher_sha256(path=None, cache=None):
    path = path or LAUNCHER_EXE_FILE
    cache = cache if cache is not None else _launcher_hash_cache
    try:
        st = os.stat(path)
        key = (st.st_mtime_ns, st.st_size)
        if cache["key"] != key:
            h = hashlib.sha256()
            with open(path, "rb") as f:
                for chunk in iter(lambda: f.read(1024 * 1024), b""):
                    h.update(chunk)
            cache["sha256"] = h.hexdigest()
            cache["key"] = key
        return cache["sha256"]
    except Exception:
        return ""


@app.get("/api/launcher/version")
def launcher_version(platform: str = ""):
    plat = platform.lower()
    is_linux = plat.startswith("linux")
    is_android = plat.startswith("android")
    if is_android:
        rel = {
            "version": "1.0.0",
            "exe": "/files/mannco/android/MannCoLegacy.apk",
            "notes": "MannCo Legacy для Android (нативный клиент лаунчера): серверы и приглашения, инвентарь, магазин, дропы, маркет, друзья и обмены, профиль с аватарками, админка",
            "sha256": "",
        }
        rel_path = os.path.join(BASE, "launcher_release_android.json")
        sha_file, sha_cache = LAUNCHER_ANDROID_FILE, _launcher_android_hash_cache
    elif is_linux:
        rel = {
            "version": "1.7.8",
            "exe": "/files/mannco/launcher/MannCoLegacy-linux-x86_64.tar.gz",
            "notes": "MannCo Legacy Launcher для Linux (x86_64): вход, магазин, инвентарь, профиль, скачивание игры и запуск нативного Linux-клиента",
            "sha256": "",
        }
        rel_path = os.path.join(BASE, "launcher_release_linux.json")
        sha_file, sha_cache = LAUNCHER_LINUX_FILE, _launcher_linux_hash_cache
    else:
        rel = {
            "version": "1.7.0",
            "exe": "/files/mannco/launcher/MannCoLegacy.exe",
            "notes": "MannCo Legacy Launcher (Rust, native): автообновление, 1995 предметов, лобби, каталог игроков, инвентари, админка",
            "sha256": "",
        }
        rel_path = os.path.join(BASE, "launcher_release.json")
        sha_file, sha_cache = LAUNCHER_EXE_FILE, _launcher_hash_cache
    try:
        with open(rel_path, encoding="utf-8") as f:
            rel.update(json.load(f))
    except Exception:
        pass
    live_sha = _launcher_sha256(sha_file, sha_cache)
    if live_sha:
        rel["sha256"] = live_sha
    return rel


@app.on_event("startup")
def on_startup():
    init_db()
    threading.Thread(target=drop_loop, daemon=True).start()
    threading.Thread(target=gc_sync_loop, daemon=True).start()
    threading.Thread(target=_admin_srv_boot_sync, daemon=True).start()
    threading.Thread(target=comp_bot_ready_loop, daemon=True).start()
