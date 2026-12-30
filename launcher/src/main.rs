#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod api;
mod game;

use api::*;
use eframe::egui;
use egui::{Align, Align2, Color32, FontFamily, FontId, Layout, Margin, Response, RichText, Rounding, Stroke};
use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use sha2::{Digest, Sha256};

const COL_BG: Color32 = Color32::from_rgb(0x19, 0x15, 0x12);
const COL_PANEL: Color32 = Color32::from_rgb(0x1f, 0x1a, 0x16);
const COL_CARD: Color32 = Color32::from_rgb(0x26, 0x20, 0x19);
const COL_CARD2: Color32 = Color32::from_rgb(0x32, 0x2a, 0x22);
const COL_LINE: Color32 = Color32::from_rgb(0x3a, 0x32, 0x2a);
const COL_TEXT: Color32 = Color32::from_rgb(0xf2, 0xe8, 0xd5);
const COL_MUTED: Color32 = Color32::from_rgb(0xa3, 0x94, 0x7f);
const COL_ACCENT: Color32 = Color32::from_rgb(0xcf, 0x6a, 0x32);
const COL_ACCENT2: Color32 = Color32::from_rgb(0xe6, 0xb2, 0x4c);
const COL_OK: Color32 = Color32::from_rgb(0x8a, 0xb8, 0x5c);
const COL_BAD: Color32 = Color32::from_rgb(0xd9, 0x61, 0x4f);
const COL_DARK_TXT: Color32 = Color32::from_rgb(0x1c, 0x10, 0x08);
pub const LAUNCHER_VERSION: &str = "1.7.24";

fn version_gt(a: &str, b: &str) -> bool {
    let pa: Vec<u64> = a.split(|c: char| !c.is_ascii_digit()).filter(|s| !s.is_empty()).filter_map(|s| s.parse().ok()).collect();
    let pb: Vec<u64> = b.split(|c: char| !c.is_ascii_digit()).filter(|s| !s.is_empty()).filter_map(|s| s.parse().ok()).collect();
    for i in 0..pa.len().max(pb.len()) {
        let x = pa.get(i).copied().unwrap_or(0);
        let y = pb.get(i).copied().unwrap_or(0);
        if x != y { return x > y; }
    }
    false
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Play,
    Lobbies,
    Mvm,
    Inventory,
    Shop,
    Drops,
    Trades,
    Market,
    Friends,
    Forum,
    Chats,
    Wallet,
    Admin,
}

const TABS: [(Tab, &str); 13] = [
    (Tab::Play, "Играть"),
    (Tab::Lobbies, "Лобби"),
    (Tab::Mvm, "MvM"),
    (Tab::Inventory, "Инвентарь"),
    (Tab::Shop, "Магазин"),
    (Tab::Drops, "Дропы"),
    (Tab::Trades, "Обмены"),
    (Tab::Market, "Маркет"),
    (Tab::Friends, "Друзья"),
    (Tab::Forum, "Форум"),
    (Tab::Chats, "Чаты"),
    (Tab::Wallet, "Профиль"),
    (Tab::Admin, "Админ"),
];

enum Ev {
    Auth(Result<AuthResp, String>),
    Me(Result<Me, String>),
    Profile(Result<Me, String>),
    Catalog(Result<Vec<CatalogItem>, String>),
    Inventory(Result<Vec<InvItem>, String>),
    Friends(Result<Friends, String>),
    Trades(Result<Trades, String>),
    Market(Result<Market, String>),
    Drops(Result<Drops, String>),
    Servers(Result<Vec<ServerInfo>, String>),
    MM(Result<Matchmaking, String>),
    Contracts(Result<ContractsResp, String>),
    ContractClaim(Result<ContractClaim, String>),
    Stats(Result<StatsResp, String>),
    Craft(Result<CraftResp, String>),
    Dismantle(Result<DismantleResp, String>),
    Wallet(Result<Wallet, String>),
    AdminUsers(Result<Vec<AdminUser>, String>),
    Lobbies(Result<Vec<Lobby>, String>),
    Mvm(Result<MvmResp, String>),
    MvmAdvance(Result<MvmAdvance, String>),
    Forum(Result<ForumThreadsResp, String>),
    ForumThread(Result<ForumThreadDetail, String>),
    ForumAction(Result<String, String>),
    Chats(Result<ChatsResp, String>),
    ChatThread(Result<ChatThreadResp, String>),
    ChatAction(Result<String, String>),
    ChatSearch(Result<Vec<PubUser>, String>),
    ViewInv(Result<UserInv, String>),
    LauncherInfo(Result<LauncherInfo, String>),
    UpdateReady(Result<String, String>),
    UserInv(Result<UserInv, String>),
    Search(Result<Vec<PubUser>, String>),
    Action(Result<String, String>),
    Icon(String, Result<(u32, u32, Vec<u8>), String>),
    Avatar(Result<(i64, u32, u32, Vec<u8>), String>),
    UserAvatar { key: String, user_id: i64, ver: i64, res: Result<(u32, u32, Vec<u8>), String> },
}

const SORT_OPTIONS: &[(&str, &str)] = &[
    ("default", "По умолчанию"),
    ("class_asc", "По классам"),
    ("slot_asc", "По слотам"),
    ("kind_asc", "По типу предмета"),
    ("rarity_desc", "Редкие → обычные"),
    ("rarity_asc", "Обычные → редкие"),
    ("name_asc", "Название А–Я"),
    ("name_desc", "Название Я–А"),
    ("price_asc", "Цена ↑"),
    ("price_desc", "Цена ↓"),
    ("time_desc", "Сначала новые"),
    ("time_asc", "Сначала старые"),
];
const DX_OPTIONS: &[(&str, &str)] = &[
    ("", "Авто (по умолчанию, DX9)"),
    ("98", "DirectX 9.0c (dxlevel 98)"),
    ("95", "DirectX 9.0c SM3 (dxlevel 95)"),
    ("90", "DirectX 9 (dxlevel 90)"),
    ("81", "DirectX 8.1 (dxlevel 81)"),
    ("80", "DirectX 8 (dxlevel 80)"),
];
fn dx_label(v: &str) -> &'static str {
    DX_OPTIONS.iter().find(|(k, _)| *k == v).map(|(_, l)| *l).unwrap_or("Авто (по умолчанию, DX9)")
}
const CLASS_OPTIONS: &[(&str, &str)] = &[
    ("scout", "Разведчик"), ("soldier", "Солдат"), ("pyro", "Поджигатель"),
    ("demoman", "Подрывник"), ("heavy", "Пулемётчик"), ("engineer", "Инженер"),
    ("medic", "Медик"), ("sniper", "Снайпер"), ("spy", "Шпион"),
];
const SLOT_OPTIONS: &[(&str, &str)] = &[
    ("primary", "Основное оружие"), ("secondary", "Дополнительное оружие"), ("melee", "Ближний бой"),
    ("pda", "PDA"), ("pda2", "PDA 2"), ("building", "Постройка"), ("head", "Голова"),
    ("misc", "Разное"), ("action", "Действие"), ("taunt", "Насмешка"),
];
#[derive(Default)]
struct SortKey {
    name: String,
    kind: u8,
    rarity: u8,
    price: i64,
    class_rank: u8,
    slot_rank: u8,
    time: f64,
}
fn class_rank(classes: &[String]) -> u8 {
    if classes.is_empty() || classes.len() >= 9 {
        99
    } else {
        classes.iter().filter_map(|c| CLASS_OPTIONS.iter().position(|(k, _)| *k == c).map(|p| p as u8 + 1)).min().unwrap_or(99)
    }
}
fn slot_rank(slot: &str) -> u8 {
    SLOT_OPTIONS.iter().position(|(k, _)| *k == slot).map(|p| p as u8 + 1).unwrap_or(90)
}
fn rarity_ord(r: &str) -> u8 {
    match r { "legendary" => 1, "rare" => 2, "uncommon" => 3, "common" => 4, _ => 5 }
}
fn kind_ord(k: &str) -> u8 {
    match k { "weapon" => 1, "hat" => 2, "cosmetic" => 3, "taunt" => 4, "tool" => 5, "action" => 6, _ => 7 }
}
fn matches_class(classes: &[String], cls: &str) -> bool {
    cls.is_empty() || classes.is_empty() || classes.len() >= 9 || classes.iter().any(|c| c == cls)
}
fn matches_slot(slot: &str, f: &str) -> bool {
    if f.is_empty() { true }
    else if f == "other" { slot.is_empty() || !SLOT_OPTIONS.iter().any(|(k, _)| *k == slot) }
    else { slot == f }
}
fn classes_label(classes: &[String]) -> String {
    if classes.is_empty() || classes.len() >= 9 {
        "Все классы".into()
    } else {
        classes.iter().map(|c| CLASS_OPTIONS.iter().find(|(k, _)| k == c).map(|(_, l)| *l).unwrap_or(c.as_str())).collect::<Vec<_>>().join(", ")
    }
}
fn item_meta_line(slot: &str, classes: &[String]) -> String {
    let mut p: Vec<String> = Vec::new();
    if !slot.is_empty() {
        p.push(SLOT_OPTIONS.iter().find(|(k, _)| *k == slot).map(|(_, l)| l.to_string()).unwrap_or_else(|| slot.to_string()));
    }
    if !classes.is_empty() && classes.len() < 9 {
        p.push(classes_label(classes));
    }
    p.join(" · ")
}
fn sort_label(id: &str) -> &'static str {
    SORT_OPTIONS.iter().find(|(k, _)| *k == id).map(|(_, l)| *l).unwrap_or("По умолчанию")
}
fn order_keys(a: &SortKey, b: &SortKey, sort: &str) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    let by_name = || a.name.cmp(&b.name).then_with(|| a.time.total_cmp(&b.time));
    match sort {
        "name_asc" => by_name(),
        "name_desc" => b.name.cmp(&a.name),
        "rarity_desc" => a.rarity.cmp(&b.rarity).then_with(by_name),
        "rarity_asc" => b.rarity.cmp(&a.rarity).then_with(by_name),
        "price_asc" => a.price.cmp(&b.price).then_with(by_name),
        "price_desc" => b.price.cmp(&a.price).then_with(by_name),
        "class_asc" => a.class_rank.cmp(&b.class_rank).then_with(|| a.slot_rank.cmp(&b.slot_rank)).then_with(|| a.name.cmp(&b.name)),
        "slot_asc" => a.slot_rank.cmp(&b.slot_rank).then_with(|| a.class_rank.cmp(&b.class_rank)).then_with(|| a.name.cmp(&b.name)),
        "kind_asc" => a.kind.cmp(&b.kind).then_with(|| a.class_rank.cmp(&b.class_rank)).then_with(|| a.name.cmp(&b.name)),
        "time_desc" => b.time.total_cmp(&a.time),
        "time_asc" => a.time.total_cmp(&b.time),
        _ => Ordering::Equal,
    }
}
fn sort_vec<T>(items: &mut Vec<T>, sort: &str, key: impl Fn(&T) -> SortKey) {
    let s = sort.to_string();
    items.sort_by(|a, b| order_keys(&key(a), &key(b), &s));
}

fn rarity_color(r: &str) -> Color32 {
    match r {
        "legendary" => Color32::from_rgb(0xe2, 0xb1, 0x3c),
        "rare" => Color32::from_rgb(0x58, 0x85, 0xa2),
        "uncommon" => Color32::from_rgb(0x70, 0xb0, 0x4a),
        _ => Color32::from_rgb(0xb2, 0xb2, 0xb2),
    }
}
fn rarity_ru(r: &str) -> &'static str {
    match r {
        "legendary" => "Легендарный",
        "rare" => "Редкий",
        "uncommon" => "Необычный",
        _ => "Обычный",
    }
}
fn kind_ru(k: &str) -> &'static str {
    match k {
        "weapon" => "Оружие",
        "cosmetic" => "Косметика",
        "hat" => "Шапка",
        "taunt" => "Насмешка",
        "tool" => "Инструмент",
        "action" => "Действие",
        _ => "Прочее",
    }
}
fn kind_letter(k: &str) -> &'static str {
    match k {
        "weapon" => "О",
        "cosmetic" => "К",
        "hat" => "Ш",
        "taunt" => "Н",
        "tool" => "И",
        "action" => "Д",
        _ => "П",
    }
}
const KINDS: &[(&str, &str)] = &[
    ("all", "Все"), ("weapon", "Оружие"), ("cosmetic", "Косметика"), ("hat", "Шапки"),
    ("taunt", "Насмешки"), ("tool", "Инструменты"), ("other", "Прочее"),
];

fn fmt_time(ts: f64) -> String {
    if ts <= 0.0 {
        return "—".into();
    }
    use chrono::TimeZone;
    match chrono::Local.timestamp_opt(ts as i64, 0) {
        chrono::LocalResult::Single(dt) => dt.format("%d.%m %H:%M").to_string(),
        _ => "—".into(),
    }
}

fn fmt_ago(ts: f64) -> String {
    let d = (game::now_ts() - ts).max(0.0) as i64;
    if d < 60 {
        "только что".into()
    } else if d < 3600 {
        format!("{} мин назад", d / 60)
    } else if d < 86400 {
        format!("{} ч назад", d / 3600)
    } else {
        format!("{} дн назад", d / 86400)
    }
}

fn fmt_play_time(sec: f64) -> String {
    let s = sec.max(0.0) as i64;
    if s >= 3600 {
        format!("{} ч {} мин", s / 3600, (s % 3600) / 60)
    } else {
        format!("{} мин", (s + 59) / 60)
    }
}

fn fmt_bytes(b: u64) -> String {
    if b >= 1_073_741_824 {
        format!("{:.2} ГБ", b as f64 / 1_073_741_824.0)
    } else if b >= 1_048_576 {
        format!("{:.0} МБ", b as f64 / 1_048_576.0)
    } else if b >= 1024 {
        format!("{:.0} КБ", b as f64 / 1024.0)
    } else {
        format!("{} Б", b)
    }
}

fn hue_color(h: f64) -> Color32 {
    // hsl(h, 70%, 58%) -> rgb
    let h = ((h % 360.0) + 360.0) % 360.0 / 360.0;
    let s = 0.70;
    let l = 0.58;
    let q = if l < 0.5 { l * (1.0 + s) } else { l + s - l * s };
    let p = 2.0 * l - q;
    let f = |t: f64| -> u8 {
        let mut t = t;
        if t < 0.0 { t += 1.0; }
        if t > 1.0 { t -= 1.0; }
        let v = if t < 1.0 / 6.0 {
            p + (q - p) * 6.0 * t
        } else if t < 0.5 {
            q
        } else if t < 2.0 / 3.0 {
            p + (q - p) * (2.0 / 3.0 - t) * 6.0
        } else {
            p
        };
        (v * 255.0) as u8
    };
    Color32::from_rgb(f(h + 1.0 / 3.0), f(h), f(h - 1.0 / 3.0))
}

fn session_path() -> std::path::PathBuf {
    game::data_dir().join("session.json")
}
fn load_session() -> Option<String> {
    let s = std::fs::read_to_string(session_path()).ok()?;
    let v: serde_json::Value = serde_json::from_str(&s).ok()?;
    v.get("token").and_then(|t| t.as_str()).map(|s| s.to_string())
}
fn save_session(token: &str) {
    let _ = std::fs::create_dir_all(game::data_dir());
    let _ = std::fs::write(session_path(), serde_json::json!({"token": token}).to_string());
}
fn clear_session() {
    let _ = std::fs::remove_file(session_path());
}

struct CardInfo {
    image: Option<egui::TextureHandle>,
    name: String,
    kind: String,
    rarity: String,
    desc: String,
    meta: String,
}

fn item_card(ui: &mut egui::Ui, _ctx: &egui::Context, width: f32, info: &CardInfo, actions: impl FnOnce(&mut egui::Ui)) {
    let rc = rarity_color(&info.rarity);
    let inner = width - 24.0;
    egui::Frame::none()
        .fill(COL_CARD)
        .stroke(Stroke::new(1.0, COL_LINE))
        .rounding(Rounding::same(10.0))
        .inner_margin(Margin::same(12.0))
        .show(ui, |ui| {
            ui.set_min_width(inner);
            ui.set_max_width(inner);
            ui.vertical(|ui| {
                ui.set_min_width(inner);
                ui.set_max_width(inner);
                let top_y = ui.cursor().top();
                ui.horizontal(|ui| {
                    // картинка
                    let size = 72.0;
                    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
                    ui.painter().rect_filled(rect, 8.0, Color32::from_rgb(0x1b, 0x16, 0x12));
                    ui.painter().rect_stroke(rect, 8.0, Stroke::new(1.0, COL_LINE));
                    if let Some(tex) = &info.image {
                        let inner_rect = rect.shrink(4.0);
                        ui.painter().image(tex.id(), inner_rect, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
                    } else {
                        ui.painter().text(rect.center(), Align2::CENTER_CENTER, kind_letter(&info.kind), FontId::proportional(20.0), COL_MUTED);
                    }
                    ui.add_space(4.0);
                    ui.vertical(|ui| {
                        ui.set_max_width((inner - size - 8.0).max(80.0));
                        ui.add(egui::Label::new(semibold(&info.name, 13.0, COL_TEXT)).wrap());
                        ui.add_space(2.0);
                        ui.add(egui::Label::new(RichText::new(format!("{} · {}", kind_ru(&info.kind), rarity_ru(&info.rarity))).size(10.5).color(rc)).wrap());
                    });
                });
                ui.add_space(6.0);
                if !info.desc.is_empty() {
                    ui.add(egui::Label::new(RichText::new(&info.desc).size(11.0).color(COL_MUTED)).wrap());
                }
                if !info.meta.is_empty() {
                    ui.add(egui::Label::new(RichText::new(&info.meta).size(10.5).color(COL_MUTED)).wrap());
                }
                // выравниваем высоту карточек в ряду
                let used = ui.cursor().top() - top_y;
                let target = 200.0;
                if used < target {
                    ui.add_space(target - used);
                }
                actions(ui);
            });
        });
}

fn tile_width(ui: &egui::Ui) -> f32 {
    let avail = ui.available_width();
    let cols = if avail > 1000.0 { 3.0 } else if avail > 660.0 { 2.0 } else { 1.0 };
    (((avail - (cols - 1.0) * 12.0) / cols) - 1.0).floor().max(240.0)
}

fn grid_cols(ui: &egui::Ui) -> usize {
    let avail = ui.available_width();
    if avail > 1000.0 {
        3
    } else if avail > 660.0 {
        2
    } else {
        1
    }
}

fn tile_rows<T>(ui: &mut egui::Ui, items: &[T], cols: usize, gap: f32, mut draw: impl FnMut(&mut egui::Ui, &T, f32)) {
    let avail = ui.available_width();
    let w = (((avail - (cols as f32 - 1.0) * gap) / cols as f32) - 2.0).floor().max(200.0);
    for chunk in items.chunks(cols) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(gap, gap);
            for it in chunk {
                draw(ui, it, w);
            }
        });
        ui.add_space(gap);
    }
}

fn semibold(text: &str, size: f32, color: Color32) -> RichText {
    RichText::new(text).size(size).color(color).family(FontFamily::Name("semibold".into()))
}
fn medium(text: &str, size: f32, color: Color32) -> RichText {
    RichText::new(text).size(size).color(color).family(FontFamily::Name("medium".into()))
}
fn draw_logo(ui: &mut egui::Ui, tex: &egui::TextureHandle, height: f32) {
    let sz = tex.size_vec2();
    let w = height * (sz.x / sz.y.max(1.0));
    let (rect, _) = ui.allocate_exact_size(egui::vec2(w, height), egui::Sense::hover());
    ui.painter().image(tex.id(), rect, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
}
#[derive(Clone, Copy, PartialEq)]
enum TfBtn {
    Primary,
    Normal,
    Danger,
    Ghost,
    Green,
}

/// TF2-style beveled button: thick dark outline, chunky rounded corners, cream/dark text.
fn tf_btn_sized(ui: &mut egui::Ui, text: &str, kind: TfBtn, enabled: bool, min_size: Option<egui::Vec2>) -> Response {
    let (base, hover, press, border, tcol) = match kind {
        TfBtn::Primary => (
            Color32::from_rgb(0xb8, 0x55, 0x2b),
            Color32::from_rgb(0xd4, 0x6d, 0x34),
            Color32::from_rgb(0x8e, 0x3e, 0x1e),
            Color32::from_rgb(0x33, 0x1a, 0x0f),
            Color32::from_rgb(0xfb, 0xf3, 0xe2),
        ),
        TfBtn::Normal => (
            Color32::from_rgb(0xcd, 0xbc, 0x9c),
            Color32::from_rgb(0xe6, 0xd8, 0xbb),
            Color32::from_rgb(0xb4, 0xa2, 0x81),
            Color32::from_rgb(0x45, 0x31, 0x1f),
            Color32::from_rgb(0x2a, 0x1c, 0x11),
        ),
        TfBtn::Danger => (
            Color32::from_rgb(0x7c, 0x32, 0x25),
            Color32::from_rgb(0x9a, 0x3f, 0x2e),
            Color32::from_rgb(0x5d, 0x23, 0x19),
            Color32::from_rgb(0x2c, 0x12, 0x0c),
            Color32::from_rgb(0xfb, 0xf3, 0xe2),
        ),
        TfBtn::Ghost => (
            Color32::from_rgb(0x26, 0x1f, 0x19),
            Color32::from_rgb(0x3b, 0x30, 0x26),
            Color32::from_rgb(0x1d, 0x17, 0x12),
            Color32::from_rgb(0x5a, 0x46, 0x36),
            Color32::from_rgb(0xd8, 0xc8, 0xaa),
        ),
        TfBtn::Green => (
            Color32::from_rgb(0x4f, 0x6d, 0x39),
            Color32::from_rgb(0x60, 0x84, 0x45),
            Color32::from_rgb(0x3d, 0x55, 0x2c),
            Color32::from_rgb(0x1f, 0x2c, 0x16),
            Color32::from_rgb(0xfb, 0xf3, 0xe2),
        ),
    };
    let fg = if enabled { tcol } else { Color32::from_rgb(0x86, 0x79, 0x69) };
    let base_c = if enabled { base } else { Color32::from_rgb(0x2b, 0x24, 0x1e) };
    let hover_c = if enabled { hover } else { base_c };
    let press_c = if enabled { press } else { base_c };
    ui.scope(|ui| {
        let w = &mut ui.style_mut().visuals.widgets;
        w.inactive.weak_bg_fill = base_c;
        w.inactive.bg_fill = base_c;
        w.hovered.weak_bg_fill = hover_c;
        w.hovered.bg_fill = hover_c;
        w.active.weak_bg_fill = press_c;
        w.active.bg_fill = press_c;
        w.inactive.bg_stroke = Stroke::new(2.0, border);
        w.hovered.bg_stroke = Stroke::new(2.0, border);
        w.active.bg_stroke = Stroke::new(2.0, border);
        w.inactive.rounding = Rounding::same(4.0);
        w.hovered.rounding = Rounding::same(4.0);
        w.active.rounding = Rounding::same(4.0);
        w.inactive.expansion = 0.0;
        w.hovered.expansion = 0.0;
        w.active.expansion = 0.0;
        let mut b = egui::Button::new(RichText::new(text).strong().color(fg).size(12.0));
        if let Some(m) = min_size {
            b = b.min_size(m);
        }
        ui.add_enabled(enabled, b)
    })
    .inner
}
fn b_primary(ui: &mut egui::Ui, text: &str) -> Response {
    tf_btn_sized(ui, text, TfBtn::Primary, true, None)
}
fn b_primary_big(ui: &mut egui::Ui, text: &str) -> Response {
    tf_btn_sized(ui, text, TfBtn::Primary, true, Some(egui::vec2(140.0, 42.0)))
}
fn b_normal(ui: &mut egui::Ui, text: &str) -> Response {
    tf_btn_sized(ui, text, TfBtn::Normal, true, None)
}
fn b_green(ui: &mut egui::Ui, text: &str) -> Response {
    tf_btn_sized(ui, text, TfBtn::Green, true, None)
}
fn b_danger(ui: &mut egui::Ui, text: &str) -> Response {
    tf_btn_sized(ui, text, TfBtn::Danger, true, None)
}
fn b_ghost(ui: &mut egui::Ui, text: &str) -> Response {
    tf_btn_sized(ui, text, TfBtn::Ghost, true, None)
}

fn section_title(ui: &mut egui::Ui, text: &str, count: Option<usize>) {
    ui.add_space(14.0);
    ui.horizontal(|ui| {
        ui.label(semibold(text, 14.5, COL_TEXT));
        if let Some(c) = count {
            ui.label(RichText::new(c.to_string()).size(11.5).color(COL_MUTED));
        }
    });
    ui.add_space(4.0);
}

fn empty_box(ui: &mut egui::Ui, text: &str) {
    egui::Frame::none()
        .fill(Color32::from_rgb(0x1f, 0x1a, 0x16))
        .stroke(Stroke::new(1.0, COL_LINE))
        .rounding(Rounding::same(9.0))
        .inner_margin(Margin::same(12.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(text).size(11.5).color(COL_MUTED));
        });
}

