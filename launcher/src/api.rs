use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub const BASE: &str = "https://mannco.lesad710.duckdns.org";
pub const UA: &str = "MannCoLegacyLauncher/1.0 (Rust)";

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AuthResp {
    pub token: String,
    pub user: Me,
    pub welcome_drop: Option<CatalogItem>,
    pub twofa_required: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Me {
    pub id: i64,
    pub username: String,
    pub display_name: String,
    pub avatar_hue: f64,
    pub avatar_updated: i64,
    pub bio: String,
    pub online: bool,
    pub tokens: i64,
    pub next_drop_at: f64,
    pub drop_interval: f64,
    pub play_seconds: f64,
    pub active_total: f64,
    pub tokens_per_hour: i64,
    pub is_admin: bool,
    pub steam_id: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AdminUser {
    pub id: i64,
    pub username: String,
    pub display_name: String,
    pub avatar_hue: f64,
    pub avatar_updated: i64,
    pub tokens: i64,
    pub is_admin: bool,
    pub banned: bool,
    pub ban_reason: String,
    pub inv_count: i64,
    pub drops_count: i64,
    pub online: bool,
    pub created_at: f64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct CatalogItem {
    pub key: String,
    pub name: String,
    pub kind: String,
    pub rarity: String,
    pub price_tokens: i64,
    pub description: String,
    pub icon: String,
    pub image: String,
    pub defindex: Option<u32>,
    pub slot: String,
    pub classes: Vec<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct InvItem {
    pub id: i64,
    pub item_key: String,
    pub name: String,
    pub kind: String,
    pub rarity: String,
    pub description: String,
    pub price_tokens: i64,
    pub acquired_at: f64,
    pub source: String,
    pub listed: bool,
    pub in_trade: bool,
    pub locked: bool,
    pub image: String,
    pub defindex: Option<u32>,
    pub slot: String,
    pub classes: Vec<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct PubUser {
    pub id: i64,
    pub username: String,
    pub display_name: String,
    pub avatar_hue: f64,
    pub avatar_updated: i64,
    pub bio: String,
    pub online: bool,
    pub relation: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct FriendLink {
    pub link_id: i64,
    pub user: PubUser,
    pub created_at: f64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Friends {
    pub friends: Vec<FriendLink>,
    pub incoming: Vec<FriendLink>,
    pub outgoing: Vec<FriendLink>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TradeItem {
    pub inv_id: i64,
    pub item_key: String,
    pub name: String,
    pub kind: String,
    pub rarity: String,
    pub description: String,
    pub image: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Trade {
    pub id: i64,
    pub from: PubUser,
    pub to: PubUser,
    pub status: String,
    pub message: String,
    pub created_at: f64,
    pub resolved_at: Option<f64>,
    pub give: Vec<TradeItem>,
    pub want: Vec<TradeItem>,
    pub give_tokens: i64,
    pub want_tokens: i64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Trades {
    pub incoming: Vec<Trade>,
    pub outgoing: Vec<Trade>,
    pub history: Vec<Trade>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Listing {
    pub id: i64,
    pub seller_id: i64,
    pub seller: String,
    pub inv_id: i64,
    pub item_key: String,
    pub name: String,
    pub kind: String,
    pub rarity: String,
    pub description: String,
    pub price: i64,
    pub created_at: f64,
    pub sold_at: Option<f64>,
    pub image: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Market {
    pub active: Vec<Listing>,
    pub mine: Vec<Listing>,
    pub sold: Vec<Listing>,
    pub bought: Vec<Listing>,
    pub fee_percent: i64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct DropItem {
    pub dropped_at: f64,
    pub key: String,
    pub name: String,
    pub kind: String,
    pub rarity: String,
    pub description: String,
    pub image: String,
    pub defindex: Option<u32>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct RecentDrop {
    pub dropped_at: f64,
    pub username: String,
    pub display_name: String,
    pub item_key: String,
    pub name: String,
    pub kind: String,
    pub rarity: String,
    pub image: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Drops {
    pub next_drop_at: f64,
    pub interval: f64,
    pub play_seconds: f64,
    pub active_total: f64,
    pub tokens_per_hour: i64,
    pub chances: HashMap<String, f64>,
    pub history: Vec<DropItem>,
    pub recent: Vec<RecentDrop>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct LedgerEntry {
    pub delta: i64,
    pub reason: String,
    pub created_at: f64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Wallet {
    pub tokens: i64,
    pub ledger: Vec<LedgerEntry>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct PlayerName {
    pub name: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ServerInfo {
    pub addr: String,
    pub title: String,
    pub note: String,
    pub online: bool,
    pub name: String,
    pub map: String,
    pub players: i64,
    pub max_players: i64,
    pub version: String,
    pub players_list: Vec<PlayerName>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct LauncherInfo {
    pub version: String,
    pub exe: String,
    pub notes: String,
    pub sha256: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct LobbyServer {
    pub addr: String,
    pub title: String,
    pub name: String,
    pub map: String,
    pub players: i64,
    pub max_players: i64,
    pub online: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Lobby {
    pub id: i64,
    pub name: String,
    pub mode: String,
    pub mode_label: String,
    pub server_addr: String,
    pub server: LobbyServer,
    pub max_players: i64,
    pub created_at: f64,
    pub owner: Option<PubUser>,
    pub members: Vec<PubUser>,
    pub member_count: i64,
    pub is_member: bool,
    pub is_owner: bool,
    pub status: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct MvmMap {
    pub map: String,
    pub map_title: String,
    pub mission: String,
    pub mission_title: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct MvmOperation {
    pub id: String,
    pub title: String,
    pub note: String,
    pub maps: Vec<MvmMap>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct MvmClass {
    pub id: String,
    pub label: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct MvmBot {
    pub id: i64,
    pub class: String,
    pub class_label: String,
    pub name: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct MvmSeq {
    pub map: String,
    pub map_title: String,
    pub mission: String,
    pub mission_title: String,
    pub done: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct MvmLobby {
    pub id: i64,
    pub name: String,
    pub mode: String,
    pub server_addr: String,
    pub server: LobbyServer,
    pub max_players: i64,
    pub owner: Option<PubUser>,
    pub members: Vec<PubUser>,
    pub member_count: i64,
    pub is_member: bool,
    pub is_owner: bool,
    pub status: String,
    pub operation_label: String,
    pub mission_label: String,
    pub progress: i64,
    pub total_maps: i64,
    pub can_advance: bool,
    pub map_sequence: Vec<MvmSeq>,
    pub current_map: String,
    pub current_map_title: String,
    pub current_mission_title: String,
    pub bots: Vec<MvmBot>,
    pub bots_count: i64,
    pub total_used: i64,
    pub classes: Vec<MvmClass>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct MvmResp {
    pub operations: Vec<MvmOperation>,
    pub lobbies: Vec<MvmLobby>,
    pub reward_tokens: i64,
    pub golden_chance: f64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct MvmReward {
    pub tokens: i64,
    pub tokens_balance: i64,
    pub golden: bool,
    pub cosmetic: Option<RewardItem>,
    pub weapon: Option<RewardItem>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct MvmAdvance {
    pub finished: bool,
    pub advanced: bool,
    pub my_reward: Option<MvmReward>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct UserProfile {
    pub created_at: f64,
    pub play_seconds: f64,
    pub items_count: i64,
    pub drops_count: i64,
    pub trades_count: i64,
    pub level: i64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct UserInv {
    pub user: PubUser,
    pub profile: UserProfile,
    pub items: Vec<InvItem>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct MMMode {
    pub id: String,
    pub name: String,
    pub desc: String,
    pub needed: i64,
    pub server: String,
    pub in_queue: i64,
    pub in_lobby: i64,
    pub wait: f64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct MMMy {
    pub state: String,
    pub mode: String,
    pub joined_at: f64,
    pub position: i64,
    pub in_queue: i64,
    pub needed: i64,
    pub lobby_id: i64,
    pub server_addr: String,
    pub created_at: f64,
    pub members: Vec<PubUser>,
    pub wait: f64,
    pub ready_at: f64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Matchmaking {
    pub modes: Vec<MMMode>,
    pub my: Option<MMMy>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Contract {
    pub id: i64,
    pub kind: String,
    pub title: String,
    pub descr: String,
    pub target: f64,
    pub progress: f64,
    pub reward_tokens: i64,
    pub reward_items: i64,
    pub status: String,
    pub created_at: f64,
    pub completed_at: Option<f64>,
    pub claimed_at: Option<f64>,
    pub expires_at: f64,
    pub pct: f64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct RewardItem {
    pub key: String,
    pub name: String,
    pub kind: String,
    pub image: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ContractsResp {
    pub contracts: Vec<Contract>,
    pub server_time: f64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ContractClaim {
    pub ok: bool,
    pub tokens: i64,
    pub reward_tokens: i64,
    pub rewards: Vec<RewardItem>,
    pub contracts: Vec<Contract>,
    pub server_time: f64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct CraftResp {
    pub ok: bool,
    pub crafted: InvItem,
    pub consumed: Vec<i64>,
    pub rarity: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct DismantleResp {
    pub ok: bool,
    pub tokens_gained: i64,
    pub tokens: i64,
    pub item_name: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct PlayerStats {
    pub play_seconds: f64,
    pub active_total: f64,
    pub items: i64,
    pub drops: i64,
    pub trades: i64,
    pub sales: i64,
    pub contracts_claimed: i64,
    pub tokens: i64,
    pub level: i64,
    pub achievements_unlocked: i64,
    pub achievements_total: i64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Achievement {
    pub code: String,
    pub title: String,
    pub descr: String,
    pub metric: String,
    pub target: f64,
    pub current: f64,
    pub reward_tokens: i64,
    pub unlocked: bool,
    pub unlocked_at: Option<f64>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct LeaderRow {
    pub rank: i64,
    pub user: PubUser,
    pub score: i64,
    pub items_count: i64,
    pub drops_count: i64,
    pub trades_count: i64,
    pub contracts_count: i64,
    pub play_seconds: f64,
    pub tokens: i64,
    pub is_me: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct StatsResp {
    pub stats: PlayerStats,
    pub achievements: Vec<Achievement>,
    pub leaderboard: Vec<LeaderRow>,
    pub newly_unlocked: Vec<String>,
}

pub fn agent_builder() -> ureq::AgentBuilder {
    let tls = native_tls::TlsConnector::new().expect("TLS init failed");
    ureq::AgentBuilder::new().tls_connector(std::sync::Arc::new(tls))
}

fn agent() -> ureq::Agent {
    agent_builder()
        .timeout_connect(std::time::Duration::from_secs(10))
        .timeout_read(std::time::Duration::from_secs(40))
        .user_agent(UA)
        .build()
}

fn err_text(code: u16, resp: ureq::Response) -> String {
    if let Ok(v) = resp.into_json::<serde_json::Value>() {
        if let Some(d) = v.get("detail") {
            if let Some(s) = d.as_str() {
                return s.to_string();
            }
            return d.to_string();
        }
    }
    format!("Ошибка сервера ({})", code)
}

pub fn call_json<T: DeserializeOwned>(
    method: &str,
    path: &str,
    token: Option<&str>,
    body: Option<serde_json::Value>,
) -> Result<T, String> {
    let url = format!("{}{}", BASE, path);
    let ag = agent();
    let mut req = ag.request(method, &url);
    if let Some(t) = token {
        req = req.set("Authorization", &format!("Bearer {}", t));
    }
    let result = match body {
        Some(b) => req.send_json(b),
        None => req.call(),
    };
    match result {
        Ok(r) => r
            .into_json::<T>()
            .map_err(|e| format!("Некорректный ответ сервера: {}", e)),
        Err(ureq::Error::Status(code, r)) => Err(err_text(code, r)),
        Err(e) => Err(format!("Нет связи с сервером: {}", e)),
    }
}

pub fn get_json<T: DeserializeOwned>(token: Option<&str>, path: &str) -> Result<T, String> {
    call_json("GET", path, token, None)
}

pub fn post_json<T: DeserializeOwned>(
    token: Option<&str>,
    path: &str,
    body: serde_json::Value,
) -> Result<T, String> {
    call_json("POST", path, token, Some(body))
}

pub fn delete_json<T: DeserializeOwned>(token: Option<&str>, path: &str) -> Result<T, String> {
    call_json("DELETE", path, token, None)
}

pub fn upload_avatar(token: Option<&str>, data: &[u8], mime: &str) -> Result<Me, String> {
    let url = format!("{}/api/me/avatar", BASE);
    let ag = agent();
    let mut req = ag.post(&url).set("Content-Type", mime);
    if let Some(t) = token {
        req = req.set("Authorization", &format!("Bearer {}", t));
    }
    match req.send_bytes(data) {
        Ok(r) => r
            .into_json::<Me>()
            .map_err(|e| format!("Некорректный ответ сервера: {}", e)),
        Err(ureq::Error::Status(code, r)) => Err(err_text(code, r)),
        Err(e) => Err(format!("Нет связи с сервером: {}", e)),
    }
}

pub fn fetch_bytes(url: &str, timeout_secs: u64) -> Result<Vec<u8>, String> {
    let ag = agent_builder()
        .timeout_connect(std::time::Duration::from_secs(10))
        .timeout_read(std::time::Duration::from_secs(timeout_secs))
        .user_agent(UA)
        .build();
    match ag.get(url).call() {
        Ok(r) => {
            let mut buf = Vec::new();
            use std::io::Read;
            r.into_reader()
                .read_to_end(&mut buf)
                .map_err(|e| format!("Ошибка чтения: {}", e))?;
            Ok(buf)
        }
        Err(e) => Err(format!("Ошибка загрузки: {}", e)),
    }
}


#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ForumThread {
    pub id: i64,
    pub title: String,
    pub body: String,
    pub created_at: f64,
    pub updated_at: f64,
    pub replies_count: i64,
    pub author: Option<PubUser>,
    pub can_delete: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ForumThreadsResp {
    pub threads: Vec<ForumThread>,
    pub total: i64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ForumReply {
    pub id: i64,
    pub thread_id: i64,
    pub body: String,
    pub created_at: f64,
    pub author: Option<PubUser>,
    pub can_delete: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ForumThreadDetail {
    pub id: i64,
    pub title: String,
    pub body: String,
    pub created_at: f64,
    pub updated_at: f64,
    pub replies_count: i64,
    pub author: Option<PubUser>,
    pub can_delete: bool,
    pub replies: Vec<ForumReply>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ChatLast {
    pub id: i64,
    pub body: String,
    pub created_at: f64,
    pub from_me: bool,
    pub read: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ChatConversation {
    pub user_id: i64,
    pub user: Option<PubUser>,
    pub last_message: Option<ChatLast>,
    pub unread: i64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ChatsResp {
    pub conversations: Vec<ChatConversation>,
    pub unread_total: i64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ChatMessage {
    pub id: i64,
    pub from_user: i64,
    pub to_user: i64,
    pub body: String,
    pub created_at: f64,
    pub read: bool,
    pub from_me: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ChatThreadResp {
    pub user: Option<PubUser>,
    pub messages: Vec<ChatMessage>,
    pub has_more: bool,
}