struct App {
    tx: Sender<Ev>,
    rx: Receiver<Ev>,
    token: Option<String>,
    me: Option<Me>,
    tab: Tab,
    data_loaded: bool,
    // auth
    auth_mode: u8,
    auth_user: String,
    auth_pass: String,
    auth_code: String,
    auth_info: String,
    auth_display: String,
    auth_err: String,
    auth_busy: bool,
    // data
    catalog: Vec<CatalogItem>,
    inventory: Vec<InvItem>,
    friends: Friends,
    trades: Trades,
    market: Market,
    drops: Option<Drops>,
    servers: Vec<ServerInfo>,
    mm: Option<Matchmaking>,
    contracts: Option<ContractsResp>,
    stats: Option<StatsResp>,
    craft_open: bool,
    craft_search: String,
    craft_sel: Vec<i64>,
    wallet: Option<Wallet>,
    // images
    icons: HashMap<String, egui::TextureHandle>,
    tf2_logo: Option<egui::TextureHandle>,
    icon_loading: HashSet<String>,
    icon_failed: HashSet<String>,
    // ui state
    admin_users: Vec<AdminUser>,
    admin_tok_inputs: HashMap<i64, String>,
    admin_tab_search: String,
    admin_item_query: String,
    admin_item_results: Vec<CatalogItem>,
    admin_item_searched: bool,
    admin_give_target: Option<i64>,
    admin_give_qty: String,
    lobbies: Vec<Lobby>,
    lobby_name: String,
    lobby_server: String,
    lobby_max: String,
    mvm: Option<MvmResp>,
    mvm_name: String,
    mvm_op: String,
    mvm_max: String,
    mvm_bot_class: String,
    mvm_bot_name: String,
    view_user: Option<PubUser>,
    view_user_id: Option<i64>,
    view_profile: Option<UserProfile>,
    view_inv: Vec<InvItem>,
    view_inv_loading: bool,
    view_inv_search: String,
    view_inv_page: usize,
    view_inv_sort: String,
    view_inv_class: String,
    view_inv_slot: String,
    update_checked: bool,
    update_downloading: bool,
    last_update_check: f64,
    pending_update: Option<String>,
    shop_filter: String,
    shop_search: String,
    shop_sort: String,
    shop_class: String,
    shop_slot: String,
    shop_page: usize,
    inv_filter: String,
    inv_search: String,
    inv_sort: String,
    inv_class: String,
    inv_slot: String,
    inv_page: usize,
    friend_search: String,
    friend_results: Vec<PubUser>,
    sell_picker_open: bool,
    sell_inv_id: Option<i64>,
    sell_price: String,
    sell_err: String,
    trade_open: bool,
    trade_friend_id: Option<i64>,
    trade_friend_inv: HashMap<i64, Vec<InvItem>>,
    trade_my_sel: HashSet<i64>,
    trade_their_sel: HashSet<i64>,
    trade_msg: String,
    trade_err: String,
    trade_give_tokens: String,
    trade_want_tokens: String,
    trade_my_search: String,
    trade_their_search: String,
    trade_my_page: usize,
    trade_their_page: usize,
    // game
    job: Arc<Mutex<game::Job>>,
    job_seq_seen: u64,
    game_dir: String,
    dxlevel: String,
    game_running: bool,
    last_mm_poll: f64,
    last_local_poll: f64,
    // misc
    last_refresh: f64,
    refreshing: bool,
    toast: Option<(String, f64)>,
    last_drop_ts: f64,
    // profile editing
    avatar_tex: Option<egui::TextureHandle>,
    avatar_tex_ver: i64,
    avatar_fetch_ver: i64,
    avatars: HashMap<i64, (i64, egui::TextureHandle)>,
    avatar_pending: HashSet<String>,
    profile_edit: bool,
    prof_name: String,
    prof_user: String,
    prof_hue: f32,
    prof_bio: String,
    prof_cur_pw: String,
    prof_new_pw: String,
    prof_new_pw2: String,
    // forum + chats
    forum_threads: ForumThreadsResp,
    forum_open_id: Option<i64>,
    forum_open: Option<ForumThreadDetail>,
    forum_title: String,
    forum_body: String,
    forum_reply: String,
    chats: ChatsResp,
    chat_open_id: Option<i64>,
    chat_open: Option<ChatThreadResp>,
    chat_input: String,
    chat_new_user: String,
    chat_search_results: Vec<PubUser>,
    chat_unread: i64,
    chat_scroll: bool,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let ctx = &cc.egui_ctx;
        // Шрифты с кириллицей
        let mut fonts = egui::FontDefinitions::default();
        fonts.font_data.insert("unbounded".to_owned(), egui::FontData::from_static(include_bytes!("../assets/Unbounded-Regular.ttf")).into());
        fonts.font_data.insert("unbounded_md".to_owned(), egui::FontData::from_static(include_bytes!("../assets/Unbounded-Medium.ttf")).into());
        fonts.font_data.insert("unbounded_sb".to_owned(), egui::FontData::from_static(include_bytes!("../assets/Unbounded-SemiBold.ttf")).into());
        let mut prop = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
        prop.insert(0, "unbounded".to_owned());
        fonts.families.insert(FontFamily::Proportional, prop);
        fonts.families.insert(FontFamily::Name("medium".into()), vec!["unbounded_md".to_owned(), "unbounded".to_owned()]);
        fonts.families.insert(FontFamily::Name("semibold".into()), vec!["unbounded_sb".to_owned(), "unbounded".to_owned()]);
        ctx.set_fonts(fonts);
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = COL_BG;
        visuals.window_fill = COL_PANEL;
        visuals.window_stroke = Stroke::new(1.0, COL_LINE);
        visuals.window_rounding = Rounding::same(10.0);
        visuals.extreme_bg_color = Color32::from_rgb(0x15, 0x11, 0x0e);
        visuals.widgets.inactive.bg_fill = COL_CARD2;
        visuals.widgets.inactive.weak_bg_fill = COL_CARD;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, COL_LINE);
        visuals.widgets.hovered.bg_fill = Color32::from_rgb(0x3d, 0x33, 0x29);
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, Color32::from_rgb(0x55, 0x48, 0x3c));
        visuals.widgets.active.bg_fill = Color32::from_rgb(0x47, 0x39, 0x2d);
        visuals.widgets.inactive.rounding = Rounding::same(6.0);
        visuals.widgets.hovered.rounding = Rounding::same(6.0);
        visuals.widgets.active.rounding = Rounding::same(6.0);
        visuals.selection.bg_fill = Color32::from_rgb(0x6b, 0x3a, 0x20);
        visuals.override_text_color = Some(COL_TEXT);
        ctx.set_visuals(visuals);
        let mut style = (*ctx.style()).clone();
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(10.0, 6.0);
        style.spacing.window_margin = Margin::same(16.0);
        style.text_styles.insert(egui::TextStyle::Body, FontId::proportional(12.5));
        style.text_styles.insert(egui::TextStyle::Button, FontId::proportional(11.5));
        style.text_styles.insert(egui::TextStyle::Small, FontId::proportional(10.5));
        style.text_styles.insert(egui::TextStyle::Heading, FontId::proportional(18.0));
        ctx.set_style(style);

        let (tx, rx) = channel::<Ev>();
        let token = load_session();
        let job = Arc::new(Mutex::new(game::Job::default()));
        let job_seq_seen = job.lock().map(|j| j.seq).unwrap_or(0);
        let mut app = App {
            tx,
            rx,
            token,
            me: None,
            tab: Tab::Play,
            data_loaded: false,
            auth_mode: 0,
            auth_user: String::new(),
            auth_pass: String::new(),
            auth_code: String::new(),
            auth_info: String::new(),
            auth_display: String::new(),
            auth_err: String::new(),
            auth_busy: false,
            catalog: Vec::new(),
            inventory: Vec::new(),
            friends: Friends::default(),
            trades: Trades::default(),
            market: Market::default(),
            drops: None,
            servers: Vec::new(),
            mm: None,
            contracts: None,
            stats: None,
            craft_open: false,
            craft_search: String::new(),
            craft_sel: Vec::new(),
            wallet: None,
            icons: HashMap::new(),
            tf2_logo: image::load_from_memory(include_bytes!("../assets/tf2_logo.png")).ok().map(|im| {
                let im = im.to_rgba8();
                let (w, h) = im.dimensions();
                cc.egui_ctx.load_texture("tf2_logo", egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &im.into_raw()), egui::TextureOptions::LINEAR)
            }),
            icon_loading: HashSet::new(),
            icon_failed: HashSet::new(),
            admin_users: Vec::new(),
            admin_tok_inputs: HashMap::new(),
            admin_tab_search: String::new(),
            admin_item_query: String::new(),
            admin_item_results: Vec::new(),
            admin_item_searched: false,
            admin_give_target: None,
            admin_give_qty: "1".into(),
            lobbies: Vec::new(),
            lobby_name: String::new(),
            lobby_server: String::new(),
            lobby_max: "12".into(),
            mvm: None,
            mvm_name: String::new(),
            mvm_op: "gear_grinder".into(),
            mvm_max: "6".into(),
            mvm_bot_class: "scout".into(),
            mvm_bot_name: String::new(),
            view_user: None,
            view_user_id: None,
            view_profile: None,
            view_inv: Vec::new(),
            view_inv_loading: false,
            view_inv_search: String::new(),
            view_inv_page: 0,
            view_inv_sort: "class_asc".into(),
            view_inv_class: String::new(),
            view_inv_slot: String::new(),
            update_checked: false,
            update_downloading: false,
            last_update_check: 0.0,
            pending_update: None,
            shop_filter: "all".into(),
            shop_search: String::new(),
            shop_sort: "default".into(),
            shop_class: String::new(),
            shop_slot: String::new(),
            shop_page: 0,
            inv_filter: "all".into(),
            inv_search: String::new(),
            inv_sort: "default".into(),
            inv_class: String::new(),
            inv_slot: String::new(),
            inv_page: 0,
            friend_search: String::new(),
            friend_results: Vec::new(),
            sell_picker_open: false,
            sell_inv_id: None,
            sell_price: String::new(),
            sell_err: String::new(),
            trade_open: false,
            trade_friend_id: None,
            trade_friend_inv: HashMap::new(),
            trade_my_sel: HashSet::new(),
            trade_their_sel: HashSet::new(),
            trade_msg: String::new(),
            trade_err: String::new(),
            trade_give_tokens: String::new(),
            trade_want_tokens: String::new(),
            trade_my_search: String::new(),
            trade_their_search: String::new(),
            trade_my_page: 0,
            trade_their_page: 0,
            job,
            job_seq_seen,
            game_dir: game::load_game_dir(),
            dxlevel: game::load_dxlevel(),
            game_running: false,
            last_mm_poll: 0.0,
            last_local_poll: 0.0,
            last_refresh: 0.0,
            refreshing: false,
            toast: None,
            last_drop_ts: 0.0,
            avatar_tex: None,
            avatar_tex_ver: 0,
            avatar_fetch_ver: 0,
            avatars: HashMap::new(),
            avatar_pending: HashSet::new(),
            profile_edit: false,
            prof_name: String::new(),
            prof_user: String::new(),
            prof_hue: 20.0,
            prof_bio: String::new(),
            prof_cur_pw: String::new(),
            prof_new_pw: String::new(),
            prof_new_pw2: String::new(),
            forum_threads: ForumThreadsResp::default(),
            forum_open_id: None,
            forum_open: None,
            forum_title: String::new(),
            forum_body: String::new(),
            forum_reply: String::new(),
            chats: ChatsResp::default(),
            chat_open_id: None,
            chat_open: None,
            chat_input: String::new(),
            chat_new_user: String::new(),
            chat_search_results: Vec::new(),
            chat_unread: 0,
            chat_scroll: false,
        };
        if app.token.is_some() {
            app.spawn_me_with_token(cc.egui_ctx.clone());
            game::spawn_background_watcher();
        }
        let upd_ctx = cc.egui_ctx.clone();
        app.last_update_check = game::now_ts();
        app.update_downloading = true;
        app.spawn(&upd_ctx, || Ev::LauncherInfo(get_json::<LauncherInfo>(None, game::launcher_info_path())));
        app
    }

    fn avatar_texture(&mut self, ctx: &egui::Context, user_id: i64, avatar_updated: i64) -> Option<egui::TextureHandle> {
        if avatar_updated <= 0 || user_id <= 0 {
            return None;
        }
        if let Some((ver, tex)) = self.avatars.get(&user_id) {
            if *ver == avatar_updated {
                return Some(tex.clone());
            }
        }
        let key = format!("{}:{}", user_id, avatar_updated);
        if !self.avatar_pending.contains(&key) {
            self.avatar_pending.insert(key.clone());
            let url = format!("{}/api/avatar/{}?v={}", api::BASE, user_id, avatar_updated);
            let tx = self.tx.clone();
            let ctx2 = ctx.clone();
            let key2 = key.clone();
            std::thread::spawn(move || {
                let res = fetch_bytes(&url, 20).and_then(|b| {
                    let img = image::load_from_memory(&b).map_err(|e| e.to_string())?.to_rgba8();
                    let (w, h) = img.dimensions();
                    Ok((w, h, img.into_raw()))
                });
                let _ = tx.send(Ev::UserAvatar { key: key2, user_id, ver: avatar_updated, res });
                ctx2.request_repaint();
            });
        }
        None
    }

    fn draw_avatar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, user_id: i64, display_name: &str, avatar_hue: f64, avatar_updated: i64, size: f32, radius: f32, font: f32) {
        let tex = self.avatar_texture(ctx, user_id, avatar_updated);
        let initial: String = display_name.trim().chars().next().unwrap_or('?').to_uppercase().collect();
        paint_avatar(ui, tex.as_ref(), avatar_hue, &initial, size, radius, font);
    }

    fn ensure_my_avatar(&mut self, ctx: &egui::Context) {
        let Some(me) = self.me.as_ref() else {
            self.avatar_tex = None;
            self.avatar_tex_ver = 0;
            return;
        };
        if me.avatar_updated <= 0 {
            self.avatar_tex = None;
            self.avatar_tex_ver = 0;
            return;
        }
        let ver = me.avatar_updated;
        if self.avatar_tex_ver == ver || self.avatar_fetch_ver == ver || self.avatar_fetch_ver == -ver {
            return;
        }
        self.avatar_fetch_ver = ver;
        let url = format!("{}/api/avatar/{}?v={}", api::BASE, me.id, ver);
        let tx = self.tx.clone();
        let ctx2 = ctx.clone();
        std::thread::spawn(move || {
            let res = fetch_bytes(&url, 20).and_then(|b| {
                let img = image::load_from_memory(&b).map_err(|e| e.to_string())?.to_rgba8();
                let (w, h) = img.dimensions();
                Ok((ver, w, h, img.into_raw()))
            });
            let _ = tx.send(Ev::Avatar(res));
            ctx2.request_repaint();
        });
    }

    fn toast(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), game::now_ts() + 3.2));
    }

    fn spawn<F>(&self, ctx: &egui::Context, f: F)
    where
        F: FnOnce() -> Ev + Send + 'static,
    {
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let ev = f();
            let _ = tx.send(ev);
            ctx.request_repaint();
        });
    }

    fn spawn_me_with_token(&self, ctx: egui::Context) {
        let token = self.token.clone();
        self.spawn(&ctx, move || {
            Ev::Me(get_json::<Me>(token.as_deref(), "/api/me"))
        });
    }

    fn reload_data(&mut self, ctx: &egui::Context) {
        if self.token.is_none() {
            return;
        }
        let token = self.token.clone();
        self.spawn(ctx, {
            let t = token.clone();
            move || Ev::Catalog(get_json::<Vec<CatalogItem>>(t.as_deref(), "/api/items"))
        });
        self.spawn(ctx, {
            let t = token.clone();
            move || Ev::Inventory(get_json::<Vec<InvItem>>(t.as_deref(), "/api/inventory"))
        });
        self.spawn(ctx, {
            let t = token.clone();
            move || Ev::Friends(get_json::<Friends>(t.as_deref(), "/api/friends"))
        });
        self.spawn(ctx, {
            let t = token.clone();
            move || Ev::Trades(get_json::<Trades>(t.as_deref(), "/api/trades"))
        });
        self.spawn(ctx, {
            let t = token.clone();
            move || Ev::Market(get_json::<Market>(t.as_deref(), "/api/market"))
        });
        self.spawn(ctx, {
            let t = token.clone();
            move || Ev::Drops(get_json::<Drops>(t.as_deref(), "/api/drops"))
        });
        self.spawn(ctx, {
            let t = token.clone();
            move || Ev::Servers(get_json::<Vec<ServerInfo>>(t.as_deref(), "/api/servers"))
        });
        self.spawn(ctx, {
            let t = token.clone();
            move || Ev::MM(get_json::<Matchmaking>(t.as_deref(), "/api/matchmaking"))
        });
        self.spawn(ctx, {
            let t = token.clone();
            move || Ev::Wallet(get_json::<Wallet>(t.as_deref(), "/api/wallet"))
        });
        self.spawn(ctx, {
            let t = token.clone();
            move || Ev::AdminUsers(get_json::<Vec<AdminUser>>(t.as_deref(), "/api/admin/users"))
        });
        self.spawn(ctx, {
            let t = token.clone();
            move || Ev::Lobbies(get_json::<Vec<Lobby>>(t.as_deref(), "/api/lobbies"))
        });
        self.spawn(ctx, {
            let t = token.clone();
            move || Ev::Mvm(get_json::<MvmResp>(t.as_deref(), "/api/mvm/lobbies"))
        });
        self.spawn(ctx, {
            let t = token.clone();
            move || Ev::Contracts(get_json::<ContractsResp>(t.as_deref(), "/api/contracts"))
        });
        self.spawn(ctx, {
            let t = token.clone();
            move || Ev::Stats(get_json::<StatsResp>(t.as_deref(), "/api/stats"))
        });
        self.forum_load(ctx);
        self.chats_load(ctx);
    }

    fn forum_load(&self, ctx: &egui::Context) {
        let token = self.token.clone();
        let open_id = self.forum_open_id;
        self.spawn(ctx, {
            let t = token.clone();
            move || Ev::Forum(get_json::<ForumThreadsResp>(t.as_deref(), "/api/forum/threads?limit=100"))
        });
        if let Some(id) = open_id {
            self.spawn(ctx, move || Ev::ForumThread(get_json::<ForumThreadDetail>(token.as_deref(), &format!("/api/forum/threads/{}", id))));
        }
    }

    fn chats_load(&self, ctx: &egui::Context) {
        let token = self.token.clone();
        let open_id = self.chat_open_id;
        self.spawn(ctx, {
            let t = token.clone();
            move || Ev::Chats(get_json::<ChatsResp>(t.as_deref(), "/api/chats"))
        });
        if let Some(id) = open_id {
            self.spawn(ctx, move || Ev::ChatThread(get_json::<ChatThreadResp>(token.as_deref(), &format!("/api/chats/{}/messages", id))));
        }
    }

    fn simple_refresh(&mut self, ctx: &egui::Context) {
        if self.token.is_none() || self.refreshing {
            return;
        }
        self.refreshing = true;
        let token = self.token.clone();
        self.spawn(ctx, {
            let t = token.clone();
            move || Ev::Me(get_json::<Me>(t.as_deref(), "/api/me"))
        });
        self.spawn(ctx, {
            let t = token.clone();
            move || Ev::Friends(get_json::<Friends>(t.as_deref(), "/api/friends"))
        });
        self.spawn(ctx, {
            let t = token.clone();
            move || Ev::Trades(get_json::<Trades>(t.as_deref(), "/api/trades"))
        });
        self.spawn(ctx, {
            let t = token.clone();
            move || Ev::Servers(get_json::<Vec<ServerInfo>>(t.as_deref(), "/api/servers"))
        });
        self.spawn(ctx, {
            let t = token.clone();
            move || Ev::MM(get_json::<Matchmaking>(t.as_deref(), "/api/matchmaking"))
        });
        self.spawn(ctx, {
            let t = token.clone();
            move || Ev::Drops(get_json::<Drops>(t.as_deref(), "/api/drops"))
        });
        self.spawn(ctx, {
            let t = token.clone();
            move || Ev::AdminUsers(get_json::<Vec<AdminUser>>(t.as_deref(), "/api/admin/users"))
        });
        self.spawn(ctx, {
            let t = token.clone();
            move || Ev::Lobbies(get_json::<Vec<Lobby>>(t.as_deref(), "/api/lobbies"))
        });
        self.spawn(ctx, {
            let t = token.clone();
            move || Ev::Mvm(get_json::<MvmResp>(t.as_deref(), "/api/mvm/lobbies"))
        });
        self.spawn(ctx, {
            let t = token.clone();
            move || Ev::Contracts(get_json::<ContractsResp>(t.as_deref(), "/api/contracts"))
        });
        self.spawn(ctx, {
            let t = token.clone();
            move || Ev::Stats(get_json::<StatsResp>(t.as_deref(), "/api/stats"))
        });
        self.forum_load(ctx);
        self.chats_load(ctx);
    }

    fn refresh_inventory_and_market(&mut self, ctx: &egui::Context) {
        let token = self.token.clone();
        self.spawn(ctx, {
            let t = token.clone();
            move || Ev::Inventory(get_json::<Vec<InvItem>>(t.as_deref(), "/api/inventory"))
        });
        self.spawn(ctx, {
            let t = token.clone();
            move || Ev::Market(get_json::<Market>(t.as_deref(), "/api/market"))
        });
        self.spawn(ctx, {
            let t = token.clone();
            move || Ev::Wallet(get_json::<Wallet>(t.as_deref(), "/api/wallet"))
        });
    }

    fn action(&mut self, ctx: &egui::Context, f: impl FnOnce(Option<&str>) -> Result<String, String> + Send + 'static) {
        let token = self.token.clone();
        self.spawn(ctx, move || Ev::Action(f(token.as_deref())));
    }

    fn mm_join(&mut self, ctx: &egui::Context, mode: &str) {
        let mode = mode.to_string();
        let token = self.token.clone();
        self.spawn(ctx, move || {
            Ev::MM(post_json::<Matchmaking>(token.as_deref(), "/api/matchmaking/join", serde_json::json!({"mode": mode})))
        });
    }

    fn claim_contract(&mut self, ctx: &egui::Context, cid: i64) {
        let token = self.token.clone();
        self.spawn(ctx, move || {
            Ev::ContractClaim(post_json::<ContractClaim>(
                token.as_deref(),
                &format!("/api/contracts/{}/claim", cid),
                serde_json::json!({}),
            ))
        });
    }

    fn do_craft(&mut self, ctx: &egui::Context) {
        if self.craft_sel.len() != 3 {
            self.toast("Выбери ровно 3 предмета".to_string());
            return;
        }
        let token = self.token.clone();
        let ids = self.craft_sel.clone();
        self.spawn(ctx, move || {
            Ev::Craft(post_json::<CraftResp>(token.as_deref(), "/api/craft", serde_json::json!({"inv_ids": ids})))
        });
    }

    fn do_dismantle(&mut self, ctx: &egui::Context, inv_id: i64) {
        let token = self.token.clone();
        let path = format!("/api/inventory/{}/dismantle", inv_id);
        self.spawn(ctx, move || {
            Ev::Dismantle(post_json::<DismantleResp>(token.as_deref(), &path, serde_json::json!({})))
        });
    }

    fn reload_after_craft(&mut self, ctx: &egui::Context) {
        let t = self.token.clone();
        self.spawn(ctx, { let t = t.clone(); move || Ev::Inventory(get_json::<Vec<InvItem>>(t.as_deref(), "/api/inventory")) });
        self.spawn(ctx, { let t = t.clone(); move || Ev::Wallet(get_json::<Wallet>(t.as_deref(), "/api/wallet")) });
        self.spawn(ctx, move || Ev::Stats(get_json::<StatsResp>(t.as_deref(), "/api/stats")));
    }

    fn mm_leave(&mut self, ctx: &egui::Context) {
        let token = self.token.clone();
        self.spawn(ctx, move || {
            Ev::MM(post_json::<Matchmaking>(token.as_deref(), "/api/matchmaking/leave", serde_json::json!({})))
        });
    }

    fn logout(&mut self, msg: &str) {
        self.token = None;
        self.me = None;
        self.data_loaded = false;
        self.catalog.clear();
        self.inventory.clear();
        self.friends = Friends::default();
        self.trades = Trades::default();
        self.market = Market::default();
        self.drops = None;
        self.servers.clear();
        self.wallet = None;
        self.admin_users.clear();
        self.admin_tok_inputs.clear();
        self.admin_item_results.clear();
        self.admin_item_searched = false;
        self.admin_give_target = None;
        self.lobbies.clear();
        self.lobby_name.clear();
        self.lobby_server.clear();
        self.mvm = None;
        self.view_user = None;
        self.view_user_id = None;
        self.view_profile = None;
        self.view_inv.clear();
        self.view_inv_loading = false;
        self.friend_results.clear();
        self.trade_open = false;
        self.sell_picker_open = false;
        self.sell_inv_id = None;
        game::clear_watcher_token();
        clear_session();
        if !msg.is_empty() {
            self.toast(msg);
        }
    }

    fn item_image(&mut self, ctx: &egui::Context, image: &str) -> Option<egui::TextureHandle> {
        if image.is_empty() {
            return None;
        }
        if let Some(t) = self.icons.get(image) {
            return Some(t.clone());
        }
        if !self.icon_loading.contains(image) && !self.icon_failed.contains(image) {
            self.icon_loading.insert(image.to_string());
            let url = format!("{}{}", BASE, image);
            let key = image.to_string();
            let tx = self.tx.clone();
            let ctx2 = ctx.clone();
            std::thread::spawn(move || {
                let res = fetch_bytes(&url, 20).and_then(|b| {
                    let img = image::load_from_memory(&b).map_err(|e| e.to_string())?.to_rgba8();
                    let (w, h) = img.dimensions();
                    Ok((w, h, img.into_raw()))
                });
                let _ = tx.send(Ev::Icon(key, res));
                ctx2.request_repaint();
            });
        }
        None
    }

    fn card_info(&mut self, ctx: &egui::Context, image: &str, name: &str, kind: &str, rarity: &str, desc: &str, meta: String) -> CardInfo {
        let tex = self.item_image(ctx, image);
        CardInfo {
            image: tex,
            name: name.to_string(),
            kind: kind.to_string(),
            rarity: rarity.to_string(),
            desc: desc.to_string(),
            meta,
        }
    }

    // ------------------------------------------------------------- events
    fn poll_events(&mut self, ctx: &egui::Context) {
        while let Ok(ev) = self.rx.try_recv() {
            self.refreshing = false;
            match ev {
                Ev::Auth(res) => {
                    self.auth_busy = false;
                    match res {
                        Ok(a) => {
                            if a.twofa_required || a.token.is_empty() {
                                self.auth_err.clear();
                                self.auth_info = "Введи код двухфакторной аутентификации из приложения MannCo Legacy (Профиль → Двухфакторка) или код восстановления".into();
                            } else {
                                save_session(&a.token);
                                self.token = Some(a.token);
                                let sid = a.user.steam_id.clone();
                                game::set_watcher_identity(self.token.clone(), Some(sid));
                                self.me = Some(a.user);
                                self.data_loaded = true;
                                self.auth_pass.clear();
                                self.auth_code.clear();
                                self.auth_info.clear();
                                self.auth_err.clear();
                                if let Some(d) = a.welcome_drop {
                                    self.toast(format!("Добро пожаловать! Первый дроп: {}", d.name));
                                }
                                self.last_refresh = game::now_ts();
                                self.reload_data(ctx);
                            }
                        }
                        Err(e) => self.auth_err = e,
                    }
                }
                Ev::Me(res) => match res {
                    Ok(m) => {
                        let was_none = self.me.is_none();
                        game::set_watcher_identity(self.token.clone(), Some(m.steam_id.clone()));
                        self.me = Some(m);
                        if was_none {
                            self.data_loaded = true;
                            self.last_refresh = game::now_ts();
                            self.reload_data(ctx);
                        }
                    }
                    Err(e) => {
                        if self.me.is_some() || self.data_loaded {
                            self.logout(&format!("Сессия истекла: {}", e));
                        } else {
                            self.logout("");
                        }
                    }
                },
                Ev::Profile(res) => match res {
                    Ok(m) => {
                        let hue = m.avatar_hue;
                        let nm = m.display_name.clone();
                        let sid = m.steam_id.clone();
                        let uid = m.id;
                        let av = m.avatar_updated;
                        self.me = Some(m);
                        self.profile_edit = false;
                        self.prof_new_pw.clear();
                        self.prof_new_pw2.clear();
                        self.prof_cur_pw.clear();
                        game::refresh_game_avatar(&self.game_dir, uid, &sid, hue, av);
                        self.toast(format!("Профиль сохранён: {}", nm));
                        self.simple_refresh(ctx);
                    }
                    Err(e) => self.toast(format!("Профиль: {}", e)),
                },
                Ev::Catalog(Ok(c)) => self.catalog = c,
                Ev::Inventory(Ok(i)) => self.inventory = i,
                Ev::Friends(Ok(f)) => self.friends = f,
                Ev::Trades(Ok(t)) => self.trades = t,
                Ev::Market(Ok(m)) => self.market = m,
                Ev::Servers(Ok(s)) => self.servers = s,
                Ev::MM(Ok(m)) => {
                    let prev = self.mm.as_ref().and_then(|x| x.my.as_ref()).map(|y| (y.state.clone(), y.lobby_id));
                    if let Some(my) = &m.my {
                        if my.state == "matched" && prev.as_ref().map(|p| p.1) != Some(my.lobby_id) {
                            let name = m.modes.iter().find(|x| x.id == my.mode).map(|x| x.name.clone()).unwrap_or_else(|| my.mode.clone());
                            let msg = format!("Матч найден: {} — {}", name, my.server_addr);
                            self.toast(msg);
                        }
                    }
                    self.mm = Some(m);
                }
                Ev::Contracts(Ok(cr)) => self.contracts = Some(cr),
                Ev::ContractClaim(Ok(c)) => {
                    self.contracts = Some(ContractsResp { contracts: c.contracts, server_time: c.server_time });
                    if let Some(m) = &mut self.me {
                        m.tokens = c.tokens;
                    }
                    let mut msg = if c.reward_tokens > 0 { format!("Награда: {} жетонов", c.reward_tokens) } else { "Награда получена".to_string() };
                    if !c.rewards.is_empty() {
                        msg.push_str(" + ");
                        msg.push_str(&c.rewards.iter().map(|r| r.name.clone()).collect::<Vec<_>>().join(", "));
                    }
                    self.toast(msg);
                    let t = self.token.clone();
                    self.spawn(ctx, move || Ev::Inventory(get_json::<Vec<InvItem>>(t.as_deref(), "/api/inventory")));
                    let t = self.token.clone();
                    self.spawn(ctx, move || Ev::Drops(get_json::<Drops>(t.as_deref(), "/api/drops")));
                }
                Ev::Stats(Ok(s)) => self.stats = Some(s),
                Ev::Craft(Ok(r)) => {
                    self.craft_sel.clear();
                    self.craft_open = false;
                    self.toast(format!("Скрафчено: {} ({})", r.crafted.name, rarity_ru(&r.rarity)));
                    self.reload_after_craft(ctx);
                }
                Ev::Craft(Err(e)) => self.toast(format!("Крафт: {}", e)),
                Ev::Dismantle(Ok(r)) => {
                    self.toast(format!("Разобрано: {} → +{} жетонов", r.item_name, r.tokens_gained));
                    if let Some(m) = &mut self.me {
                        m.tokens = r.tokens;
                    }
                    self.reload_after_craft(ctx);
                }
                Ev::Dismantle(Err(e)) => self.toast(format!("Разбор: {}", e)),
                Ev::Wallet(Ok(w)) => self.wallet = Some(w),
                Ev::Drops(Ok(d)) => {
                    let top = d.history.first().map(|h| h.dropped_at).unwrap_or(0.0);
                    if self.drops.is_some() && top > self.last_drop_ts && self.last_drop_ts > 0.0 {
                        if let Some(h) = d.history.first() {
                            let msg = format!("Новый дроп: {}", h.name);
                            self.toast(msg);
                        }
                        let token = self.token.clone();
                        self.spawn(ctx, {
                            let t = token.clone();
                            move || Ev::Inventory(get_json::<Vec<InvItem>>(t.as_deref(), "/api/inventory"))
                        });
                    }
                    if top > 0.0 {
                        self.last_drop_ts = top;
                    }
                    self.drops = Some(d);
                }
                Ev::UserInv(Ok(u)) => {
                    self.trade_friend_inv.insert(u.user.id, u.items);
                }
                Ev::UserInv(Err(e)) => {
                    self.trade_err = e;
                }
                Ev::Search(res) => match res {
                    Ok(r) => self.friend_results = r,
                    Err(e) => self.toast(e),
                },
                Ev::Action(res) => match res {
                    Ok(msg) => {
                        self.toast(msg);
                        self.refresh_inventory_and_market(ctx);
                        self.simple_refresh(ctx);
                        self.last_refresh = game::now_ts();
                    }
                    Err(e) => self.toast(e),
                },
                Ev::Icon(key, res) => {
                    self.icon_loading.remove(&key);
                    match res {
                        Ok((w, h, pix)) => {
                            let img = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &pix);
                            let tex = ctx.load_texture(key.clone(), img, egui::TextureOptions::LINEAR);
                            self.icons.insert(key, tex);
                        }
                        Err(_) => {
                            self.icon_failed.insert(key);
                        }
                    }
                }
                Ev::Avatar(res) => {
                    match res {
                        Ok((ver, w, h, pix)) => {
                            self.avatar_fetch_ver = 0;
                            if self.me.as_ref().map(|m| m.avatar_updated == ver).unwrap_or(false) {
                                let img = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &pix);
                                self.avatar_tex = Some(ctx.load_texture(format!("my_avatar_{}", ver), img, egui::TextureOptions::LINEAR));
                                self.avatar_tex_ver = ver;
                            }
                        }
                        Err(_) => {
                            self.avatar_fetch_ver = self.me.as_ref().map(|m| -m.avatar_updated).unwrap_or(0);
                        }
                    }
                }
                Ev::UserAvatar { key, user_id, ver, res } => {
                    self.avatar_pending.remove(&key);
                    if let Ok((w, h, pix)) = res {
                        let img = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &pix);
                        let tex = ctx.load_texture(format!("avatar_{}_{}", user_id, ver), img, egui::TextureOptions::LINEAR);
                        self.avatars.insert(user_id, (ver, tex));
                    }
                }
                Ev::AdminUsers(res) => {
                    if let Ok(list) = res {
                        self.admin_users = list;
                        if self.admin_give_target.is_none() || !self.admin_users.iter().any(|u| Some(u.id) == self.admin_give_target) {
                            self.admin_give_target = self.admin_users.first().map(|u| u.id);
                        }
                    }
                }
                Ev::Lobbies(res) => {
                    if let Ok(list) = res {
                        self.lobbies = list;
                    }
                }
                Ev::Mvm(res) => {
                    match res {
                        Ok(d) => self.mvm = Some(d),
                        Err(_) => { /* keep old */ }
                    }
                }
                Ev::MvmAdvance(res) => {
                    match res {
                        Ok(v) => {
                            if v.finished {
                                if let Some(r) = &v.my_reward {
                                    let cos = r.cosmetic.as_ref().map(|x| x.name.clone()).unwrap_or_default();
                                    let wp = r.weapon.as_ref().map(|x| x.name.clone()).unwrap_or_default();
                                    let g = if r.golden { " ★ ЗОЛОТО" } else { "" };
                                    self.toast(format!("Операция пройдена! +{} жетонов, шапка: {}, оружие: {}{}", r.tokens, cos, wp, g));
                                } else {
                                    self.toast("Операция пройдена! Награды выданы участникам лобби");
                                }
                            } else if v.advanced {
                                self.toast("Карта пройдена — загружается следующая карта операции");
                            }
                            self.refresh_inventory_and_market(ctx);
                            self.simple_refresh(ctx);
                            self.last_refresh = game::now_ts();
                        }
                        Err(e) => self.toast(e),
                    }
                }
                Ev::ViewInv(res) => {
                    self.view_inv_loading = false;
                    match res {
                        Ok(u) => {
                            self.view_user = Some(u.user);
                            self.view_profile = Some(u.profile);
                            self.view_inv = u.items;
                            self.view_inv_page = 0;
                        }
                        Err(e) => self.toast(e),
                    }
                }
                Ev::LauncherInfo(res) => {
                    self.update_downloading = false;
                    if let Ok(info) = res {
                        #[cfg(not(target_os = "windows"))]
                        let _ = &info;
                        #[cfg(target_os = "windows")]
                        if self.pending_update.is_none() {
                            self.update_checked = true;
                            if version_gt(&info.version, LAUNCHER_VERSION) {
                                self.update_downloading = true;
                                self.toast(format!("Найдено обновление {} — скачиваю…", info.version));
                                let url = if info.exe.starts_with("http") { info.exe.clone() } else { format!("{}{}", BASE, info.exe) };
                                let expected = info.sha256.to_lowercase();
                                self.spawn(ctx, move || {
                                    let r = fetch_bytes(&url, 180).and_then(|b| {
                                        if !expected.is_empty() {
                                            let got = hex::encode(Sha256::digest(&b));
                                            if got != expected { return Err("хэш обновления не совпадает".to_string()); }
                                        }
                                        let dir = game::data_dir().join("update");
                                        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
                                        let p = dir.join("MannCoLegacy.new.exe");
                                        std::fs::write(&p, &b).map_err(|e| e.to_string())?;
                                        Ok(p.display().to_string())
                                    });
                                    Ev::UpdateReady(r)
                                });
                            }
                        }
                    }
                }
                Ev::Forum(res) => {
                    if let Ok(f) = res {
                        self.forum_threads = f;
                    }
                }
                Ev::ForumThread(res) => {
                    if let Ok(t) = res {
                        if self.forum_open_id == Some(t.id) {
                            self.forum_open = Some(t);
                        }
                    }
                }
                Ev::ForumAction(res) => {
                    match res {
                        Ok(msg) => {
                            if !msg.is_empty() { self.toast(msg); }
                            self.forum_load(ctx);
                        }
                        Err(e) => self.toast(format!("Ошибка: {}", e)),
                    }
                }
                Ev::Chats(res) => {
                    if let Ok(c) = res {
                        self.chat_unread = c.unread_total;
                        self.chats = c;
                    }
                }
                Ev::ChatThread(res) => {
                    if let Ok(t) = res {
                        let matches = t.user.as_ref().map(|u| Some(u.id) == self.chat_open_id).unwrap_or(false);
                        if matches && self.chat_open_id.is_some() {
                            let prev_len = self.chat_open.as_ref().map(|x| x.messages.len()).unwrap_or(0);
                            if t.messages.len() != prev_len {
                                self.chat_scroll = true;
                            }
                            self.chat_open = Some(t);
                        }
                        let tk = self.token.clone();
                        self.spawn(ctx, move || Ev::Chats(get_json::<ChatsResp>(tk.as_deref(), "/api/chats")));
                    }
                }
                Ev::ChatAction(res) => {
                    match res {
                        Ok(msg) => {
                            if !msg.is_empty() { self.toast(msg); }
                            self.chats_load(ctx);
                        }
                        Err(e) => self.toast(format!("Ошибка: {}", e)),
                    }
                }
                Ev::ChatSearch(res) => {
                    match res {
                        Ok(list) => self.chat_search_results = list,
                        Err(e) => self.toast(format!("Ошибка: {}", e)),
                    }
                }
                Ev::UpdateReady(res) => {
                    self.update_downloading = false;
                    match res {
                        Ok(path) => {
                            self.pending_update = Some(path);
                            if !game::is_game_running() {
                                self.apply_update(ctx);
                            } else {
                                self.toast("Обновление скачано — применится после закрытия игры");
                            }
                        }
                        Err(e) => self.toast(format!("Ошибка обновления: {}", e)),
                    }
                }
                _ => {}
            }
        }
    }

    fn apply_update(&mut self, ctx: &egui::Context) {
        #[cfg(not(target_os = "windows"))]
        {
            let _ = ctx;
            self.pending_update = None;
            return;
        }
        let Some(newp) = self.pending_update.take() else { return; };
        let Ok(exe) = std::env::current_exe() else { return; };
        let target = exe.display().to_string();
        let pid = std::process::id();
        let q = |s: &str| s.replace('\'', "''");
        let ps = format!(
            "try {{ Wait-Process -Id {} -Timeout 25 -ErrorAction SilentlyContinue }} catch {{}}; for ($i=0; $i -lt 80; $i++) {{ try {{ Copy-Item -LiteralPath '{}' -Destination '{}' -Force -ErrorAction Stop; Start-Process -FilePath '{}'; exit 0 }} catch {{ Start-Sleep -Milliseconds 300 }} }}",
            pid, q(&newp), q(&target), q(&target)
        );
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            let _ = std::process::Command::new("powershell")
                .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &ps])
                .creation_flags(0x08000000)
                .spawn();
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        std::process::exit(0);
    }

    fn handle_job_completion(&mut self) {
        let job = self.job.lock().map(|j| j.clone()).unwrap_or_default();
        if job.seq != self.job_seq_seen {
            self.job_seq_seen = job.seq;
            if job.done && !job.active {
                if let Some(err) = &job.error {
                    self.toast(format!("Ошибка: {}", err));
                } else if let Some(r) = &job.result {
                    if job.jtype == "check" {
                        if r.up_to_date {
                            self.toast(format!("Все файлы на месте (проверено {})", r.checked));
                        } else {
                            self.toast(format!("Не хватает: {}, повреждено: {} — нажми «Скачать / обновить игру»", r.missing, r.corrupt));
                        }
                    } else if job.jtype == "install" {
                        if r.up_to_date {
                            self.toast("Обновлений нет — игра актуальна");
                        } else {
                            self.toast(format!("Установлено файлов: {}", r.installed));
                        }
                    }
                }
            }
        }
    }

    // ------------------------------------------------------------- auth UI
    fn ui_login(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(COL_BG))
            .show(ctx, |ui| {
                let h = ui.available_height();
                ui.vertical_centered(|ui| {
                    ui.add_space((h - 420.0).max(24.0) * 0.35);
                    egui::Frame::none()
                        .fill(COL_PANEL)
                        .stroke(Stroke::new(1.0, COL_LINE))
                        .rounding(Rounding::same(14.0))
                        .inner_margin(Margin::same(26.0))
                        .show(ui, |ui| {
                            ui.set_width(360.0);
                            if let Some(logo) = self.tf2_logo.clone() {
                                ui.vertical_centered(|ui| {
                                    draw_logo(ui, &logo, 52.0);
                                    ui.add_space(8.0);
                                    ui.label(semibold("MannCo Legacy", 15.0, COL_TEXT));
                                    ui.label(RichText::new("Свой Steam для Team Fortress 2 · 2015").size(10.5).color(COL_MUTED));
                                });
                            }
                            ui.add_space(16.0);
                            ui.horizontal(|ui| {
                                let w = (ui.available_width() - 8.0) / 2.0;
                                let login_active = self.auth_mode == 0;
                                let r1 = tf_btn_sized(ui, "Вход", if login_active { TfBtn::Primary } else { TfBtn::Ghost }, true, Some(egui::vec2(w, 34.0)));
                                if r1.clicked() {
                                    self.auth_mode = 0;
                                    self.auth_err.clear();
                                    self.auth_info.clear();
                                }
                                let reg_active = self.auth_mode == 1;
                                let r2 = tf_btn_sized(ui, "Регистрация", if reg_active { TfBtn::Primary } else { TfBtn::Ghost }, true, Some(egui::vec2(w, 34.0)));
                                if r2.clicked() {
                                    self.auth_mode = 1;
                                    self.auth_err.clear();
                                    self.auth_info.clear();
                                }
                            });
                            ui.add_space(10.0);
                            ui.label(RichText::new("Логин").size(11.0).color(COL_MUTED));
                            ui.add(egui::TextEdit::singleline(&mut self.auth_user).hint_text("например, lesad").desired_width(f32::INFINITY));
                            if self.auth_mode == 1 {
                                ui.add_space(4.0);
                                ui.label(RichText::new("Ник в игре").size(11.0).color(COL_MUTED));
                                ui.add(egui::TextEdit::singleline(&mut self.auth_display).hint_text("как тебя звать в TF2").desired_width(f32::INFINITY));
                            }
                            ui.add_space(4.0);
                            ui.label(RichText::new("Пароль").size(11.0).color(COL_MUTED));
                            let pass_edit = egui::TextEdit::singleline(&mut self.auth_pass).password(true).desired_width(f32::INFINITY);
                            let pass_resp = ui.add(pass_edit);
                            if self.auth_mode == 0 {
                                ui.add_space(4.0);
                                ui.label(RichText::new("Код 2FA (если включена)").size(11.0).color(COL_MUTED));
                                ui.add(egui::TextEdit::singleline(&mut self.auth_code).hint_text("6 цифр из приложения MannCo Legacy или код восстановления").desired_width(f32::INFINITY));
                            }
                            ui.add_space(8.0);
                            let enter = pass_resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                            ui.add_space(4.0);
                            let btn_text = if self.auth_busy {
                                "Подождите…"
                            } else if self.auth_mode == 0 {
                                "Войти"
                            } else {
                                "Создать аккаунт"
                            };
                            let clicked = tf_btn_sized(ui, btn_text, TfBtn::Primary, !self.auth_busy, Some(egui::vec2(ui.available_width(), 40.0))).clicked() || enter;
                            if clicked && !self.auth_busy {
                                self.submit_auth(ctx);
                            }
                            if !self.auth_err.is_empty() {
                                ui.add_space(4.0);
                                ui.label(RichText::new(&self.auth_err).size(11.5).color(COL_BAD));
                            }
                            if !self.auth_info.is_empty() {
                                ui.add_space(4.0);
                                ui.label(RichText::new(&self.auth_info).size(11.5).color(COL_ACCENT));
                            }
                            ui.add_space(10.0);
                            ui.label(RichText::new("При регистрации: 500 жетонов и первый дроп сразу").size(10.5).color(COL_MUTED));
                        });
                });
            });
    }

    fn submit_auth(&mut self, ctx: &egui::Context) {
        let username = self.auth_user.trim().to_string();
        let password = self.auth_pass.clone();
        let code = self.auth_code.trim().to_string();
        let display = self.auth_display.trim().to_string();
        if username.is_empty() || password.is_empty() {
            self.auth_err = "Заполни логин и пароль".into();
            return;
        }
        self.auth_busy = true;
        self.auth_err.clear();
        let mode = self.auth_mode;
        self.spawn(ctx, move || {
            let res = if mode == 0 {
                let mut body = serde_json::json!({"username": username, "password": password});
                if !code.is_empty() {
                    body["code"] = serde_json::Value::String(code);
                }
                post_json::<AuthResp>(None, "/api/login", body)
            } else {
                let mut body = serde_json::json!({"username": username, "password": password});
                if !display.is_empty() {
                    body["display_name"] = serde_json::Value::String(display);
                }
                post_json::<AuthResp>(None, "/api/register", body)
            };
            Ev::Auth(res)
        });
    }

    // ------------------------------------------------------------- top bar
    fn ui_topbar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("topbar")
            .frame(egui::Frame::none().fill(COL_PANEL).inner_margin(Margin::symmetric(14.0, 9.0)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if let Some(logo) = self.tf2_logo.clone() {
                        draw_logo(ui, &logo, 25.0);
                    }
                    ui.add_space(4.0);
                    let inc_trades = self.trades.incoming.len();
                    let inc_friends = self.friends.incoming.len();
                    ui.spacing_mut().item_spacing = egui::vec2(4.0, 3.0);
                    ui.spacing_mut().button_padding = egui::vec2(6.0, 4.0);
                    let is_admin = self.me.as_ref().map(|m| m.is_admin).unwrap_or(false);
                    for (tab, label) in TABS {
                        if tab == Tab::Admin && !is_admin { continue; }
                        let active = self.tab == tab;
                        let resp = tf_btn_sized(ui, label, if active { TfBtn::Primary } else { TfBtn::Ghost }, true, None);
                        if resp.clicked() {
                            self.tab = tab;
                        }
                        // бейдж
                        if tab == Tab::Trades && inc_trades > 0 {
                            ui.label(RichText::new(format!("({})", inc_trades)).size(11.5).color(COL_ACCENT2));
                        } else if tab == Tab::Friends && inc_friends > 0 {
                            ui.label(RichText::new(format!("({})", inc_friends)).size(11.5).color(COL_ACCENT2));
                        } else if tab == Tab::Chats && self.chat_unread > 0 {
                            ui.label(RichText::new(format!("({})", self.chat_unread)).size(11.5).color(COL_ACCENT2));
                        }
                        ui.add_space(2.0);
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if b_ghost(ui, "Выйти").clicked() {
                            let token = self.token.clone();
                            if let Some(t) = token {
                                let _ = delete_json::<serde_json::Value>(Some(&t), "/api/logout");
                            }
                            self.logout("");
                        }
                        if let Some(me) = self.me.clone() {
                            self.draw_avatar(ui, ctx, me.id, &me.display_name, me.avatar_hue, me.avatar_updated, 26.0, 7.0, 11.5);
                            ui.label(RichText::new(&me.display_name).size(12.0).color(COL_TEXT));
                            ui.add_space(10.0);
                            ui.label(RichText::new(me.tokens.to_string()).strong().size(12.5).color(COL_ACCENT2));
                            let (rect2, _) = ui.allocate_exact_size(egui::vec2(12.0, 12.0), egui::Sense::hover());
                            ui.painter().circle_filled(rect2.center(), 5.5, COL_ACCENT2);
                            ui.painter().circle_stroke(rect2.center(), 3.0, Stroke::new(1.0, Color32::from_rgb(0xa9, 0x7a, 0x26)));
                        }
                    });
                });
            });
    }

    // ------------------------------------------------------------- tabs
    fn ui_play(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let job = self.job.lock().map(|j| j.clone()).unwrap_or_default();
        let manifest = game::cached_manifest();
        let game_dir = self.game_dir.clone();
        let has_game = game::game_exe_exists(&game_dir);
        let running = self.game_running;

        egui::Frame::none()
            .fill(COL_CARD)
            .stroke(Stroke::new(1.0, Color32::from_rgb(0x5a, 0x46, 0x36)))
            .rounding(Rounding::same(12.0))
            .inner_margin(Margin::same(16.0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(semibold("MannCo Legacy Launcher", 14.5, COL_TEXT));
                            ui.label(RichText::new(format!("v{}", LAUNCHER_VERSION)).size(10.5).color(COL_MUTED));
                        });
                        ui.label(
                            RichText::new(format!(
                                "Папка игры: {}  ·  {}",
                                game_dir,
                                if has_game { "игра найдена" } else { "игра не найдена" }
                            ))
                            .size(11.0)
                            .color(if has_game { COL_OK } else { COL_BAD }),
                        );
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if b_normal(ui, "Открыть папку").clicked() {
                            game::open_folder(&game_dir);
                        }
                        if tf_btn_sized(ui, "Сменить папку", TfBtn::Normal, !job.active, None).clicked() {
                            if let Some(dir) = rfd::FileDialog::new().set_directory(&game_dir).pick_folder() {
                                let p = dir.display().to_string();
                                game::save_game_dir(&p);
                                self.game_dir = p;
                            }
                        }
                    });
                });
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    let play_enabled = !job.active && !running && has_game;
                    let play_label = if running { "Игра запущена" } else { "ИГРАТЬ" };
                    if tf_btn_sized(ui, play_label, TfBtn::Primary, play_enabled, Some(egui::vec2(150.0, 42.0))).clicked() {
                        match game::launch_game(&game_dir, self.token.as_deref()) {
                            Ok(_) => {
                                self.toast("Запускаю Team Fortress 2…");
                                self.game_running = true;
                            }
                            Err(e) => self.toast(e),
                        }
                    }
                    if tf_btn_sized(ui, "Проверить файлы", TfBtn::Normal, !job.active, Some(egui::vec2(0.0, 42.0))).clicked()
                    {
                        game::spawn_check(self.job.clone(), true);
                        self.job_seq_seen = self.job.lock().map(|j| j.seq).unwrap_or(0);
                    }
                    if tf_btn_sized(ui, "Скачать / обновить игру", TfBtn::Normal, !job.active, Some(egui::vec2(0.0, 42.0))).clicked()
                    {
                        game::spawn_install(self.job.clone());
                        self.job_seq_seen = self.job.lock().map(|j| j.seq).unwrap_or(0);
                    }
                    let minfo = match &manifest {
                        Some(m) => format!("Манифест: {} · {} файлов · {}", m.version, m.files.len(), fmt_bytes(m.total_size)),
                        None => "Манифест: ещё не загружен".into(),
                    };
                    ui.label(RichText::new(minfo).size(11.0).color(COL_MUTED));
                });
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("DirectX:").size(11.0).color(COL_MUTED));
                    let cur = self.dxlevel.clone();
                    let mut sel = cur.clone();
                    egui::ComboBox::from_id_source("dxlevel_cb").selected_text(dx_label(&cur)).width(240.0).show_ui(ui, |ui| {
                        for (val, lab) in DX_OPTIONS {
                            if ui.selectable_label(sel == *val, *lab).clicked() {
                                sel = (*val).to_string();
                            }
                        }
                    });
                    if sel != self.dxlevel {
                        self.dxlevel = sel.clone();
                        game::save_dxlevel(&sel);
                    }
                    ui.label(RichText::new("версия DirectX для запуска TF2 (Windows; применится при следующем запуске)").size(10.0).color(COL_MUTED));
                });
                // прогресс / результат
                ui.add_space(8.0);
                if job.active {
                    let label = if job.phase == "check" {
                        format!("Проверка файлов: {} / {}", job.current, job.total)
                    } else if job.phase == "download" {
                        format!(
                            "{} — {} / {}",
                            job.message,
                            fmt_bytes(job.bytes_done),
                            fmt_bytes(job.bytes_total)
                        )
                    } else if job.phase == "extract" {
                        format!("Установка файлов: {} / {}", job.current, job.total)
                    } else {
                        job.message.clone()
                    };
                    ui.label(RichText::new(label).size(11.5).strong());
                    if !job.file.is_empty() {
                        ui.label(RichText::new(&job.file).size(11.5).color(COL_MUTED));
                    }
                    let frac = if job.phase == "download" && job.bytes_total > 0 {
                        job.bytes_done as f32 / job.bytes_total as f32
                    } else if job.total > 0 {
                        job.current as f32 / job.total as f32
                    } else {
                        0.0
                    };
                    ui.add(egui::ProgressBar::new(frac.clamp(0.0, 1.0)).desired_width(560.0).fill(COL_ACCENT));
                } else if let Some(err) = &job.error {
                    ui.label(RichText::new(format!("Ошибка: {}", err)).size(11.5).color(COL_BAD));
                } else if let Some(r) = &job.result {
                    if job.jtype == "check" {
                        if r.up_to_date {
                            ui.label(RichText::new(format!("Файлы в порядке: проверено {} файлов, версия {}", r.checked, r.version)).size(11.5).color(COL_OK));
                        } else {
                            ui.label(
                                RichText::new(format!(
                                    "Не хватает файлов: {}, повреждено: {} (нужно докачать {}) — нажми «Скачать / обновить игру»",
                                    r.missing, r.corrupt, fmt_bytes(r.need_bytes)
                                ))
                                .size(11.5)
                                .color(COL_ACCENT2),
                            );
                        }
                    } else if job.jtype == "install" {
                        if r.up_to_date {
                            ui.label(RichText::new(format!("Обновлений нет — игра актуальна (версия {})", r.version)).size(11.5).color(COL_OK));
                        } else {
                            ui.label(RichText::new(format!("Установлено файлов: {} (паки: {})", r.installed, r.packs.join(", "))).size(11.5).color(COL_OK));
                        }
                    }
                } else {
                    ui.label(RichText::new("Проверка файлов ещё не запускалась.").size(11.0).color(COL_MUTED));
                }
            });

        section_title(ui, "Серверы", None);
        let servers = self.servers.clone();
        for s in &servers {
            egui::Frame::none()
                .fill(COL_CARD)
                .stroke(Stroke::new(1.0, COL_LINE))
                .rounding(Rounding::same(10.0))
                .inner_margin(Margin::same(12.0))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                let (r, _) = ui.allocate_exact_size(egui::vec2(9.0, 9.0), egui::Sense::hover());
                                ui.painter().circle_filled(r.center(), 4.5, if s.online { COL_OK } else { Color32::from_rgb(0x80, 0x50, 0x48) });
                                ui.label(RichText::new(if s.online { s.name.clone() } else { s.title.clone() }).strong().size(13.0));
                                if s.online {
                                    ui.label(RichText::new(format!("{} · {}/{} · v{}", s.map, s.players, s.max_players, s.version)).size(11.0).color(COL_MUTED));
                                }
                            });
                            ui.label(RichText::new(format!("{}  {}", s.addr, s.note)).size(10.5).color(COL_MUTED));
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if s.online {
                                let cmd = format!("connect {}", s.addr);
                                if b_primary(ui, "Копировать connect").clicked() {
                                    ctx.copy_text(cmd);
                                    self.toast("Команда connect скопирована");
                                }
                            }
                        });
                    });
                });
            ui.add_space(6.0);
        }
        // ---- поиск матча ----
        ui.add_space(16.0);
        ui.label(semibold("Поиск матча", 14.5, COL_TEXT));
        ui.add_space(6.0);
        let mm = self.mm.clone().unwrap_or_default();
        if let Some(my) = &mm.my {
            if my.state == "matched" {
                egui::Frame::none()
                    .fill(COL_CARD)
                    .stroke(Stroke::new(1.0, Color32::from_rgb(0x5a, 0x46, 0x36)))
                    .rounding(Rounding::same(10.0))
                    .inner_margin(Margin::same(14.0))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        let mode_name = mm.modes.iter().find(|x| x.id == my.mode).map(|x| x.name.clone()).unwrap_or_else(|| my.mode.clone());
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(semibold(&format!("Матч найден: {}", mode_name), 13.0, COL_TEXT));
                                ui.label(RichText::new(format!("Лобби: {} игроков · {}", my.members.len(), my.server_addr)).size(11.0).color(COL_MUTED));
                                let names: Vec<String> = my.members.iter().map(|u| u.display_name.clone()).collect();
                                ui.label(RichText::new(format!("В лобби: {}", names.join(", "))).size(11.0).color(COL_MUTED));
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if b_primary(ui, "Подключиться к матчу").clicked() {
                                    let addr = my.server_addr.clone();
                                    match game::launch_game_at(&self.game_dir, self.token.as_deref(), &addr) {
                                        Ok(_) => self.toast("Подключаюсь к матчу…".to_string()),
                                        Err(e) => self.toast(e),
                                    }
                                }
                                if b_ghost(ui, "Копировать connect").clicked() {
                                    ctx.copy_text(format!("connect {}", my.server_addr));
                                    self.toast("Команда connect скопирована");
                                }
                                if b_ghost(ui, "Выйти из лобби").clicked() {
                                    self.mm_leave(ctx);
                                }
                            });
                        });
                    });
                ui.add_space(8.0);
            } else if my.state == "queued" {
                let mode_name = mm.modes.iter().find(|x| x.id == my.mode).map(|x| x.name.clone()).unwrap_or_else(|| my.mode.clone());
                let left = (my.ready_at - game::now_ts()).max(0.0).ceil() as i64;
                egui::Frame::none()
                    .fill(COL_CARD)
                    .stroke(Stroke::new(1.0, Color32::from_rgb(0x8a, 0x46, 0x22)))
                    .rounding(Rounding::same(10.0))
                    .inner_margin(Margin::same(14.0))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(semibold(&format!("Идёт поиск матча: {}", mode_name), 13.0, COL_TEXT));
                                ui.label(RichText::new(format!("Подбираем сервер и игроков… {} сек · в очереди {}", left, my.in_queue)).size(11.0).color(COL_MUTED));
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if b_danger(ui, "Отменить поиск").clicked() {
                                    self.mm_leave(ctx);
                                }
                            });
                        });
                    });
                ui.add_space(8.0);
            }
        }
        let queued_mode: Option<String> = mm.my.as_ref().filter(|m| m.state == "queued").map(|m| m.mode.clone());
        let modes = mm.modes.clone();
        for m in &modes {
            egui::Frame::none()
                .fill(COL_CARD)
                .stroke(Stroke::new(1.0, COL_LINE))
                .rounding(Rounding::same(10.0))
                .inner_margin(Margin::same(14.0))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(semibold(&m.name, 13.0, COL_TEXT));
                            ui.label(RichText::new(&m.desc).size(11.0).color(COL_MUTED));
                            ui.label(
                                RichText::new(format!("до {} игроков · {} · в очереди {} · поиск ~{:.0} сек", m.needed, m.server, m.in_queue, if m.wait > 0.0 { m.wait } else { 5.0 }))
                                    .size(11.0)
                                    .color(COL_MUTED),
                            );
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let mine = queued_mode.as_deref() == Some(m.id.as_str());
                            if mine {
                                if b_danger(ui, "Отменить поиск").clicked() {
                                    self.mm_leave(ctx);
                                }
                            } else {
                                let other = queued_mode.is_some();
                                ui.add_enabled_ui(!other, |ui| {
                                    if b_primary(ui, "Найти матч").clicked() {
                                        self.mm_join(ctx, &m.id);
                                    }
                                });
                            }
                        });
                    });
                });
            ui.add_space(6.0);
        }
    }

    fn pager(ui: &mut egui::Ui, page: &mut usize, total: usize, per: usize) {
        let pages = ((total + per - 1) / per).max(1);
        if *page >= pages { *page = pages - 1; }
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if tf_btn_sized(ui, "Назад", TfBtn::Normal, *page > 0, None).clicked() && *page > 0 {
                *page -= 1;
            }
            ui.label(RichText::new(format!("Стр. {} из {} · {} предм.", *page + 1, pages, total)).size(11.0).color(COL_MUTED));
            if tf_btn_sized(ui, "Далее", TfBtn::Normal, *page + 1 < pages, None).clicked() && *page + 1 < pages {
                *page += 1;
            }
        });
    }

    // ------------------------------------------------------------- mvm
    fn mvm_advance(&mut self, ctx: &egui::Context, id: i64) {
        let token = self.token.clone();
        self.spawn(ctx, move || {
            Ev::MvmAdvance(post_json::<MvmAdvance>(token.as_deref(), &format!("/api/mvm/lobbies/{}/advance", id), serde_json::json!({})))
        });
    }

    fn ui_mvm(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.horizontal(|ui| {
            ui.label(semibold("MvM", 18.0, COL_TEXT));
            ui.label(RichText::new("операции против роботов · все карты операции → награды всем участникам").size(11.0).color(COL_MUTED));
        });
        ui.add_space(6.0);
        let Some(data) = self.mvm.clone() else {
            ui.label(RichText::new("Загрузка MvM…").size(12.0).color(COL_MUTED));
            return;
        };
        let is_admin = self.me.as_ref().map(|m| m.is_admin).unwrap_or(false);
        if is_admin {
            if self.mvm_op.is_empty() || !data.operations.iter().any(|o| o.id == self.mvm_op) {
                self.mvm_op = data.operations.first().map(|o| o.id.clone()).unwrap_or_default();
            }
            egui::Frame::none().fill(COL_CARD).stroke(Stroke::new(1.0, COL_LINE)).rounding(Rounding::same(10.0)).inner_margin(Margin::same(12.0)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(semibold("Создать MvM-лобби", 13.5, COL_TEXT));
                ui.horizontal_wrapped(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.mvm_name).hint_text("Название лобби").desired_width(200.0));
                    let cur_label = data.operations.iter().find(|o| o.id == self.mvm_op).map(|o| {
                        format!("{} · {}", o.title, o.maps.iter().map(|m| m.map_title.clone()).collect::<Vec<_>>().join(" → "))
                    }).unwrap_or_else(|| "выбери операцию".into());
                    let cur_id = self.mvm_op.clone();
                    egui::ComboBox::from_id_source("mvm_op_sel").selected_text(cur_label).width(390.0).show_ui(ui, |ui| {
                        for o in &data.operations {
                            let label = format!("{} · {}", o.title, o.maps.iter().map(|m| m.map_title.clone()).collect::<Vec<_>>().join(" → "));
                            if ui.selectable_label(o.id == cur_id, label).clicked() {
                                self.mvm_op = o.id.clone();
                            }
                        }
                    });
                    ui.label(RichText::new("Мест:").size(11.0).color(COL_MUTED));
                    ui.add(egui::TextEdit::singleline(&mut self.mvm_max).desired_width(36.0));
                    if b_primary(ui, "Создать лобби").clicked() {
                        let name = self.mvm_name.trim().to_string();
                        let op = self.mvm_op.clone();
                        let maxp: i64 = self.mvm_max.trim().parse().unwrap_or(6).max(1).min(6);
                        if name.len() < 2 { self.toast("Введи название лобби (минимум 2 символа)"); }
                        else if op.is_empty() { self.toast("Выбери операцию"); }
                        else {
                            self.mvm_name.clear();
                            self.action(ctx, move |tk| post_json::<serde_json::Value>(tk, "/api/mvm/lobbies", serde_json::json!({"name": name, "operation": op, "max_players": maxp})).map(|_| "MvM-лобби создано — сервер запускается".to_string()));
                        }
                    }
                });
                ui.label(RichText::new(format!("Пройди все карты операции. После последней карты все участники лобби получают +{} жетонов, случайную MvM-шапку и случайное оружие; шанс золотого предмета — {:.0}%.", data.reward_tokens, data.golden_chance * 100.0)).size(10.5).color(COL_MUTED));
            });
        } else {
            ui.label(RichText::new("Создавать MvM-лобби и запускать сервер может админ. Присоединяйся к открытому лобби ниже.").size(11.5).color(COL_MUTED));
        }
        ui.add_space(8.0);
        section_title(ui, "Открытые MvM-лобби", Some(data.lobbies.len()));
        if data.lobbies.is_empty() {
            empty_box(ui, "Открытых MvM-лобби нет. Создай первое и выбери операцию!");
        }
        for l in data.lobbies.clone() {
            let bots = &l.bots;
            let used = l.total_used.max(l.member_count + l.bots_count);
            let full = used >= l.max_players;
            let prog = l.progress.min((l.total_maps - 1).max(0));
            egui::Frame::none().fill(COL_CARD).stroke(Stroke::new(1.0, COL_LINE)).rounding(Rounding::same(10.0)).inner_margin(Margin::same(12.0)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(semibold(&l.name, 13.5, COL_TEXT));
                    ui.label(RichText::new(&l.operation_label).size(10.5).color(COL_ACCENT2));
                    ui.label(RichText::new(format!("Карта {} из {}", prog + 1, l.total_maps.max(1))).size(10.5).color(COL_TEXT));
                    let srv = &l.server;
                    ui.label(RichText::new(format!("{} · {} · {}/{} мест", l.current_map, if srv.online { "онлайн" } else { "офлайн" }, used, l.max_players)).size(10.5).color(COL_MUTED));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if let Some(o) = &l.owner { ui.label(RichText::new(format!("владелец: {}", o.display_name)).size(10.5).color(COL_MUTED)); }
                    });
                });
                ui.horizontal_wrapped(|ui| {
                    for (i, m) in l.map_sequence.iter().enumerate() {
                        let cur = i as i64 == prog;
                        let prefix = if m.done { "✓ " } else if cur { "▶ " } else { "" };
                        let color = if cur { COL_ACCENT2 } else if m.done { COL_OK } else { COL_MUTED };
                        ui.label(RichText::new(format!("{}{} · {}", prefix, m.map_title, m.mission_title)).size(10.5).color(color));
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("Люди:").size(10.5).color(COL_MUTED));
                    let names: Vec<String> = l.members.iter().map(|m| m.display_name.clone()).collect();
                    ui.label(RichText::new(names.join(", ")).size(11.0).color(COL_TEXT));
                    if !bots.is_empty() {
                        ui.label(RichText::new("Боты:").size(10.5).color(COL_MUTED));
                        for b in bots {
                            ui.label(RichText::new(format!("{} ({})", b.name, b.class_label)).size(11.0).color(Color32::from_rgb(0x9f, 0xb8, 0xd8)));
                            if l.is_owner && b_ghost(ui, "✕").clicked() {
                                let (lid, bid) = (l.id, b.id);
                                self.action(ctx, move |tk| post_json::<serde_json::Value>(tk, &format!("/api/mvm/lobbies/{}/bots/{}/delete", lid, bid), serde_json::json!({})).map(|_| "Бот убран".to_string()));
                            }
                        }
                    }
                });
                if l.is_owner {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new("Добавить бота:").size(10.5).color(COL_MUTED));
                        let classes: Vec<MvmClass> = if l.classes.is_empty() {
                            vec![
                                MvmClass { id: "scout".into(), label: "Разведчик".into() },
                                MvmClass { id: "soldier".into(), label: "Солдат".into() },
                                MvmClass { id: "pyro".into(), label: "Поджигатель".into() },
                                MvmClass { id: "demoman".into(), label: "Подрывник".into() },
                                MvmClass { id: "heavy".into(), label: "Пулемётчик".into() },
                                MvmClass { id: "engineer".into(), label: "Инженер".into() },
                                MvmClass { id: "medic".into(), label: "Медик".into() },
                                MvmClass { id: "sniper".into(), label: "Снайпер".into() },
                                MvmClass { id: "spy".into(), label: "Шпион".into() },
                            ]
                        } else { l.classes.clone() };
                        if !classes.iter().any(|c| c.id == self.mvm_bot_class) {
                            self.mvm_bot_class = classes.first().map(|c| c.id.clone()).unwrap_or_else(|| "scout".into());
                        }
                        let cur_cls = self.mvm_bot_class.clone();
                        let cur_label = classes.iter().find(|c| c.id == cur_cls).map(|c| c.label.clone()).unwrap_or_default();
                        egui::ComboBox::from_id_source(format!("mvm_bot_cls_{}", l.id)).selected_text(cur_label).width(140.0).show_ui(ui, |ui| {
                            for c in &classes {
                                if ui.selectable_label(c.id == cur_cls, &c.label).clicked() { self.mvm_bot_class = c.id.clone(); }
                            }
                        });
                        ui.add(egui::TextEdit::singleline(&mut self.mvm_bot_name).hint_text("Имя (необяз.)").desired_width(130.0));
                        let add_btn = ui.add_enabled(!full, egui::Button::new(RichText::new("Добавить бота").size(11.0).color(if full { COL_MUTED } else { COL_ACCENT2 })));
                        if add_btn.clicked() {
                            let lid = l.id;
                            let cls = self.mvm_bot_class.clone();
                            let nm = self.mvm_bot_name.trim().to_string();
                            self.mvm_bot_name.clear();
                            self.action(ctx, move |tk| post_json::<serde_json::Value>(tk, &format!("/api/mvm/lobbies/{}/bots", lid), serde_json::json!({"class_name": cls, "name": nm})).map(|_| "Бот добавлен в лобби".to_string()));
                        }
                        if full { ui.label(RichText::new("нет свободных мест").size(10.5).color(COL_MUTED)); }
                    });
                }
                if l.is_member {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("connect {}", l.server_addr)).size(11.0).color(COL_TEXT));
                        if b_normal(ui, "Скопировать").clicked() {
                            ctx.copy_text(format!("connect {}", l.server_addr));
                            self.toast("Скопировано");
                        }
                        if b_primary(ui, "Играть на этом сервере").clicked() {
                            match game::launch_game_at(&self.game_dir, self.token.as_deref(), &l.server_addr) {
                                Ok(_) => self.toast("Запускаю игру…"),
                                Err(e) => self.toast(e),
                            }
                        }
                    });
                }
                ui.horizontal_wrapped(|ui| {
                    let lid = l.id;
                    if l.is_member {
                        if l.is_owner {
                            if b_danger(ui, "Закрыть лобби").clicked() {
                                self.action(ctx, move |tk| post_json::<serde_json::Value>(tk, &format!("/api/lobbies/{}/close", lid), serde_json::json!({})).map(|_| "Лобби закрыто".to_string()));
                            }
                        } else if b_ghost(ui, "Выйти из лобби").clicked() {
                            self.action(ctx, move |tk| post_json::<serde_json::Value>(tk, &format!("/api/lobbies/{}/leave", lid), serde_json::json!({})).map(|_| "Вышел из лобби".to_string()));
                        }
                    } else if full {
                        ui.label(RichText::new("Лобби заполнено").size(11.0).color(COL_MUTED));
                    } else if b_primary(ui, "Присоединиться").clicked() {
                        self.action(ctx, move |tk| post_json::<serde_json::Value>(tk, &format!("/api/lobbies/{}/join", lid), serde_json::json!({})).map(|_| "Ты в лобби".to_string()));
                    }
                    if l.is_owner && l.can_advance {
                        let label = if prog + 1 < l.total_maps { "Карта пройдена → следующая" } else { "Завершить операцию и получить награды" };
                        if b_primary(ui, label).clicked() {
                            self.mvm_advance(ctx, lid);
                        }
                    }
                });
            });
            ui.add_space(4.0);
        }
    }

    // ------------------------------------------------------------- lobbies
    fn show_user_inventory(&mut self, ctx: &egui::Context, u: &PubUser) {
        self.view_user = Some(u.clone());
        self.view_user_id = Some(u.id);
        self.view_profile = None;
        self.view_inv.clear();
        self.view_inv_search.clear();
        self.view_inv_page = 0;
        self.view_inv_sort = "class_asc".into();
        self.view_inv_class.clear();
        self.view_inv_slot.clear();
        self.view_inv_loading = true;
        let token = self.token.clone();
        let path = format!("/api/users/{}/inventory", u.id);
        self.spawn(ctx, move || Ev::ViewInv(get_json::<UserInv>(token.as_deref(), &path)));
    }

    fn ui_lobbies(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.horizontal(|ui| {
            ui.label(semibold("Лобби", 18.0, COL_TEXT));
            ui.label(RichText::new("создавай свои лобби и подключайся к чужим").size(11.0).color(COL_MUTED));
        });
        ui.add_space(6.0);
        if self.lobby_server.is_empty() || !self.servers.iter().any(|s| s.addr == self.lobby_server) {
            if let Some(s) = self.servers.iter().find(|s| s.online).or_else(|| self.servers.first()) {
                self.lobby_server = s.addr.clone();
            }
        }
        egui::Frame::none().fill(COL_CARD).stroke(Stroke::new(1.0, COL_LINE)).rounding(Rounding::same(10.0)).inner_margin(Margin::same(12.0)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(semibold("Создать лобби", 13.5, COL_TEXT));
            ui.horizontal_wrapped(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.lobby_name).hint_text("Название лобби").desired_width(220.0));
                let cur = self.lobby_server.clone();
                let cur_label = self.servers.iter().find(|s| s.addr == cur).map(|s| {
                    let mode = if s.title.to_lowercase().contains("mvm") || s.name.to_lowercase().contains("mvm") { "MvM" }
                        else if s.title.to_lowercase().contains("6v6") || s.name.to_lowercase().contains("6v6") { "6v6" } else { "Паблик" };
                    format!("{} · {} · {}", mode, s.title, if s.online { s.map.as_str() } else { "офлайн" })
                }).unwrap_or_else(|| "выбери сервер".into());
                egui::ComboBox::from_id_source("lobby_server_sel").selected_text(cur_label).width(330.0).show_ui(ui, |ui| {
                    for s in &self.servers {
                        let sel = s.addr == self.lobby_server;
                        let mode = if s.title.to_lowercase().contains("mvm") || s.name.to_lowercase().contains("mvm") { "MvM" }
                            else if s.title.to_lowercase().contains("6v6") || s.name.to_lowercase().contains("6v6") { "6v6" } else { "Паблик" };
                        let label = format!("{} · {} · {}", mode, s.title, if s.online { s.map.as_str() } else { "офлайн" });
                        if ui.selectable_label(sel, label).clicked() {
                            self.lobby_server = s.addr.clone();
                        }
                    }
                });
                ui.label(RichText::new("Макс. игроков:").size(11.0).color(COL_MUTED));
                ui.add(egui::TextEdit::singleline(&mut self.lobby_max).desired_width(48.0));
                if b_primary(ui, "Создать лобби").clicked() {
                    let name = self.lobby_name.trim().to_string();
                    let addr = self.lobby_server.clone();
                    let maxp: i64 = self.lobby_max.trim().parse().unwrap_or(12).max(2).min(32);
                    if name.len() < 2 {
                        self.toast("Введи название лобби (минимум 2 символа)");
                    } else if addr.is_empty() {
                        self.toast("Выбери сервер");
                    } else {
                        let mode = if let Some(s) = self.servers.iter().find(|s| s.addr == addr) {
                            let t = format!("{} {}", s.title.to_lowercase(), s.name.to_lowercase());
                            if t.contains("mvm") { "mvm" } else if t.contains("6v6") { "comp" } else { "pub" }
                        } else { "pub" };
                        self.lobby_name.clear();
                        self.action(ctx, move |tk| post_json::<serde_json::Value>(tk, "/api/lobbies", serde_json::json!({"name": name, "mode": mode, "server_addr": addr, "max_players": maxp})).map(|_| "Лобби создано".to_string()));
                    }
                }
            });
        });
        ui.add_space(8.0);
        section_title(ui, "Открытые лобби", Some(self.lobbies.len()));
        if self.lobbies.is_empty() {
            empty_box(ui, "Пока нет открытых лобби. Создай первое!");
        }
        for l in self.lobbies.clone() {
            egui::Frame::none().fill(COL_CARD).stroke(Stroke::new(1.0, COL_LINE)).rounding(Rounding::same(10.0)).inner_margin(Margin::same(12.0)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(semibold(&l.name, 13.5, COL_TEXT));
                    ui.label(RichText::new(&l.mode_label).size(10.5).color(COL_ACCENT2));
                    let srv = &l.server;
                    ui.label(RichText::new(format!("{} · {} · {}/{}", srv.map, if srv.online { "онлайн" } else { "офлайн" }, l.member_count, l.max_players)).size(10.5).color(COL_MUTED));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if let Some(o) = &l.owner {
                            ui.label(RichText::new(format!("владелец: {}", o.display_name)).size(10.5).color(COL_MUTED));
                        }
                    });
                });
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Участники:").size(10.5).color(COL_MUTED));
                    let names: Vec<String> = l.members.iter().map(|m| m.display_name.clone()).collect();
                    ui.label(RichText::new(names.join(", ")).size(11.0).color(COL_TEXT));
                });
                if l.is_member {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("connect {}", l.server_addr)).size(11.0).color(COL_TEXT));
                        if b_normal(ui, "Скопировать").clicked() {
                            ctx.copy_text(format!("connect {}", l.server_addr));
                            self.toast("Скопировано");
                        }
                        if b_primary(ui, "Играть на этом сервере").clicked() {
                            match game::launch_game_at(&self.game_dir, self.token.as_deref(), &l.server_addr) {
                                Ok(_) => self.toast("Запускаю игру…"),
                                Err(e) => self.toast(e),
                            }
                        }
                    });
                }
                ui.horizontal(|ui| {
                    let lid = l.id;
                    if l.is_member {
                        if l.is_owner {
                            if b_danger(ui, "Закрыть лобби").clicked() {
                                self.action(ctx, move |tk| post_json::<serde_json::Value>(tk, &format!("/api/lobbies/{}/close", lid), serde_json::json!({})).map(|_| "Лобби закрыто".to_string()));
                            }
                        } else if b_ghost(ui, "Выйти из лобби").clicked() {
                            self.action(ctx, move |tk| post_json::<serde_json::Value>(tk, &format!("/api/lobbies/{}/leave", lid), serde_json::json!({})).map(|_| "Вышел из лобби".to_string()));
                        }
                    } else if l.member_count >= l.max_players {
                        ui.label(RichText::new("Лобби заполнено").size(11.0).color(COL_MUTED));
                    } else if b_primary(ui, "Присоединиться").clicked() {
                        self.action(ctx, move |tk| post_json::<serde_json::Value>(tk, &format!("/api/lobbies/{}/join", lid), serde_json::json!({})).map(|_| "Ты в лобби".to_string()));
                    }
                });
            });
            ui.add_space(4.0);
        }
    }

    fn ui_view_inv(&mut self, ctx: &egui::Context) {
        if self.view_user_id.is_none() {
            return;
        }
        let mut open = true;
        let user = self.view_user.clone().unwrap_or_default();
        let prof = self.view_profile.clone();
        let title = format!("Профиль: {} (@{})", user.display_name, user.username);
        egui::Window::new(title)
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_width(700.0)
            .anchor(Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(egui::vec2(56.0, 56.0), egui::Sense::hover());
                    let _ = r;
                    self.draw_avatar(ui, ctx, user.id, &user.display_name, user.avatar_hue, user.avatar_updated, 56.0, 12.0, 22.0);
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(semibold(&user.display_name, 16.0, COL_TEXT));
                            ui.label(RichText::new(format!("@{}", user.username)).size(11.0).color(COL_MUTED));
                            ui.label(RichText::new(if user.online { "в сети" } else { "не в сети" }).size(10.5).color(if user.online { COL_OK } else { COL_MUTED }));
                        });
                        if let Some(p) = &prof {
                            ui.label(RichText::new(format!("Уровень {} · в игре {} · предметов {} · обменов {} · дропов {}", p.level, fmt_play_time(p.play_seconds), p.items_count, p.trades_count, p.drops_count)).size(10.5).color(COL_MUTED));
                        }
                    });
                });
                ui.add_space(6.0);
                egui::Frame::none().fill(COL_CARD2).stroke(Stroke::new(1.0, COL_LINE)).rounding(Rounding::same(8.0)).inner_margin(Margin::same(10.0)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    if user.bio.trim().is_empty() {
                        ui.label(RichText::new("Описание профиля не заполнено.").size(11.0).color(COL_MUTED));
                    } else {
                        ui.label(RichText::new(&user.bio).size(11.5).color(COL_TEXT));
                    }
                });
                ui.add_space(8.0);
                ui.label(semibold("Инвентарь", 13.5, COL_TEXT));
                if self.view_inv_loading {
                    ui.label(RichText::new("Загружаю инвентарь…").color(COL_MUTED));
                    return;
                }
                ui.horizontal_wrapped(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.view_inv_search).hint_text("Поиск по названию").desired_width(190.0));
                    let mut sort = self.view_inv_sort.clone();
                    let mut cf = self.view_inv_class.clone();
                    let mut sf = self.view_inv_slot.clone();
                    let sort_text = format!("Сортировка: {}", sort_label(&sort));
                    egui::ComboBox::from_id_source("view_sort_cb").selected_text(sort_text).width(220.0).show_ui(ui, |ui| {
                        for (id, label) in SORT_OPTIONS { if ui.selectable_label(sort == *id, *label).clicked() { sort = (*id).to_string(); self.view_inv_page = 0; } }
                    });
                    let cf_text = format!("Класс: {}", if cf.is_empty() { "Все".to_string() } else { CLASS_OPTIONS.iter().find(|(k, _)| *k == cf).map(|(_, l)| l.to_string()).unwrap_or_else(|| cf.clone()) });
                    egui::ComboBox::from_id_source("view_class_cb").selected_text(cf_text).width(165.0).show_ui(ui, |ui| {
                        if ui.selectable_label(cf.is_empty(), "Все классы").clicked() { cf.clear(); self.view_inv_page = 0; }
                        for (k, l) in CLASS_OPTIONS { if ui.selectable_label(cf == *k, *l).clicked() { cf = (*k).to_string(); self.view_inv_page = 0; } }
                    });
                    let sf_text = format!("Слот: {}", if sf.is_empty() { "Все".to_string() } else if sf == "other" { "Прочее".to_string() } else { SLOT_OPTIONS.iter().find(|(k, _)| *k == sf).map(|(_, l)| l.to_string()).unwrap_or_else(|| sf.clone()) });
                    egui::ComboBox::from_id_source("view_slot_cb").selected_text(sf_text).width(190.0).show_ui(ui, |ui| {
                        if ui.selectable_label(sf.is_empty(), "Все слоты").clicked() { sf.clear(); self.view_inv_page = 0; }
                        for (k, l) in SLOT_OPTIONS { if ui.selectable_label(sf == *k, *l).clicked() { sf = (*k).to_string(); self.view_inv_page = 0; } }
                        if ui.selectable_label(sf == "other", "Прочее / без слота").clicked() { sf = "other".into(); self.view_inv_page = 0; }
                    });
                    self.view_inv_sort = sort; self.view_inv_class = cf; self.view_inv_slot = sf;
                });
                let q = self.view_inv_search.trim().to_lowercase();
                let vs = self.view_inv_sort.clone(); let vc = self.view_inv_class.clone(); let vl = self.view_inv_slot.clone();
                let mut filtered: Vec<InvItem> = self.view_inv.iter()
                    .filter(|i| matches_class(&i.classes, &vc) && matches_slot(&i.slot, &vl))
                    .filter(|i| q.is_empty() || i.name.to_lowercase().contains(&q))
                    .cloned().collect();
                sort_vec(&mut filtered, &vs, |it| SortKey { name: it.name.to_lowercase(), kind: kind_ord(&it.kind), rarity: rarity_ord(&it.rarity), price: it.price_tokens, class_rank: class_rank(&it.classes), slot_rank: slot_rank(&it.slot), time: it.acquired_at });
                ui.label(RichText::new(format!("всего: {} · найдено: {}", self.view_inv.len(), filtered.len())).size(10.5).color(COL_MUTED));
                if filtered.is_empty() {
                    empty_box(ui, "Ничего не найдено.");
                    return;
                }
                let per = 60usize;
                let pages = ((filtered.len() + per - 1) / per).max(1);
                if self.view_inv_page >= pages { self.view_inv_page = pages - 1; }
                let start = self.view_inv_page * per;
                let end = ((self.view_inv_page + 1) * per).min(filtered.len());
                let slice: Vec<InvItem> = filtered[start..end].to_vec();
                egui::ScrollArea::vertical().id_source("view_inv_scroll").max_height(430.0).show(ui, |ui| {
                    let cols = grid_cols(ui);
                    tile_rows(ui, &slice, cols, 10.0, |ui, it, width| {
                        let mut meta = item_meta_line(&it.slot, &it.classes);
                        if !meta.is_empty() { meta.push_str(" · "); }
                        meta.push_str(&format!("{} · {} · {}", kind_ru(&it.kind), rarity_ru(&it.rarity), fmt_ago(it.acquired_at)));
                        let info = self.card_info(ctx, &it.image, &it.name, &it.kind, &it.rarity, &it.description, meta);
                        item_card(ui, ctx, width, &info, |_ui| {});
                    });
                });
                ui.horizontal(|ui| {
                    if b_normal(ui, "Назад").clicked() && self.view_inv_page > 0 { self.view_inv_page -= 1; }
                    ui.label(RichText::new(format!("Стр. {} из {} · найдено {}", self.view_inv_page + 1, pages, filtered.len())).size(10.5).color(COL_MUTED));
                    if b_normal(ui, "Далее").clicked() && self.view_inv_page + 1 < pages { self.view_inv_page += 1; }
                });
            });
        if !open {
            self.view_user = None;
            self.view_user_id = None;
            self.view_profile = None;
            self.view_inv.clear();
        }
    }

    // ------------------------------------------------------------- inventory
    fn ui_inventory(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let all_items: Vec<InvItem> = self.inventory.clone();
        let free = all_items.iter().filter(|i| !i.locked).count();
        ui.horizontal(|ui| {
            ui.label(semibold("Инвентарь", 18.0, COL_TEXT));
            ui.label(RichText::new(format!("{} предметов · свободно {}", all_items.len(), free)).size(11.0).color(COL_MUTED));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if b_primary(ui, "Крафт 3 → 1").clicked() {
                    self.craft_open = true;
                    self.craft_search.clear();
                    self.craft_sel.clear();
                }
            });
        });
        ui.add_space(4.0);
        let mut filter = self.inv_filter.clone();
        ui.horizontal_wrapped(|ui| {
            for (id, label) in KINDS {
                let active = filter == *id;
                if tf_btn_sized(ui, label, if active { TfBtn::Primary } else { TfBtn::Normal }, true, None).clicked() {
                    filter = (*id).to_string();
                    self.inv_page = 0;
                }
            }
        });
        self.inv_filter = filter.clone();
        ui.horizontal_wrapped(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.inv_search).hint_text("Поиск по названию").desired_width(220.0));
            if !self.inv_search.is_empty() && b_normal(ui, "Сбросить").clicked() {
                self.inv_search.clear();
                self.inv_page = 0;
            }
            let mut sort = self.inv_sort.clone();
            let mut cf = self.inv_class.clone();
            let mut sf = self.inv_slot.clone();
            let sort_text = format!("Сортировка: {}", sort_label(&sort));
            egui::ComboBox::from_id_source("inv_sort_cb").selected_text(sort_text).width(220.0).show_ui(ui, |ui| {
                for (id, label) in SORT_OPTIONS { if ui.selectable_label(sort == *id, *label).clicked() { sort = (*id).to_string(); self.inv_page = 0; } }
            });
            let cf_text = format!("Класс: {}", if cf.is_empty() { "Все".to_string() } else { CLASS_OPTIONS.iter().find(|(k, _)| *k == cf).map(|(_, l)| l.to_string()).unwrap_or_else(|| cf.clone()) });
            egui::ComboBox::from_id_source("inv_class_cb").selected_text(cf_text).width(165.0).show_ui(ui, |ui| {
                if ui.selectable_label(cf.is_empty(), "Все классы").clicked() { cf.clear(); self.inv_page = 0; }
                for (k, l) in CLASS_OPTIONS { if ui.selectable_label(cf == *k, *l).clicked() { cf = (*k).to_string(); self.inv_page = 0; } }
            });
            let sf_text = format!("Слот: {}", if sf.is_empty() { "Все".to_string() } else if sf == "other" { "Прочее".to_string() } else { SLOT_OPTIONS.iter().find(|(k, _)| *k == sf).map(|(_, l)| l.to_string()).unwrap_or_else(|| sf.clone()) });
            egui::ComboBox::from_id_source("inv_slot_cb").selected_text(sf_text).width(190.0).show_ui(ui, |ui| {
                if ui.selectable_label(sf.is_empty(), "Все слоты").clicked() { sf.clear(); self.inv_page = 0; }
                for (k, l) in SLOT_OPTIONS { if ui.selectable_label(sf == *k, *l).clicked() { sf = (*k).to_string(); self.inv_page = 0; } }
                if ui.selectable_label(sf == "other", "Прочее / без слота").clicked() { sf = "other".into(); self.inv_page = 0; }
            });
            self.inv_sort = sort; self.inv_class = cf; self.inv_slot = sf;
        });
        ui.add_space(4.0);
        let q = self.inv_search.trim().to_lowercase();
        let isf = self.inv_sort.clone(); let icf = self.inv_class.clone(); let isl = self.inv_slot.clone();
        let mut items: Vec<InvItem> = all_items.iter()
            .filter(|i| filter == "all" || i.kind == filter)
            .filter(|i| matches_class(&i.classes, &icf) && matches_slot(&i.slot, &isl))
            .filter(|i| q.is_empty() || i.name.to_lowercase().contains(&q))
            .cloned()
            .collect();
        sort_vec(&mut items, &isf, |it| SortKey { name: it.name.to_lowercase(), kind: kind_ord(&it.kind), rarity: rarity_ord(&it.rarity), price: it.price_tokens, class_rank: class_rank(&it.classes), slot_rank: slot_rank(&it.slot), time: it.acquired_at });
        if all_items.is_empty() {
            empty_box(ui, "Пусто. Загляни в магазин или подожди дропа.");
            return;
        }
        if items.is_empty() {
            empty_box(ui, "Ничего не найдено.");
            return;
        }
        let per = 60usize;
        let pages = ((items.len() + per - 1) / per).max(1);
        if self.inv_page >= pages { self.inv_page = pages - 1; }
        let page = self.inv_page;
        ui.label(RichText::new(format!("Найдено: {}", items.len())).size(10.5).color(COL_MUTED));
        let slice = &items[page * per..((page + 1) * per).min(items.len())];
        let cols = grid_cols(ui);
        tile_rows(ui, slice, cols, 12.0, |ui, it, width| {
            let info = self.card_info(
                ctx,
                &it.image,
                &it.name,
                &it.kind,
                &it.rarity,
                &it.description,
                {
                    let mut meta = item_meta_line(&it.slot, &it.classes);
                    if !meta.is_empty() { meta.push_str(" · "); }
                    meta.push_str(&format!("{} · {}", fmt_ago(it.acquired_at), if it.locked { if it.listed { "на маркете" } else { "в обмене" } } else { "свободен" }));
                    meta
                },
            );
            let id = it.id;
            let locked = it.locked;
            let price_default = it.price_tokens;
            let gain = (((price_default as f64) * 0.35).round() as i64).max(10);
            item_card(ui, ctx, width, &info, |ui| {
                if tf_btn_sized(ui, "Выставить на маркет", TfBtn::Primary, !locked, None).clicked() {
                    self.sell_inv_id = Some(id);
                    self.sell_price = price_default.to_string();
                    self.sell_err.clear();
                }
                ui.add_space(3.0);
                if tf_btn_sized(ui, &format!("Разобрать (+{} ж.)", gain), TfBtn::Ghost, !locked, None).clicked() {
                    self.do_dismantle(ctx, id);
                }
            });
        });
        App::pager(ui, &mut self.inv_page, items.len(), per);
    }

    // ------------------------------------------------------------- shop
    fn ui_shop(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.horizontal(|ui| {
            ui.label(semibold("Магазин Mann Co.", 18.0, COL_TEXT));
            ui.label(RichText::new("все предметы TF2 за жетоны").size(11.0).color(COL_MUTED));
        });
        ui.add_space(4.0);
        let mut filter = self.shop_filter.clone();
        ui.horizontal_wrapped(|ui| {
            for (id, label) in KINDS {
                let active = filter == *id;
                if tf_btn_sized(ui, label, if active { TfBtn::Primary } else { TfBtn::Normal }, true, None).clicked() {
                    filter = (*id).to_string();
                    self.shop_page = 0;
                }
            }
        });
        self.shop_filter = filter.clone();
        ui.horizontal_wrapped(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.shop_search).hint_text("Поиск по названию").desired_width(220.0));
            if !self.shop_search.is_empty() && b_normal(ui, "Сбросить").clicked() {
                self.shop_search.clear();
                self.shop_page = 0;
            }
            let mut sort = self.shop_sort.clone();
            let mut cf = self.shop_class.clone();
            let mut sf = self.shop_slot.clone();
            let sort_text = format!("Сортировка: {}", sort_label(&sort));
            egui::ComboBox::from_id_source("shop_sort_cb").selected_text(sort_text).width(220.0).show_ui(ui, |ui| {
                for (id, label) in SORT_OPTIONS { if id.starts_with("time_") { continue; } if ui.selectable_label(sort == *id, *label).clicked() { sort = (*id).to_string(); self.shop_page = 0; } }
            });
            let cf_text = format!("Класс: {}", if cf.is_empty() { "Все".to_string() } else { CLASS_OPTIONS.iter().find(|(k, _)| *k == cf).map(|(_, l)| l.to_string()).unwrap_or_else(|| cf.clone()) });
            egui::ComboBox::from_id_source("shop_class_cb").selected_text(cf_text).width(165.0).show_ui(ui, |ui| {
                if ui.selectable_label(cf.is_empty(), "Все классы").clicked() { cf.clear(); self.shop_page = 0; }
                for (k, l) in CLASS_OPTIONS { if ui.selectable_label(cf == *k, *l).clicked() { cf = (*k).to_string(); self.shop_page = 0; } }
            });
            let sf_text = format!("Слот: {}", if sf.is_empty() { "Все".to_string() } else if sf == "other" { "Прочее".to_string() } else { SLOT_OPTIONS.iter().find(|(k, _)| *k == sf).map(|(_, l)| l.to_string()).unwrap_or_else(|| sf.clone()) });
            egui::ComboBox::from_id_source("shop_slot_cb").selected_text(sf_text).width(190.0).show_ui(ui, |ui| {
                if ui.selectable_label(sf.is_empty(), "Все слоты").clicked() { sf.clear(); self.shop_page = 0; }
                for (k, l) in SLOT_OPTIONS { if ui.selectable_label(sf == *k, *l).clicked() { sf = (*k).to_string(); self.shop_page = 0; } }
                if ui.selectable_label(sf == "other", "Прочее / без слота").clicked() { sf = "other".into(); self.shop_page = 0; }
            });
            self.shop_sort = sort; self.shop_class = cf; self.shop_slot = sf;
        });
        ui.add_space(4.0);
        let q = self.shop_search.trim().to_lowercase();
        let ssf = self.shop_sort.clone(); let scf = self.shop_class.clone(); let ssl = self.shop_slot.clone();
        let mut items: Vec<CatalogItem> = self.catalog.iter()
            .filter(|i| filter == "all" || i.kind == filter)
            .filter(|i| matches_class(&i.classes, &scf) && matches_slot(&i.slot, &ssl))
            .filter(|i| q.is_empty() || i.name.to_lowercase().contains(&q))
            .cloned()
            .collect();
        let shop_mode = if ssf == "default" { "price_asc".to_string() } else { ssf };
        sort_vec(&mut items, &shop_mode, |it| SortKey { name: it.name.to_lowercase(), kind: kind_ord(&it.kind), rarity: rarity_ord(&it.rarity), price: it.price_tokens, class_rank: class_rank(&it.classes), slot_rank: slot_rank(&it.slot), time: 0.0 });
        let per = 60usize;
        let pages = ((items.len() + per - 1) / per).max(1);
        if self.shop_page >= pages { self.shop_page = pages - 1; }
        let page = self.shop_page;
        let tokens = self.me.as_ref().map(|m| m.tokens).unwrap_or(0);
        ui.label(RichText::new(format!("Найдено: {} · жетонов: {}", items.len(), tokens)).size(10.5).color(COL_MUTED));
        let slice = &items[page * per..((page + 1) * per).min(items.len())];
        let cols = grid_cols(ui);
        tile_rows(ui, slice, cols, 12.0, |ui, it, width| {
            let mut meta = item_meta_line(&it.slot, &it.classes);
            if !meta.is_empty() { meta.push_str(" · "); }
            let info = self.card_info(ctx, &it.image, &it.name, &it.kind, &it.rarity, &it.description, format!("{}{} · {}", meta, kind_ru(&it.kind), rarity_ru(&it.rarity)));
            let can = tokens >= it.price_tokens;
            let key = it.key.clone();
            let price = it.price_tokens;
            item_card(ui, ctx, width, &info, |ui| {
                ui.label(RichText::new(format!("{} жетонов", price)).strong().size(12.5).color(COL_ACCENT2));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if tf_btn_sized(ui, if can { "Купить" } else { "Мало жетонов" }, TfBtn::Primary, can, None).clicked() {
                        let k = key.clone();
                        self.action(ctx, move |t| {
                            post_json::<serde_json::Value>(t, "/api/shop/buy", serde_json::json!({"item_key": k})).map(|_| "Куплено!".to_string())
                        });
                    }
                });
            });
        });
        App::pager(ui, &mut self.shop_page, items.len(), per);
    }

    // ------------------------------------------------------------- drops
    fn ui_drops(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let d = self.drops.clone().unwrap_or_default();
        let tph = if d.tokens_per_hour > 0 { d.tokens_per_hour } else { 10 };
        ui.label(semibold("Дропы", 18.0, COL_TEXT));
        ui.label(RichText::new(format!("каждый час активной игры — {} жетонов и один случайный предмет", tph)).size(11.0).color(COL_MUTED));
        ui.add_space(8.0);
        egui::Frame::none().fill(COL_CARD).stroke(Stroke::new(1.0, COL_LINE)).rounding(Rounding::same(10.0)).inner_margin(Margin::same(14.0)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let left = (d.interval - d.play_seconds).max(0.0) as i64;
            let h = left / 3600;
            let m = (left % 3600) / 60;
            let s = left % 60;
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new("Осталось активной игры до награды").size(11.0).color(COL_MUTED));
                    ui.label(RichText::new(format!("{:02}:{:02}:{:02}", h, m, s)).strong().size(26.0).color(COL_ACCENT2));
                    ui.label(RichText::new("Время идёт, пока запущена TF2 через лаунчер.").size(10.0).color(COL_MUTED));
                });
                ui.add_space(30.0);
                ui.vertical(|ui| {
                    ui.label(RichText::new("Шансы по категориям").strong().size(12.0));
                    let w = *d.chances.get("weapon").unwrap_or(&0.0);
                    let c = *d.chances.get("cosmetic").unwrap_or(&0.0);
                    let hh = *d.chances.get("hat").unwrap_or(&0.0);
                    let tl = *d.chances.get("tool").unwrap_or(&0.0);
                    let tn = *d.chances.get("taunt").unwrap_or(&0.0);
                    let ot = *d.chances.get("other").unwrap_or(&0.0);
                    ui.label(RichText::new(format!("Оружие — {:.1}%   ·   Косметика — {:.1}%   ·   Шапки — {:.1}%", w, c, hh)).size(11.5).color(COL_TEXT));
                    ui.label(RichText::new(format!("Инструменты — {:.1}%   ·   Насмешки — {:.1}%   ·   Прочее — {:.1}%", tl, tn, ot)).size(11.5).color(COL_TEXT));
                    let (rect, _) = ui.allocate_exact_size(egui::vec2(520.0, 10.0), egui::Sense::hover());
                    let total = (w + c + hh + tl + tn + ot).max(0.001) as f32;
                    let mut x = rect.left();
                    for (val, col) in [
                        (w, Color32::from_rgb(0xb2, 0xb2, 0xb2)),
                        (c, Color32::from_rgb(0x70, 0xb0, 0x4a)),
                        (hh, Color32::from_rgb(0xe2, 0xb1, 0x3c)),
                        (tl, Color32::from_rgb(0x58, 0x85, 0xa2)),
                        (tn, Color32::from_rgb(0xcf, 0x6a, 0x32)),
                        (ot, Color32::from_rgb(0x7a, 0x6b, 0x58)),
                    ] {
                        let wd = rect.width() * (val as f32 / total);
                        ui.painter().rect_filled(egui::Rect::from_min_size(egui::pos2(x, rect.top()), egui::vec2(wd, rect.height())), 0.0, col);
                        x += wd;
                    }
                });
            });
        });
        // ---- контракты (аналог контрактов кампаний Valve) ----
        let contracts = self.contracts.clone().map(|c| c.contracts).unwrap_or_default();
        let active_n = contracts.iter().filter(|c| c.status == "active" || c.status == "completed").count();
        section_title(ui, "Контракты", Some(active_n));
        let mut claim_id: Option<i64> = None;
        if contracts.is_empty() {
            empty_box(ui, "Контракты загружаются…");
        } else {
            for c in contracts.iter() {
                let (border, title_col) = match c.status.as_str() {
                    "completed" => (COL_ACCENT, COL_ACCENT2),
                    "active" => (COL_LINE, COL_TEXT),
                    "claimed" => (COL_LINE, COL_MUTED),
                    _ => (COL_LINE, COL_MUTED),
                };
                egui::Frame::none()
                    .fill(COL_CARD)
                    .stroke(Stroke::new(1.0, border))
                    .rounding(Rounding::same(10.0))
                    .inner_margin(Margin::same(12.0))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(semibold(&c.title, 13.0, title_col));
                                ui.label(RichText::new(&c.descr).size(11.0).color(COL_MUTED));
                                let frac = if c.target > 0.0 { (c.progress / c.target).clamp(0.0, 1.0) as f32 } else { 0.0 };
                                ui.add(egui::ProgressBar::new(frac).desired_width(460.0).fill(if c.status == "completed" || c.status == "claimed" { COL_OK } else { COL_ACCENT }).text(format!("{} / {}", fmt_play_time(c.progress), fmt_play_time(c.target))));
                                let mut rw = String::new();
                                if c.reward_tokens > 0 { rw.push_str(&format!("{} жетонов", c.reward_tokens)); }
                                if c.reward_items > 0 { if !rw.is_empty() { rw.push_str(" + "); } rw.push_str(&format!("{} предмет(а)", c.reward_items)); }
                                let status_tx = match c.status.as_str() {
                                    "completed" => "Выполнен — забери награду".to_string(),
                                    "claimed" => "Награда получена".to_string(),
                                    "expired" => "Срок истёк".to_string(),
                                    _ => format!("Награда: {}", if rw.is_empty() { "—".to_string() } else { rw }),
                                };
                                ui.label(RichText::new(status_tx).size(11.0).color(if c.status == "completed" { COL_ACCENT2 } else { COL_MUTED }));
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if c.status == "completed" && b_primary(ui, "Получить награду").clicked() {
                                    claim_id = Some(c.id);
                                }
                            });
                        });
                    });
                ui.add_space(6.0);
            }
        }
        if let Some(id) = claim_id {
            self.claim_contract(ctx, id);
        }
        section_title(ui, "Мои дропы", Some(d.history.len()));
        if d.history.is_empty() {
            empty_box(ui, "Дропов пока не было.");
        } else {
            for it in d.history.iter().take(20) {
                let row = egui::Frame::none().fill(Color32::from_rgb(0x1f, 0x1a, 0x16)).stroke(Stroke::new(1.0, COL_LINE)).rounding(Rounding::same(8.0)).inner_margin(Margin::same(9.0));
                row.show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(&it.name).strong().color(rarity_color(&it.rarity)));
                        ui.label(RichText::new(format!("{} · {}", kind_ru(&it.kind), rarity_ru(&it.rarity))).size(10.5).color(COL_MUTED));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(RichText::new(fmt_time(it.dropped_at)).size(10.5).color(COL_MUTED));
                        });
                    });
                });
            }
        }
        section_title(ui, "Последние дропы игроков", None);
        if d.recent.is_empty() {
            empty_box(ui, "Пока никто ничего не выбил.");
        } else {
            for it in d.recent.iter().take(15) {
                egui::Frame::none().fill(Color32::from_rgb(0x1f, 0x1a, 0x16)).stroke(Stroke::new(1.0, COL_LINE)).rounding(Rounding::same(8.0)).inner_margin(Margin::same(9.0)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(&it.display_name).strong());
                        ui.label(RichText::new("—").color(COL_MUTED));
                        ui.label(RichText::new(&it.name).color(rarity_color(&it.rarity)));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(RichText::new(fmt_ago(it.dropped_at)).size(10.5).color(COL_MUTED));
                        });
                    });
                });
            }
        }
    }

    // ------------------------------------------------------------- trades
    fn draw_trade_card(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, t: &Trade, mode: &str) {
        let other = if mode == "incoming" { &t.from } else { &t.to };
        egui::Frame::none().fill(COL_CARD).stroke(Stroke::new(1.0, COL_LINE)).rounding(Rounding::same(10.0)).inner_margin(Margin::same(12.0)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                self.draw_avatar(ui, ctx, other.id, &other.display_name, other.avatar_hue, other.avatar_updated, 24.0, 6.0, 10.5);
                if ui.add(egui::Label::new(RichText::new(&other.display_name).strong()).sense(egui::Sense::click())).on_hover_text("Открыть профиль").clicked() {
                    let uu = other.clone();
                    self.show_user_inventory(ctx, &uu);
                }
                ui.label(RichText::new(format!("@{}", other.username)).size(10.5).color(COL_MUTED));
                let status = match mode {
                    "incoming" => "хочет обменяться с тобой".to_string(),
                    "outgoing" => "ждём ответа".to_string(),
                    _ => format!("обмен: {}", match t.status.as_str() { "accepted" => "принят", "declined" => "отклонён", "cancelled" => "отменён", s => s }),
                };
                ui.label(RichText::new(status).size(10.5).color(COL_MUTED));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(RichText::new(fmt_time(t.created_at)).size(10.5).color(COL_MUTED));
                });
            });
            ui.add_space(4.0);
            ui.columns(2, |cols| {
                let col_give = if mode == "incoming" { "Даёт тебе" } else if mode == "outgoing" { "Ты отдаёшь" } else { "Отдал(а)" };
                let col_want = if mode == "incoming" { "Просит у тебя" } else if mode == "outgoing" { "Ты получаешь" } else { "Получил(а)" };
                cols[0].label(RichText::new(col_give).size(11.5).color(COL_MUTED));
                for it in &t.give {
                    cols[0].label(RichText::new(&it.name).color(rarity_color(&it.rarity)));
                }
                if t.give_tokens > 0 {
                    cols[0].label(RichText::new(format!("{} жетонов", t.give_tokens)).color(COL_ACCENT2));
                }
                if t.give.is_empty() && t.give_tokens <= 0 {
                    cols[0].label(RichText::new("— ничего —").color(COL_MUTED).size(10.5));
                }
                cols[1].label(RichText::new(col_want).size(11.5).color(COL_MUTED));
                for it in &t.want {
                    cols[1].label(RichText::new(&it.name).color(rarity_color(&it.rarity)));
                }
                if t.want_tokens > 0 {
                    cols[1].label(RichText::new(format!("{} жетонов", t.want_tokens)).color(COL_ACCENT2));
                }
                if t.want.is_empty() && t.want_tokens <= 0 {
                    cols[1].label(RichText::new("— ничего —").color(COL_MUTED).size(10.5));
                }
            });
            if !t.message.is_empty() {
                ui.label(RichText::new(format!("Сообщение: «{}»", t.message)).size(11.0).color(COL_MUTED));
            }
        });
    }

    fn ui_trades(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let trades = self.trades.clone();
        ui.horizontal(|ui| {
            ui.label(semibold("Обмены", 18.0, COL_TEXT));
            ui.label(RichText::new("трейды предметами и жетонами между игроками").size(11.0).color(COL_MUTED));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if b_primary(ui, "Предложить обмен").clicked() {
                    self.trade_open = true;
                    self.trade_err.clear();
                    self.trade_msg.clear();
                    self.trade_my_sel.clear();
                    self.trade_their_sel.clear();
                    self.trade_give_tokens.clear();
                    self.trade_want_tokens.clear();
                    self.trade_my_search.clear();
                    self.trade_their_search.clear();
                    self.trade_my_page = 0;
                    self.trade_their_page = 0;
                    if self.trade_friend_id.is_none() {
                        self.trade_friend_id = self.friends.friends.first().map(|f| f.user.id);
                    }
                    if let Some(fid) = self.trade_friend_id {
                        if !self.trade_friend_inv.contains_key(&fid) {
                            let token = self.token.clone();
                            let path = format!("/api/users/{}/inventory", fid);
                            self.spawn(ctx, move || Ev::UserInv(get_json::<UserInv>(token.as_deref(), &path)));
                        }
                    }
                }
            });
        });
        section_title(ui, "Входящие", Some(trades.incoming.len()));
        if trades.incoming.is_empty() {
            empty_box(ui, "Входящих обменов нет.");
        }
        for t in &trades.incoming {
            self.draw_trade_card(ui, ctx, t, "incoming");
            ui.horizontal(|ui| {
                let id = t.id;
                if b_green(ui, "Принять").clicked() {
                    self.action(ctx, move |tk| post_json::<serde_json::Value>(tk, &format!("/api/trades/{}/accept", id), serde_json::json!({})).map(|_| "Обмен принят!".to_string()));
                }
                if b_danger(ui, "Отклонить").clicked() {
                    self.action(ctx, move |tk| post_json::<serde_json::Value>(tk, &format!("/api/trades/{}/decline", id), serde_json::json!({})).map(|_| "Обмен отклонён".to_string()));
                }
            });
            ui.add_space(6.0);
        }
        section_title(ui, "Исходящие", Some(trades.outgoing.len()));
        if trades.outgoing.is_empty() {
            empty_box(ui, "Исходящих обменов нет.");
        }
        for t in &trades.outgoing {
            self.draw_trade_card(ui, ctx, t, "outgoing");
            let id = t.id;
            if b_ghost(ui, "Отменить").clicked() {
                self.action(ctx, move |tk| post_json::<serde_json::Value>(tk, &format!("/api/trades/{}/cancel", id), serde_json::json!({})).map(|_| "Обмен отменён".to_string()));
            }
            ui.add_space(6.0);
        }
        section_title(ui, "История", None);
        if trades.history.is_empty() {
            empty_box(ui, "История пуста.");
        }
        for t in trades.history.iter().take(10) {
            self.draw_trade_card(ui, ctx, t, "history");
            ui.add_space(6.0);
        }
    }

    fn ui_trade_modal(&mut self, ctx: &egui::Context) {
        if !self.trade_open {
            return;
        }
        let friends = self.friends.friends.clone();
        let mut open = self.trade_open;
        egui::Window::new("Новый обмен")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(720.0)
            .anchor(Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ctx, |ui| {
                if friends.is_empty() {
                    ui.label(RichText::new("Сначала добавь кого-нибудь в друзья (вкладка «Друзья»).").color(COL_MUTED));
                    return;
                }
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Друг:").color(COL_MUTED));
                    let cur_name = self
                        .trade_friend_id
                        .and_then(|id| friends.iter().find(|f| f.user.id == id))
                        .map(|f| format!("{} (@{})", f.user.display_name, f.user.username))
                        .unwrap_or_else(|| "выбери друга…".into());
                    egui::ComboBox::from_id_source("trade_friend")
                        .selected_text(cur_name)
                        .width(260.0)
                        .show_ui(ui, |ui| {
                            for f in &friends {
                                let id = f.user.id;
                                let sel = self.trade_friend_id == Some(id);
                                if ui.selectable_label(sel, format!("{} (@{})", f.user.display_name, f.user.username)).clicked() {
                                    if self.trade_friend_id != Some(id) {
                                        self.trade_friend_id = Some(id);
                                        self.trade_my_sel.clear();
                                        self.trade_their_sel.clear();
                                        self.trade_my_search.clear();
                                        self.trade_their_search.clear();
                                        self.trade_my_page = 0;
                                        self.trade_their_page = 0;
                                        self.trade_err.clear();
                                        if !self.trade_friend_inv.contains_key(&id) {
                                            let token = self.token.clone();
                                            let path = format!("/api/users/{}/inventory", id);
                                            self.spawn(ctx, move || Ev::UserInv(get_json::<UserInv>(token.as_deref(), &path)));
                                        }
                                    }
                                }
                            }
                        });
                });
                ui.add_space(6.0);
                if let Some(fid) = self.trade_friend_id {
                    let my_all: Vec<InvItem> = self.inventory.iter().filter(|i| !i.locked).cloned().collect();
                    let their_all: Vec<InvItem> = self
                        .trade_friend_inv
                        .get(&fid)
                        .map(|v| v.iter().filter(|i| !i.locked).cloned().collect())
                        .unwrap_or_default();
                    let loaded = self.trade_friend_inv.contains_key(&fid);
                    let per = 50usize;
                    let my_q = self.trade_my_search.trim().to_lowercase();
                    let their_q = self.trade_their_search.trim().to_lowercase();
                    let my_filtered: Vec<InvItem> = my_all.iter().filter(|i| my_q.is_empty() || i.name.to_lowercase().contains(&my_q)).cloned().collect();
                    let their_filtered: Vec<InvItem> = their_all.iter().filter(|i| their_q.is_empty() || i.name.to_lowercase().contains(&their_q)).cloned().collect();
                    ui.columns(2, |cols| {
                        cols[0].horizontal(|ui| {
                            ui.label(RichText::new("Ты отдаёшь жетонов:").size(11.0).color(COL_MUTED));
                            ui.add(egui::TextEdit::singleline(&mut self.trade_give_tokens).hint_text("0").desired_width(80.0));
                        });
                        cols[1].horizontal(|ui| {
                            ui.label(RichText::new("Он отдаёт жетонов:").size(11.0).color(COL_MUTED));
                            ui.add(egui::TextEdit::singleline(&mut self.trade_want_tokens).hint_text("0").desired_width(80.0));
                        });
                    });
                    ui.add_space(4.0);
                    ui.columns(2, |cols| {
                        // ---- my items
                        cols[0].label(RichText::new(format!("Ты отдаёшь предметы ({})", self.trade_my_sel.len())).strong().size(11.5));
                        let my_pages = ((my_filtered.len() + per - 1) / per).max(1);
                        if self.trade_my_page >= my_pages { self.trade_my_page = my_pages - 1; }
                        let mut reset_my = false;
                        cols[0].horizontal(|ui| {
                            let resp = ui.add(egui::TextEdit::singleline(&mut self.trade_my_search).hint_text("Поиск предмета").desired_width(150.0));
                            if resp.changed() { reset_my = true; }
                            ui.label(RichText::new(format!("{}/{}", my_filtered.len(), my_pages)).size(10.0).color(COL_MUTED));
                        });
                        if reset_my { self.trade_my_page = 0; }
                        if my_all.is_empty() {
                            cols[0].label(RichText::new("Нет свободных предметов").color(COL_MUTED).size(11.0));
                        } else if my_filtered.is_empty() {
                            cols[0].label(RichText::new("Ничего не найдено").color(COL_MUTED).size(11.0));
                        } else {
                            let start = self.trade_my_page * per;
                            let end = ((self.trade_my_page + 1) * per).min(my_filtered.len());
                            egui::ScrollArea::vertical().id_source("trade_mine").max_height(220.0).show(&mut cols[0], |ui| {
                                for it in &my_filtered[start..end] {
                                    let mut checked = self.trade_my_sel.contains(&it.id);
                                    if ui.checkbox(&mut checked, RichText::new(format!("{} · {}", it.name, rarity_ru(&it.rarity))).color(rarity_color(&it.rarity))).changed() {
                                        if checked { self.trade_my_sel.insert(it.id); } else { self.trade_my_sel.remove(&it.id); }
                                    }
                                }
                            });
                            cols[0].horizontal(|ui| {
                                if b_normal(ui, "Назад").clicked() && self.trade_my_page > 0 { self.trade_my_page -= 1; }
                                ui.label(RichText::new(format!("стр. {}/{}", self.trade_my_page + 1, my_pages)).size(10.0).color(COL_MUTED));
                                if b_normal(ui, "Далее").clicked() && self.trade_my_page + 1 < my_pages { self.trade_my_page += 1; }
                            });
                        }
                        // ---- their items
                        cols[1].label(RichText::new(format!("Он отдаёт предметы ({})", self.trade_their_sel.len())).strong().size(11.5));
                        if !loaded {
                            cols[1].label(RichText::new("Загружаю инвентарь…").color(COL_MUTED).size(11.0));
                        } else if their_all.is_empty() {
                            cols[1].label(RichText::new("У него нет свободных предметов").color(COL_MUTED).size(11.0));
                        } else {
                            let their_pages = ((their_filtered.len() + per - 1) / per).max(1);
                            if self.trade_their_page >= their_pages { self.trade_their_page = their_pages - 1; }
                            let mut reset_their = false;
                            cols[1].horizontal(|ui| {
                                let resp = ui.add(egui::TextEdit::singleline(&mut self.trade_their_search).hint_text("Поиск предмета").desired_width(150.0));
                                if resp.changed() { reset_their = true; }
                                ui.label(RichText::new(format!("{}/{}", their_filtered.len(), their_pages)).size(10.0).color(COL_MUTED));
                            });
                            if reset_their { self.trade_their_page = 0; }
                            if their_filtered.is_empty() {
                                cols[1].label(RichText::new("Ничего не найдено").color(COL_MUTED).size(11.0));
                            } else {
                                let start = self.trade_their_page * per;
                                let end = ((self.trade_their_page + 1) * per).min(their_filtered.len());
                                egui::ScrollArea::vertical().id_source("trade_theirs").max_height(190.0).show(&mut cols[1], |ui| {
                                    for it in &their_filtered[start..end] {
                                        let mut checked = self.trade_their_sel.contains(&it.id);
                                        if ui.checkbox(&mut checked, RichText::new(format!("{} · {}", it.name, rarity_ru(&it.rarity))).color(rarity_color(&it.rarity))).changed() {
                                            if checked { self.trade_their_sel.insert(it.id); } else { self.trade_their_sel.remove(&it.id); }
                                        }
                                    }
                                });
                                cols[1].horizontal(|ui| {
                                    if b_normal(ui, "Назад").clicked() && self.trade_their_page > 0 { self.trade_their_page -= 1; }
                                    ui.label(RichText::new(format!("стр. {}/{}", self.trade_their_page + 1, their_pages)).size(10.0).color(COL_MUTED));
                                    if b_normal(ui, "Далее").clicked() && self.trade_their_page + 1 < their_pages { self.trade_their_page += 1; }
                                });
                            }
                        }
                    });
                }
                ui.add_space(6.0);
                ui.add(egui::TextEdit::singleline(&mut self.trade_msg).hint_text("Сообщение (необязательно)").desired_width(f32::INFINITY));
                if !self.trade_err.is_empty() {
                    ui.label(RichText::new(&self.trade_err).size(11.5).color(COL_BAD));
                }
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if b_primary(ui, "Отправить предложение").clicked() {
                        let Some(fid) = self.trade_friend_id else {
                            self.trade_err = "Выбери друга".into();
                            return;
                        };
                        let give: Vec<i64> = self.trade_my_sel.iter().cloned().collect();
                        let want: Vec<i64> = self.trade_their_sel.iter().cloned().collect();
                        let give_tokens = match self.trade_give_tokens.trim().parse::<i64>() { Ok(v) if v >= 0 => v, Err(_) if self.trade_give_tokens.trim().is_empty() => 0, _ => { self.trade_err = "Некорректное число жетонов".into(); return; } };
                        let want_tokens = match self.trade_want_tokens.trim().parse::<i64>() { Ok(v) if v >= 0 => v, Err(_) if self.trade_want_tokens.trim().is_empty() => 0, _ => { self.trade_err = "Некорректное число жетонов".into(); return; } };
                        if give.is_empty() && want.is_empty() && give_tokens == 0 && want_tokens == 0 {
                            self.trade_err = "Выбери предметы или укажи жетоны".into();
                            return;
                        }
                        let to = friends.iter().find(|f| f.user.id == fid).map(|f| f.user.username.clone()).unwrap_or_default();
                        let msg = self.trade_msg.clone();
                        self.trade_open = false;
                        self.trade_my_sel.clear();
                        self.trade_their_sel.clear();
                        self.trade_give_tokens.clear();
                        self.trade_want_tokens.clear();
                        self.action(ctx, move |tk| {
                            post_json::<serde_json::Value>(tk, "/api/trades", serde_json::json!({"to": to, "give": give, "want": want, "message": msg, "give_tokens": give_tokens, "want_tokens": want_tokens})).map(|_| "Предложение обмена отправлено".to_string())
                        });
                    }
                    if b_ghost(ui, "Отмена").clicked() {
                        self.trade_open = false;
                    }
                    ui.label(RichText::new("Можно обменивать предметы и жетоны вместе. После отправки предметы блокируются до ответа друга.").size(10.5).color(COL_MUTED));
                });
            });
        if !open {
            self.trade_open = false;
        }
    }

    // ------------------------------------------------------------- market
    fn ui_market(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let m = self.market.clone();
        let me_id = self.me.as_ref().map(|x| x.id).unwrap_or(0);
        let tokens = self.me.as_ref().map(|x| x.tokens).unwrap_or(0);
        ui.horizontal(|ui| {
            ui.label(semibold("Торговая площадка", 18.0, COL_TEXT));
            ui.label(RichText::new(format!("комиссия {}% · активных лотов: {}", m.fee_percent, m.active.len())).size(11.0).color(COL_MUTED));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if b_primary(ui, "Выставить предмет").clicked() {
                    self.sell_picker_open = true;
                }
            });
        });
        if !m.mine.is_empty() {
            section_title(ui, "Мои лоты", Some(m.mine.len()));
            let cols = grid_cols(ui);
            let mine = m.mine.clone();
            tile_rows(ui, &mine, cols, 12.0, |ui, l, width| {
                let info = self.card_info(ctx, &l.image, &l.name, &l.kind, &l.rarity, &l.description, format!("{} · выставлен {}", kind_ru(&l.kind), fmt_ago(l.created_at)));
                let id = l.id;
                let price = l.price;
                item_card(ui, ctx, width, &info, |ui| {
                    ui.label(RichText::new(format!("{} жетонов", price)).strong().color(COL_ACCENT2));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if b_danger(ui, "Снять").clicked() {
                            self.action(ctx, move |tk| post_json::<serde_json::Value>(tk, &format!("/api/market/{}/cancel", id), serde_json::json!({})).map(|_| "Лот снят".to_string()));
                        }
                    });
                });
            });
        }
        section_title(ui, "Все лоты", Some(m.active.len()));
        if m.active.is_empty() {
            empty_box(ui, "Пока никто ничего не продаёт. Выстави предмет из инвентаря.");
        }
        let cols = grid_cols(ui);
        let active = m.active.clone();
        tile_rows(ui, &active, cols, 12.0, |ui, l, width| {
            let info = self.card_info(ctx, &l.image, &l.name, &l.kind, &l.rarity, &l.description, format!("Продавец: @{} · {}", l.seller, fmt_ago(l.created_at)));
            let id = l.id;
            let price = l.price;
            let own = l.seller_id == me_id;
            let can = !own && tokens >= price;
            item_card(ui, ctx, width, &info, |ui| {
                ui.label(RichText::new(format!("{} жетонов", price)).strong().color(COL_ACCENT2));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if own {
                        ui.label(RichText::new("твой лот").size(11.0).color(COL_MUTED));
                    } else {
                        if tf_btn_sized(ui, if can { "Купить" } else { "Мало жетонов" }, TfBtn::Primary, can, None).clicked() {
                            self.action(ctx, move |tk| post_json::<serde_json::Value>(tk, &format!("/api/market/{}/buy", id), serde_json::json!({})).map(|_| format!("Куплено за {} жетонов", price)));
                        }
                    }
                });
            });
        });
        if !m.sold.is_empty() || !m.bought.is_empty() {
            section_title(ui, "История сделок", None);
            for l in &m.sold {
                ui.label(RichText::new(format!("Продано: {} за {} жетонов · {} · {}", l.name, l.price, fmt_time(l.sold_at.unwrap_or(0.0)), l.seller)).size(11.0).color(COL_TEXT));
            }
            for l in &m.bought {
                ui.label(RichText::new(format!("Куплено: {} за {} жетонов у @{} · {}", l.name, l.price, l.seller, fmt_time(l.sold_at.unwrap_or(0.0)))).size(11.0).color(COL_TEXT));
            }
        }
    }

    fn ui_sell_picker(&mut self, ctx: &egui::Context) {
        if !self.sell_picker_open {
            return;
        }
        let free: Vec<InvItem> = self.inventory.iter().filter(|i| !i.locked).cloned().collect();
        let mut open = true;
        egui::Window::new("Что выставить на маркет?").open(&mut open).collapsible(false).resizable(false).default_width(460.0).anchor(Align2::CENTER_CENTER, egui::vec2(0.0, 0.0)).show(ctx, |ui| {
            if free.is_empty() {
                ui.label(RichText::new("Нет свободных предметов для продажи.").color(COL_MUTED));
            }
            egui::ScrollArea::vertical().id_source("sell_picker_scroll").max_height(360.0).show(ui, |ui| {
                for it in &free {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(&it.name).color(rarity_color(&it.rarity)));
                        ui.label(RichText::new(format!("({})", rarity_ru(&it.rarity))).size(10.5).color(COL_MUTED));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if b_primary(ui, "Выставить").clicked() {
                                self.sell_inv_id = Some(it.id);
                                self.sell_price = it.price_tokens.to_string();
                                self.sell_err.clear();
                                self.sell_picker_open = false;
                            }
                        });
                    });
                }
            });
        });
        if !open {
            self.sell_picker_open = false;
        }
    }

    fn ui_sell_modal(&mut self, ctx: &egui::Context) {
        let Some(inv_id) = self.sell_inv_id else {
            return;
        };
        let item = self.inventory.iter().find(|i| i.id == inv_id).cloned();
        let Some(it) = item else {
            self.sell_inv_id = None;
            return;
        };
        let mut open = true;
        let mut do_sell = false;
        egui::Window::new("Выставить на маркет").open(&mut open).collapsible(false).resizable(false).default_width(420.0).anchor(Align2::CENTER_CENTER, egui::vec2(0.0, 0.0)).show(ctx, |ui| {
            ui.label(RichText::new(&it.name).strong().size(13.5).color(rarity_color(&it.rarity)));
            ui.label(RichText::new(format!("{} · {} · рекомендуемая цена: {} жетонов", kind_ru(&it.kind), rarity_ru(&it.rarity), it.price_tokens)).size(11.0).color(COL_MUTED));
            ui.add_space(8.0);
            ui.label(RichText::new("Цена в жетонах").size(11.0).color(COL_MUTED));
            ui.add(egui::TextEdit::singleline(&mut self.sell_price).desired_width(140.0));
            ui.label(RichText::new(format!("Комиссия маркета {}%. Пока лот активен, предмет нельзя обменивать.", self.market.fee_percent.max(5))).size(10.5).color(COL_MUTED));
            if !self.sell_err.is_empty() {
                ui.label(RichText::new(&self.sell_err).size(11.5).color(COL_BAD));
            }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if b_primary(ui, "Выставить").clicked() {
                    do_sell = true;
                }
                if b_ghost(ui, "Отмена").clicked() {
                    self.sell_inv_id = None;
                }
            });
        });
        if do_sell {
            let price: i64 = self.sell_price.trim().parse().unwrap_or(0);
            if price < 10 {
                self.sell_err = "Цена должна быть не меньше 10 жетонов".into();
            } else {
                self.sell_inv_id = None;
                self.action(ctx, move |tk| {
                    post_json::<serde_json::Value>(tk, "/api/market/list", serde_json::json!({"inv_id": inv_id, "price": price})).map(|_| format!("Лот выставлен за {} жетонов", price))
                });
            }
        }
        if !open {
            self.sell_inv_id = None;
        }
    }

    // ------------------------------------------------------------- friends
    fn ui_friends(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let f = self.friends.clone();
        ui.label(semibold("Друзья", 18.0, COL_TEXT));
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            let resp = ui.add(egui::TextEdit::singleline(&mut self.friend_search).hint_text("Найти игрока по логину или нику…").desired_width(320.0));
            let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if b_primary(ui, "Найти").clicked() || enter {
                let q = self.friend_search.trim().to_string();
                if !q.is_empty() {
                    let token = self.token.clone();
                    let path = format!("/api/users?q={}", q.replace(' ', "%20"));
                    self.spawn(ctx, move || Ev::Search(get_json::<Vec<PubUser>>(token.as_deref(), &path)));
                }
            }
        });
        if !self.friend_results.is_empty() {
            ui.add_space(6.0);
            let results = self.friend_results.clone();
            egui::Frame::none().fill(Color32::from_rgb(0x1f, 0x1a, 0x16)).stroke(Stroke::new(1.0, COL_LINE)).rounding(Rounding::same(9.0)).inner_margin(Margin::same(10.0)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                for u in &results {
                    ui.horizontal(|ui| {
                        self.draw_avatar(ui, ctx, u.id, &u.display_name, u.avatar_hue, u.avatar_updated, 22.0, 6.0, 9.5);
                        if ui.add(egui::Label::new(RichText::new(&u.display_name).strong()).sense(egui::Sense::click())).on_hover_text("Открыть профиль").clicked() {
                            let uu = u.clone();
                            self.show_user_inventory(ctx, &uu);
                        }
                        ui.label(RichText::new(format!("@{}", u.username)).size(10.5).color(COL_MUTED));
                        if u.online {
                            ui.label(RichText::new("в сети").size(10.5).color(COL_OK));
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let uname = u.username.clone();
                            if b_normal(ui, "Профиль").clicked() {
                                let uu = u.clone();
                                self.show_user_inventory(ctx, &uu);
                            }
                            match u.relation.as_str() {
                                "friends" => {
                                    ui.label(RichText::new("уже в друзьях").size(10.5).color(COL_MUTED));
                                }
                                "outgoing" => {
                                    ui.label(RichText::new("заявка отправлена").size(10.5).color(COL_MUTED));
                                }
                                _ => {
                                    if b_primary(ui, "Добавить в друзья").clicked() {
                                        let q = self.friend_search.clone();
                                        let token = self.token.clone();
                                        let un = uname.clone();
                                        self.spawn(ctx, move || {
                                            let res = post_json::<serde_json::Value>(token.as_deref(), "/api/friends/request", serde_json::json!({"username": un})).map(|_| "Заявка отправлена".to_string());
                                            let r = match res { Ok(m) => m, Err(e) => format!("Ошибка: {}", e) };
                                            // обновим поиск
                                            let srch = get_json::<Vec<PubUser>>(token.as_deref(), &format!("/api/users?q={}", q.trim().replace(' ', "%20")));
                                            Ev::Action(srch.map(|_| r))
                                        });
                                    }
                                }
                            }
                        });
                    });
                }
            });
        }
        if !f.incoming.is_empty() {
            section_title(ui, "Входящие заявки", Some(f.incoming.len()));
            for l in &f.incoming {
                egui::Frame::none().fill(COL_CARD).stroke(Stroke::new(1.0, COL_LINE)).rounding(Rounding::same(9.0)).inner_margin(Margin::same(10.0)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(&l.user.display_name).strong());
                        ui.label(RichText::new(format!("@{}", l.user.username)).size(10.5).color(COL_MUTED));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let lid = l.link_id;
                            if b_danger(ui, "Отклонить").clicked() {
                                self.action(ctx, move |tk| post_json::<serde_json::Value>(tk, "/api/friends/respond", serde_json::json!({"link_id": lid, "accept": false})).map(|_| "Заявка отклонена".to_string()));
                            }
                            if b_green(ui, "Принять").clicked() {
                                self.action(ctx, move |tk| post_json::<serde_json::Value>(tk, "/api/friends/respond", serde_json::json!({"link_id": lid, "accept": true})).map(|_| "Заявка принята".to_string()));
                            }
                        });
                    });
                });
            }
        }
        section_title(ui, "Мои друзья", Some(f.friends.len()));
        if f.friends.is_empty() {
            empty_box(ui, "Друзей пока нет — найди кого-нибудь через поиск выше.");
        }
        for l in &f.friends {
            egui::Frame::none().fill(COL_CARD).stroke(Stroke::new(1.0, COL_LINE)).rounding(Rounding::same(9.0)).inner_margin(Margin::same(10.0)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    self.draw_avatar(ui, ctx, l.user.id, &l.user.display_name, l.user.avatar_hue, l.user.avatar_updated, 30.0, 8.0, 11.5);
                    if ui.add(egui::Label::new(RichText::new(&l.user.display_name).strong()).sense(egui::Sense::click())).on_hover_text("Открыть профиль").clicked() {
                        let uu = l.user.clone();
                        self.show_user_inventory(ctx, &uu);
                    }
                    ui.label(RichText::new(format!("@{}", l.user.username)).size(10.5).color(COL_MUTED));
                    ui.label(RichText::new(if l.user.online { "в сети" } else { "не в сети" }).size(10.5).color(if l.user.online { COL_OK } else { COL_MUTED }));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let lid = l.link_id;
                        if b_ghost(ui, "Удалить").clicked() {
                            self.action(ctx, move |tk| delete_json::<serde_json::Value>(tk, &format!("/api/friends/{}", lid)).map(|_| "Удалено".to_string()));
                        }
                        if b_normal(ui, "Профиль").clicked() {
                            let uu = l.user.clone();
                            self.show_user_inventory(ctx, &uu);
                        }
                        if b_primary(ui, "Обмен").clicked() {
                            self.trade_open = true;
                            self.trade_friend_id = Some(l.user.id);
                            self.trade_err.clear();
                            self.trade_my_sel.clear();
                            self.trade_their_sel.clear();
                            self.trade_give_tokens.clear();
                            self.trade_want_tokens.clear();
                            self.trade_my_search.clear();
                            self.trade_their_search.clear();
                            self.trade_my_page = 0;
                            self.trade_their_page = 0;
                            if !self.trade_friend_inv.contains_key(&l.user.id) {
                                let token = self.token.clone();
                                let path = format!("/api/users/{}/inventory", l.user.id);
                                self.spawn(ctx, move || Ev::UserInv(get_json::<UserInv>(token.as_deref(), &path)));
                            }
                        }
                    });
                });
            });
            ui.add_space(4.0);
        }
        if !f.outgoing.is_empty() {
            section_title(ui, "Исходящие заявки", Some(f.outgoing.len()));
            for l in &f.outgoing {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&l.user.display_name).strong());
                    ui.label(RichText::new(format!("@{}", l.user.username)).size(10.5).color(COL_MUTED));
                    let lid = l.link_id;
                    if b_ghost(ui, "Отменить").clicked() {
                        self.action(ctx, move |tk| delete_json::<serde_json::Value>(tk, &format!("/api/friends/{}", lid)).map(|_| "Заявка отменена".to_string()));
                    }
                });
            }
        }
    }

    // ------------------------------------------------------------- wallet
    // ------------------------------------------------------------- admin
    fn ui_admin(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.horizontal(|ui| {
            ui.label(semibold("Админ-панель", 18.0, COL_TEXT));
            ui.label(RichText::new("жетоны, предметы, баны и управление игроками").size(11.0).color(COL_MUTED));
        });
        ui.add_space(6.0);
        if self.admin_give_target.is_none() {
            self.admin_give_target = self.admin_users.first().map(|u| u.id);
        }
        egui::Frame::none().fill(COL_CARD).stroke(Stroke::new(1.0, COL_LINE)).rounding(Rounding::same(10.0)).inner_margin(Margin::same(12.0)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(semibold("Выдать предмет", 13.5, COL_TEXT));
            ui.horizontal(|ui| {
                ui.label(RichText::new("Кому:").size(11.0).color(COL_MUTED));
                let cur_name = self.admin_give_target.and_then(|id| self.admin_users.iter().find(|u| u.id == id)).map(|u| format!("{} (@{})", u.display_name, u.username)).unwrap_or_else(|| "выбери игрока".into());
                egui::ComboBox::from_id_source("adm_give_target").selected_text(cur_name).width(220.0).show_ui(ui, |ui| {
                    for u in &self.admin_users {
                        if ui.selectable_label(self.admin_give_target == Some(u.id), format!("{} (@{})", u.display_name, u.username)).clicked() {
                            self.admin_give_target = Some(u.id);
                        }
                    }
                });
                ui.label(RichText::new("Кол-во:").size(11.0).color(COL_MUTED));
                ui.add(egui::TextEdit::singleline(&mut self.admin_give_qty).desired_width(56.0));
            });
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.admin_item_query).hint_text("Название предмета, ключ или defindex").desired_width(320.0));
                if b_primary(ui, "Найти").clicked() {
                    let q = self.admin_item_query.trim().to_lowercase();
                    self.admin_item_searched = true;
                    if q.is_empty() {
                        self.admin_item_results.clear();
                    } else {
                        self.admin_item_results = self.catalog.iter().filter(|it| {
                            it.name.to_lowercase().contains(&q) || it.key.to_lowercase().contains(&q) || it.key.to_lowercase() == format!("tf2-{}", q) || it.key.to_lowercase() == q
                        }).take(40).cloned().collect();
                    }
                }
                ui.label(RichText::new(format!("в каталоге: {}", self.catalog.len())).size(10.5).color(COL_MUTED));
            });
            if !self.admin_item_results.is_empty() {
                ui.add_space(4.0);
                let results = self.admin_item_results.clone();
                let target = self.admin_give_target;
                let qty: i64 = self.admin_give_qty.trim().parse().unwrap_or(1).max(1).min(1000);
                egui::ScrollArea::vertical().id_source("adm_items").max_height(220.0).show(ui, |ui| {
                    for it in results {
                        ui.horizontal(|ui| {
                            let (rect, _) = ui.allocate_exact_size(egui::vec2(22.0, 22.0), egui::Sense::hover());
                            ui.painter().rect_filled(rect, 4.0, COL_CARD2);
                            ui.painter().text(rect.center(), Align2::CENTER_CENTER, kind_letter(&it.kind), FontId::proportional(11.0), COL_MUTED);
                            ui.label(RichText::new(&it.name).color(rarity_color(&it.rarity)).size(11.5));
                            ui.label(RichText::new(format!("{} · defindex {}", kind_ru(&it.kind), it.defindex.unwrap_or(0))).size(10.0).color(COL_MUTED));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if tf_btn_sized(ui, "Выдать", TfBtn::Primary, target.is_some(), None).clicked() {
                                    if let Some(uid) = target {
                                        let key = it.key.clone();
                                        let name = it.name.clone();
                                        self.action(ctx, move |tk| post_json::<serde_json::Value>(tk, &format!("/api/admin/users/{}/items", uid), serde_json::json!({"item_key": key, "quantity": qty})).map(|_| format!("Выдано: {} × {}", name, qty)));
                                    }
                                }
                            });
                        });
                    }
                });
            } else if self.admin_item_searched {
                ui.label(RichText::new("Ничего не найдено.").size(11.0).color(COL_MUTED));
            }
        });
        ui.add_space(8.0);
        section_title(ui, "Игроки", Some(self.admin_users.len()));
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.admin_tab_search).hint_text("Фильтр по логину или нику").desired_width(260.0));
        });
        let me_id = self.me.as_ref().map(|m| m.id).unwrap_or(0);
        let filter = self.admin_tab_search.trim().to_lowercase();
        let users: Vec<AdminUser> = self.admin_users.iter().filter(|u| filter.is_empty() || u.username.to_lowercase().contains(&filter) || u.display_name.to_lowercase().contains(&filter)).cloned().collect();
        for u in users {
            egui::Frame::none().fill(COL_CARD).stroke(Stroke::new(1.0, COL_LINE)).rounding(Rounding::same(10.0)).inner_margin(Margin::same(12.0)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    self.draw_avatar(ui, ctx, u.id, &u.display_name, u.avatar_hue, u.avatar_updated, 26.0, 7.0, 11.0);
                    if ui.add(egui::Label::new(RichText::new(&u.display_name).strong()).sense(egui::Sense::click())).on_hover_text("Открыть профиль").clicked() {
                        let uu = PubUser { id: u.id, username: u.username.clone(), display_name: u.display_name.clone(), avatar_hue: u.avatar_hue, avatar_updated: u.avatar_updated, bio: String::new(), online: u.online, relation: String::new() };
                        self.show_user_inventory(ctx, &uu);
                    }
                    ui.label(RichText::new(format!("@{} · id {}", u.username, u.id)).size(10.5).color(COL_MUTED));
                    if u.is_admin { ui.label(RichText::new("админ").size(10.5).color(COL_ACCENT2)); }
                    if u.banned { ui.label(RichText::new("забанен").size(10.5).color(COL_BAD)); }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new(format!("{} жет. · предметов {} · дропов {}", u.tokens, u.inv_count, u.drops_count)).size(10.5).color(COL_TEXT));
                    });
                });
                if u.banned && !u.ban_reason.is_empty() {
                    ui.label(RichText::new(format!("Причина бана: {}", u.ban_reason)).size(10.5).color(COL_BAD));
                }
                ui.horizontal_wrapped(|ui| {
                    {
                        let buf = self.admin_tok_inputs.entry(u.id).or_default();
                        ui.add(egui::TextEdit::singleline(buf).hint_text("жетоны").desired_width(90.0));
                    }
                    let val: i64 = self.admin_tok_inputs.get(&u.id).and_then(|s| s.trim().parse::<i64>().ok()).unwrap_or(0);
                    let uid = u.id;
                    if tf_btn_sized(ui, "Начислить", TfBtn::Green, val > 0, None).clicked() {
                        self.action(ctx, move |tk| post_json::<serde_json::Value>(tk, &format!("/api/admin/users/{}/tokens", uid), serde_json::json!({"delta": val, "reason": "Админ-панель: начисление"})).map(|_| format!("Начислено {} жетонов", val)));
                    }
                    if tf_btn_sized(ui, "Списать", TfBtn::Normal, val > 0, None).clicked() {
                        self.action(ctx, move |tk| post_json::<serde_json::Value>(tk, &format!("/api/admin/users/{}/tokens", uid), serde_json::json!({"delta": -val, "reason": "Админ-панель: списание"})).map(|_| format!("Списано {} жетонов", val)));
                    }
                    if tf_btn_sized(ui, "Установить", TfBtn::Normal, val >= 0, None).clicked() {
                        self.action(ctx, move |tk| post_json::<serde_json::Value>(tk, &format!("/api/admin/users/{}/tokens", uid), serde_json::json!({"set_tokens": val, "reason": "Админ-панель: установка баланса"})).map(|_| format!("Баланс установлен: {}", val)));
                    }
                    ui.add_space(6.0);
                    if tf_btn_sized(ui, "Выдать все предметы", TfBtn::Normal, true, None).clicked() {
                        self.action(ctx, move |tk| post_json::<serde_json::Value>(tk, &format!("/api/admin/users/{}/items/all", uid), serde_json::json!({})).map(|_| "Все предметы выданы".to_string()));
                    }
                    if tf_btn_sized(ui, "Очистить инвентарь", TfBtn::Normal, true, None).clicked() {
                        self.action(ctx, move |tk| post_json::<serde_json::Value>(tk, &format!("/api/admin/users/{}/inventory/clear", uid), serde_json::json!({})).map(|_| "Инвентарь очищен".to_string()));
                    }
                    if uid != me_id {
                        let new_banned = !u.banned;
                        if tf_btn_sized(ui, if u.banned { "Разбанить" } else { "Забанить" }, if u.banned { TfBtn::Green } else { TfBtn::Danger }, true, None).clicked() {
                            self.action(ctx, move |tk| post_json::<serde_json::Value>(tk, &format!("/api/admin/users/{}/ban", uid), serde_json::json!({"banned": new_banned, "reason": if new_banned { "Заблокирован администратором" } else { "" }})).map(|_| if new_banned { "Игрок забанен".to_string() } else { "Игрок разбанен".to_string() }));
                        }
                        let new_admin = !u.is_admin;
                        if tf_btn_sized(ui, if u.is_admin { "Снять админа" } else { "Сделать админом" }, TfBtn::Normal, true, None).clicked() {
                            self.action(ctx, move |tk| post_json::<serde_json::Value>(tk, &format!("/api/admin/users/{}/admin", uid), serde_json::json!({"is_admin": new_admin})).map(|_| if new_admin { "Права выданы".to_string() } else { "Права сняты".to_string() }));
                        }
                        if !u.is_admin && tf_btn_sized(ui, "Удалить", TfBtn::Danger, true, None).clicked() {
                            self.action(ctx, move |tk| delete_json::<serde_json::Value>(tk, &format!("/api/admin/users/{}", uid)).map(|_| "Игрок удалён".to_string()));
                        }
                    }
                });
            });
            ui.add_space(4.0);
        }
    }

    // ------------------------------------------------------------- wallet? (anchor)
    fn ui_craft_modal(&mut self, ctx: &egui::Context) {
        if !self.craft_open {
            return;
        }
        let mut open = true;
        let mut craft_now = false;
        egui::Window::new("Крафт: 3 предмета → 1")
            .collapsible(false)
            .resizable(false)
            .default_width(600.0)
            .anchor(Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .open(&mut open)
            .show(ctx, |ui| {
                ui.label(RichText::new("Выбери 3 свободных предмета. Результат — случайный предмет следующего уровня редкости.").size(11.0).color(COL_MUTED));
                ui.add_space(5.0);
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.craft_search).hint_text("Поиск по названию").desired_width(260.0));
                    ui.label(RichText::new(format!("Выбрано: {}/3", self.craft_sel.len())).size(11.5).color(if self.craft_sel.len() == 3 { COL_OK } else { COL_ACCENT2 }));
                });
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    let sel = self.craft_sel.clone();
                    for sid in sel {
                        if let Some(it) = self.inventory.iter().find(|x| x.id == sid) {
                            if b_ghost(ui, &format!("{} ×", it.name)).clicked() {
                                self.craft_sel.retain(|x| *x != sid);
                            }
                        }
                    }
                });
                ui.separator();
                let q = self.craft_search.trim().to_lowercase();
                let mut chosen: Option<i64> = None;
                egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
                    let mut shown = 0;
                    for it in self.inventory.iter().filter(|i| !i.locked && (q.is_empty() || i.name.to_lowercase().contains(&q))) {
                        let is_sel = self.craft_sel.contains(&it.id);
                        let label = format!("{}  ·  {} · {}", it.name, kind_ru(&it.kind), rarity_ru(&it.rarity));
                        if ui.selectable_label(is_sel, label).clicked() {
                            chosen = Some(it.id);
                        }
                        shown += 1;
                        if shown >= 250 {
                            break;
                        }
                    }
                    if shown == 0 {
                        ui.label(RichText::new("Ничего не найдено").color(COL_MUTED));
                    }
                });
                if let Some(cid) = chosen {
                    if self.craft_sel.contains(&cid) {
                        self.craft_sel.retain(|x| *x != cid);
                    } else if self.craft_sel.len() < 3 {
                        self.craft_sel.push(cid);
                    }
                }
                ui.separator();
                ui.horizontal(|ui| {
                    if tf_btn_sized(ui, "Перековать 3 → 1", TfBtn::Primary, self.craft_sel.len() == 3, None).clicked() {
                        craft_now = true;
                    }
                    if b_ghost(ui, "Закрыть").clicked() {
                        self.craft_open = false;
                    }
                });
            });
        if !open {
            self.craft_open = false;
        }
        if craft_now {
            self.do_craft(ctx);
        }
    }

    // ------------------------------------------------------------- forum
    fn ui_forum(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.horizontal(|ui| {
            ui.label(semibold("Форум", 18.0, COL_TEXT));
            ui.label(RichText::new("обсуждения, гайды и вопросы").size(11.0).color(COL_MUTED));
        });
        ui.add_space(8.0);
        if let Some(id) = self.forum_open_id {
            let _ = id;
            if b_ghost(ui, "← К списку тем").clicked() {
                self.forum_open_id = None;
                self.forum_open = None;
                self.forum_reply.clear();
            }
            ui.add_space(8.0);
            if let Some(t) = self.forum_open.clone() {
                egui::Frame::none().fill(COL_CARD).stroke(Stroke::new(1.0, COL_LINE)).rounding(Rounding::same(10.0)).inner_margin(Margin::same(12.0)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(semibold(&t.title, 16.0, COL_TEXT));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if t.can_delete && b_danger(ui, "Удалить тему").clicked() {
                                let tk = self.token.clone();
                                let tid = t.id;
                                self.spawn(ctx, move || Ev::ForumAction(delete_json::<serde_json::Value>(tk.as_deref(), &format!("/api/forum/threads/{}", tid)).map(|_| "Тема удалена".to_string())));
                                self.forum_open_id = None;
                                self.forum_open = None;
                            }
                        });
                    });
                    if let Some(a) = &t.author {
                        ui.horizontal(|ui| {
                            self.draw_avatar(ui, ctx, a.id, &a.display_name, a.avatar_hue, a.avatar_updated, 24.0, 6.0, 10.0);
                            ui.label(RichText::new(format!("{} · @{}", a.display_name, a.username)).size(11.0).color(COL_MUTED));
                            ui.label(RichText::new(fmt_time(t.created_at)).size(10.5).color(COL_MUTED));
                        });
                    }
                    ui.add_space(6.0);
                    ui.label(RichText::new(&t.body).size(12.5).color(COL_TEXT));
                });
                section_title(ui, "Ответы", Some(t.replies.len()));
                if t.replies.is_empty() {
                    empty_box(ui, "Ответов пока нет — будь первым!");
                }
                for r in &t.replies {
                    egui::Frame::none().fill(COL_CARD).stroke(Stroke::new(1.0, COL_LINE)).rounding(Rounding::same(9.0)).inner_margin(Margin::same(10.0)).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            if let Some(a) = &r.author {
                                self.draw_avatar(ui, ctx, a.id, &a.display_name, a.avatar_hue, a.avatar_updated, 20.0, 5.0, 9.0);
                                ui.label(RichText::new(&a.display_name).strong().size(12.0).color(COL_TEXT));
                            }
                            ui.label(RichText::new(fmt_time(r.created_at)).size(10.5).color(COL_MUTED));
                            if r.can_delete {
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if b_ghost(ui, "Удалить").clicked() {
                                        let tk = self.token.clone();
                                        let rid = r.id;
                                        self.spawn(ctx, move || Ev::ForumAction(delete_json::<serde_json::Value>(tk.as_deref(), &format!("/api/forum/replies/{}", rid)).map(|_| "Ответ удалён".to_string())));
                                    }
                                });
                            }
                        });
                        ui.add_space(4.0);
                        ui.label(RichText::new(&r.body).size(12.5).color(COL_TEXT));
                    });
                    ui.add_space(4.0);
                }
                ui.add_space(8.0);
                egui::Frame::none().fill(COL_CARD).stroke(Stroke::new(1.0, COL_LINE)).rounding(Rounding::same(10.0)).inner_margin(Margin::same(12.0)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new("Ответить в теме").size(11.0).color(COL_MUTED));
                    ui.add(egui::TextEdit::multiline(&mut self.forum_reply).desired_width(f32::INFINITY).desired_rows(3).hint_text("Текст ответа…"));
                    if b_primary(ui, "Ответить").clicked() {
                        let text = self.forum_reply.trim().to_string();
                        if !text.is_empty() {
                            let tk = self.token.clone();
                            let tid = t.id;
                            self.forum_reply.clear();
                            self.spawn(ctx, move || Ev::ForumAction(post_json::<serde_json::Value>(tk.as_deref(), &format!("/api/forum/threads/{}/replies", tid), serde_json::json!({"body": text})).map(|_| "Ответ добавлен".to_string())));
                        }
                    }
                });
            } else {
                empty_box(ui, "Загрузка темы…");
            }
            return;
        }
        let threads = self.forum_threads.threads.clone();
        egui::Frame::none().fill(COL_CARD).stroke(Stroke::new(1.0, COL_LINE)).rounding(Rounding::same(10.0)).inner_margin(Margin::same(12.0)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(semibold("Новая тема", 13.5, COL_TEXT));
            ui.add(egui::TextEdit::singleline(&mut self.forum_title).hint_text("Заголовок темы").desired_width(f32::INFINITY));
            ui.add(egui::TextEdit::multiline(&mut self.forum_body).hint_text("О чём хочешь рассказать или спросить?").desired_width(f32::INFINITY).desired_rows(3));
            if b_primary(ui, "Создать тему").clicked() {
                let title = self.forum_title.trim().to_string();
                let body = self.forum_body.trim().to_string();
                if title.chars().count() >= 3 && !body.is_empty() {
                    let tk = self.token.clone();
                    self.forum_title.clear();
                    self.forum_body.clear();
                    self.spawn(ctx, move || Ev::ForumAction(post_json::<serde_json::Value>(tk.as_deref(), "/api/forum/threads", serde_json::json!({"title": title, "body": body})).map(|_| "Тема создана".to_string())));
                } else {
                    self.toast("Заголовок минимум 3 символа и нужен текст темы");
                }
            }
        });
        section_title(ui, "Темы", Some(self.forum_threads.total.max(0) as usize));
        if threads.is_empty() {
            empty_box(ui, "Тем пока нет. Создай первую!");
        }
        for t in &threads {
            egui::Frame::none().fill(COL_CARD).stroke(Stroke::new(1.0, COL_LINE)).rounding(Rounding::same(9.0)).inner_margin(Margin::same(10.0)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    if ui.add(egui::Label::new(semibold(&t.title, 13.5, COL_TEXT)).sense(egui::Sense::click())).on_hover_text("Открыть тему").clicked() {
                        self.forum_open_id = Some(t.id);
                        self.forum_open = None;
                        self.forum_reply.clear();
                        let tk = self.token.clone();
                        let tid = t.id;
                        self.spawn(ctx, move || Ev::ForumThread(get_json::<ForumThreadDetail>(tk.as_deref(), &format!("/api/forum/threads/{}", tid))));
                    }
                    ui.label(RichText::new(format!("{} отв.", t.replies_count)).size(10.5).color(COL_MUTED));
                    if t.can_delete {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if b_ghost(ui, "Удалить").clicked() {
                                let tk = self.token.clone();
                                let tid = t.id;
                                self.spawn(ctx, move || Ev::ForumAction(delete_json::<serde_json::Value>(tk.as_deref(), &format!("/api/forum/threads/{}", tid)).map(|_| "Тема удалена".to_string())));
                            }
                        });
                    }
                });
                let preview: String = t.body.chars().take(140).collect();
                ui.label(RichText::new(preview.replace('\n', " ")).size(11.0).color(COL_MUTED));
                ui.horizontal(|ui| {
                    if let Some(a) = &t.author {
                        ui.label(RichText::new(&a.display_name).size(10.5).color(COL_MUTED));
                    }
                    ui.label(RichText::new(fmt_ago(t.updated_at)).size(10.5).color(COL_MUTED));
                    if ui.add(egui::Label::new(RichText::new("Открыть →").size(10.5).color(COL_ACCENT2)).sense(egui::Sense::click())).clicked() {
                        self.forum_open_id = Some(t.id);
                        self.forum_open = None;
                        self.forum_reply.clear();
                        let tk = self.token.clone();
                        let tid = t.id;
                        self.spawn(ctx, move || Ev::ForumThread(get_json::<ForumThreadDetail>(tk.as_deref(), &format!("/api/forum/threads/{}", tid))));
                    }
                });
            });
            ui.add_space(4.0);
        }
    }

    // ------------------------------------------------------------- chats (ЛС)
    fn ui_chats(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.horizontal(|ui| {
            ui.label(semibold("Чаты", 18.0, COL_TEXT));
            ui.label(RichText::new("личные сообщения между игроками").size(11.0).color(COL_MUTED));
        });
        ui.add_space(8.0);
        if let Some(uid) = self.chat_open_id {
            if b_ghost(ui, "← Все чаты").clicked() {
                self.chat_open_id = None;
                self.chat_open = None;
                self.chat_input.clear();
            }
            ui.add_space(6.0);
            if let Some(t) = self.chat_open.clone() {
                if let Some(u) = &t.user {
                    ui.horizontal(|ui| {
                        self.draw_avatar(ui, ctx, u.id, &u.display_name, u.avatar_hue, u.avatar_updated, 28.0, 7.0, 11.0);
                        ui.label(semibold(&u.display_name, 14.0, COL_TEXT));
                        ui.label(RichText::new(format!("@{}", u.username)).size(11.0).color(COL_MUTED));
                        if ui.add(egui::Label::new(RichText::new("Профиль").size(11.0).color(COL_ACCENT2)).sense(egui::Sense::click())).clicked() {
                            let uu = u.clone();
                            self.show_user_inventory(ctx, &uu);
                        }
                    });
                }
                ui.add_space(6.0);
                egui::Frame::none().fill(Color32::from_rgb(0x1f, 0x1a, 0x16)).stroke(Stroke::new(1.0, COL_LINE)).rounding(Rounding::same(10.0)).inner_margin(Margin::same(10.0)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    if t.messages.is_empty() {
                        ui.label(RichText::new("Сообщений пока нет — напиши первым!").size(11.5).color(COL_MUTED));
                    }
                    for m in &t.messages {
                        ui.horizontal(|ui| {
                            if m.from_me {
                                ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
                                    ui.vertical(|ui| {
                                        ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
                                            egui::Frame::none().fill(Color32::from_rgb(0xb8, 0x55, 0x2b)).stroke(Stroke::new(1.0, Color32::from_rgb(0x33, 0x1a, 0x0f))).rounding(Rounding::same(8.0)).inner_margin(Margin::symmetric(8.0, 5.0)).show(ui, |ui| {
                                                ui.set_max_width(460.0);
                                                ui.label(RichText::new(&m.body).size(12.0).color(Color32::from_rgb(0xfb, 0xf3, 0xe2)));
                                            });
                                        });
                                        ui.label(RichText::new(format!("{}{}", fmt_time(m.created_at), if m.read { " · прочитано" } else { "" })).size(9.5).color(COL_MUTED));
                                    });
                                });
                            } else {
                                ui.vertical(|ui| {
                                    egui::Frame::none().fill(Color32::from_rgb(0x2e, 0x27, 0x20)).stroke(Stroke::new(1.0, COL_LINE)).rounding(Rounding::same(8.0)).inner_margin(Margin::symmetric(8.0, 5.0)).show(ui, |ui| {
                                        ui.set_max_width(460.0);
                                        ui.label(RichText::new(&m.body).size(12.0).color(COL_TEXT));
                                    });
                                    ui.label(RichText::new(fmt_time(m.created_at)).size(9.5).color(COL_MUTED));
                                });
                            }
                        });
                        ui.add_space(3.0);
                    }
                });
                if self.chat_scroll {
                    ui.scroll_to_cursor(Some(Align::BOTTOM));
                    self.chat_scroll = false;
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let resp = ui.add(egui::TextEdit::singleline(&mut self.chat_input).hint_text("Сообщение…").desired_width((ui.available_width() - 110.0).max(160.0)));
                    let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    if b_primary(ui, "Отправить").clicked() || enter {
                        let body = self.chat_input.trim().to_string();
                        if !body.is_empty() {
                            let tk = self.token.clone();
                            self.chat_input.clear();
                            self.chat_scroll = true;
                            self.spawn(ctx, move || Ev::ChatAction(post_json::<serde_json::Value>(tk.as_deref(), &format!("/api/chats/{}/messages", uid), serde_json::json!({"body": body})).map(|_| String::new())));
                        }
                    }
                });
            } else {
                empty_box(ui, "Загрузка чата…");
            }
            return;
        }
        egui::Frame::none().fill(COL_CARD).stroke(Stroke::new(1.0, COL_LINE)).rounding(Rounding::same(10.0)).inner_margin(Margin::same(10.0)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let resp = ui.add(egui::TextEdit::singleline(&mut self.chat_new_user).hint_text("Логин игрока, чтобы начать чат").desired_width(280.0));
                let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if b_primary(ui, "Найти").clicked() || enter {
                    let q = self.chat_new_user.trim().to_string();
                    if !q.is_empty() {
                        let tk = self.token.clone();
                        let path = format!("/api/users/search?q={}", q.replace(' ', "%20"));
                        self.spawn(ctx, move || Ev::ChatSearch(get_json::<Vec<PubUser>>(tk.as_deref(), &path)));
                    }
                }
            });
        });
        if !self.chat_search_results.is_empty() {
            let results = self.chat_search_results.clone();
            ui.add_space(6.0);
            egui::Frame::none().fill(Color32::from_rgb(0x1f, 0x1a, 0x16)).stroke(Stroke::new(1.0, COL_LINE)).rounding(Rounding::same(9.0)).inner_margin(Margin::same(10.0)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                for u in &results {
                    ui.horizontal(|ui| {
                        self.draw_avatar(ui, ctx, u.id, &u.display_name, u.avatar_hue, u.avatar_updated, 22.0, 6.0, 9.5);
                        ui.label(RichText::new(&u.display_name).strong());
                        ui.label(RichText::new(format!("@{}", u.username)).size(10.5).color(COL_MUTED));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if b_primary(ui, "Написать").clicked() {
                                let id = u.id;
                                self.chat_open_id = Some(id);
                                self.chat_open = None;
                                self.chat_scroll = true;
                                self.chat_search_results.clear();
                                self.chat_new_user.clear();
                                let tk = self.token.clone();
                                self.spawn(ctx, move || Ev::ChatThread(get_json::<ChatThreadResp>(tk.as_deref(), &format!("/api/chats/{}/messages", id))));
                            }
                        });
                    });
                }
            });
        }
        let convs = self.chats.conversations.clone();
        section_title(ui, "Диалоги", Some(convs.len()));
        if convs.is_empty() {
            empty_box(ui, "Диалогов пока нет — найди игрока по логину выше и напиши первым.");
        }
        for c in &convs {
            egui::Frame::none().fill(COL_CARD).stroke(Stroke::new(1.0, COL_LINE)).rounding(Rounding::same(9.0)).inner_margin(Margin::same(10.0)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    if let Some(u) = &c.user {
                        self.draw_avatar(ui, ctx, u.id, &u.display_name, u.avatar_hue, u.avatar_updated, 30.0, 8.0, 11.5);
                        ui.label(RichText::new(&u.display_name).strong());
                        ui.label(RichText::new(format!("@{}", u.username)).size(10.5).color(COL_MUTED));
                    }
                    if let Some(last) = &c.last_message {
                        let preview = format!("{}{}", if last.from_me { "Ты: " } else { "" }, last.body.chars().take(60).collect::<String>());
                        ui.label(RichText::new(preview).size(11.0).color(COL_MUTED));
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if b_primary(ui, "Открыть").clicked() {
                            let id = c.user_id;
                            self.chat_open_id = Some(id);
                            self.chat_open = None;
                            self.chat_scroll = true;
                            let tk = self.token.clone();
                            self.spawn(ctx, move || Ev::ChatThread(get_json::<ChatThreadResp>(tk.as_deref(), &format!("/api/chats/{}/messages", id))));
                        }
                        if c.unread > 0 {
                            ui.label(RichText::new(format!("{} новых", c.unread)).size(10.5).color(COL_ACCENT2));
                        }
                    });
                });
            });
            ui.add_space(4.0);
        }
    }

    fn ui_wallet(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let w = self.wallet.clone().unwrap_or_default();
        let tokens = self.me.as_ref().map(|m| m.tokens).unwrap_or(w.tokens);
        let st = self.stats.clone().unwrap_or_default();
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(semibold("Профиль", 18.0, COL_TEXT));
                ui.label(RichText::new("профиль Steam, жетоны, статистика, достижения и таблица лидеров").size(11.0).color(COL_MUTED));
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if b_normal(ui, if self.profile_edit { "Свернуть" } else { "Редактировать профиль" }).clicked() {
                    if !self.profile_edit {
                        if let Some(m) = &self.me {
                            self.prof_name = m.display_name.clone();
                            self.prof_user = m.username.clone();
                            self.prof_hue = m.avatar_hue as f32;
                            self.prof_bio = m.bio.clone();
                            self.prof_cur_pw.clear();
                            self.prof_new_pw.clear();
                            self.prof_new_pw2.clear();
                        }
                    }
                    self.profile_edit = !self.profile_edit;
                }
            });
        });
        ui.add_space(8.0);
        if self.profile_edit {
            let me_snapshot = self.me.clone().unwrap_or_default();
            egui::Frame::none().fill(COL_CARD).stroke(Stroke::new(1.0, COL_ACCENT)).rounding(Rounding::same(10.0)).inner_margin(Margin::same(14.0)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(semibold("Редактирование профиля", 14.0, COL_TEXT));
                ui.label(RichText::new("Ник и цвет аватарки видны в лаунчере, на сайте и в игре (Steam-профиль Goldberg).").size(10.5).color(COL_MUTED));
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    // live avatar preview
                    let nm_av = self.prof_name.clone();
                    self.draw_avatar(ui, ctx, me_snapshot.id, &nm_av, self.prof_hue as f64, me_snapshot.avatar_updated, 64.0, 14.0, 26.0);
                    ui.add_space(10.0);
                    ui.vertical(|ui| {
                        ui.label(RichText::new("Отображаемое имя (ник в игре)").size(10.5).color(COL_MUTED));
                        ui.add(egui::TextEdit::singleline(&mut self.prof_name).hint_text("Ник (1–24 символа)").desired_width(320.0).char_limit(24));
                        ui.add_space(4.0);
                        ui.label(RichText::new("Логин (для входа)").size(10.5).color(COL_MUTED));
                        ui.add(egui::TextEdit::singleline(&mut self.prof_user).hint_text("латиница, цифры, _ (3–20)").desired_width(220.0).char_limit(20));
                    });
                });
                ui.add_space(4.0);
                ui.label(RichText::new("Описание профиля (до 300 символов)").size(10.5).color(COL_MUTED));
                ui.add(egui::TextEdit::multiline(&mut self.prof_bio).hint_text("Расскажи о себе — видно в профиле").desired_width(560.0).desired_rows(3).char_limit(300));
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Цвет аватарки:").size(11.0).color(COL_MUTED));
                    let hue_label = format!("{}°", self.prof_hue.round() as i32);
                    ui.add(egui::Slider::new(&mut self.prof_hue, 0.0..=359.0).show_value(false).text(hue_label));
                    ui.label(RichText::new("Логин: @").size(10.5).color(COL_MUTED));
                    ui.label(RichText::new(&me_snapshot.username).size(10.5).color(COL_MUTED));
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if b_primary(ui, "Сохранить профиль").clicked() {
                        let dn = self.prof_name.trim().to_string();
                        let un = self.prof_user.trim().to_string();
                        let hue = self.prof_hue.round() as i64;
                        let bio = self.prof_bio.trim().to_string();
                        let ok_un = un.len() >= 3 && un.len() <= 20 && un.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
                        if dn.is_empty() || dn.chars().count() > 24 {
                            self.toast("Ник: от 1 до 24 символов");
                        } else if !ok_un {
                            self.toast("Логин: 3–20 символов, латиница, цифры, _");
                        } else if bio.chars().count() > 300 {
                            self.toast("Описание: максимум 300 символов");
                        } else {
                            let tk = self.token.clone();
                            let body = serde_json::json!({"display_name": dn, "username": un, "avatar_hue": hue, "bio": bio});
                            self.spawn(ctx, move || Ev::Profile(post_json::<Me>(tk.as_deref(), "/api/me/profile", body)));
                        }
                    }
                    if b_ghost(ui, "Отмена").clicked() {
                        self.profile_edit = false;
                    }
                    if b_ghost(ui, "Загрузить аватарку").clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("Изображения", &["png", "jpg", "jpeg", "webp"])
                            .pick_file()
                        {
                            match std::fs::read(&path) {
                                Ok(data) if data.is_empty() => self.toast("Пустой файл"),
                                Ok(data) if data.len() > 12 * 1024 * 1024 => self.toast("Файл слишком большой (максимум 12 МБ)"),
                                Ok(data) => {
                                    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
                                    let mime = match ext.as_str() {
                                        "png" => "image/png",
                                        "webp" => "image/webp",
                                        _ => "image/jpeg",
                                    };
                                    let tk = self.token.clone();
                                    self.spawn(ctx, move || Ev::Profile(upload_avatar(tk.as_deref(), &data, mime)));
                                }
                                Err(e) => self.toast(format!("Не удалось прочитать файл: {}", e)),
                            }
                        }
                    }
                    if me_snapshot.avatar_updated > 0 && b_ghost(ui, "Сбросить аватарку").clicked() {
                        let tk = self.token.clone();
                        self.spawn(ctx, move || Ev::Profile(delete_json::<Me>(tk.as_deref(), "/api/me/avatar")));
                    }
                });
                ui.label(RichText::new("Кастомная аватарка (PNG/JPG/WebP до 12 МБ) видна на сайте, в лаунчере и в игре — в том числе как аватарка Steam-профиля Goldberg.").size(10.0).color(COL_MUTED));
                ui.add_space(8.0);
                ui.separator();
                ui.add_space(4.0);
                ui.label(semibold("Смена пароля", 13.0, COL_TEXT));
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new("Текущий пароль").size(10.5).color(COL_MUTED));
                        ui.add(egui::TextEdit::singleline(&mut self.prof_cur_pw).password(true).desired_width(200.0));
                    });
                    ui.vertical(|ui| {
                        ui.label(RichText::new("Новый пароль").size(10.5).color(COL_MUTED));
                        ui.add(egui::TextEdit::singleline(&mut self.prof_new_pw).password(true).desired_width(200.0));
                    });
                    ui.vertical(|ui| {
                        ui.label(RichText::new("Повторите новый").size(10.5).color(COL_MUTED));
                        ui.add(egui::TextEdit::singleline(&mut self.prof_new_pw2).password(true).desired_width(200.0));
                    });
                });
                ui.add_space(4.0);
                if b_normal(ui, "Сменить пароль").clicked() {
                    let cur = self.prof_cur_pw.clone();
                    let new1 = self.prof_new_pw.clone();
                    let new2 = self.prof_new_pw2.clone();
                    if new1.len() < 4 {
                        self.toast("Новый пароль минимум 4 символа");
                    } else if new1 != new2 {
                        self.toast("Пароли не совпадают");
                    } else if cur.is_empty() {
                        self.toast("Введи текущий пароль");
                    } else {
                        self.prof_cur_pw.clear();
                        self.prof_new_pw.clear();
                        self.prof_new_pw2.clear();
                        self.action(ctx, move |tk| {
                            post_json::<serde_json::Value>(tk, "/api/me/password", serde_json::json!({"current_password": cur, "new_password": new1}))
                                .map(|_| "Пароль изменён".to_string())
                        });
                    }
                }
            });
            ui.add_space(8.0);
        }
        let s = &st.stats;
        egui::Frame::none().fill(COL_CARD).stroke(Stroke::new(1.0, COL_LINE)).rounding(Rounding::same(10.0)).inner_margin(Margin::same(14.0)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new("Баланс").size(11.0).color(COL_MUTED));
                    ui.label(RichText::new(format!("{} жетонов", tokens)).strong().size(22.0).color(COL_ACCENT2));
                });
                ui.add_space(24.0);
                ui.vertical(|ui| {
                    ui.label(RichText::new("Уровень").size(11.0).color(COL_MUTED));
                    ui.label(RichText::new(format!("{}", s.level.max(1))).strong().size(22.0).color(COL_TEXT));
                });
                ui.add_space(24.0);
                ui.vertical(|ui| {
                    ui.label(RichText::new("Активная игра").size(11.0).color(COL_MUTED));
                    ui.label(RichText::new(fmt_play_time(s.play_seconds)).strong().size(17.0).color(COL_TEXT));
                });
                ui.add_space(24.0);
                ui.vertical(|ui| {
                    ui.label(RichText::new("Предметов").size(11.0).color(COL_MUTED));
                    ui.label(RichText::new(format!("{}", s.items)).strong().size(17.0).color(COL_TEXT));
                });
                ui.add_space(24.0);
                ui.vertical(|ui| {
                    ui.label(RichText::new("Достижения").size(11.0).color(COL_MUTED));
                    ui.label(RichText::new(format!("{}/{}", s.achievements_unlocked, s.achievements_total)).strong().size(17.0).color(COL_TEXT));
                });
            });
            ui.add_space(6.0);
            ui.label(RichText::new(format!("Обменов: {} · Продаж: {} · Контрактов получено: {} · Дропов: {}", s.trades, s.sales, s.contracts_claimed, s.drops)).size(11.0).color(COL_MUTED));
        });
        section_title(ui, "Достижения", Some(st.achievements.iter().filter(|a| a.unlocked).count()));
        if st.achievements.is_empty() {
            empty_box(ui, "Достижения загружаются…");
        } else {
            for a in &st.achievements {
                let border = if a.unlocked { Color32::from_rgb(0x3f, 0x5a, 0x33) } else { COL_LINE };
                egui::Frame::none().fill(COL_CARD).stroke(Stroke::new(1.0, border)).rounding(Rounding::same(8.0)).inner_margin(Margin::same(10.0)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(semibold(&a.title, 12.5, if a.unlocked { COL_TEXT } else { COL_MUTED }));
                        ui.label(RichText::new(&a.descr).size(10.5).color(COL_MUTED));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if a.unlocked {
                                ui.label(RichText::new(format!("получено · +{} ж.", a.reward_tokens)).size(10.5).color(COL_OK));
                            } else {
                                ui.label(RichText::new(format!("+{} ж.", a.reward_tokens)).size(10.5).color(COL_ACCENT2));
                                let frac = if a.target > 0.0 { (a.current / a.target).clamp(0.0, 1.0) as f32 } else { 0.0 };
                                ui.add(egui::ProgressBar::new(frac).desired_width(170.0).fill(COL_ACCENT).text(format!("{:.0} / {:.0}", a.current, a.target)));
                            }
                        });
                    });
                });
                ui.add_space(3.0);
            }
        }
        section_title(ui, "Таблица лидеров", Some(st.leaderboard.len()));
        if st.leaderboard.is_empty() {
            empty_box(ui, "Пока пусто.");
        } else {
            for r in &st.leaderboard {
                let (fill, stroke_c) = if r.is_me { (COL_CARD2, COL_ACCENT) } else { (Color32::from_rgb(0x1f, 0x1a, 0x16), COL_LINE) };
                egui::Frame::none().fill(fill).stroke(Stroke::new(1.0, stroke_c)).rounding(Rounding::same(8.0)).inner_margin(Margin::same(8.0)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("#{}", r.rank)).strong().size(12.0).color(if r.rank <= 3 { COL_ACCENT2 } else { COL_MUTED }));
                        ui.label(RichText::new(&r.user.display_name).strong().color(if r.is_me { COL_ACCENT2 } else { COL_TEXT }));
                        ui.label(RichText::new(format!("@{}", r.user.username)).size(10.5).color(COL_MUTED));
                        ui.label(RichText::new(format!("{} очков", r.score)).size(11.0).color(COL_TEXT));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(RichText::new(format!("{} предм. · {} · {} обм.", r.items_count, fmt_play_time(r.play_seconds), r.trades_count)).size(10.5).color(COL_MUTED));
                        });
                    });
                });
                ui.add_space(3.0);
            }
        }
        section_title(ui, "Операции", None);
        if w.ledger.is_empty() {
            empty_box(ui, "Операций пока нет.");
        }
        for op in &w.ledger {
            egui::Frame::none().fill(Color32::from_rgb(0x1f, 0x1a, 0x16)).stroke(Stroke::new(1.0, COL_LINE)).rounding(Rounding::same(8.0)).inner_margin(Margin::same(9.0)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let pos = op.delta > 0;
                    ui.label(RichText::new(format!("{}{}", if pos { "+" } else { "" }, op.delta)).strong().color(if pos { COL_OK } else { COL_BAD }));
                    ui.label(RichText::new(&op.reason).color(COL_TEXT));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new(fmt_time(op.created_at)).size(10.5).color(COL_MUTED));
                    });
                });
            });
            ui.add_space(3.0);
        }
    }

    fn ui_toast(&mut self, ctx: &egui::Context) {
        if let Some((msg, until)) = self.toast.clone() {
            if game::now_ts() > until {
                self.toast = None;
                return;
            }
            egui::Area::new(egui::Id::new("toast"))
                .anchor(Align2::CENTER_BOTTOM, egui::vec2(0.0, -22.0))
                .show(ctx, |ui| {
                    egui::Frame::none().fill(COL_CARD2).stroke(Stroke::new(1.0, COL_ACCENT)).rounding(Rounding::same(9.0)).inner_margin(Margin::symmetric(14.0, 9.0)).show(ui, |ui| {
                        ui.label(RichText::new(&msg).size(12.0).color(COL_TEXT));
                    });
                });
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_events(ctx);
        self.handle_job_completion();
        self.ensure_my_avatar(ctx);

        let now = game::now_ts();
        if self.pending_update.is_some() && !game::is_game_running() {
            self.apply_update(ctx);
        }
        if now - self.last_update_check > 1800.0 {
            self.last_update_check = now;
            if !self.update_downloading && self.pending_update.is_none() {
                self.update_downloading = true;
                self.spawn(ctx, || Ev::LauncherInfo(get_json::<LauncherInfo>(None, game::launcher_info_path())));
            }
        }
        if self.token.is_some() && self.me.is_some() {
            if now - self.last_refresh > 8.0 {
                self.last_refresh = now;
                self.simple_refresh(ctx);
            }
            if now - self.last_local_poll > 2.0 {
                self.last_local_poll = now;
                self.game_running = game::is_game_running();
            }
            if now - self.last_mm_poll > 2.5 {
                self.last_mm_poll = now;
                let t = self.token.clone();
                self.spawn(ctx, move || Ev::MM(get_json::<Matchmaking>(t.as_deref(), "/api/matchmaking")));
            }
        }

        if self.me.is_none() {
            self.ui_login(ctx);
        } else {
            self.ui_topbar(ctx);
            egui::CentralPanel::default()
                .frame(egui::Frame::none().fill(COL_BG).inner_margin(Margin::symmetric(18.0, 14.0)))
                .show(ctx, |ui| {
                    egui::ScrollArea::vertical().id_source("main_scroll").auto_shrink([false, false]).show(ui, |ui| {
                        match self.tab {
                            Tab::Play => self.ui_play(ui, ctx),
                            Tab::Lobbies => self.ui_lobbies(ui, ctx),
                            Tab::Mvm => self.ui_mvm(ui, ctx),
                            Tab::Inventory => self.ui_inventory(ui, ctx),
                            Tab::Shop => self.ui_shop(ui, ctx),
                            Tab::Drops => self.ui_drops(ui, ctx),
                            Tab::Trades => self.ui_trades(ui, ctx),
                            Tab::Market => self.ui_market(ui, ctx),
                            Tab::Friends => self.ui_friends(ui, ctx),
                            Tab::Forum => self.ui_forum(ui, ctx),
                            Tab::Chats => self.ui_chats(ui, ctx),
                            Tab::Wallet => self.ui_wallet(ui, ctx),
                            Tab::Admin => self.ui_admin(ui, ctx),
                        }
                        ui.add_space(30.0);
                    });
                });
            self.ui_trade_modal(ctx);
            self.ui_view_inv(ctx);
            self.ui_sell_picker(ctx);
            self.ui_sell_modal(ctx);
            self.ui_craft_modal(ctx);
        }
        self.ui_toast(ctx);
        ctx.request_repaint_after(Duration::from_millis(250));
    }
}

fn paint_avatar(ui: &mut egui::Ui, tex: Option<&egui::TextureHandle>, hue: f64, initial: &str, size: f32, radius: f32, font: f32) {
    let (r, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    if let Some(t) = tex {
        ui.put(
            r,
            egui::Image::new(egui::load::SizedTexture::new(t.id(), egui::vec2(size, size)))
                .rounding(Rounding::same(radius)),
        );
    } else {
        ui.painter().circle_filled(r.center(), size / 2.0 - 1.0, hue_color(hue));
        ui.painter().text(r.center(), Align2::CENTER_CENTER, initial, FontId::proportional(font), COL_DARK_TXT);
    }
}

fn load_icon() -> egui::IconData {
    match image::load_from_memory(game::EMBED_ICON_PNG) {
        Ok(im) => {
            let rgba = im.to_rgba8();
            let (w, h) = rgba.dimensions();
            egui::IconData { rgba: rgba.into_raw(), width: w, height: h }
        }
        Err(_) => egui::IconData { rgba: vec![], width: 0, height: 0 },
    }
}

#[cfg(target_os = "windows")]
fn acquire_watcher_lock() -> bool {
    use std::os::windows::ffi::OsStrExt;
    let name: Vec<u16> = std::ffi::OsStr::new("Local\\MannCoLegacyLoadoutWatcher").encode_wide().chain(std::iter::once(0)).collect();
    extern "system" {
        fn CreateMutexW(attrs: *mut std::ffi::c_void, initial_owner: i32, name: *const u16) -> *mut std::ffi::c_void;
        fn GetLastError() -> u32;
    }
    unsafe {
        let h = CreateMutexW(std::ptr::null_mut(), 0, name.as_ptr());
        if h.is_null() {
            return true;
        }
        if GetLastError() == 183 {
            return false;
        }
        true
    }
}

#[cfg(not(target_os = "windows"))]
fn acquire_watcher_lock() -> bool {
    use std::os::unix::io::AsRawFd;
    extern "C" {
        fn flock(fd: i32, operation: i32) -> i32;
    }
    let _ = std::fs::create_dir_all(game::data_dir());
    let path = game::data_dir().join("watch.lock");
    if let Ok(f) = std::fs::OpenOptions::new().create(true).write(true).open(&path) {
        let r = unsafe { flock(f.as_raw_fd(), 2 | 4) };
        if r == 0 {
            std::mem::forget(f);
            return true;
        }
    }
    false
}

fn watch_log(msg: &str) {
    if std::env::var_os("MCL_WATCH_DEBUG").is_none() {
        return;
    }
    let _ = std::fs::create_dir_all(game::data_dir());
    let path = game::data_dir().join("watch.log");
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
        let _ = writeln!(f, "{} {}", game::now_ts() as i64, msg);
    }
}

fn run_loadout_watcher() {
    watch_log("start");
    if !acquire_watcher_lock() {
        watch_log("lock busy, exit");
        return;
    }
    watch_log("lock acquired");
    let env_token = std::env::var("MCL_WATCH_TOKEN").ok().filter(|s| !s.is_empty());
    let mut token: Option<String> = env_token.clone();
    let mut sid: Option<String> = None;
    let mut last_identity_check = 0.0f64;
    loop {
        let now = game::now_ts();
        if token.is_none() || now - last_identity_check > 30.0 {
            last_identity_check = now;
            if token.is_none() {
                token = load_session();
            }
            if let Some(t) = token.clone() {
                match get_json::<Me>(Some(&t), "/api/me") {
                    Ok(me) => {
                        watch_log(&format!("identity sid={}", me.steam_id));
                        sid = Some(me.steam_id);
                    }
                    Err(e) => {
                        watch_log(&format!("me error: {}", e));
                        if env_token.is_none() {
                            token = None;
                            sid = None;
                        }
                    }
                }
            }
        }
        let (Some(tk), Some(my_sid)) = (token.clone(), sid.clone()) else {
            std::thread::sleep(Duration::from_millis(1500));
            continue;
        };
        while !game::is_game_running() {
            std::thread::sleep(Duration::from_millis(800));
            if game::now_ts() - last_identity_check > 20.0 {
                break;
            }
        }
        if !game::is_game_running() {
            continue;
        }
        let gd = game::load_game_dir();
        watch_log(&format!("game running gd={} sid={}", gd, my_sid));
        game::sync_game_avatars(&gd, &my_sid);
        watch_log("avatars synced");
        let mut cur_path: Option<std::path::PathBuf> = None;
        let mut last_sig: Option<(u128, u64)> = None;
        let mut last_sent: Option<(String, String, String)> = None;
        let mut next_hb = Instant::now() + Duration::from_secs(30);
        while game::is_game_running() {
            let active = game::active_game_steamid(&gd);
            let mine = active.as_deref() == Some(my_sid.as_str());
            if !mine {
                watch_log(&format!("steamid mismatch active={:?} mine={}", active, my_sid));
            }
            if mine {
                let path = game::save_root(&gd, &my_sid).join("440").join("items.json");
                if cur_path.as_deref() != Some(path.as_path()) {
                    cur_path = Some(path.clone());
                    last_sig = None;
                    last_sent = None;
                }
                if Instant::now() >= next_hb {
                    next_hb = Instant::now() + Duration::from_secs(30);
                    let _ = post_json::<serde_json::Value>(Some(&tk), "/api/play/heartbeat", serde_json::json!({ "seconds": 30 }));
                }
                let sig = std::fs::metadata(&path).ok().and_then(|m| {
                    let t = m.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_nanos();
                    Some((t, m.len()))
                });
                if sig.is_some() && sig != last_sig {
                    if let Some(equip) = game::equip_map_from_items_file(&gd, &my_sid) {
                        last_sig = sig;
                        let s = equip.to_string();
                        let already = last_sent.as_ref().map(|(t, id, e)| t == &tk && id == &my_sid && e == &s).unwrap_or(false);
                        if !already {
                            watch_log(&format!("sync equip {}", s));
                            let res = post_json::<serde_json::Value>(Some(&tk), "/api/loadout/sync", serde_json::json!({ "equip": equip }));
                            match &res {
                                Ok(_) => {
                                    watch_log("sync ok");
                                    last_sent = Some((tk.clone(), my_sid.clone(), s));
                                }
                                Err(e) => watch_log(&format!("sync error: {}", e)),
                            }
                        }
                    }
                } else if sig.is_none() {
                    watch_log("items.json missing");
                }
            }
            std::thread::sleep(Duration::from_millis(700));
        }
    }
}

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    #[cfg(not(target_os = "windows"))]
    if args.iter().any(|a| a == "--extract-linux32") {
        match game::extract_linux32_runtime() {
            Some(p) => println!("{}", p.display()),
            None => eprintln!("failed to extract bundled 32-bit runtime"),
        }
        return Ok(());
    }
    #[cfg(not(target_os = "windows"))]
    if args.iter().any(|a| a == "--extract-xwayland") {
        match game::extract_bundled_xwayland() {
            Some(p) => println!("{}", p.display()),
            None => eprintln!("failed to extract bundled Xwayland"),
        }
        return Ok(());
    }
    if args.iter().any(|a| a == "--watch") {
        run_loadout_watcher();
        return Ok(());
    }
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("MannCo Legacy Launcher {} ({}-{})", LAUNCHER_VERSION, std::env::consts::OS, std::env::consts::ARCH);
        return Ok(());
    }
    if args.iter().any(|a| a == "--sync-only") {
        // Headless helper: materialise embedded GC/emulator files and sync inventory.
        let dir = game::load_game_dir();
        let token = load_session();
        let has_tok = token.is_some();
        let me = token.as_deref().and_then(|t| get_json::<Me>(Some(t), "/api/me").ok());
        let sid = me.as_ref().map(|m| m.steam_id.clone()).unwrap_or_else(|| "76561198000000440".to_string());
        game::ensure_gc_setup_for(
            &dir,
            me.as_ref().map(|m| m.steam_id.as_str()),
            me.as_ref().map(|m| m.username.as_str()),
            me.as_ref().map(|m| m.display_name.as_str()),
            me.as_ref().map(|m| m.avatar_hue).unwrap_or(20.0),
        );
        game::sync_gc_items(&dir, token.as_deref(), &sid);
        if let Some(m) = &me {
            game::refresh_game_avatar(&dir, m.id, &sid, m.avatar_hue, m.avatar_updated);
        }
        game::sync_game_avatars(&dir, &sid);
        if let Some(t) = token.as_deref() {
            match game::sync_loadout(&dir, t, &sid) {
                Ok(n) => println!("loadout synced: {} equipped", n),
                Err(e) => println!("loadout sync err: {}", e),
            }
        }
        let p = game::save_root(&dir, &sid).join("440").join("items.json");
        let (count, qualities): (usize, Vec<i64>) = std::fs::read_to_string(&p).ok()
            .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
            .and_then(|v| v.as_object().cloned())
            .map(|o| {
                let mut q: Vec<i64> = o.values().filter_map(|x| x.get("quality").and_then(|v| v.as_i64())).collect();
                q.sort_unstable(); q.dedup();
                (o.len(), q)
            })
            .unwrap_or((0, vec![]));
        println!("sync-only dir={} token={} items={} qualities={:?}", dir, has_tok, count, qualities);
        return Ok(());
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 780.0])
            .with_min_inner_size([980.0, 640.0])
            .with_icon(load_icon())
            .with_title("MannCo Legacy Launcher"),
        centered: true,
        ..Default::default()
    };
    let _ = Instant::now();
    eframe::run_native(
        "MannCo Legacy Launcher",
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
}
