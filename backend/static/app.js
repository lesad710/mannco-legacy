/* MannCo Legacy — frontend */
const RARITY = { common: 'Обычный', uncommon: 'Необычный', rare: 'Редкий', legendary: 'Легендарный' };
const KIND = { weapon: 'Оружие', cosmetic: 'Косметика', hat: 'Шапка', taunt: 'Насмешка', tool: 'Инструмент', action: 'Действие', other: 'Прочее' };
const KIND_PLURAL = { weapon: 'Оружие', cosmetic: 'Косметика', hat: 'Шапки', taunt: 'Насмешки', tool: 'Инструменты', action: 'Действия', other: 'Прочее' };
const KINDS = [['all', 'Все'], ['weapon', 'Оружие'], ['cosmetic', 'Косметика'], ['hat', 'Шапки'], ['taunt', 'Насмешки'], ['tool', 'Инструменты'], ['other', 'Прочее']];
const CLASS_LIST = [['scout', 'Разведчик'], ['soldier', 'Солдат'], ['pyro', 'Поджигатель'], ['demoman', 'Подрывник'], ['heavy', 'Пулемётчик'], ['engineer', 'Инженер'], ['medic', 'Медик'], ['sniper', 'Снайпер'], ['spy', 'Шпион']];
const CLASS_RU = Object.fromEntries(CLASS_LIST);
const CLASS_ORDER = { scout: 1, soldier: 2, pyro: 3, demoman: 4, heavy: 5, engineer: 6, medic: 7, sniper: 8, spy: 9 };
const SLOT_LIST = [['primary', 'Основное оружие'], ['secondary', 'Дополнительное оружие'], ['melee', 'Ближний бой'], ['pda', 'PDA'], ['pda2', 'PDA 2'], ['building', 'Постройка'], ['head', 'Голова'], ['misc', 'Разное'], ['action', 'Действие'], ['taunt', 'Насмешка']];
const SLOT_RU = Object.fromEntries(SLOT_LIST);
const SLOT_ORDER = { primary: 1, secondary: 2, melee: 3, pda: 4, pda2: 5, building: 6, head: 7, misc: 8, action: 9, taunt: 10 };
const RARITY_ORDER = { legendary: 1, rare: 2, uncommon: 3, common: 4 };
const PAGE_SIZE = 48;
const TABS = [
  ['play', 'Играть'], ['lobbies', 'Лобби'], ['mvm', 'MvM'], ['inventory', 'Инвентарь'], ['shop', 'Магазин'], ['drops', 'Дропы'],
  ['trades', 'Обмены'], ['market', 'Маркет'], ['friends', 'Друзья'], ['forum', 'Форум'], ['chats', 'Чаты'], ['wallet', 'Профиль'], ['android', 'Android'], ['admin', 'Админ'],
];

const S = {
  token: localStorage.getItem('mcl_token') || null,
  me: null,
  catalog: [],
  inventory: [],
  friends: { friends: [], incoming: [], outgoing: [] },
  trades: { incoming: [], outgoing: [], history: [] },
  market: { active: [], mine: [], sold: [], bought: [], fee_percent: 5 },
  drops: null,
  contracts: null,
  stats: null,
  craftOpen: false,
  craftSel: [],
  craftSearch: '',
  servers: [],
  mm: null,
  activity: [],
  wallet: null,
  tab: localStorage.getItem('mcl_tab') || 'play',
  shopFilter: 'all',
  shopSearch: '',
  shopPage: 0,
  invFilter: 'all',
  invSearch: '',
  invPage: 0,
  adminUsers: [],
  adminStats: null,
  adminItemResults: [],
  adminItemFound: false,
  adminItemQuery: '',
  adminGiveTarget: '',
  lobbies: [],
  mvm: { operations: [], missions: [], lobbies: [], reward_tokens: 500 },
  mvmReward: null,
  invites: { pending: [] },
  forum: { list: { threads: [], total: 0 }, thread: null },
  forumOpenId: null,
  chats: { conversations: [], unread_total: 0, withUser: null, other: null, messages: [] },
  chatUnread: 0,
  twofa: null,
  twofaSetup: null,
  recoveryCodes: [],
  myServers: [],
  adminServers: [],
  adminSrvOptions: null,
  adminSrvLimits: null,
  srvForm: { name: '', mode: 'pub', map: 'cp_process_final', bots: 0, max_players: '', privacy: 'public', invites: '' },
  usersDir: [],
  usersDirQuery: '',
  dirLoaded: false,
  userInvView: null,
  authMode: 'login',
  tradeDraft: null,
  lastDropTs: 0,
  timersStarted: false,
  profDirty: false,
  clientOS: localStorage.getItem('mcl_client_os') || 'windows',
  invSort: localStorage.getItem('mcl_invSort') || 'default',
  invClass: '',
  invSlot: '',
  shopSort: localStorage.getItem('mcl_shopSort') || 'default',
  shopClass: '',
  shopSlot: '',
};

// ---------------------------------------------------------------- utils
function esc(s) {
  return String(s == null ? '' : s).replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
}
function $(id) { return document.getElementById(id); }
function fmtDate(ts) {
  if (!ts) return '—';
  return new Date(ts * 1000).toLocaleString('ru-RU', { day: '2-digit', month: '2-digit', hour: '2-digit', minute: '2-digit' });
}
function ago(ts) {
  const d = Math.max(0, Math.floor(Date.now() / 1000 - ts));
  if (d < 60) return 'только что';
  if (d < 3600) return d + ' мин назад';
  if (d < 86400) return Math.floor(d / 3600) + ' ч назад';
  return Math.floor(d / 86400) + ' дн назад';
}
function hue(h) { return 'hsl(' + (h || 20) + ', 72%, 58%)'; }
function avatarUrl(u) {
  return (u && u.id && u.avatar_updated) ? '/api/avatar/' + encodeURIComponent(u.id) + '?v=' + encodeURIComponent(u.avatar_updated) : null;
}
function avatarInner(u) {
  const url = avatarUrl(u);
  if (url) return '<img src="' + esc(url) + '" alt="">';
  return esc((u.display_name || u.username || '?').trim().charAt(0).toUpperCase());
}
function avatarHtml(u, big) {
  const url = avatarUrl(u);
  const style = url ? '' : ' style="background:' + hue(u.avatar_hue) + '"';
  const sz = big === 'xl' ? 'xl ' : (big ? 'big ' : '');
  return '<div class="avatar ' + sz + (url ? 'has-img' : '') + '"' + style + '>' + avatarInner(u) + '</div>';
}
function userAvaHtml(u, big) {
  return '<span class="user-link" onclick="openUserProfile(' + Number(u.id) + ')" title="Открыть профиль">' + avatarHtml(u, big) + '</span>';
}
function userNameHtml(u) {
  return '<span class="user-link" onclick="openUserProfile(' + Number(u.id) + ')" title="Открыть профиль"><b>' + esc(u.display_name) + '</b></span> <span class="muted small">@' + esc(u.username) + '</span>';
}
function itemClassKey(it) {
  const cls = it.classes || [];
  if (!cls.length || cls.length >= 9) return 'all';
  let best = null;
  cls.forEach(c => { if (CLASS_ORDER[c] && (!best || CLASS_ORDER[c] < CLASS_ORDER[best])) best = c; });
  return best || 'all';
}
function itemClassesRu(it) {
  const cls = it.classes || [];
  if (!cls.length || cls.length >= 9) return 'Все классы';
  return cls.map(c => CLASS_RU[c] || c).join(', ');
}
function itemMetaLine(it) {
  const parts = [];
  if (it.slot) parts.push(SLOT_RU[it.slot] || it.slot);
  if (it.classes && it.classes.length && it.classes.length < 9) parts.push(itemClassesRu(it));
  return parts.join(' · ');
}
function itemMatchesClass(it, cls) {
  if (!cls) return true;
  const list = it.classes || [];
  return list.length === 0 || list.length >= 9 || list.includes(cls);
}
function itemMatchesSlot(it, slot) {
  if (!slot) return true;
  if (slot === 'other') return !it.slot || !SLOT_RU[it.slot];
  return (it.slot || '') === slot;
}
function sortItems(arr, mode) {
  const a = (arr || []).slice();
  const byName = (x, y) => String(x.name || '').localeCompare(String(y.name || ''), 'ru');
  const byRarity = (x, y) => ((RARITY_ORDER[x.rarity] || 9) - (RARITY_ORDER[y.rarity] || 9)) || byName(x, y);
  const byPrice = (x, y) => ((x.price_tokens || 0) - (y.price_tokens || 0)) || byName(x, y);
  const byClass = (x, y) => {
    const kx = itemClassKey(x), ky = itemClassKey(y);
    return ((CLASS_ORDER[kx] || 99) - (CLASS_ORDER[ky] || 99)) || ((SLOT_ORDER[x.slot] || 99) - (SLOT_ORDER[y.slot] || 99)) || byName(x, y);
  };
  const bySlot = (x, y) => ((SLOT_ORDER[x.slot] || 99) - (SLOT_ORDER[y.slot] || 99)) || byClass(x, y);
  const kindRank = { weapon: 1, hat: 2, cosmetic: 3, taunt: 4, tool: 5, action: 6, other: 7 };
  switch (mode) {
    case 'name_asc': return a.sort(byName);
    case 'name_desc': return a.sort((x, y) => byName(y, x));
    case 'rarity_desc': return a.sort(byRarity);
    case 'rarity_asc': return a.sort((x, y) => byRarity(y, x));
    case 'price_asc': return a.sort(byPrice);
    case 'price_desc': return a.sort((x, y) => byPrice(y, x));
    case 'class_asc': return a.sort(byClass);
    case 'slot_asc': return a.sort(bySlot);
    case 'kind_asc': return a.sort((x, y) => ((kindRank[x.kind] || 9) - (kindRank[y.kind] || 9)) || byClass(x, y) || byName(x, y));
    case 'time_desc': return a.sort((x, y) => (y.acquired_at || 0) - (x.acquired_at || 0));
    case 'time_asc': return a.sort((x, y) => (x.acquired_at || 0) - (y.acquired_at || 0));
    default: return a;
  }
}
function sortControls(scope) {
  const isShop = scope === 'shop', isPv = scope === 'pv';
  const sort = isPv ? ((S.userInvView && S.userInvView.sort) || 'class_asc') : (isShop ? S.shopSort : S.invSort);
  const cls = isPv ? ((S.userInvView && S.userInvView.classF) || '') : (isShop ? S.shopClass : S.invClass);
  const slot = isPv ? ((S.userInvView && S.userInvView.slotF) || '') : (isShop ? S.shopSlot : S.invSlot);
  const sortOpts = [
    ['default', isShop ? 'Сортировка: по цене' : 'Сортировка: по умолчанию'],
    ['class_asc', 'Сортировка: по классам'],
    ['slot_asc', 'Сортировка: по слотам'],
    ['kind_asc', 'Сортировка: по типу'],
    ['rarity_desc', 'Сортировка: редкие → обычные'],
    ['rarity_asc', 'Сортировка: обычные → редкие'],
    ['name_asc', 'Сортировка: название А–Я'],
    ['name_desc', 'Сортировка: название Я–А'],
    ['price_asc', 'Сортировка: цена ↑'],
    ['price_desc', 'Сортировка: цена ↓'],
  ];
  if (!isShop) sortOpts.push(['time_desc', 'Сортировка: сначала новые'], ['time_asc', 'Сортировка: сначала старые']);
  const oh = (arr, val) => arr.map(o => '<option value="' + o[0] + '"' + (String(o[0]) === String(val) ? ' selected' : '') + '>' + o[1] + '</option>').join('');
  const setter = isPv ? 'Pv' : (isShop ? 'Shop' : 'Inv');
  return '<select id="' + scope + 'Sort" title="Сортировка" style="width:auto;min-width:195px" onchange="set' + setter + 'Sort(this.value)">' + oh(sortOpts, sort) + '</select>' +
    '<select id="' + scope + 'Class" title="Фильтр по классу" style="width:auto" onchange="set' + setter + 'Class(this.value)"><option value="">Все классы</option>' + oh(CLASS_LIST, cls) + '</select>' +
    '<select id="' + scope + 'Slot" title="Фильтр по слоту" style="width:auto" onchange="set' + setter + 'Slot(this.value)"><option value="">Все слоты</option>' + oh(SLOT_LIST, slot) + '<option value="other"' + (slot === 'other' ? ' selected' : '') + '>Прочее / без слота</option></select>';
}
function setInvSort(v) { S.invSort = v; localStorage.setItem('mcl_invSort', v); S.invPage = 0; render(); }
function setInvClass(v) { S.invClass = v; S.invPage = 0; render(); }
function setInvSlot(v) { S.invSlot = v; S.invPage = 0; render(); }
function setShopSort(v) { S.shopSort = v; localStorage.setItem('mcl_shopSort', v); S.shopPage = 0; render(); }
function setShopClass(v) { S.shopClass = v; S.shopPage = 0; render(); }
function setShopSlot(v) { S.shopSlot = v; S.shopPage = 0; render(); }
function pvCaptureSearch() { const el = $('userInvSearch'); if (el && S.userInvView) S.userInvView.search = el.value.trim(); }
function setPvSort(v) { pvCaptureSearch(); if (!S.userInvView) return; S.userInvView.sort = v; S.userInvView.page = 0; renderUserInvModal(); }
function setPvClass(v) { pvCaptureSearch(); if (!S.userInvView) return; S.userInvView.classF = v; S.userInvView.page = 0; renderUserInvModal(); }
function setPvSlot(v) { pvCaptureSearch(); if (!S.userInvView) return; S.userInvView.slotF = v; S.userInvView.page = 0; renderUserInvModal(); }
function badge(kind, rarity) {
  const label = KIND[kind] || kind;
  return '<span class="tag ' + esc(rarity) + '">' + esc(label) + ' · ' + esc(RARITY[rarity] || rarity) + '</span>';
}
let toastTimer = null;
function showToast(text) {
  const t = $('toast');
  t.textContent = text;
  t.classList.add('show');
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => t.classList.remove('show'), 2600);
}
function copyText(text) {
  const done = () => showToast('Скопировано: ' + text);
  if (navigator.clipboard && window.isSecureContext) {
    navigator.clipboard.writeText(text).then(done).catch(() => fallbackCopy(text, done));
  } else fallbackCopy(text, done);
}
function fallbackCopy(text, done) {
  const ta = document.createElement('textarea');
  ta.value = text; document.body.appendChild(ta); ta.select();
  try { document.execCommand('copy'); done(); } catch (e) { showToast(text); }
  ta.remove();
}

async function api(path, opts) {
  opts = opts || {};
  const headers = Object.assign({ 'Content-Type': 'application/json' }, opts.headers || {});
  if (S.token) headers['Authorization'] = 'Bearer ' + S.token;
  let res;
  try {
    res = await fetch(path, { method: opts.method || 'GET', headers, body: opts.body ? JSON.stringify(opts.body) : undefined });
  } catch (e) {
    throw new Error('Нет связи с сервером');
  }
  let data = null;
  try { data = await res.json(); } catch (e) { /* ignore */ }
  if (res.status === 401) {
    if (S.token) { S.token = null; localStorage.removeItem('mcl_token'); showLogin(); }
    throw new Error((data && data.detail) || 'Требуется вход');
  }
  if (res.status === 403 && data && String(data.detail || '').includes('заблокирован')) {
    S.token = null; localStorage.removeItem('mcl_token'); showLogin();
    showToast(String(data.detail));
    throw new Error(String(data.detail));
  }
  if (!res.ok) throw new Error((data && data.detail) || ('Ошибка ' + res.status));
  return data;
}

// ---------------------------------------------------------------- auth
function switchAuth(mode) {
  S.authMode = mode;
  $('tabLogin').classList.toggle('active', mode === 'login');
  $('tabReg').classList.toggle('active', mode === 'reg');
  $('regDisplayWrap').classList.toggle('hidden', mode !== 'reg');
  $('authSubmit').textContent = mode === 'login' ? 'Войти' : 'Создать аккаунт';
  $('authMsg').textContent = '';
  if (mode !== 'login') { $('authCodeWrap').classList.add('hidden'); }
}
async function submitAuth(e) {
  e.preventDefault();
  const username = $('authUser').value.trim();
  const password = $('authPass').value;
  const display_name = $('authDisplay').value.trim();
  $('authMsg').textContent = '';
  try {
    let data;
    if (S.authMode === 'login') {
      const code = ($('authCode') && $('authCode').value || '').trim();
      const body = { username, password };
      if (code) body.code = code;
      data = await api('/api/login', { method: 'POST', body });
      if (data && data.twofa_required) {
        $('authCodeWrap').classList.remove('hidden');
        $('authMsg').style.color = 'var(--accent)';
        $('authMsg').textContent = 'Введи код двухфакторной аутентификации из приложения MannCo Legacy (Профиль → Двухфакторная аутентификация) или код восстановления';
        $('authCode').focus();
        return;
      }
    } else {
      data = await api('/api/register', { method: 'POST', body: { username, password, display_name: display_name || undefined } });
    }
    S.token = data.token;
    localStorage.setItem('mcl_token', data.token);
    S.me = data.user;
    await loadAll();
    enterApp();
    if (data.welcome_drop) showToast('Первый дроп: ' + data.welcome_drop.icon + ' ' + data.welcome_drop.name + '!');
  } catch (err) {
    $('authMsg').style.color = 'var(--bad)';
    $('authMsg').textContent = err.message;
  }
}
function showLogin() {
  S.me = null;
  $('appView').classList.add('hidden');
  $('loginView').classList.remove('hidden');
  if ($('authCode')) { $('authCode').value = ''; $('authCodeWrap').classList.add('hidden'); }
  closeModal();
}
function enterApp() {
  $('loginView').classList.add('hidden');
  $('appView').classList.remove('hidden');
  if (!TABS.some(t => t[0] === S.tab) || (S.tab === 'admin' && !(S.me && S.me.is_admin))) S.tab = 'play';
  render();
  startTimers();
}
async function doLogout() {
  try { await api('/api/logout', { method: 'POST' }); } catch (e) { /* ignore */ }
  S.token = null; localStorage.removeItem('mcl_token');
  showLogin();
}

// ---------------------------------------------------------------- data loading
async function loadMe() { S.me = await api('/api/me'); }
async function loadCatalog() { S.catalog = await api('/api/items'); }
async function loadInventory() { S.inventory = await api('/api/inventory'); }
async function loadFriends() { S.friends = await api('/api/friends'); }
async function loadTrades() { S.trades = await api('/api/trades'); }
async function loadMarket() { S.market = await api('/api/market'); }
async function loadDrops() {
  const d = await api('/api/drops');
  const top = d.history && d.history[0] ? d.history[0].dropped_at : 0;
  if (S.drops && top > S.lastDropTs && S.lastDropTs > 0) {
    const it = d.history[0];
    showToast('Новый дроп: ' + it.icon + ' ' + it.name + '!');
    loadInventory().catch(() => {});
  }
  S.drops = d;
  if (top) S.lastDropTs = top;
}
async function loadServers() { S.servers = await api('/api/servers'); }
async function loadMM() {
  const prev = S.mm && S.mm.my ? S.mm.my.state : null;
  const prevLobby = S.mm && S.mm.my ? S.mm.my.lobby_id : null;
  const d = await api('/api/matchmaking');
  S.mm = d;
  const my = d.my;
  if (my && my.state === 'matched' && (prev !== 'matched' || prevLobby !== my.lobby_id)) {
    showToast('Матч найден: ' + modeName(my.mode) + ' — сервер ' + my.server_addr);
  }
}
function modeName(id) {
  const m = ((S.mm && S.mm.modes) || []).find(x => x.id === id);
  return m ? m.name : id;
}
async function mmJoin(mode) {
  try {
    const d = await api('/api/matchmaking/join', { method: 'POST', body: { mode } });
    S.mm = d;
    const my = d.my;
    if (my && my.state === 'matched') showToast('Матч найден: ' + modeName(my.mode));
    else showToast('Поиск матча: ' + modeName(mode));
    render();
  } catch (e) { showToast(e.message); }
}
async function mmLeave() {
  try {
    S.mm = await api('/api/matchmaking/leave', { method: 'POST', body: {} });
    showToast('Поиск отменён');
    render();
  } catch (e) { showToast(e.message); }
}
function mmSection() {
  const mm = S.mm || { modes: [], my: null };
  const my = mm.my;
  let html = '<h3 class="section">Поиск матча</h3>';
  if (my && my.state === 'matched') {
    const cmd = 'connect ' + my.server_addr;
    html += '<div class="card srv-card hl" style="margin-bottom:12px"><div class="row" style="justify-content:space-between">' +
      '<div><div class="srv-name">Матч найден: ' + esc(modeName(my.mode)) + '</div>' +
      '<div class="muted small">Игроков в лобби: ' + my.members.length + ' из ' + my.needed + ' · ' + esc(my.server_addr) + '</div></div>' +
      '<button class="btn btn-red btn-sm" onclick="mmLeave()">Выйти из лобби</button></div>' +
      '<div class="conn-box" style="margin-top:10px"><span>' + esc(cmd) + '</span><button class="btn btn-primary btn-sm" onclick="copyText(\'' + esc(cmd) + '\')">Копировать</button></div>' +
      '<div class="muted small" style="margin-top:8px">В лобби: ' + my.members.map(x => esc(x.display_name)).join(', ') + '</div></div>';
  }
  html += '<div class="grid cards">';
  (mm.modes || []).forEach(m => {
    const mine = my && my.state === 'queued' && my.mode === m.id;
    const otherQueue = my && my.state === 'queued' && my.mode !== m.id;
    let actions = '';
    if (mine) actions = '<button class="btn btn-red" onclick="mmLeave()">Отменить поиск</button>';
    else actions = '<button class="btn btn-primary" ' + (otherQueue ? 'disabled' : '') + ' onclick="mmJoin(\'' + m.id + '\')">Найти матч</button>';
    html += '<div class="card srv-card">' +
      '<div class="row"><span class="pill">' + (mine ? 'идёт поиск' : (m.in_queue ? m.in_queue + ' в очереди' : 'очередь пуста')) + '</span>' +
      '<span class="tag">' + m.needed + ' игроков</span><span class="tag">' + esc(m.server) + '</span></div>' +
      '<div class="srv-name">' + esc(m.name) + '</div>' +
      '<div class="muted small">' + esc(m.desc) + '</div>' +
      '<div class="row">' + actions + '<span class="muted small">' + m.in_queue + ' / ' + m.needed + ' в очереди</span></div></div>';
  });
  html += '</div>';
  return html;
}
async function loadActivity() { S.activity = await api('/api/activity'); }
async function loadWallet() { S.wallet = await api('/api/wallet'); }
async function loadTwoFa() { try { S.twofa = await api('/api/me/2fa'); } catch (e) { /* ignore */ } }
function b32decode(s) {
  const abc = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ234567';
  const str = String(s || '').trim().replace(/=+$/, '').replace(/\s+/g, '').toUpperCase();
  const out = []; let buf = 0, bits = 0;
  for (const ch of str) {
    const v = abc.indexOf(ch);
    if (v < 0) continue;
    buf = (buf << 5) | v; bits += 5;
    if (bits >= 8) { bits -= 8; out.push((buf >>> bits) & 0xff); }
  }
  return new Uint8Array(out);
}
async function totpCode(secret) {
  if (!(window.crypto && crypto.subtle)) return '';
  const key = b32decode(secret);
  const counter = Math.floor(Date.now() / 1000 / 30);
  const msg = new Uint8Array(8);
  let c = counter;
  for (let i = 7; i >= 0; i--) { msg[i] = c & 0xff; c = Math.floor(c / 256); }
  const ck = await crypto.subtle.importKey('raw', key, { name: 'HMAC', hash: 'SHA-1' }, false, ['sign']);
  const sig = new Uint8Array(await crypto.subtle.sign('HMAC', ck, msg));
  const off = sig[sig.length - 1] & 0x0f;
  const bin = ((sig[off] & 0x7f) << 24) | (sig[off + 1] << 16) | (sig[off + 2] << 8) | sig[off + 3];
  return String(bin % 1000000).padStart(6, '0');
}
function twofaCardHtml() {
  const tf = S.twofa || { enabled: false, recovery_left: 0 };
  let html = '<h3 class="section">Двухфакторная аутентификация</h3><div class="card" style="margin-bottom:16px">';
  if (S.twofaSetup && S.twofaSetup.secret) {
    const groups = String(S.twofaSetup.secret).replace(/(.{4})/g, '$1 ').trim();
    html += '<div class="row" style="justify-content:space-between"><b>Настройка 2FA</b><span class="pill">ожидает подтверждения</span></div>' +
      '<div class="muted small" style="margin:6px 0 10px">Секрет для ручного добавления в приложение-аутентификатор (в приложении MannCo Legacy достаточно нажать «Включить 2FA» — секрет сохранится там сам):</div>' +
      '<div class="conn-box"><span>' + esc(groups) + '</span><button class="btn btn-ghost btn-sm" onclick="copyText(\'' + esc(S.twofaSetup.secret) + '\')">Копировать</button></div>' +
      '<div style="font-size:26px;font-weight:600;letter-spacing:2px;color:var(--accent);margin:12px 0 2px" id="twofaLive">······</div>' +
      '<div class="muted small">Текущий код из этого секрета · обновится через <span id="twofaLeft">30</span> с</div>' +
      '<div class="row" style="margin-top:10px"><input id="twofaCode" maxlength="6" placeholder="6 цифр" style="max-width:160px">' +
      '<button class="btn btn-primary btn-sm" onclick="confirm2faEnable()">Подтвердить и включить</button>' +
      '<button class="btn btn-ghost btn-sm" onclick="cancel2faSetup()">Отмена</button></div>';
  } else if (tf.enabled) {
    html += '<div class="row" style="justify-content:space-between"><b>Двухфакторная аутентификация</b><span class="pill" style="color:var(--ok)">включена</span></div>' +
      '<div class="muted small" style="margin:6px 0 10px">При входе на сайт, в лаунчер и в Android-приложение нужен 6-значный код из приложения MannCo Legacy (Профиль → Двухфакторная аутентификация) или код восстановления. Осталось кодов восстановления: ' + (tf.recovery_left || 0) + '.</div>' +
      '<div class="row"><button class="btn btn-ghost btn-sm" onclick="regen2fa()">Перевыпустить коды восстановления</button>' +
      '<button class="btn btn-red btn-sm" onclick="disable2fa()">Отключить 2FA</button></div>';
  } else {
    html += '<div class="row" style="justify-content:space-between"><b>Двухфакторная аутентификация</b><span class="pill">выключена</span></div>' +
      '<div class="muted small" style="margin:6px 0 10px">Защити аккаунт: при входе нужно будет вводить 6-значный код из Android-приложения MannCo Legacy (раздел «Профиль → Двухфакторная аутентификация»). Секрет сохраняется в приложении и работает офлайн; также выдаются коды восстановления.</div>' +
      '<button class="btn btn-primary btn-sm" onclick="start2faSetup()">Включить 2FA</button>';
  }
  html += '</div>';
  return html;
}
async function start2faSetup() {
  try {
    const r = await api('/api/me/2fa/setup', { method: 'POST', body: {} });
    S.twofaSetup = r; S.profDirty = false;
    if (S.tab !== 'wallet') go('wallet'); else render();
    showToast('Секрет создан — подтверди кодом из приложения');
  } catch (e) { showToast(e.message); }
}
function cancel2faSetup() { S.twofaSetup = null; render(); }
async function confirm2faEnable() {
  const code = ($('twofaCode') && $('twofaCode').value || '').trim();
  if (code.length !== 6) { showToast('Введи 6-значный код'); return; }
  try {
    const r = await api('/api/me/2fa/enable', { method: 'POST', body: { code } });
    S.twofaSetup = null;
    await Promise.all([loadTwoFa(), loadMe()]);
    render();
    showRecoveryCodesModal(r.recovery_codes || []);
  } catch (e) { showToast(e.message); }
}
function showRecoveryCodesModal(codes) {
  S.recoveryCodes = codes || [];
  openModal('<h3>Коды восстановления</h3>' +
    '<div class="muted small" style="margin-bottom:10px">Каждый код работает один раз. Сохрани их в надёжном месте — больше они не будут показаны.</div>' +
    '<pre style="font-family:Consolas,monospace;font-size:15px;line-height:1.7;background:var(--bg-elev);border:1px solid var(--line);border-radius:8px;padding:12px;margin:0 0 12px;white-space:pre-wrap">' + esc(S.recoveryCodes.join('\n')) + '</pre>' +
    '<div class="row"><button class="btn btn-primary btn-sm" onclick="copyRecoveryCodes()">Скопировать</button>' +
    '<button class="btn btn-ghost btn-sm" onclick="closeModal()">Закрыть</button></div>');
}
function copyRecoveryCodes() { copyText((S.recoveryCodes || []).join('\n')); }
async function disable2fa() {
  const code = prompt('Введи код из приложения (6 цифр) или код восстановления, чтобы отключить 2FA:');
  if (!code) return;
  try {
    await api('/api/me/2fa/disable', { method: 'POST', body: { code: code.trim() } });
    showToast('Двухфакторная аутентификация отключена');
    await Promise.all([loadTwoFa(), loadMe()]);
    render();
  } catch (e) { showToast(e.message); }
}
async function regen2fa() {
  const code = prompt('Введи текущий код из приложения (6 цифр), чтобы перевыпустить коды восстановления:');
  if (!code) return;
  try {
    const r = await api('/api/me/2fa/recovery', { method: 'POST', body: { code: code.trim() } });
    await loadTwoFa();
    render();
    showRecoveryCodesModal(r.recovery_codes || []);
  } catch (e) { showToast(e.message); }
}
async function loadContracts() { S.contracts = await api('/api/contracts'); }
async function loadStats() { S.stats = await api('/api/stats'); }
function fmtPlayTime(sec) {
  sec = Math.max(0, sec || 0);
  if (sec >= 3600) { const h = Math.floor(sec / 3600), m = Math.floor((sec % 3600) / 60); return h + ' ч ' + m + ' мин'; }
  return Math.ceil(sec / 60) + ' мин';
}
async function loadLobbies() { S.lobbies = await api('/api/lobbies'); }
async function loadMvm() { S.mvm = await api('/api/mvm/lobbies'); }
async function loadInvites() { S.invites = await api('/api/invites'); }
async function loadForum() { try { S.forum.list = await api('/api/forum/threads?limit=100'); } catch (e) { /* ignore */ } }
async function loadForumThread(id, silent) {
  try {
    const t = await api('/api/forum/threads/' + id);
    if (S.forumOpenId === id) S.forum.thread = t;
  } catch (e) {
    if (!silent) { S.forumOpenId = null; S.forum.thread = null; }
  }
  if (!silent) render();
}
async function loadChats() {
  try {
    const d = await api('/api/chats');
    S.chats.conversations = d.conversations || [];
    S.chats.unread_total = d.unread_total || 0;
    S.chatUnread = d.unread_total || 0;
  } catch (e) { /* ignore */ }
}
async function loadChatThread(userId, silent) {
  try {
    const d = await api('/api/chats/' + userId + '/messages');
    S.chats.other = d.user;
    S.chats.messages = d.messages || [];
  } catch (e) { /* ignore */ }
  if (!silent) render();
}
async function loadMyServers() { S.myServers = await api('/api/my-servers'); }
async function loadAdminServers() {
  const d = await api('/api/admin/servers');
  S.adminServers = d.servers || [];
  S.adminSrvOptions = d.options || null;
  S.adminSrvLimits = d.limits || null;
}
async function loadUsersDirectory() { S.usersDir = await api('/api/users?q=' + encodeURIComponent(S.usersDirQuery || '')); S.dirLoaded = true; }
async function loadAdmin() {
  const res = await Promise.all([api('/api/admin/users'), api('/api/admin/stats')]);
  S.adminUsers = res[0]; S.adminStats = res[1];
  if ((!S.adminGiveTarget || !S.adminUsers.some(u => String(u.id) === String(S.adminGiveTarget))) && S.adminUsers.length) {
    S.adminGiveTarget = String(S.adminUsers[0].id);
  }
}
async function loadAll() {
  await Promise.all([loadMe(), loadCatalog(), loadInventory(), loadFriends(), loadTrades(), loadMarket(), loadDrops(), loadContracts(), loadStats(), loadServers(), loadMM(), loadActivity(), loadWallet(), loadLobbies(), loadMvm(), loadUsersDirectory(), loadInvites(), loadMyServers(), loadTwoFa(), loadForum(), loadChats()]);
  const top = S.drops && S.drops.history && S.drops.history[0] ? S.drops.history[0].dropped_at : 0;
  S.lastDropTs = top;
  if (S.me && S.me.is_admin) { try { await Promise.all([loadAdmin(), loadAdminServers()]); } catch (e) { /* ignore */ } }
}

function startTimers() {
  if (S.timersStarted) return;
  S.timersStarted = true;
  setInterval(tickDropTimer, 1000);
  setInterval(async () => {
    if (!S.twofaSetup || !S.twofaSetup.secret) return;
    const el = $('twofaLive');
    if (!el) return;
    try {
      const c = await totpCode(S.twofaSetup.secret);
      if (c) el.textContent = c;
      const left = $('twofaLeft');
      if (left) left.textContent = String(30 - (Math.floor(Date.now() / 1000) % 30));
    } catch (e) { /* ignore */ }
  }, 1000);
  setInterval(async () => {
    if (!S.token || document.hidden) return;
    try {
      await Promise.all([loadMe(), loadFriends(), loadTrades(), loadServers(), loadDrops(), loadContracts(), loadStats(), loadMM(), loadLobbies(), loadMvm(), loadUsersDirectory(), loadInvites(), loadMyServers(), loadTwoFa(), loadForum(), loadChats()]);
      if (S.tab === 'forum' && S.forumOpenId) { await loadForumThread(S.forumOpenId, true); }
      if (S.tab === 'chats' && S.chats.withUser) { await loadChatThread(S.chats.withUser, true); }
      if (S.tab === 'market' || S.tab === 'shop' || S.tab === 'wallet' || S.tab === 'inventory') {
        await Promise.all([loadMarket(), loadActivity(), loadInventory(), loadWallet()]);
      }
      if (S.tab === 'admin' && S.me && S.me.is_admin) {
        await Promise.all([loadAdmin(), loadAdminServers(), loadMe(), loadInventory(), loadWallet()]);
      }
      const ae = document.activeElement;
      const typing = ae && ['INPUT', 'TEXTAREA', 'SELECT'].includes(ae.tagName);
      if (!typing && !document.querySelector('.modal-back') && !(S.tab === 'wallet' && S.profDirty)) render();
      else updateHeader();
    } catch (e) { /* тихо */ }
  }, 8000);
}
function updateHeader() {
  if (!S.me) return;
  $('tokenBal').textContent = S.me.tokens;
  updateUserChip();
}
function tickDropTimer() {
  const el = $('dropTimer');
  if (!el || !S.drops) return;
  const interval = S.drops.interval || 3600;
  const play = S.drops.play_seconds || 0;
  const left = Math.max(0, Math.round(interval - play));
  const h = String(Math.floor(left / 3600)).padStart(2, '0');
  const m = String(Math.floor((left % 3600) / 60)).padStart(2, '0');
  const s = String(left % 60).padStart(2, '0');
  el.textContent = left > 0 ? h + ':' + m + ':' + s : 'готово';
}

// ---------------------------------------------------------------- shell
function pendingCounts() {
  return {
    trades: (S.trades.incoming || []).length,
    friends: (S.friends.incoming || []).length,
    play: ((S.invites && S.invites.pending) || []).length,
    chats: S.chatUnread || 0,
  };
}
function updateUserChip() {
  const u = S.me;
  $('userChip').innerHTML = avatarHtml(u) + '<span>' + esc(u.display_name || u.username) + '</span>';
}
function renderNav() {
  const pc = pendingCounts();
  const isAdmin = S.me && S.me.is_admin;
  $('nav').innerHTML = TABS.filter(([id]) => id !== 'admin' || isAdmin).map(([id, label]) => {
    const badge = pc[id] ? '<span class="badge-dot">' + pc[id] + '</span>' : '';
    return '<button class="' + (S.tab === id ? 'active' : '') + '" onclick="go(\'' + id + '\')">' + label + badge + '</button>';
  }).join('');
}
function go(tab) {
  if (tab !== S.tab) S.profDirty = false;
  S.tab = tab;
  localStorage.setItem('mcl_tab', tab);
  render();
  window.scrollTo(0, 0);
}
function render() {
  if (!S.me) return;
  updateHeader();
  renderNav();
  const fn = { play: playTab, lobbies: lobbiesTab, mvm: mvmTab, inventory: inventoryTab, shop: shopTab, drops: dropsTab, trades: tradesTab, market: marketTab, friends: friendsTab, forum: forumTab, chats: chatsTab, wallet: walletTab, android: androidTab, admin: adminTab }[S.tab] || playTab;
  const safeFn = (S.tab === 'admin' && !(S.me && S.me.is_admin)) ? playTab : fn;
  $('content').innerHTML = safeFn();
  if (S.tab === 'drops') tickDropTimer();
  if (S.tab === 'chats' && $('chatScroll')) $('chatScroll').scrollTop = $('chatScroll').scrollHeight;
}

// ---------------------------------------------------------------- components
const COIN = '<i class="coin"></i>';
function kindLetter(k) { return { weapon: 'О', cosmetic: 'К', hat: 'Ш', taunt: 'Н', tool: 'И', action: 'Д', other: 'П' }[k] || '?'; }
function imgSrc(it) {
  if (it.image !== undefined && it.image !== null) return it.image;
  const k = it.item_key || it.key;
  return k ? '/static/icons/' + k + '.png' : '';
}
function itemImg(it, big) {
  const src = imgSrc(it);
  return '<span class="thumb' + (big ? ' thumb-lg' : '') + '">' +
    (src ? '<img src="' + esc(src) + '" alt="" loading="lazy" onerror="this.style.display=\'none\';this.nextElementSibling.style.display=\'grid\'">' : '') +
    '<span class="ph" ' + (src ? 'style="display:none"' : '') + '>' + kindLetter(it.kind) + '</span></span>';
}
function miniImg(it, cls) {
  const src = imgSrc(it);
  return '<span class="mini-ico ' + (cls || '') + '">' +
    (src ? '<img src="' + esc(src) + '" alt="" loading="lazy" onerror="this.style.display=\'none\';this.nextElementSibling.style.display=\'grid\'">' : '') +
    '<span class="ph" ' + (src ? 'style="display:none"' : '') + '>' + kindLetter(it.kind) + '</span></span>';
}
function itemThumb(it) {
  const src = imgSrc(it);
  return '<div class="item-thumb">' +
    (src ? '<img src="' + esc(src) + '" alt="" loading="lazy" onerror="this.style.display=\'none\';this.nextElementSibling.style.display=\'grid\'">' : '') +
    '<span class="ph" ' + (src ? 'style="display:none"' : '') + '>' + kindLetter(it.kind) + '</span></div>';
}
function itemCard(it, actions, big) {
  return '<article class="item-card r-' + esc(it.rarity) + '">' + itemThumb(it) +
    '<div class="item-body">' +
    '<div class="item-name">' + esc(it.name) + '</div>' +
    '<div class="item-sub"><i class="rdot r-' + esc(it.rarity) + '"></i>' + esc(KIND[it.kind] || it.kind) + ' · ' + esc(RARITY[it.rarity] || it.rarity) + '</div>' +
    (itemMetaLine(it) ? '<div class="item-meta">' + esc(itemMetaLine(it)) + '</div>' : '') +
    '<div class="item-desc">' + esc(it.description || '') + '</div>' +
    (actions ? '<div class="item-actions">' + actions + '</div>' : '') +
    '</div></article>';
}
function miniItems(arr) {
  if (!arr || !arr.length) return '<div class="muted small">— ничего —</div>';
  return arr.map(i => '<div class="mini-item">' + miniImg(i) + '<span class="kind-' + esc(i.rarity) + '">' + esc(i.name) + '</span></div>').join('');
}

// ---------------------------------------------------------------- PLAY
function playTab() {
  const onlineFriends = (S.friends.friends || []).filter(f => f.user.online);
  let html = '<h2 class="page-title">Играть <small>официальный сервер Team Fortress 2 · сборка 2959078 (2015)</small></h2>';
  html += '<div class="grid cards">';
  (S.servers || []).forEach(s => {
    if (s.online) {
      const cmd = 'connect ' + s.addr;
      html += '<div class="card srv-card hl">' +
        '<div class="row"><span class="pill"><span class="online-dot on"></span>онлайн</span>' +
        '<span class="tag">' + esc(s.map) + '</span>' +
        '<span class="tag">' + s.players + '/' + s.max_players + ' игроков</span>' +
        '<span class="tag">v' + esc(s.version) + '</span></div>' +
        '<div class="srv-name">' + esc(s.name || s.title) + '</div>' +
        '<div class="muted small">' + esc(s.note || '') + '</div>' +
        '<div class="conn-box"><span>' + esc(cmd) + '</span>' +
        '<button class="btn btn-primary btn-sm" onclick="copyText(\'' + esc(cmd) + '\')">Копировать</button></div>' +
        (s.players_list && s.players_list.length ? '<div class="muted small">Сейчас играют: ' + s.players_list.map(p => esc(p.name)).join(', ') + '</div>' : '') +
        '</div>';
    } else {
      html += '<div class="card srv-card">' +
        '<div class="row"><span class="pill"><span class="online-dot"></span>офлайн</span></div>' +
        '<div class="srv-name">' + esc(s.title || 'Сервер') + '</div>' +
        '<div class="muted small">' + esc(s.addr) + (s.note ? ' · ' + esc(s.note) : '') + '</div></div>';
    }
  });
  html += '</div>';
  html += playPrivateServers();
  html += mmSection();

  const linux = S.clientOS === 'linux';
  html += '<h3 class="section">Как запустить игру</h3><div class="card">' +
    '<div class="row" style="margin-bottom:8px"><span class="muted small">Клиент:</span>' +
    '<button class="btn btn-sm js-dl-win' + (linux ? '' : ' btn-primary') + '" onclick="setClientOS(\'windows\')">Windows</button>' +
    '<button class="btn btn-sm js-dl-linux' + (linux ? ' btn-primary' : '') + '" onclick="setClientOS(\'linux\')">Linux</button>' +
    '<a class="btn btn-sm js-dl-link" style="margin-left:auto" href="' + (linux ? '/files/mannco/launcher/MannCoLegacy-linux-x86_64.tar.gz' : '/files/mannco/launcher/MannCoLegacy.exe?v=20261255') + '" download>' + (linux ? 'Скачать лаунчер для Linux (x86_64)' : 'Скачать лаунчер для Windows') + '</a></div>' +
    '<div class="muted small js-dl-hint" style="margin-bottom:10px">' + (linux
      ? 'Linux: <code>tar xzf MannCoLegacy-linux-x86_64.tar.gz</code>, затем <code>cd MannCoLegacy && ./install.sh</code>. Нативный клиент <b>hl2_linux</b> + Goldberg, без Wine.'
      : 'Windows: лаунчер сам скачает игру и настроит <b>hl2.exe</b> + Goldberg.') + '</div>' +
    '<ol class="steps">' +
    '<li>Запусти лаунчер (' + (linux ? 'MannCoLegacy после установки' : 'MannCo Legacy.exe') + ') и нажми <b>ИГРАТЬ</b> — игра стартует и сама подключится к серверу.</li>' +
    '<li>Или запусти TF2 как обычно, открой консоль (<code>~</code>) и выполни <code>connect 178.20.46.39:27117</code>.</li>' +
    '<li>Для MvM и 6v6 нажми «Найти матч» — когда лобби соберётся, появится команда connect для нужного сервера.</li></ol></div>';

  html += '<h3 class="section">Друзья онлайн <span class="count">' + onlineFriends.length + '</span></h3>';
  if (onlineFriends.length) {
    html += '<div class="card"><div class="list">' + onlineFriends.map(f =>
      '<div class="user-row">' + avatarHtml(f.user) + '<span class="online-dot on"></span><b>' + esc(f.user.display_name) + '</b>' +
      '<span class="muted small">@' + esc(f.user.username) + '</span>' +
      '<button class="btn btn-sm" onclick="openTradeModal(' + f.user.id + ')">Обмен</button></div>').join('') + '</div></div>';
  } else {
    html += '<div class="empty-box">Пока никого из друзей нет онлайн. Добавь друзей во вкладке «Друзья».</div>';
  }

  html += '<h3 class="section">Лента сообщества</h3><div class="card"><div class="list">';
  if ((S.activity || []).length) {
    S.activity.forEach(a => {
      if (a.kind === 'drop') {
        html += '<div class="list-row">' + miniImg(a) + '<span><b>' + esc(a.display_name) + '</b> выбил <span class="kind-' + esc(a.rarity) + '">' + esc(a.name) + '</span></span><span class="time">' + ago(a.ts) + '</span></div>';
      } else if (a.kind === 'trade') {
        html += '<div class="list-row"><span class="pill">обмен</span><span><b>' + esc(a.display_name) + '</b> и <b>' + esc(a.partner) + '</b> совершили обмен (' + a.items_count + ' предм.)</span><span class="time">' + ago(a.ts) + '</span></div>';
      } else {
        html += '<div class="list-row">' + miniImg(a) + '<span><b>' + esc(a.display_name) + '</b> купил <span class="kind-' + esc(a.rarity) + '">' + esc(a.name) + '</span> за ' + a.price + ' ' + COIN + '</span><span class="time">' + ago(a.ts) + '</span></div>';
      }
    });
  } else html += '<div class="empty-box">Пока тихо.</div>';
  html += '</div></div>';
  return html;
}

function pagerHtml(total, page) {
  const pages = Math.max(1, Math.ceil(total / PAGE_SIZE));
  if (pages <= 1) return '';
  return '<div class="row" style="margin-top:14px;justify-content:center">' +
    '<button class="btn btn-ghost btn-sm" ' + (page <= 0 ? 'disabled' : '') + ' onclick="setInvPage(' + (page - 1) + ')" data-pager="inv">Назад</button>' +
    '<span class="muted small">Стр. ' + (page + 1) + ' из ' + pages + ' · ' + total + ' предм.</span>' +
    '<button class="btn btn-ghost btn-sm" ' + (page >= pages - 1 ? 'disabled' : '') + ' onclick="setInvPage(' + (page + 1) + ')" data-pager="inv">Далее</button></div>';
}
function pagerHtmlN(total, page, fn) {
  const pages = Math.max(1, Math.ceil(total / PAGE_SIZE));
  if (pages <= 1) return '';
  return '<div class="row" style="margin-top:14px;justify-content:center">' +
    '<button class="btn btn-ghost btn-sm" ' + (page <= 0 ? 'disabled' : '') + ' onclick="' + fn + '(' + (page - 1) + ')">Назад</button>' +
    '<span class="muted small">Стр. ' + (page + 1) + ' из ' + pages + ' · ' + total + ' предм.</span>' +
    '<button class="btn btn-ghost btn-sm" ' + (page >= pages - 1 ? 'disabled' : '') + ' onclick="' + fn + '(' + (page + 1) + ')">Далее</button></div>';
}
function applySearch(prefix) {
  const el = $(prefix + 'Search');
  S[prefix + 'Search'] = el ? el.value.trim().toLowerCase() : '';
  S[prefix + 'Page'] = 0;
  render();
}
function setInvFilter(f) { S.invFilter = f; S.invPage = 0; render(); }
function setInvPage(p) { S.invPage = Math.max(0, p); render(); window.scrollTo(0, 0); }
function setShopPage(p) { S.shopPage = Math.max(0, p); render(); window.scrollTo(0, 0); }

// ---------------------------------------------------------------- LOBBIES
function serverModeOf(s) {
  const t = ((s.title || '') + ' ' + (s.name || '')).toLowerCase();
  if (t.includes('mvm')) return 'mvm';
  if (t.includes('6v6') || t.includes('соревн')) return 'comp';
  return 'pub';
}
function lobbiesTab() {
  const lobbies = (S.lobbies || []).filter(l => l.mode !== 'mvm');
  const servers = (S.servers || []).filter(s => serverModeOf(s) !== 'mvm').slice().sort((a, b) => a.addr.localeCompare(b.addr));
  let html = '<h2 class="page-title">Лобби <small>создавай свои лобби и подключайся к чужим</small></h2>';
  html += '<div class="card" style="margin-bottom:14px"><h3 class="section" style="margin-top:0">Создать лобби</h3>' +
    '<div class="row"><input id="lobName" placeholder="Название лобби" maxlength="40" style="flex:1;min-width:180px">' +
    '<select id="lobServer" style="min-width:250px">' +
    (servers.length ? servers.map(s => {
      const mode = serverModeOf(s);
      const label = (mode === 'mvm' ? 'MvM' : mode === 'comp' ? '6v6' : 'Паблик') + ' · ' + (s.title || s.name || s.addr) + ' · ' + (s.online ? (s.map || 'online') : 'офлайн');
      return '<option value="' + esc(s.addr) + '" data-mode="' + mode + '"' + (s.online ? '' : ' disabled') + '>' + esc(label) + '</option>';
    }).join('') : '<option value="178.20.46.39:27117" data-mode="pub">Паблик · 178.20.46.39:27117</option>') +
    '</select>' +
    '<input id="lobMax" type="number" min="2" max="32" value="12" style="width:92px" title="Макс. игроков">' +
    '<button class="btn btn-primary" onclick="createLobby()">Создать лобби</button></div>' +
    '<div class="muted small" style="margin-top:6px">Выбери сервер и лимит игроков — режим определяется сервером. Ты автоматически попадёшь в лобби.</div></div>';
  if (!lobbies.length) {
    html += '<div class="empty-box">Пока нет открытых лобби. Создай первое!</div>';
  } else {
    html += '<div class="grid cards">';
    lobbies.forEach(l => {
      const srv = l.server || {};
      const full = l.member_count >= l.max_players;
      html += '<div class="card">' +
        '<div class="row"><span class="pill">' + esc(l.mode_label) + '</span>' +
        '<span class="pill"><span class="online-dot ' + (srv.online ? 'on' : '') + '"></span>' + (srv.online ? 'онлайн' : 'офлайн') + '</span>' +
        '<span class="muted small" style="margin-left:auto">' + fmtDate(l.created_at) + '</span></div>' +
        '<div class="srv-name" style="margin-top:6px">' + esc(l.name) + '</div>' +
        '<div class="muted small">Владелец: ' + esc(l.owner ? l.owner.display_name : '?') + (l.owner ? ' (@' + esc(l.owner.username) + ')' : '') +
        ' · ' + l.member_count + '/' + l.max_players + ' игроков' + (srv.map ? ' · ' + esc(srv.map) : '') + '</div>' +
        '<div class="row" style="margin-top:6px">' + (l.members || []).map(m => '<span class="pill"><span class="online-dot ' + (m.online ? 'on' : '') + '"></span>' + esc(m.display_name) + '</span>').join('') + '</div>' +
        (l.is_member ? '<div class="conn-box" style="margin-top:8px"><span>connect ' + esc(l.server_addr) + '</span>' +
          '<button class="btn btn-primary btn-sm" onclick="copyText(\'connect ' + esc(l.server_addr) + '\')">Копировать</button></div>' : '') +
        '<div class="row" style="margin-top:10px">' +
        (l.is_member
          ? (l.is_owner
              ? '<button class="btn btn-red btn-sm" onclick="closeLobby(' + l.id + ')">Закрыть лобби</button>'
              : '<button class="btn btn-ghost btn-sm" onclick="leaveLobby(' + l.id + ')">Выйти из лобби</button>')
          : (full ? '<span class="pill">лобби заполнено</span>' : '<button class="btn btn-primary btn-sm" onclick="joinLobby(' + l.id + ')">Присоединиться</button>')) +
        '</div></div>';
    });
    html += '</div>';
  }
  return html;
}
async function refreshLobbies() {
  try { await Promise.all([loadLobbies(), loadServers(), loadMvm()]); render(); } catch (e) { showToast(e.message); }
}
async function createLobby() {
  const name = ($('lobName') && $('lobName').value || '').trim();
  const sel = $('lobServer');
  const server_addr = sel ? sel.value : '';
  const mode = (sel && sel.options[sel.selectedIndex] && sel.options[sel.selectedIndex].dataset.mode) || 'pub';
  const max_players = Math.max(2, Math.min(32, parseInt(($('lobMax') && $('lobMax').value) || '12', 10) || 12));
  if (name.length < 2) { showToast('Введи название лобби (минимум 2 символа)'); return; }
  try {
    await api('/api/lobbies', { method: 'POST', body: { name, mode, server_addr, max_players } });
    showToast('Лобби создано');
    await refreshLobbies();
  } catch (e) { showToast(e.message); }
}
async function joinLobby(id) {
  try { await api('/api/lobbies/' + id + '/join', { method: 'POST', body: {} }); showToast('Ты в лобби'); await refreshLobbies(); }
  catch (e) { showToast(e.message); }
}
async function leaveLobby(id) {
  try { await api('/api/lobbies/' + id + '/leave', { method: 'POST', body: {} }); showToast('Вышел из лобби'); await refreshLobbies(); }
  catch (e) { showToast(e.message); }
}
async function closeLobby(id) {
  try { await api('/api/lobbies/' + id + '/close', { method: 'POST', body: {} }); showToast('Лобби закрыто'); await refreshLobbies(); }
  catch (e) { showToast(e.message); }
}

// ---------------------------------------------------------------- MVM
function mvmTab() {
  const groups = (S.mvm && S.mvm.operations) || [];
  const lobbies = (S.mvm && S.mvm.lobbies) || [];
  const recent = (S.mvm && S.mvm.my_rewards) || [];
  const tokenReward = (S.mvm && S.mvm.reward_tokens) || 1000;
  const goldChance = Math.round(((S.mvm && S.mvm.golden_chance) || 0.07) * 100);
  let html = '<h2 class="page-title">MvM <small>кооперативные операции против роботов · пройди все карты операции и получи награды</small></h2>';
  if (S.mvmReward) {
    const r = S.mvmReward;
    const gold = r.golden || (r.cosmetic && r.cosmetic.golden) || (r.weapon && r.weapon.golden);
    html += '<div class="card" style="margin-bottom:14px;border-color:' + (gold ? '#c9a227' : '#6d5a2e') + ';background:#2a2416">' +
      '<h3 class="section" style="margin-top:0">Операция пройдена! Твоя награда' + (gold ? ' · <span class="pill" style="color:#FFD24A">ЗОЛОТО</span>' : '') + '</h3>' +
      '<div class="row"><span class="pill">+' + r.tokens + ' жетонов</span>' +
      '<span class="pill"' + (r.cosmetic && r.cosmetic.golden ? ' style="color:#FFD24A;border-color:#c9a227"' : '') + '>Шапка: ' + esc(r.cosmetic ? r.cosmetic.name : '') + (r.cosmetic && r.cosmetic.golden ? ' ★' : '') + '</span>' +
      '<span class="pill"' + (r.weapon && r.weapon.golden ? ' style="color:#FFD24A;border-color:#c9a227"' : '') + '>Оружие: ' + esc(r.weapon ? r.weapon.name : '') + (r.weapon && r.weapon.golden ? ' ★' : '') + '</span></div>' +
      '<div class="muted small" style="margin-top:6px">Баланс: ' + (r.tokens_balance != null ? r.tokens_balance + ' ж.' : '') + ' · предметы добавлены в инвентарь</div></div>';
  }
  if (S.me && S.me.is_admin) {
    html += '<div class="card" style="margin-bottom:14px"><h3 class="section" style="margin-top:0">Создать MvM-лобби</h3>' +
      '<div class="row"><input id="mvmName" placeholder="Название лобби" maxlength="40" style="flex:1;min-width:180px">' +
      '<select id="mvmOp" style="min-width:300px">' +
      groups.map(g => '<option value="' + esc(g.id) + '">' + esc(g.title) + ' · карты: ' + esc((g.maps || []).map(m => m.map_title).join(' → ')) + '</option>').join('') +
      '</select>' +
      '<input id="mvmMax" type="number" min="1" max="6" value="6" style="width:84px" title="Макс. игроков">' +
      '<button class="btn btn-primary" onclick="createMvmLobby()">Создать лобби</button></div>' +
      '<div class="muted small" style="margin-top:6px">Выбери одну из 5 операций — сервер запустится на первой карте. Когда команда прошла карту, владелец лобби нажимает «Карта пройдена → следующая» (сервер сам сменит карту). После последней карты все участники лобби автоматически получают +' + tokenReward + ' жетонов, случайную MvM-шапку (косметику) и случайное оружие; шанс золотого предмета — ' + goldChance + '%.</div>' +
      '<div class="row" style="margin-top:10px">' + groups.map(g => '<span class="pill" title="' + esc(g.note || '') + '">' + esc(g.title) + ' · ' + esc((g.maps || []).map(m => m.map_title).join(' → ')) + '</span>').join('') + '</div></div>';
  } else {
    html += '<div class="card" style="margin-bottom:14px"><div class="muted small">Создавать MvM-лобби и запускать сервер может админ. Присоединяйся к открытому лобби ниже — после прохождения всех карт операции ты получишь +' + tokenReward + ' жетонов, случайную MvM-шапку и случайное оружие (шанс золотого — ' + goldChance + '%).</div></div>';
  }
  if (!lobbies.length) {
    html += '<div class="empty-box">Открытых MvM-лобби нет. Создай первое и выбери операцию!</div>';
  } else {
    html += '<div class="grid cards">';
    lobbies.forEach(l => {
      const srv = l.server || {};
      const bots = l.bots || [];
      const used = (l.member_count || 0) + bots.length;
      const full = used >= l.max_players;
      const total = l.total_maps || 1;
      const prog = Math.min(l.progress || 0, total - 1);
      const seq = (l.map_sequence || []).map((m, i) => {
        const cur = i === prog;
        return '<span class="pill"' + (cur ? ' style="color:#FFD24A;border-color:#c9a227"' : '') + '>' + (m.done ? '✓ ' : cur ? '▶ ' : '') + esc(m.map_title) + ' · ' + esc(m.mission_title) + '</span>';
      }).join('');
      html += '<div class="card">' +
        '<div class="row"><span class="pill">MvM</span>' + (l.operation_label ? '<span class="pill">' + esc(l.operation_label) + '</span>' : '') +
        '<span class="pill">Карта ' + (prog + 1) + ' из ' + total + '</span>' +
        '<span class="pill"><span class="online-dot ' + (srv.online ? 'on' : '') + '"></span>' + (srv.online ? 'онлайн' : 'офлайн') + '</span>' +
        '<span class="muted small" style="margin-left:auto">' + fmtDate(l.created_at) + '</span></div>' +
        '<div class="srv-name" style="margin-top:6px">' + esc(l.name) + '</div>' +
        '<div class="muted small">Владелец: ' + esc(l.owner ? l.owner.display_name : '?') + (l.owner ? ' (@' + esc(l.owner.username) + ')' : '') +
        ' · ' + used + '/' + l.max_players + ' мест (люди: ' + l.member_count + ', боты: ' + bots.length + ')' + (l.current_map ? ' · ' + esc(l.current_map) : '') + '</div>' +
        '<div class="row" style="margin-top:6px">' + seq + '</div>' +
        '<div class="row" style="margin-top:6px">' + (l.members || []).map(m => '<span class="pill"><span class="online-dot ' + (m.online ? 'on' : '') + '"></span>' + esc(m.display_name) + '</span>').join('') + (bots.map(b => '<span class="pill" style="border-color:#5c6f8a">Бот: ' + esc(b.name) + ' · ' + esc(b.class_label) + (l.is_owner ? ' <a href="#" onclick="removeMvmBot(' + l.id + ',' + b.id + ');return false" title="Убрать бота">✕</a>' : '') + '</span>').join('')) + '</div>' + (l.is_owner ? '<div class="row" style="margin-top:8px"><select id="mvmBotClass' + l.id + '">' + ((l.classes && l.classes.length) ? l.classes : [{id:'scout',label:'Разведчик'},{id:'soldier',label:'Солдат'},{id:'pyro',label:'Поджигатель'},{id:'demoman',label:'Подрывник'},{id:'heavy',label:'Пулемётчик'},{id:'engineer',label:'Инженер'},{id:'medic',label:'Медик'},{id:'sniper',label:'Снайпер'},{id:'spy',label:'Шпион'}]).map(c => '<option value="' + esc(c.id) + '">' + esc(c.label) + '</option>').join('') + '</select>' + '<input id="mvmBotName' + l.id + '" placeholder="Имя бота (необяз.)" maxlength="20" style="width:170px">' + '<button class="btn btn-sm" onclick="addMvmBot(' + l.id + ')"' + (full ? ' disabled' : '') + '>Добавить бота</button>' + (full ? '<span class="muted small">нет свободных мест</span>' : '<span class="muted small">бот займёт слот игрока и будет играть за выбранный класс</span>') + '</div>' : '') +
        (l.is_member ? '<div class="conn-box" style="margin-top:8px"><span>connect ' + esc(l.server_addr) + '</span>' +
          '<button class="btn btn-primary btn-sm" onclick="copyText(\'connect ' + esc(l.server_addr) + '\')">Копировать</button></div>' : '') +
        '<div class="row" style="margin-top:10px">' +
        (l.is_member
          ? (l.is_owner
              ? '<button class="btn btn-red btn-sm" onclick="closeLobby(' + l.id + ')">Закрыть лобби</button>'
              : '<button class="btn btn-ghost btn-sm" onclick="leaveLobby(' + l.id + ')">Выйти из лобби</button>')
          : (full ? '<span class="pill">лобби заполнено</span>' : '<button class="btn btn-primary btn-sm" onclick="joinLobby(' + l.id + ')">Присоединиться</button>')) +
        (l.is_owner && l.can_advance ? '<button class="btn btn-primary btn-sm" onclick="advanceMvm(' + l.id + ')">' + (prog + 1 < total ? 'Карта пройдена → следующая' : 'Завершить операцию и получить награды') + '</button>' : '') +
        '</div></div>';
    });
    html += '</div>';
  }
  if (recent.length) {
    html += '<h3 class="section" style="margin-top:18px">Мои награды MvM</h3><div class="grid cards">';
    recent.forEach(r => {
      const gold = r.golden || (r.cosmetic && r.cosmetic.golden) || (r.weapon && r.weapon.golden);
      html += '<div class="card"' + (gold ? ' style="border-color:#c9a227"' : '') + '>' +
        '<div class="row"><span class="pill">+' + r.tokens + ' ж.</span>' + (gold ? '<span class="pill" style="color:#FFD24A">ЗОЛОТО</span>' : '') +
        '<span class="muted small" style="margin-left:auto">' + fmtDate(r.claimed_at) + '</span></div>' +
        '<div class="muted small" style="margin-top:4px">' + esc(r.mission || '') + '</div>' +
        '<div class="muted small">Шапка: ' + esc(r.cosmetic ? r.cosmetic.name : '') + (r.cosmetic && r.cosmetic.golden ? ' ★' : '') + '</div>' +
        '<div class="muted small">Оружие: ' + esc(r.weapon ? r.weapon.name : '') + (r.weapon && r.weapon.golden ? ' ★' : '') + '</div></div>';
    });
    html += '</div>';
  }
  return html;
}
async function createMvmLobby() {
  const name = ($('mvmName') && $('mvmName').value || '').trim();
  const operation = ($('mvmOp') && $('mvmOp').value) || 'gear_grinder';
  const max_players = Math.max(1, Math.min(6, parseInt(($('mvmMax') && $('mvmMax').value) || '6', 10) || 6));
  if (name.length < 2) { showToast('Введи название лобби (минимум 2 символа)'); return; }
  try {
    await api('/api/mvm/lobbies', { method: 'POST', body: { name, operation, max_players } });
    showToast('MvM-лобби создано — сервер запускается на первой карте');
    await refreshLobbies();
  } catch (e) { showToast(e.message); }
}
async function addMvmBot(id) {
  const cls = ($('mvmBotClass' + id) && $('mvmBotClass' + id).value) || 'scout';
  const name = ($('mvmBotName' + id) && $('mvmBotName' + id).value || '').trim();
  try {
    await api('/api/mvm/lobbies/' + id + '/bots', { method: 'POST', body: { class_name: cls, name } });
    showToast('Бот добавлен в лобби');
    await refreshLobbies();
  } catch (e) { showToast(e.message); }
}
async function removeMvmBot(id, botId) {
  try {
    await api('/api/mvm/lobbies/' + id + '/bots/' + botId + '/delete', { method: 'POST', body: {} });
    showToast('Бот убран из лобби');
    await refreshLobbies();
  } catch (e) { showToast(e.message); }
}
async function advanceMvm(id) {
  try {
    const res = await api('/api/mvm/lobbies/' + id + '/advance', { method: 'POST', body: {} });
    if (res.finished) {
      S.mvmReward = res.my_reward;
      showToast('Операция пройдена! Награды выданы всем участникам лобби');
      try { await Promise.all([loadMe(), loadInventory(), loadWallet(), loadStats()]); } catch (e) { /* ignore */ }
    } else if (res.advanced) {
      showToast('Карта пройдена — загружается следующая карта операции');
    }
    await refreshLobbies();
  } catch (e) { showToast(e.message); }
}

// ---------------------------------------------------------------- INVENTORY
function inventoryTab() {
  const all = S.inventory || [];
  const free = all.filter(i => !i.locked).length;
  const f = S.invFilter, q = (S.invSearch || '').trim().toLowerCase();
  const filtered = sortItems(all.filter(i => (f === 'all' || i.kind === f) && itemMatchesClass(i, S.invClass) && itemMatchesSlot(i, S.invSlot) && (!q || (i.name || '').toLowerCase().includes(q))), S.invSort);
  const pages = Math.max(1, Math.ceil(filtered.length / PAGE_SIZE));
  S.invPage = Math.min(S.invPage, pages - 1);
  const items = filtered.slice(S.invPage * PAGE_SIZE, (S.invPage + 1) * PAGE_SIZE);
  let html = '<h2 class="page-title">Инвентарь <small>' + all.length + ' предметов · свободно ' + free + '</small></h2>';
  html += '<div class="filters">' +
    KINDS.map(([id, label]) => '<button class="' + (f === id ? 'active' : '') + '" onclick="setInvFilter(\'' + id + '\')">' + label + '</button>').join('') + '</div>';
  html += '<div class="row" style="margin-bottom:12px"><input id="invSearch" type="text" placeholder="Поиск по названию" value="' + esc(S.invSearch || '') + '" style="flex:1;min-width:180px;max-width:320px" onkeydown="if(event.key===\'Enter\')applySearch(\'inv\')">' +
    '<button class="btn btn-primary" onclick="applySearch(\'inv\')">Найти</button>' +
    '<button class="btn" onclick="openCraftModal()">Крафт 3 → 1</button></div>' +
    '<div class="row" style="margin-bottom:12px">' + sortControls('inv') +
    '<span class="muted small">Найдено: ' + filtered.length + '</span></div>';
  if (!all.length) return html + '<div class="empty-box">Пусто. Загляни в магазин или подожди дропа.</div>';
  if (!filtered.length) return html + '<div class="empty-box">Ничего не найдено.</div>';
  html += '<div class="grid items">';
  items.forEach(it => {
    let actions;
    if (it.listed) actions = '<span class="pill">на маркете</span>';
    else if (it.in_trade) actions = '<span class="pill">в обмене</span>';
    else {
      const gain = Math.max(10, Math.round((it.price_tokens || 0) * 0.35));
      actions = '<button class="btn btn-sm btn-primary" onclick="openSellModal(' + it.id + ')">Выставить на маркет</button>' +
        '<button class="btn btn-sm" onclick="dismantleItem(' + it.id + ')">Разобрать (+' + gain + ' ж.)</button>';
    }
    html += itemCard(it, actions + '<span class="muted small" style="margin-left:auto">' + esc(ago(it.acquired_at)) + '</span>', true);
  });
  html += '</div>' + pagerHtmlN(filtered.length, S.invPage, 'setInvPage');
  return html;
}

// ---------------------------------------------------------------- SHOP
function setShopFilter(f) { S.shopFilter = f; S.shopPage = 0; render(); }
function shopTab() {
  const f = S.shopFilter, q = (S.shopSearch || '').trim().toLowerCase();
  const base = (S.catalog || []).filter(i => (f === 'all' || i.kind === f) && itemMatchesClass(i, S.shopClass) && itemMatchesSlot(i, S.shopSlot) && (!q || (i.name || '').toLowerCase().includes(q)));
  const filtered = sortItems(base, S.shopSort === 'default' ? 'price_asc' : S.shopSort);
  const pages = Math.max(1, Math.ceil(filtered.length / PAGE_SIZE));
  S.shopPage = Math.min(S.shopPage, pages - 1);
  const list = filtered.slice(S.shopPage * PAGE_SIZE, (S.shopPage + 1) * PAGE_SIZE);
  let html = '<h2 class="page-title">Магазин Mann Co. <small>все предметы TF2 за жетоны</small></h2>';
  html += '<div class="filters">' +
    KINDS.map(([id, label]) => '<button class="' + (f === id ? 'active' : '') + '" onclick="setShopFilter(\'' + id + '\')">' + label + '</button>').join('') + '</div>';
  html += '<div class="row" style="margin-bottom:12px"><input id="shopSearch" type="text" placeholder="Поиск по названию" value="' + esc(S.shopSearch || '') + '" style="flex:1;min-width:180px;max-width:320px" onkeydown="if(event.key===\'Enter\')applySearch(\'shop\')">' +
    '<button class="btn btn-primary" onclick="applySearch(\'shop\')">Найти</button><span class="muted small">Найдено: ' + filtered.length + ' · жетонов: ' + S.me.tokens + '</span></div>' +
    '<div class="row" style="margin-bottom:12px">' + sortControls('shop') + '</div>';
  html += '<div class="grid items">';
  list.forEach(it => {
    const can = S.me.tokens >= it.price_tokens;
    html += itemCard(it, '<span class="item-price">' + it.price_tokens + ' ' + COIN + '</span>' +
      '<button class="btn btn-primary btn-sm" style="margin-left:auto" ' + (can ? '' : 'disabled') + ' onclick="buyShop(\'' + it.key + '\')" title="' + (can ? '' : 'Не хватает жетонов') + '">' + (can ? 'Купить' : 'Мало жетонов') + '</button>', true);
  });
  html += '</div>' + pagerHtmlN(filtered.length, S.shopPage, 'setShopPage');
  return html;
}
async function buyShop(key) {
  try {
    const r = await api('/api/shop/buy', { method: 'POST', body: { item_key: key } });
    showToast('Куплено. Баланс: ' + r.tokens + ' жет.');
    await Promise.all([loadMe(), loadInventory(), loadWallet(), loadActivity()]);
    render();
  } catch (e) { showToast(e.message); }
}

// ---------------------------------------------------------------- DROPS
function dropsTab() {
  const d = S.drops || { chances: {}, history: [], recent: [] };
  const c = d.chances || {};
  const w = c.weapon || 0, co = c.cosmetic || 0, h = c.hat || 0, tl = c.tool || 0, tn = c.taunt || 0, ot = c.other || 0;
  const tph = d.tokens_per_hour || 10;
  let html = '<h2 class="page-title">Дропы <small>каждый час активной игры — ' + tph + ' жетонов и случайный предмет</small></h2>';
  html += '<div class="card drop-hero"><div class="grow" style="min-width:240px">' +
    '<div class="muted small">Осталось активной игры до награды</div>' +
    '<div class="drop-timer" id="dropTimer">—</div>' +
    '<div class="muted small">Награда идёт за активную игру в TF2: лаунчер отмечает время, пока игра запущена.</div></div>' +
    '<div class="grow" style="min-width:260px"><div class="small"><b>Шансы по категориям</b></div>' +
    '<div class="chance-bar"><div style="width:' + w + '%;background:var(--r-common)"></div><div style="width:' + co + '%;background:var(--r-uncommon)"></div><div style="width:' + h + '%;background:var(--r-legendary)"></div><div style="width:' + tl + '%;background:var(--r-rare)"></div><div style="width:' + tn + '%;background:var(--accent)"></div><div style="width:' + ot + '%;background:#7a6b58"></div></div>' +
    '<div class="chance-legend"><span><i class="cdot c-weapon"></i>Оружие <b>' + w + '%</b></span><span><i class="cdot c-cosmetic"></i>Косметика <b>' + co + '%</b></span><span><i class="cdot c-hat"></i>Шапки <b>' + h + '%</b></span><span><i class="cdot" style="background:var(--r-rare)"></i>Инструменты <b>' + tl + '%</b></span><span><i class="cdot" style="background:var(--accent)"></i>Насмешки <b>' + tn + '%</b></span></div></div></div>';

  const cts = (S.contracts && S.contracts.contracts) || [];
  html += '<h3 class="section">Контракты <span class="count">' + cts.filter(c => c.status === 'active' || c.status === 'completed').length + '</span></h3>';
  html += '<div class="grid cards" style="margin-bottom:16px">';
  if (!cts.length) html += '<div class="empty-box">Контракты загружаются…</div>';
  cts.forEach(c => {
    const pct = Math.max(0, Math.min(100, c.pct || 0));
    let rw = [];
    if (c.reward_tokens > 0) rw.push(c.reward_tokens + ' жетонов');
    if (c.reward_items > 0) rw.push(c.reward_items + ' предмет(а)');
    const done = c.status === 'completed';
    const claimed = c.status === 'claimed';
    const expired = c.status === 'expired';
    const col = done ? 'var(--ok)' : (claimed || expired ? 'var(--muted)' : 'var(--accent)');
    html += '<div class="card" style="' + (done ? 'border-color:var(--accent)' : '') + '">' +
      '<div class="row" style="justify-content:space-between"><b>' + esc(c.title) + '</b>' +
      '<span class="pill">' + (done ? 'выполнен' : claimed ? 'награда получена' : expired ? 'срок истёк' : 'активен') + '</span></div>' +
      '<div class="muted small" style="margin:4px 0 8px">' + esc(c.descr) + '</div>' +
      '<div style="height:9px;background:#2a231d;border-radius:6px;overflow:hidden"><div style="height:100%;width:' + pct + '%;background:' + col + '"></div></div>' +
      '<div class="row" style="margin-top:8px;justify-content:space-between">' +
      '<span class="muted small">' + fmtPlayTime(c.progress) + ' / ' + fmtPlayTime(c.target) + '</span>' +
      '<span class="muted small">Награда: ' + esc(rw.join(' + ') || '—') + '</span></div>' +
      (done ? '<div class="row" style="margin-top:8px"><button class="btn btn-primary btn-sm" onclick="claimContract(' + c.id + ')">Получить награду</button></div>' : '') +
      '</div>';
  });
  html += '</div>';
  html += '<div class="grid cards" style="margin-top:16px">';
  html += '<div class="card"><h3 class="section" style="margin-top:0">Мои дропы <span class="count">' + (d.history || []).length + '</span></h3><div class="list">';
  if ((d.history || []).length) {
    d.history.forEach(it => {
      html += '<div class="list-row">' + miniImg(it) + '<span class="kind-' + esc(it.rarity) + '">' + esc(it.name) + '</span>' +
        '<span class="tag ' + esc(it.rarity) + '">' + esc(RARITY[it.rarity] || it.rarity) + '</span><span class="time">' + fmtDate(it.dropped_at) + '</span></div>';
    });
  } else html += '<div class="empty-box">Дропов пока не было.</div>';
  html += '</div></div>';
  html += '<div class="card"><h3 class="section" style="margin-top:0">Последние дропы игроков</h3><div class="list">';
  if ((d.recent || []).length) {
    d.recent.forEach(it => {
      html += '<div class="list-row">' + miniImg(it) + '<span><b>' + esc(it.display_name) + '</b> — <span class="kind-' + esc(it.rarity) + '">' + esc(it.name) + '</span></span><span class="time">' + ago(it.dropped_at) + '</span></div>';
    });
  } else html += '<div class="empty-box">Пока никто ничего не выбил.</div>';
  html += '</div></div></div>';
  return html;
}

// ---------------------------------------------------------------- TRADES
function tradeItemList(arr) { return miniItems(arr); }
function tradeCard(t, mode) {
  const other = mode === 'incoming' ? t.from : t.to;
  let actions = '';
  if (mode === 'incoming') {
    actions = '<button class="btn btn-green btn-sm" onclick="acceptTrade(' + t.id + ')">Принять</button>' +
      '<button class="btn btn-danger btn-sm" onclick="declineTrade(' + t.id + ')">Отклонить</button>';
  } else if (mode === 'outgoing') {
    actions = '<button class="btn btn-ghost btn-sm" onclick="cancelTrade(' + t.id + ')">Отменить</button>';
  }
  const statusLabel = { accepted: 'принят', declined: 'отклонён', cancelled: 'отменён' }[t.status] || t.status;
  const tokenLine = n => n > 0 ? '<div class="mini-item"><i class="coin"></i><span>' + n + ' жетонов</span></div>' : '';
  const sideHtml = (items, tok) => (((items && items.length) || tok > 0) ? ((items && items.length) ? tradeItemList(items) : '') + tokenLine(tok) : '<div class="muted small">— ничего —</div>');
  return '<div class="card trade-card">' +
    '<div class="row">' + userAvaHtml(other) + '<div>' + userNameHtml(other) + '</div>' +
    '<span class="pill">' + (mode === 'incoming' ? 'хочет обменяться с тобой' : mode === 'outgoing' ? 'ждём ответа' : 'обмен ' + statusLabel) + '</span>' +
    '<span class="time muted small" style="margin-left:auto">' + fmtDate(t.created_at) + '</span></div>' +
    '<div class="trade-items"><div class="trade-col"><h4>' + (mode === 'incoming' ? 'Даёт тебе' : mode === 'outgoing' ? 'Ты отдаёшь' : 'Отдал(а)') + '</h4>' + sideHtml(t.give, t.give_tokens || 0) + '</div>' +
    '<div class="trade-col"><h4>' + (mode === 'incoming' ? 'Просит у тебя' : mode === 'outgoing' ? 'Ты получаешь' : 'Получил(а)') + '</h4>' + sideHtml(t.want, t.want_tokens || 0) + '</div></div>' +
    (t.message ? '<div class="muted small">Сообщение: «' + esc(t.message) + '»</div>' : '') +
    '<div class="row">' + actions + '</div></div>';
}
function tradesTab() {
  const T = S.trades || {};
  let html = '<h2 class="page-title">Обмены <small>трейды предметами и жетонами между игроками</small></h2>' +
    '<div class="row" style="margin-bottom:14px"><button class="btn btn-primary" onclick="openTradeModal()">Предложить обмен</button>' +
    '<span class="muted small">Предметы в активном обмене блокируются, пока сделка не завершится.</span></div>';
  html += '<h3 class="section">Входящие <span class="count">' + (T.incoming || []).length + '</span></h3>';
  html += (T.incoming || []).length ? '<div class="grid cards">' + T.incoming.map(t => tradeCard(t, 'incoming')).join('') + '</div>' : '<div class="empty-box">Входящих обменов нет.</div>';
  html += '<h3 class="section">Исходящие <span class="count">' + (T.outgoing || []).length + '</span></h3>';
  html += (T.outgoing || []).length ? '<div class="grid cards">' + T.outgoing.map(t => tradeCard(t, 'outgoing')).join('') + '</div>' : '<div class="empty-box">Исходящих обменов нет.</div>';
  html += '<h3 class="section">История</h3>';
  html += (T.history || []).length ? '<div class="grid cards">' + T.history.slice(0, 12).map(t => tradeCard(t, 'history')).join('') + '</div>' : '<div class="empty-box">История пуста.</div>';
  return html;
}
async function acceptTrade(id) {
  try { await api('/api/trades/' + id + '/accept', { method: 'POST' }); showToast('Обмен принят!'); await Promise.all([loadTrades(), loadInventory(), loadWallet(), loadActivity()]); render(); }
  catch (e) { showToast(e.message); await loadTrades().catch(() => {}); render(); }
}
async function declineTrade(id) {
  try { await api('/api/trades/' + id + '/decline', { method: 'POST' }); showToast('Обмен отклонён'); await loadTrades(); render(); } catch (e) { showToast(e.message); }
}
async function cancelTrade(id) {
  try { await api('/api/trades/' + id + '/cancel', { method: 'POST' }); showToast('Обмен отменён'); await loadTrades(); render(); } catch (e) { showToast(e.message); }
}

// ---- trade modal
function openModal(html) { $('modalRoot').innerHTML = '<div class="modal-back" onclick="if(event.target===this)closeModal()"><div class="modal">' + html + '</div></div>'; }
function closeModal() { $('modalRoot').innerHTML = ''; S.tradeDraft = null; S.userInvView = null; }
let TRADE_PAGE_SIZE = 60;
function tradeCapture() {
  const d = S.tradeDraft;
  if (!d) return;
  const gv = $('tradeGiveTokens'); const wv = $('tradeWantTokens');
  if (gv) d.giveTokens = gv.value;
  if (wv) d.wantTokens = wv.value;
  const ms = $('tradeMineSearch'); const ts = $('tradeTheirsSearch');
  if (ms) d.mineSearch = ms.value;
  if (ts) d.theirsSearch = ts.value;
}
function tradeApplySearch(side) {
  const d = S.tradeDraft; if (!d) return;
  const el = $(side === 'mine' ? 'tradeMineSearch' : 'tradeTheirsSearch');
  d[side + 'Search'] = el ? el.value : '';
  d[side + 'Page'] = 0;
  tradeCapture();
  renderTradeModal();
}
function tradePage(side, page) {
  const d = S.tradeDraft; if (!d) return;
  tradeCapture();
  d[side + 'Page'] = Math.max(0, page);
  renderTradeModal();
}
function toggleTradePick(side, invId, on) {
  if (!S.tradeDraft) return;
  tradeCapture();
  const sel = side === 'mine' ? S.tradeDraft.mine : S.tradeDraft.theirs;
  if (on) sel[invId] = true; else delete sel[invId];
  renderTradeModal();
}
function tradePickColumn(side, title, arr) {
  const d = S.tradeDraft;
  const q = (d[side + 'Search'] || '').trim().toLowerCase();
  const filtered = arr.filter(it => !q || (it.name || '').toLowerCase().includes(q));
  const pages = Math.max(1, Math.ceil(filtered.length / TRADE_PAGE_SIZE));
  const pg = Math.min(d[side + 'Page'] || 0, pages - 1);
  const slice = filtered.slice(pg * TRADE_PAGE_SIZE, (pg + 1) * TRADE_PAGE_SIZE);
  const sel = side === 'mine' ? d.mine : d.theirs;
  const rows = slice.map(it => {
    const checked = sel[it.id] ? 'checked' : '';
    return '<label class="pick-item"><input type="checkbox" ' + checked + ' onchange="toggleTradePick(\'' + side + '\',' + it.id + ',this.checked)">' +
      miniImg(it) + '<span class="kind-' + esc(it.rarity) + '">' + esc(it.name) + '</span></label>';
  }).join('');
  return '<div class="pick-col"><h4>' + title + ' (' + Object.keys(sel).length + ')</h4>' +
    '<div class="row" style="margin-bottom:6px"><input id="trade' + (side === 'mine' ? 'Mine' : 'Theirs') + 'Search" type="text" placeholder="Поиск предмета" value="' + esc(d[side + 'Search'] || '') + '" style="flex:1;min-width:80px" onkeydown="if(event.key===\'Enter\')tradeApplySearch(\'' + side + '\')">' +
    '<button class="btn btn-primary btn-sm" onclick="tradeApplySearch(\'' + side + '\')">Найти</button></div>' +
    '<div class="muted small" style="margin:2px 4px 6px">Найдено: ' + filtered.length + (pages > 1 ? ' · стр. ' + (pg + 1) + '/' + pages : '') + '</div>' +
    (filtered.length ? rows : '<div class="muted small" style="padding:8px">Ничего не найдено</div>') +
    (pages > 1 ? '<div class="row" style="margin-top:6px"><button class="btn btn-ghost btn-sm" ' + (pg <= 0 ? 'disabled' : '') + ' onclick="tradePage(\'' + side + '\',' + (pg - 1) + ')">Назад</button>' +
      '<button class="btn btn-ghost btn-sm" ' + (pg >= pages - 1 ? 'disabled' : '') + ' onclick="tradePage(\'' + side + '\',' + (pg + 1) + ')">Далее</button></div>' : '') +
    '</div>';
}
function renderTradeModal(err) {
  const d = S.tradeDraft;
  if (!d) return;
  const myFree = (S.inventory || []).filter(i => !i.locked);
  const theirFree = (d.friendItems || []).filter(i => !i.locked);
  const html = '<button class="modal-close" onclick="closeModal()">×</button><h3>Обмен с ' + esc(d.friend.display_name) + '</h3>' +
    (err ? '<div class="auth-msg" style="margin-bottom:6px">' + esc(err) + '</div>' : '') +
    '<div class="pick-grid" style="margin-top:4px">' +
    '<div><label class="muted small">Ты отдаёшь жетонов</label><input id="tradeGiveTokens" type="number" min="0" step="1" value="' + esc(d.giveTokens || '') + '" placeholder="0" style="margin-top:4px"></div>' +
    '<div><label class="muted small">' + esc(d.friend.display_name) + ' отдаёт жетонов</label><input id="tradeWantTokens" type="number" min="0" step="1" value="' + esc(d.wantTokens || '') + '" placeholder="0" style="margin-top:4px"></div>' +
    '</div>' +
    '<div class="pick-grid">' +
    tradePickColumn('mine', 'Ты отдаёшь', myFree) +
    tradePickColumn('theirs', esc(d.friend.display_name) + ' отдаёт', theirFree) +
    '</div>' +
    '<input id="tradeMsg" placeholder="Сообщение (необязательно)" maxlength="200" style="margin-bottom:12px">' +
    '<div class="row"><button class="btn btn-primary" onclick="submitTrade()">Отправить предложение</button>' +
    '<button class="btn btn-ghost" onclick="closeModal()">Отмена</button>' +
    '<span class="muted small">Можно обменивать предметы и жетоны вместе. После отправки предметы блокируются до ответа друга.</span></div>';
  openModal(html);
  if (S.tradeDraftMsg) { const el = $('tradeMsg'); if (el) el.value = S.tradeDraftMsg; }
}
async function openTradeModal(friendId) {
  const friends = S.friends.friends || [];
  if (!friends.length) { showToast('Сначала добавь кого-нибудь в друзья'); go('friends'); return; }
  let selected = null;
  if (friendId) selected = friends.find(f => f.user.id === friendId) || null;
  if (!selected) {
    openModal('<button class="modal-close" onclick="closeModal()">×</button><h3>Новый обмен</h3>' +
      '<div class="muted small" style="margin-bottom:10px">Выбери друга, с которым хочешь обменяться:</div>' +
      '<div class="list">' + friends.map(f => '<div class="list-row"><div class="user-row grow">' + avatarHtml(f.user) +
        '<b>' + esc(f.user.display_name) + '</b> <span class="muted small">@' + esc(f.user.username) + '</span>' +
        '<span class="online-dot ' + (f.user.online ? 'on' : '') + '"></span></div>' +
        '<button class="btn btn-primary btn-sm" onclick="openTradeModal(' + f.user.id + ')">Выбрать</button></div>').join('') + '</div>');
    return;
  }
  let friendInv;
  try { friendInv = await api('/api/users/' + selected.user.id + '/inventory'); } catch (e) { showToast(e.message); return; }
  S.tradeDraft = { friend: selected.user, mine: {}, theirs: {}, friendItems: friendInv.items || [], giveTokens: '', wantTokens: '', mineSearch: '', theirsSearch: '', minePage: 0, theirsPage: 0 };
  S.tradeDraftMsg = '';
  renderTradeModal();
}
async function submitTrade() {
  const d = S.tradeDraft;
  if (!d) return;
  tradeCapture();
  const give = Object.keys(d.mine).map(Number);
  const want = Object.keys(d.theirs).map(Number);
  const give_tokens = Math.max(0, parseInt(d.giveTokens || '0', 10) || 0);
  const want_tokens = Math.max(0, parseInt(d.wantTokens || '0', 10) || 0);
  if (!give.length && !want.length && !give_tokens && !want_tokens) { renderTradeModal('Выбери предметы или укажи жетоны'); return; }
  const msg = ($('tradeMsg') && $('tradeMsg').value) || '';
  try {
    await api('/api/trades', { method: 'POST', body: { to: d.friend.username, give, want, message: msg, give_tokens, want_tokens } });
    S.tradeDraftMsg = '';
    closeModal();
    showToast('Предложение обмена отправлено');
    await Promise.all([loadTrades(), loadInventory()]);
    render();
  } catch (e) { tradeCapture(); renderTradeModal(e.message); }
}

// ---------------------------------------------------------------- MARKET
function marketTab() {
  const M = S.market || { active: [], mine: [], sold: [], bought: [] };
  let html = '<h2 class="page-title">Торговая площадка <small>покупка и продажа предметов за жетоны · комиссия ' + (M.fee_percent || 5) + '%</small></h2>';
  html += '<div class="row" style="margin-bottom:14px"><button class="btn btn-primary" onclick="openSellPicker()">Выставить предмет</button>' +
    '<span class="muted small">Активных лотов: ' + (M.active || []).length + ' · моих: ' + (M.mine || []).length + '</span></div>';
  if ((M.mine || []).length) {
    html += '<h3 class="section">Мои лоты <span class="count">' + M.mine.length + '</span></h3><div class="grid items">';
    M.mine.forEach(l => {
      html += itemCard(l, '<span class="item-price">' + l.price + ' ' + COIN + '</span><button class="btn btn-danger btn-sm" style="margin-left:auto" onclick="cancelListing(' + l.id + ')">Снять</button>', true);
    });
    html += '</div>';
  }
  html += '<h3 class="section">Все лоты <span class="count">' + (M.active || []).length + '</span></h3>';
  if (!(M.active || []).length) html += '<div class="empty-box">Пока никто ничего не продаёт. Будь первым — выстави предмет со вкладки «Инвентарь».</div>';
  else {
    html += '<div class="grid items">';
    M.active.forEach(l => {
      const mine = l.seller_id === S.me.id;
      const can = S.me.tokens >= l.price;
      html += itemCard(l, '<span class="item-price">' + l.price + ' ' + COIN + '</span>' +
        (mine ? '<span class="pill" style="margin-left:auto">твой лот</span>' :
          '<button class="btn btn-primary btn-sm" style="margin-left:auto" ' + (can ? '' : 'disabled') + ' onclick="buyListing(' + l.id + ')" title="' + (can ? '' : 'Не хватает жетонов') + '">' + (can ? 'Купить' : 'Мало жетонов') + '</button>') +
        '<div class="muted small" style="width:100%">Продавец: ' + (l.seller_id ? '<span class="user-link" onclick="openUserProfile(' + l.seller_id + ')">@' + esc(l.seller) + '</span>' : '@' + esc(l.seller)) + ' · ' + ago(l.created_at) + '</div>', true);
    });
    html += '</div>';
  }
  if ((M.sold || []).length || (M.bought || []).length) {
    html += '<h3 class="section">История сделок</h3><div class="card"><div class="list">';
    M.sold.forEach(l => { html += '<div class="list-row"><span class="pill">продано</span><span><b>' + esc(l.name) + '</b> за ' + l.price + ' ' + COIN + ' (на руки ' + Math.floor(l.price * (1 - (M.fee_percent || 5) / 100)) + ')</span><span class="time">' + fmtDate(l.sold_at) + '</span></div>'; });
    M.bought.forEach(l => { html += '<div class="list-row"><span class="pill">куплено</span><span><b>' + esc(l.name) + '</b> за ' + l.price + ' ' + COIN + ' у @' + esc(l.seller) + '</span><span class="time">' + fmtDate(l.sold_at) + '</span></div>'; });
    html += '</div></div>';
  }
  return html;
}
function openSellPicker() {
  const free = (S.inventory || []).filter(i => !i.locked);
  if (!free.length) { showToast('Нет свободных предметов для продажи'); return; }
  openModal('<button class="modal-close" onclick="closeModal()">×</button><h3>Что выставить на маркет?</h3>' +
    '<div class="list" style="margin-top:10px">' + free.map(i =>
      '<div class="list-row"><span style="font-size:18px">' + esc(i.icon) + '</span><span class="kind-' + esc(i.rarity) + ' grow">' + esc(i.name) + '</span>' +
      '<button class="btn btn-primary btn-sm" onclick="openSellModal(' + i.id + ')">Выставить</button></div>').join('') + '</div>');
}
function openSellModal(invId) {
  const it = (S.inventory || []).find(i => i.id === invId);
  if (!it) return;
  openModal('<button class="modal-close" onclick="closeModal()">×</button><h3>Выставить на маркет</h3>' +
    '<div class="row" style="margin-bottom:12px">' + itemImg(it, true) + '<div><div class="item-name">' + esc(it.name) + '</div><div class="item-meta">' + badge(it.kind, it.rarity) + '</div></div></div>' +
    '<label>Цена в жетонах (рекомендуем ' + it.price_tokens + ')<input id="sellPrice" type="number" min="10" step="1" value="' + it.price_tokens + '"></label>' +
    '<div class="muted small" style="margin:8px 0 12px">Комиссия маркета ' + (S.market.fee_percent || 5) + '%. Пока лот активен, предмет нельзя обменивать.</div>' +
    '<div class="auth-msg" id="sellErr"></div>' +
    '<div class="row"><button class="btn btn-primary" onclick="submitSell(' + invId + ')">Выставить</button><button class="btn btn-ghost" onclick="closeModal()">Отмена</button></div>');
}
async function submitSell(invId) {
  const price = parseInt($('sellPrice').value, 10);
  if (!price || price < 10) { $('sellErr').textContent = 'Цена должна быть не меньше 10 жетонов'; return; }
  try {
    await api('/api/market/list', { method: 'POST', body: { inv_id: invId, price } });
    closeModal();
    showToast('Лот выставлен за ' + price + ' жет.');
    await Promise.all([loadMarket(), loadInventory(), loadWallet()]);
    S.tab = 'market'; render();
  } catch (e) { $('sellErr').textContent = e.message; }
}
async function cancelListing(id) {
  try { await api('/api/market/' + id + '/cancel', { method: 'POST' }); showToast('Лот снят'); await Promise.all([loadMarket(), loadInventory()]); render(); }
  catch (e) { showToast(e.message); }
}
async function buyListing(id) {
  try {
    const r = await api('/api/market/' + id + '/buy', { method: 'POST' });
    showToast('Куплено. Потрачено ' + r.paid + ' жет., осталось ' + r.tokens);
    await Promise.all([loadMe(), loadMarket(), loadInventory(), loadWallet(), loadActivity()]);
    render();
  } catch (e) { showToast(e.message); await loadMarket().catch(() => {}); render(); }
}

// ---------------------------------------------------------------- FRIENDS
function friendRelBtn(u) {
  if (u.is_self) return '<span class="pill">это ты</span>';
  if (u.relation === 'friends') return '<span class="pill">в друзьях</span>';
  if (u.relation === 'outgoing') return '<span class="pill">заявка отправлена</span>';
  if (u.relation === 'incoming') return '<button class="btn btn-green btn-sm" onclick="addFriend(\'' + esc(u.username) + '\')">Принять заявку</button>';
  return '<button class="btn btn-ghost btn-sm" onclick="addFriend(\'' + esc(u.username) + '\')">Добавить в друзья</button>';
}
function dirRowHtml(u) {
  return '<div class="list-row"><div class="user-row grow">' + userAvaHtml(u) +
    '<span class="online-dot ' + (u.online ? 'on' : '') + '"></span>' +
    userNameHtml(u) +
    (u.is_admin ? '<span class="pill">админ</span>' : '') +
    '<span class="pill">предметов: ' + (u.inv_count || 0) + '</span></div>' +
    '<button class="btn btn-primary btn-sm" onclick="openUserProfile(' + u.id + ')">Профиль</button>' +
    friendRelBtn(u) + '</div>';
}
function friendsTab() {
  const F = S.friends || { friends: [], incoming: [], outgoing: [] };
  const dir = S.usersDir || [];
  let html = '<h2 class="page-title">Друзья и игроки <small>список всех игроков, заявки, обмены и просмотр инвентарей</small></h2>';
  html += '<div class="card"><div class="row"><input id="friendSearch" class="grow" placeholder="Найти игрока по логину или нику…" value="' + esc(S.usersDirQuery || '') + '" oninput="if(!this.value)clearUserSearch()" onkeydown="if(event.key===\'Enter\')searchUsers()" style="max-width:420px">' +
    '<button class="btn btn-primary" onclick="searchUsers()">Найти</button>' +
    '<button class="btn btn-ghost" onclick="clearUserSearch()">Все игроки</button>' +
    '<span class="muted small">Найдено: ' + dir.length + '</span></div>' +
    '<div class="list" style="margin-top:10px" id="usersDirList">' +
    (dir.length ? dir.map(dirRowHtml).join('') : '<div class="empty-box">Никого не нашли.</div>') +
    '</div></div>';

  if ((F.incoming || []).length) {
    html += '<h3 class="section">Входящие заявки <span class="count">' + F.incoming.length + '</span></h3><div class="card"><div class="list">' +
      F.incoming.map(f => '<div class="user-row"><div class="grow">' + userAvaHtml(f.user) + ' ' + userNameHtml(f.user) + '</div>' +
        '<button class="btn btn-green btn-sm" onclick="respondFriend(' + f.link_id + ',true)">Принять</button>' +
        '<button class="btn btn-danger btn-sm" onclick="respondFriend(' + f.link_id + ',false)">Отклонить</button></div>').join('') + '</div></div>';
  }
  html += '<h3 class="section">Мои друзья <span class="count">' + (F.friends || []).length + '</span></h3>';
  if ((F.friends || []).length) {
    html += '<div class="grid cards">';
    F.friends.forEach(f => {
      html += '<div class="card"><div class="user-row">' + userAvaHtml(f.user, true) +
        '<div class="grow"><div class="user-link" onclick="openUserProfile(' + f.user.id + ')" title="Открыть профиль"><b>' + esc(f.user.display_name) + '</b></div><div class="muted small">@' + esc(f.user.username) + ' · <span style="color:' + (f.user.online ? 'var(--ok)' : 'var(--muted)') + '">' + (f.user.online ? 'онлайн' : 'офлайн') + '</span></div></div></div>' +
        '<div class="row" style="margin-top:10px"><button class="btn btn-primary btn-sm" onclick="openTradeModal(' + f.user.id + ')">Обмен</button>' +
        '<button class="btn btn-ghost btn-sm" onclick="openUserProfile(' + f.user.id + ')">Профиль и инвентарь</button>' +
        '<button class="btn btn-ghost btn-sm" onclick="removeFriend(' + f.link_id + ')">Удалить</button></div></div>';
    });
    html += '</div>';
  } else html += '<div class="empty-box">Друзей пока нет — найди кого-нибудь в списке игроков выше.</div>';
  if ((F.outgoing || []).length) {
    html += '<h3 class="section">Исходящие заявки <span class="count">' + F.outgoing.length + '</span></h3><div class="card"><div class="list">' +
      F.outgoing.map(f => '<div class="user-row">' + userAvaHtml(f.user) + ' ' + userNameHtml(f.user) + ' <span class="pill" style="margin-left:auto">ждём ответа</span>' +
        '<button class="btn btn-ghost btn-sm" onclick="removeFriend(' + f.link_id + ')">Отменить</button></div>').join('') + '</div></div>';
  }
  return html;
}
async function searchUsers() {
  const el = $('friendSearch');
  S.usersDirQuery = el ? el.value.trim() : '';
  try {
    await loadUsersDirectory();
    render();
  } catch (e) { showToast(e.message); }
}
async function clearUserSearch() {
  S.usersDirQuery = '';
  try { await loadUsersDirectory(); render(); } catch (e) { showToast(e.message); }
}
async function openUserProfile(userId) {
  if (S.me && Number(userId) === Number(S.me.id)) { S.userInvView = null; closeModal(); go('wallet'); return; }
  S.userInvView = { loading: true, userId: Number(userId), user: null, profile: null, items: [], search: '', page: 0, classF: '', slotF: '', sort: 'class_asc', err: '' };
  renderUserInvModal();
  try {
    const res = await api('/api/users/' + userId + '/inventory');
    if (!S.userInvView || S.userInvView.userId !== Number(userId)) return;
    Object.assign(S.userInvView, { loading: false, user: res.user, profile: res.profile || {}, items: res.items || [] });
    renderUserInvModal();
  } catch (e) {
    if (S.userInvView && S.userInvView.userId === Number(userId)) {
      S.userInvView.loading = false; S.userInvView.err = e.message; renderUserInvModal();
    }
  }
}
function openUserInventory(userId) { openUserProfile(userId); }
function renderUserInvModal() {
  const v = S.userInvView;
  if (!v) return;
  let html = '<button class="modal-close" onclick="closeUserInvModal()">×</button>';
  if (v.loading) { openModal(html + '<h3>Профиль игрока</h3><div class="muted small">Загружаем профиль…</div>'); return; }
  if (v.err) { openModal(html + '<h3>Профиль игрока</h3><div class="auth-msg">' + esc(v.err) + '</div>'); return; }
  const u = v.user, pf = v.profile || {};
  const q = (v.search || '').trim().toLowerCase();
  const filtered = sortItems((v.items || []).filter(it => (!q || (it.name || '').toLowerCase().includes(q)) && itemMatchesClass(it, v.classF) && itemMatchesSlot(it, v.slotF)), v.sort || 'class_asc');
  const pages = Math.max(1, Math.ceil(filtered.length / 24));
  const pg = Math.min(v.page || 0, pages - 1);
  const slice = filtered.slice(pg * 24, (pg + 1) * 24);
  html += '<div class="profile-modal-head">' + avatarHtml(u, 'xl') +
    '<div class="grow"><div class="row" style="gap:8px;align-items:center"><span style="font-size:17px;font-weight:600">' + esc(u.display_name) + '</span>' +
    '<span class="muted small">@' + esc(u.username) + '</span>' +
    '<span class="pill"><span class="online-dot ' + (u.online ? 'on' : '') + '"></span>' + (u.online ? 'онлайн' : 'офлайн') + '</span>' +
    '<span class="pill">Уровень ' + (pf.level || 1) + '</span></div>' +
    '<div class="row" style="margin-top:6px">' +
    '<span class="pill">Игровое время: ' + fmtPlayTime(pf.play_seconds || 0) + '</span>' +
    '<span class="pill">Предметов: ' + (pf.items_count || 0) + '</span>' +
    '<span class="pill">Обменов: ' + (pf.trades_count || 0) + '</span>' +
    '<span class="pill">Дропов: ' + (pf.drops_count || 0) + '</span>' +
    (pf.created_at ? '<span class="pill">С нами с ' + fmtDate(pf.created_at) + '</span>' : '') +
    '</div></div></div>' +
    '<div class="profile-bio">' + (u.bio ? esc(u.bio) : '<span class="muted">Описание профиля не заполнено.</span>') + '</div>' +
    '<h3 style="margin:14px 0 8px">Инвентарь <span class="muted small" style="font-weight:400">' + (v.items || []).length + ' предметов</span></h3>' +
    '<div class="row" style="margin-bottom:10px"><input id="userInvSearch" type="text" placeholder="Поиск по названию" value="' + esc(v.search || '') + '" style="flex:1;min-width:140px" onkeydown="if(event.key===\'Enter\')userInvSearch()">' +
    '<button class="btn btn-primary btn-sm" onclick="userInvSearch()">Найти</button>' + sortControls('pv') +
    '<span class="muted small">Найдено: ' + filtered.length + '</span></div>';
  if (slice.length) {
    html += '<div class="grid items" style="max-height:50vh;overflow:auto;padding-right:4px">' + slice.map(it => itemCard(it, '<span class="muted small">' + esc(ago(it.acquired_at)) + '</span>', true)).join('') + '</div>';
  } else {
    html += '<div class="empty-box">' + ((v.items || []).length ? 'Ничего не найдено по фильтрам.' : 'У игрока пока нет предметов.') + '</div>';
  }
  if (pages > 1) html += '<div class="row" style="margin-top:10px;justify-content:center"><button class="btn btn-ghost btn-sm" ' + (pg <= 0 ? 'disabled' : '') + ' onclick="userInvPage(' + (pg - 1) + ')">Назад</button><span class="muted small">Стр. ' + (pg + 1) + ' из ' + pages + '</span><button class="btn btn-ghost btn-sm" ' + (pg >= pages - 1 ? 'disabled' : '') + ' onclick="userInvPage(' + (pg + 1) + ')">Далее</button></div>';
  openModal(html);
}
function userInvSearch() {
  const v = S.userInvView; if (!v) return;
  const el = $('userInvSearch'); v.search = el ? el.value.trim() : ''; v.page = 0;
  renderUserInvModal();
}
function userInvPage(p) {
  const v = S.userInvView; if (!v) return;
  const el = $('userInvSearch'); if (el) v.search = el.value.trim();
  v.page = Math.max(0, p);
  renderUserInvModal();
}
function closeUserInvModal() { S.userInvView = null; closeModal(); }
async function addFriend(username) {
  try {
    const r = await api('/api/friends/request', { method: 'POST', body: { username } });
    showToast(r.status === 'accepted' ? 'Теперь вы друзья!' : 'Заявка отправлена');
    await Promise.all([loadFriends(), loadUsersDirectory()]); render();
  } catch (e) { showToast(e.message); }
}
async function respondFriend(linkId, accept) {
  try {
    await api('/api/friends/respond', { method: 'POST', body: { link_id: linkId, accept } });
    showToast(accept ? 'Заявка принята' : 'Заявка отклонена');
    await Promise.all([loadFriends(), loadUsersDirectory()]); render();
  } catch (e) { showToast(e.message); }
}
async function removeFriend(linkId) {
  try { await api('/api/friends/' + linkId, { method: 'DELETE' }); showToast('Готово'); await Promise.all([loadFriends(), loadTrades()]); render(); }
  catch (e) { showToast(e.message); }
}

// ---------------------------------------------------------------- WALLET
// ---------------------------------------------------------------- ADMIN
async function adminReloadAll() {
  try { await Promise.all([loadAdmin(), loadAdminServers(), loadInvites(), loadMyServers(), loadMe(), loadInventory(), loadWallet()]); } catch (e) { /* ignore */ }
  render();
}
async function adminPost(path, body, okMsg) {
  try {
    await api(path, { method: 'POST', body: body || {} });
    showToast(okMsg);
    await adminReloadAll();
  } catch (e) { showToast(e.message); }
}
function adminFindItems() {
  const el = $('admItemSearch');
  const q = (el ? el.value : '').trim().toLowerCase();
  S.adminItemQuery = el ? el.value.trim() : '';
  S.adminItemFound = true;
  if (!q) { S.adminItemResults = []; render(); return; }
  const res = (S.catalog || []).filter(it =>
    (it.name || '').toLowerCase().includes(q) ||
    String(it.defindex) === q ||
    (it.key || '').toLowerCase().includes(q) ||
    (it.key || '').toLowerCase() === 'tf2-' + q
  );
  S.adminItemResults = res.slice(0, 40);
  render();
}
async function adminGiveItem(key) {
  const sel = $('admGiveTarget');
  const target = sel ? sel.value : S.adminGiveTarget;
  if (!target) { showToast('Выбери игрока'); return; }
  const qtyEl = $('admQty');
  const qty = Math.max(1, parseInt((qtyEl && qtyEl.value) || '1', 10) || 1);
  try {
    const r = await api('/api/admin/users/' + target + '/items', { method: 'POST', body: { item_key: key, quantity: qty } });
    showToast('Выдано ' + r.added + ' шт. Всего в инвентаре: ' + r.inv_count);
    await adminReloadAll();
  } catch (e) { showToast(e.message); }
}
async function adminTokens(id, sign) {
  const el = $('admTok' + id);
  const v = Math.abs(parseInt((el && el.value) || '0', 10) || 0);
  if (!v) { showToast('Введи сумму жетонов'); return; }
  const delta = v * sign;
  await adminPost('/api/admin/users/' + id + '/tokens', { delta, reason: sign > 0 ? 'Админ-панель: начисление' : 'Админ-панель: списание' },
    (sign > 0 ? 'Начислено ' : 'Списано ') + v + ' жетонов');
}
async function adminSetTokens(id) {
  const el = $('admTok' + id);
  const v = parseInt((el && el.value) || '', 10);
  if (!Number.isFinite(v) || v < 0) { showToast('Введи новое количество жетонов'); return; }
  await adminPost('/api/admin/users/' + id + '/tokens', { set_tokens: v, reason: 'Админ-панель: установка баланса' }, 'Баланс установлен: ' + v);
}
async function adminGiveAll(id) {
  if (!confirm('Выдать этому игроку все предметы TF2, которых у него ещё нет?')) return;
  await adminPost('/api/admin/users/' + id + '/items/all', {}, 'Все предметы выданы');
}
async function adminClearInv(id) {
  if (!confirm('Полностью очистить инвентарь игрока?')) return;
  await adminPost('/api/admin/users/' + id + '/inventory/clear', {}, 'Инвентарь очищен');
}
async function adminToggleBan(id, ban) {
  let reason = '';
  if (ban) {
    reason = prompt('Причина бана (необязательно):', 'Нарушение правил');
    if (reason === null) return;
  }
  await adminPost('/api/admin/users/' + id + '/ban', { banned: !!ban, reason: reason || '' }, ban ? 'Игрок забанен' : 'Игрок разбанен');
}
async function adminToggleAdmin(id, flag) {
  await adminPost('/api/admin/users/' + id + '/admin', { is_admin: !!flag }, flag ? 'Права администратора выданы' : 'Права администратора сняты');
}
async function adminDeleteUser(id) {
  if (!confirm('Удалить игрока и все его данные без возможности восстановления?')) return;
  try {
    await api('/api/admin/users/' + id, { method: 'DELETE' });
    showToast('Игрок удалён');
    await adminReloadAll();
  } catch (e) { showToast(e.message); }
}
function adminFilterUsers(q) {
  const needle = String(q || '').trim().toLowerCase();
  document.querySelectorAll('.adm-user').forEach(el => {
    el.style.display = (!needle || (el.getAttribute('data-search') || '').includes(needle)) ? '' : 'none';
  });
}
// ---------------------------------------------------------------- ADMIN SERVERS + INVITES
const SRV_MODE_LABEL = { pub: 'Паблик', mvm: 'MvM', comp: '6v6' };
const SRV_STATUS_LABEL = { running: 'работает', starting: 'запускается', stopped: 'остановлен', error: 'ошибка' };
const SRV_INV_LABEL = { pending: 'ждёт ответа', accepted: 'принял', declined: 'отклонил', revoked: 'отозвано' };
function srvPill(s) {
  const cls = s.status === 'running' ? 'online-dot on' : 'online-dot';
  const col = s.status === 'error' ? ' style="color:var(--bad);border-color:#7a463e"' : '';
  return '<span class="pill"' + col + '><span class="' + cls + '"></span>' + esc(SRV_STATUS_LABEL[s.status] || s.status) + '</span>';
}
function srvConnectBox(s) {
  if (!s.online) {
    const what = s.status === 'starting' ? 'Сервер запускается…' : (s.status === 'error' ? 'Сервер не запустился' : 'Сервер остановлен');
    return '<div class="muted small" style="margin-top:6px">' + esc(what) + (s.error ? ': ' + esc(s.error) : '') + '</div>';
  }
  const cmd = s.connect;
  return '<div class="conn-box" style="margin-top:8px"><span>' + esc(cmd) + '</span><button class="btn btn-primary btn-sm" onclick="copyText(\'' + esc(cmd) + '\')">Копировать</button></div>';
}
function srvMetaLine(s) {
  const parts = [SRV_MODE_LABEL[s.mode] || s.mode, s.map || s.configured_map];
  if (s.mode !== 'mvm') parts.push(s.bots ? (s.bots + ' ботов') : 'без ботов');
  parts.push(s.privacy === 'invite' ? 'по приглашениям' : 'публичный');
  if (s.online) parts.push(s.players + '/' + (s.max_online || s.max_players) + ' игроков');
  return parts.join(' · ');
}
function playPrivateServers() {
  const pending = (S.invites && S.invites.pending) || [];
  const mine = S.myServers || [];
  let html = '';
  if (pending.length) {
    html += '<h3 class="section">Приглашения на серверы <span class="count">' + pending.length + '</span></h3><div class="grid cards">';
    pending.forEach(p => {
      html += '<div class="card srv-card hl">' +
        '<div class="row"><span class="pill">приглашение</span>' + srvPill(p) +
        '<span class="tag">' + esc(SRV_MODE_LABEL[p.mode] || p.mode) + '</span><span class="tag">' + esc(p.map) + '</span></div>' +
        '<div class="srv-name">' + esc(p.name) + '</div>' +
        '<div class="muted small">Пригласил: ' + (p.inviter ? esc(p.inviter.display_name) + ' (@' + esc(p.inviter.username) + ')' : 'администратор') + ' · ' + esc(srvMetaLine(p)) + '</div>' +
        '<div class="row" style="margin-top:10px"><button class="btn btn-primary btn-sm" onclick="acceptInvite(' + p.invite_id + ')">Принять</button>' +
        '<button class="btn btn-ghost btn-sm" onclick="declineInvite(' + p.invite_id + ')">Отклонить</button></div></div>';
    });
    html += '</div>';
  }
  if (mine.length) {
    html += '<h3 class="section">Мои серверы <span class="count">' + mine.length + '</span></h3><div class="grid cards">';
    mine.forEach(s => {
      html += '<div class="card srv-card">' +
        '<div class="row">' + srvPill(s) + '<span class="pill">' + (s.privacy === 'invite' ? 'по приглашениям' : 'публичный') + '</span>' +
        '<span class="tag">' + esc(SRV_MODE_LABEL[s.mode] || s.mode) + '</span><span class="tag">' + esc(s.map) + '</span></div>' +
        '<div class="srv-name">' + esc(s.name) + '</div>' +
        '<div class="muted small">' + esc(srvMetaLine(s)) + (s.owner ? ' · владелец: ' + esc(s.owner.display_name) : '') + '</div>' +
        srvConnectBox(s) + '</div>';
    });
    html += '</div>';
  }
  return html;
}
async function acceptInvite(id) {
  try {
    await api('/api/invites/' + id + '/accept', { method: 'POST', body: {} });
    showToast('Приглашение принято');
    await Promise.all([loadInvites(), loadMyServers()]);
    render();
  } catch (e) { showToast(e.message); }
}
async function declineInvite(id) {
  try {
    await api('/api/invites/' + id + '/decline', { method: 'POST', body: {} });
    showToast('Приглашение отклонено');
    await loadInvites();
    render();
  } catch (e) { showToast(e.message); }
}
function srvMapsFor(mode, bots) {
  const O = S.adminSrvOptions || { maps: {}, bot_maps: [] };
  let maps = ((O.maps || {})[mode] || []).slice();
  if (mode !== 'mvm' && Number(bots) > 0) maps = maps.filter(m => (O.bot_maps || []).includes(m));
  return maps;
}
function srvModeConf(mode) {
  return (((S.adminSrvOptions || {}).modes) || []).find(m => m.id === mode) || { id: mode, label: SRV_MODE_LABEL[mode] || mode, default_map: '', default_players: 12, min_players: 1, max_players: 24, bots: true };
}
function srvFormSyncMap() {
  const F = S.srvForm;
  const maps = srvMapsFor(F.mode, F.bots);
  if (!maps.includes(F.map)) {
    const dm = srvModeConf(F.mode).default_map;
    F.map = maps.includes(dm) ? dm : (maps[0] || '');
  }
}
function srvFormChange(k, v) {
  const F = S.srvForm;
  F[k] = v;
  if (k === 'mode') {
    const c = srvModeConf(v);
    F.bots = 0;
    F.max_players = c.default_players;
    const maps = srvMapsFor(v, 0);
    F.map = maps.includes(c.default_map) ? c.default_map : (maps[0] || '');
  }
  if (k === 'bots') {
    F.bots = Math.max(0, Math.min(23, parseInt(v, 10) || 0));
    srvFormSyncMap();
  }
  render();
}
function parseUsernames(text) {
  return String(text || '').split(/[\s,;]+/).map(x => x.trim().replace(/^@/, '')).filter(Boolean);
}
function adminServersSection() {
  const servers = S.adminServers || [];
  const lim = S.adminSrvLimits || { max_total: 3, max_per_owner: 2, active: 0 };
  const F = S.srvForm;
  const conf = srvModeConf(F.mode);
  srvFormSyncMap();
  const maps = srvMapsFor(F.mode, F.bots);
  const mapOpts = maps.length ? maps.map(m => '<option value="' + esc(m) + '"' + (m === F.map ? ' selected' : '') + '>' + esc(m) + '</option>').join('') : '<option value="">нет карт</option>';
  const modes = ((S.adminSrvOptions || {}).modes) || [{ id: 'pub', label: 'Паблик' }, { id: 'mvm', label: 'MvM' }, { id: 'comp', label: '6v6' }];
  const botMaps = (S.adminSrvOptions && S.adminSrvOptions.bot_maps) || [];
  const maxV = (F.max_players === '' || F.max_players == null) ? conf.default_players : F.max_players;
  const botOpts = Array.from({ length: 24 }, (_, i) => '<option value="' + i + '"' + (Number(F.bots) === i ? ' selected' : '') + '>' + (F.mode === 'mvm' ? '—' : (i === 0 ? 'нет' : String(i))) + '</option>').join('');
  let html = '<h3 class="section">Серверы <span class="count">' + (lim.active || 0) + '/' + (lim.max_total || 3) + ' запущено</span></h3>';
  html += '<div class="card" style="margin-bottom:14px">' +
    '<div class="row" style="align-items:flex-end">' +
    '<label style="flex:1;min-width:180px">Название сервера<input id="admSrvName" maxlength="40" placeholder="Например, Turbo MvM" value="' + esc(F.name || '') + '" oninput="S.srvForm.name=this.value"></label>' +
    '<label style="min-width:120px">Режим<select id="admSrvMode" onchange="srvFormChange(\'mode\', this.value)">' + modes.map(m => '<option value="' + esc(m.id) + '"' + (F.mode === m.id ? ' selected' : '') + '>' + esc(m.label) + '</option>').join('') + '</select></label>' +
    '<label style="flex:1;min-width:190px">Карта<select id="admSrvMap" onchange="S.srvForm.map=this.value">' + mapOpts + '</select></label>' +
    '<label style="width:100px">Боты<select id="admSrvBots"' + (F.mode === 'mvm' ? ' disabled' : '') + ' onchange="srvFormChange(\'bots\', this.value)">' + botOpts + '</select></label>' +
    '<label style="width:96px">Игроков<input id="admSrvMax" type="number" min="' + conf.min_players + '" max="' + conf.max_players + '" value="' + esc(String(maxV)) + '" oninput="S.srvForm.max_players=this.value"></label>' +
    '<label style="min-width:200px">Доступ<select id="admSrvPrivacy" onchange="S.srvForm.privacy=this.value"><option value="public"' + (F.privacy === 'public' ? ' selected' : '') + '>Публичный (в списке серверов)</option><option value="invite"' + (F.privacy === 'invite' ? ' selected' : '') + '>Приватный (по приглашениям)</option></select></label>' +
    '</div>' +
    '<div class="row" style="align-items:flex-end;margin-top:10px">' +
    '<label style="flex:1;min-width:220px">Пригласить игроков (логины через запятую, необязательно)<input id="admSrvInvites" placeholder="например, player1, player2" value="' + esc(F.invites || '') + '" oninput="S.srvForm.invites=this.value"></label>' +
    '<button class="btn btn-primary" onclick="adminSrvCreate()">Запустить сервер</button></div>' +
    '<div class="muted small" style="margin-top:8px">Режимы: «Паблик» — обычная игра, «6v6» — соревновательный турнирный режим, «MvM» — кооператив против роботов (до 6 игроков). ' +
    (F.mode === 'mvm' ? 'В MvM боты-роботы уже предусмотрены режимом. ' : (botMaps.length ? 'Боты доступны на картах с навигацией: ' + esc(botMaps.join(', ')) + '. ' : '')) +
    'Приватный сервер не показывается в общем списке — подключиться смогут только приглашённые игроки. Лимит: ' + (lim.max_per_owner || 2) + ' сервера на админа, ' + (lim.max_total || 3) + ' одновременно всего.</div>' +
    '</div>';
  if (!servers.length) {
    html += '<div class="empty-box">Серверов пока нет. Создай первый!</div>';
  } else {
    html += '<div class="grid cards">';
    servers.forEach(s => {
      const inv = s.invites || [];
      html += '<div class="card srv-card">' +
        '<div class="row">' + srvPill(s) + '<span class="pill">' + (s.privacy === 'invite' ? 'по приглашениям' : 'публичный') + '</span>' +
        '<span class="tag">' + esc(SRV_MODE_LABEL[s.mode] || s.mode) + '</span><span class="tag">' + esc(s.map) + '</span></div>' +
        '<div class="srv-name">' + esc(s.name) + '</div>' +
        '<div class="muted small">' + esc(srvMetaLine(s)) + (s.owner ? ' · админ: ' + esc(s.owner.display_name) + ' (@' + esc(s.owner.username) + ')' : '') + '</div>' +
        (s.status === 'error' && s.error ? '<div class="muted small" style="color:var(--bad)">Ошибка: ' + esc(s.error) + '</div>' : '') +
        srvConnectBox(s) +
        '<div class="row" style="margin-top:10px">' +
        ((s.status === 'running' || s.status === 'starting')
          ? '<button class="btn btn-red btn-sm" onclick="adminSrvStop(' + s.id + ')">Остановить</button>'
          : '<button class="btn btn-green btn-sm" onclick="adminSrvStart(' + s.id + ')">Запустить</button>') +
        '<button class="btn btn-ghost btn-sm" onclick="adminSrvPrivacy(' + s.id + ',\'' + (s.privacy === 'invite' ? 'public' : 'invite') + '\')">' + (s.privacy === 'invite' ? 'Сделать публичным' : 'Сделать приватным') + '</button>' +
        '<button class="btn btn-ghost btn-sm" onclick="adminSrvDelete(' + s.id + ')">Удалить</button></div>' +
        '<div class="row" style="margin-top:10px;align-items:flex-end"><input id="admSrvInv' + s.id + '" placeholder="Логины игроков через запятую" style="flex:1;min-width:160px"><button class="btn btn-primary btn-sm" onclick="adminSrvInvite(' + s.id + ')">Пригласить</button></div>' +
        (inv.length
          ? '<div class="row" style="margin-top:8px">' + inv.map(i => '<span class="pill" title="' + esc(i.user.display_name) + '">@' + esc(i.user.username) + ' · ' + esc(SRV_INV_LABEL[i.status] || i.status) + '</span><button class="btn btn-ghost btn-sm" onclick="adminSrvInviteRevoke(' + s.id + ',' + i.id + ')" title="Отозвать приглашение">×</button>').join(' ') + '</div>'
          : '<div class="muted small" style="margin-top:6px">Приглашений пока нет.</div>') +
        '</div>';
    });
    html += '</div>';
  }
  return html;
}
async function adminSrvCreate() {
  const F = S.srvForm;
  const name = String(F.name || '').trim();
  if (name.length < 2) { showToast('Введи название сервера (минимум 2 символа)'); return; }
  const conf = srvModeConf(F.mode);
  const max_players = parseInt(F.max_players, 10) || conf.default_players;
  try {
    const r = await api('/api/admin/servers', { method: 'POST', body: {
      name, mode: F.mode, map: F.map, bots: F.mode === 'mvm' ? 0 : (parseInt(F.bots, 10) || 0),
      max_players, privacy: F.privacy, invite_usernames: parseUsernames(F.invites),
    } });
    showToast('Сервер «' + r.name + '» запускается');
    S.srvForm = { name: '', mode: F.mode, map: '', bots: 0, max_players: '', privacy: 'public', invites: '' };
    await adminReloadAll();
  } catch (e) { showToast(e.message); }
}
async function adminSrvStop(id) {
  try { await api('/api/admin/servers/' + id + '/stop', { method: 'POST', body: {} }); showToast('Сервер остановлен'); await adminReloadAll(); }
  catch (e) { showToast(e.message); }
}
async function adminSrvStart(id) {
  try { const r = await api('/api/admin/servers/' + id + '/start', { method: 'POST', body: {} }); showToast('Сервер запускается: ' + r.connect); await adminReloadAll(); }
  catch (e) { showToast(e.message); }
}
async function adminSrvPrivacy(id, privacy) {
  try { await api('/api/admin/servers/' + id + '/privacy', { method: 'POST', body: { privacy } }); showToast(privacy === 'invite' ? 'Сервер теперь приватный (по приглашениям)' : 'Сервер теперь публичный'); await adminReloadAll(); }
  catch (e) { showToast(e.message); }
}
async function adminSrvDelete(id) {
  if (!confirm('Остановить и удалить сервер?')) return;
  try { await api('/api/admin/servers/' + id, { method: 'DELETE' }); showToast('Сервер удалён'); await adminReloadAll(); }
  catch (e) { showToast(e.message); }
}
async function adminSrvInvite(id) {
  const el = $('admSrvInv' + id);
  const usernames = parseUsernames(el ? el.value : '');
  if (!usernames.length) { showToast('Введи логин игрока'); return; }
  try {
    const r = await api('/api/admin/servers/' + id + '/invites', { method: 'POST', body: { usernames } });
    showToast(r.invite_message || 'Приглашение отправлено');
    await adminReloadAll();
  } catch (e) { showToast(e.message); }
}
async function adminSrvInviteRevoke(id, invId) {
  try { await api('/api/admin/servers/' + id + '/invites/' + invId, { method: 'DELETE' }); showToast('Приглашение отозвано'); await adminReloadAll(); }
  catch (e) { showToast(e.message); }
}

function adminTab() {
  const st = S.adminStats || {};
  const users = S.adminUsers || [];
  const statCard = (label, val) => '<div class="card" style="padding:12px 14px"><div class="muted small">' + esc(label) + '</div><div style="font-size:20px;font-weight:600">' + esc(String(val == null ? 0 : val)) + '</div></div>';
  let html = '<h2 class="page-title">Админ-панель <small>управление игроками, жетонами и предметами</small></h2>';
  html += '<div class="grid cards" style="grid-template-columns:repeat(auto-fill,minmax(150px,1fr));margin-bottom:8px">' +
    statCard('Игроков', st.users) + statCard('Онлайн', st.online) + statCard('Забанено', st.banned) +
    statCard('Предметов в каталоге', st.items) + statCard('Всего в инвентарях', st.inventories) +
    statCard('Жетонов у игроков', st.tokens_total) + statCard('Дропов', st.drops) + statCard('Обменов', st.trades) +
    '</div>';
  html += adminServersSection();
  // give item block
  html += '<h3 class="section">Выдать предмет</h3><div class="card">' +
    '<div class="row" style="margin-bottom:8px">' +
    '<label class="muted small">Кому:</label><select id="admGiveTarget" onchange="S.adminGiveTarget=this.value">' +
    users.map(u => '<option value="' + u.id + '"' + (String(S.adminGiveTarget) === String(u.id) ? ' selected' : '') + '>' + esc(u.display_name) + ' (@' + esc(u.username) + ', id ' + u.id + ')</option>').join('') +
    '</select>' +
    '<input id="admQty" type="number" min="1" max="1000" value="1" style="width:88px" title="Количество">' +
    '<input id="admItemSearch" type="text" placeholder="Название предмета или defindex" value="' + esc(S.adminItemQuery || '') + '" style="flex:1;min-width:180px" onkeydown="if(event.key===\'Enter\')adminFindItems()">' +
    '<button class="btn btn-primary" onclick="adminFindItems()">Найти</button></div>';
  if (S.adminItemResults && S.adminItemResults.length) {
    html += '<div class="list" style="max-height:340px;overflow:auto">' + S.adminItemResults.map(it =>
      '<div class="list-row">' + miniImg(it) + '<span class="kind-' + esc(it.rarity) + '">' + esc(it.name) + '</span>' +
      '<span class="muted small">' + esc(KIND[it.kind] || it.kind) + ' · defindex ' + esc(it.defindex) + '</span>' +
      '<button class="btn btn-primary btn-sm" style="margin-left:auto" onclick="adminGiveItem(\'' + esc(it.key) + '\')">Выдать</button></div>').join('') + '</div>';
  } else if (S.adminItemFound) {
    html += '<div class="muted small">Ничего не найдено.</div>';
  } else {
    html += '<div class="muted small">Введи название предмета (например, «насмешка» или «Huntsman») и нажми «Найти». Количество задаётся слева от поиска.</div>';
  }
  html += '</div>';
  // users
  html += '<h3 class="section">Игроки <span class="count">' + users.length + '</span></h3>' +
    '<div class="row" style="margin-bottom:10px"><input id="admUserSearch" type="text" placeholder="Фильтр по логину или нику" oninput="adminFilterUsers(this.value)" style="max-width:320px"></div>' +
    '<div class="grid cards">';
  users.forEach(u => {
    const self = S.me && u.id === S.me.id;
    html += '<div class="card adm-user" data-search="' + esc(((u.username || '') + ' ' + (u.display_name || '')).toLowerCase()) + '">' +
      '<div class="row">' + userAvaHtml(u) + '<div class="grow"><span class="user-link" onclick="openUserProfile(' + u.id + ')" title="Открыть профиль"><b>' + esc(u.display_name) + '</b></span> <span class="muted small">@' + esc(u.username) + ' · id ' + u.id + '</span></div>' +
      '<span class="online-dot ' + (u.online ? 'on' : '') + '" title="' + (u.online ? 'онлайн' : 'офлайн') + '"></span>' +
      (u.is_admin ? '<span class="pill">админ</span>' : '') +
      (u.banned ? '<span class="pill" style="color:var(--bad);border-color:#7a463e">забанен</span>' : '') + '</div>' +
      '<div class="row" style="margin-top:4px"><span class="pill">' + u.tokens + ' ' + COIN + '</span>' +
      '<span class="pill">предметов: ' + (u.inv_count || 0) + '</span><span class="pill">дропов: ' + (u.drops_count || 0) + '</span>' +
      '<span class="muted small">создан ' + fmtDate(u.created_at) + '</span></div>' +
      (u.banned && u.ban_reason ? '<div class="muted small" style="color:var(--bad)">Причина бана: ' + esc(u.ban_reason) + '</div>' : '') +
      '<div class="row" style="margin-top:8px"><input id="admTok' + u.id + '" type="number" min="0" placeholder="жетоны" style="width:120px">' +
      '<button class="btn btn-green btn-sm" onclick="adminTokens(' + u.id + ',1)">Начислить</button>' +
      '<button class="btn btn-ghost btn-sm" onclick="adminTokens(' + u.id + ',-1)">Списать</button>' +
      '<button class="btn btn-ghost btn-sm" onclick="adminSetTokens(' + u.id + ')">Установить</button></div>' +
      '<div class="row" style="margin-top:6px">' +
      '<button class="btn btn-ghost btn-sm" onclick="adminGiveAll(' + u.id + ')">Выдать все предметы</button>' +
      '<button class="btn btn-ghost btn-sm" onclick="adminClearInv(' + u.id + ')">Очистить инвентарь</button>' +
      (self ? '' : '<button class="btn btn-ghost btn-sm" onclick="adminToggleBan(' + u.id + ',' + (u.banned ? 'false' : 'true') + ')">' + (u.banned ? 'Разбанить' : 'Забанить') + '</button>') +
      (self ? '' : '<button class="btn btn-ghost btn-sm" onclick="adminToggleAdmin(' + u.id + ',' + (u.is_admin ? 'false' : 'true') + ')">' + (u.is_admin ? 'Снять админа' : 'Сделать админом') + '</button>') +
      (self || u.is_admin ? '' : '<button class="btn btn-red btn-sm" onclick="adminDeleteUser(' + u.id + ')">Удалить</button>') +
      '</div></div>';
  });
  html += '</div>';
  return html;
}

function walletTab() {
  const W = S.wallet || { tokens: S.me.tokens, ledger: [] };
  const ST = S.stats || { stats: {}, achievements: [], leaderboard: [] };
  const st = ST.stats || {};
  const unlocked = (ST.achievements || []).filter(a => a.unlocked).length;
  let html = '<h2 class="page-title">Профиль <small>редактирование, жетоны, статистика, достижения и таблица лидеров</small></h2>';
  const me = S.me || {};
  const huev = Math.round(Number(me.avatar_hue) || 0);
  html += '<div class="card" style="margin-bottom:16px">' +
    '<div class="row" style="gap:16px;align-items:flex-start">' +
    '<div id="profAvatarBig" class="avatar big' + (avatarUrl(me) ? ' has-img' : '') + '" style="width:76px;height:76px;font-size:28px;border-radius:16px;' + (avatarUrl(me) ? '' : 'background:' + hue(huev)) + '">' + avatarInner(me) + '</div>' +
    '<div class="grow" style="min-width:260px">' +
    '<div class="row" style="align-items:flex-end">' +
    '<label style="flex:1;min-width:150px">Ник в игре (1–24 символа)<input id="profDisplay" maxlength="24" value="' + esc(me.display_name || '') + '" oninput="S.profDirty=true;profHuePreview()"></label>' +
    '<label style="flex:1;min-width:150px">Логин для входа (3–20, латиница/цифры/_)<input id="profUsername" maxlength="20" value="' + esc(me.username || '') + '" oninput="S.profDirty=true"></label>' +
    '</div>' +
    '<label style="margin-top:10px">О себе (до 300 символов)<textarea id="profBio" maxlength="300" rows="2" placeholder="Расскажи о себе — видно в твоём профиле и при просмотре другими игроками" style="resize:vertical;min-height:52px" oninput="S.profDirty=true">' + esc(me.bio || '') + '</textarea></label>' +
    '<div class="row" style="margin-top:10px;align-items:center">' +
    '<span class="muted small">Цвет аватарки</span>' +
    '<input id="profHue" type="range" min="0" max="359" value="' + huev + '" style="flex:1;min-width:160px;max-width:280px;padding:0;accent-color:var(--accent)" oninput="S.profDirty=true;profHuePreview()">' +
    '<span id="profHueVal" class="pill">' + huev + '°</span></div>' +
    '<div class="row" style="margin-top:10px">' +
    '<input id="profAvatarFile" type="file" accept="image/png,image/jpeg,image/webp" class="hidden" onchange="uploadProfileAvatar(this)">' +
    '<button class="btn btn-ghost btn-sm" type="button" onclick="profPickAvatar()">Загрузить аватарку</button>' +
    (me.avatar_updated ? '<button class="btn btn-ghost btn-sm" type="button" onclick="resetProfileAvatar()">Сбросить аватарку</button>' : '') +
    '<button class="btn btn-primary btn-sm" type="button" onclick="saveProfile()">Сохранить профиль</button>' +
    '<span class="muted small">PNG / JPG / WebP до 12 МБ — видна на сайте, в лаунчере и в игре</span>' +
    '</div></div></div>' +
    '<div class="row" style="margin-top:14px;align-items:flex-end;gap:8px">' +
    '<label style="min-width:150px;flex:1;max-width:220px">Текущий пароль<input id="profCurPw" type="password" autocomplete="current-password"></label>' +
    '<label style="min-width:150px;flex:1;max-width:220px">Новый пароль<input id="profNewPw" type="password" autocomplete="new-password"></label>' +
    '<label style="min-width:150px;flex:1;max-width:220px">Повторите новый<input id="profNewPw2" type="password" autocomplete="new-password"></label>' +
    '<button class="btn btn-sm" type="button" onclick="changePassword()">Сменить пароль</button>' +
    '</div></div>';
  html += '<div class="card drop-hero"><div><div class="muted small">Баланс</div><div class="drop-timer">' + W.tokens + ' ' + COIN + '</div></div>' +
    '<div class="grow" style="min-width:260px"><div class="row"><span class="pill">Уровень ' + (st.level || 1) + '</span>' +
    '<span class="pill">Игровое время: ' + fmtPlayTime(st.play_seconds || 0) + '</span>' +
    '<span class="pill">Предметов: ' + (st.items || 0) + '</span>' +
    '<span class="pill">Достижения: ' + unlocked + '/' + (ST.achievements || []).length + '</span></div>' +
    '<div class="muted small" style="margin-top:8px">Обменов: ' + (st.trades || 0) + ' · продаж: ' + (st.sales || 0) + ' · контрактов получено: ' + (st.contracts_claimed || 0) + ' · дропов: ' + (st.drops || 0) + '</div></div></div>';

  html += twofaCardHtml();
  html += '<h3 class="section">Достижения <span class="count">' + unlocked + '</span></h3><div class="grid cards" style="margin-bottom:16px">';
  (ST.achievements || []).forEach(a => {
    const pct = a.target > 0 ? Math.min(100, Math.round(100 * (a.current || 0) / a.target)) : 0;
    html += '<div class="card" style="' + (a.unlocked ? 'border-color:rgba(112,176,74,.55)' : '') + '">' +
      '<div class="row" style="justify-content:space-between"><b>' + esc(a.title) + '</b>' +
      '<span class="pill">' + (a.unlocked ? 'получено' : '+' + a.reward_tokens + ' ж.') + '</span></div>' +
      '<div class="muted small" style="margin:4px 0 8px">' + esc(a.descr) + '</div>' +
      '<div style="height:8px;background:#2a231d;border-radius:6px;overflow:hidden"><div style="height:100%;width:' + (a.unlocked ? 100 : pct) + '%;background:' + (a.unlocked ? 'var(--ok)' : 'var(--accent)') + '"></div></div>' +
      (a.unlocked ? '' : '<div class="muted small" style="margin-top:6px">' + (a.metric === 'play_seconds' ? fmtPlayTime(a.current) + ' / ' + fmtPlayTime(a.target) : Math.round(a.current) + ' / ' + Math.round(a.target)) + '</div>') +
      '</div>';
  });
  if (!(ST.achievements || []).length) html += '<div class="empty-box">Достижения загружаются…</div>';
  html += '</div>';

  html += '<h3 class="section">Таблица лидеров <span class="count">' + (ST.leaderboard || []).length + '</span></h3><div class="card"><div class="list">';
  if ((ST.leaderboard || []).length) {
    ST.leaderboard.forEach(r => {
      html += '<div class="list-row" style="' + (r.is_me ? 'background:rgba(207,106,50,.12);border-radius:8px;padding-left:8px;padding-right:8px' : '') + '">' +
        '<b style="min-width:38px;color:' + (r.rank <= 3 ? 'var(--accent)' : 'var(--muted)') + '">#' + r.rank + '</b>' +
        userAvaHtml(r.user) +
        '<span>' + userNameHtml(r.user) + '</span>' +
        '<span class="pill">' + r.score + ' очков</span>' +
        '<span class="muted small grow" style="text-align:right">' + r.items_count + ' предм. · ' + fmtPlayTime(r.play_seconds) + ' · ' + r.trades_count + ' обм.</span></div>';
    });
  } else html += '<div class="empty-box">Пока пусто.</div>';
  html += '</div></div>';

  html += '<h3 class="section">Операции</h3><div class="card"><div class="list">';
  if ((W.ledger || []).length) {
    W.ledger.forEach(op => {
      const pos = op.delta > 0;
      html += '<div class="list-row"><span style="font-weight:700;color:' + (pos ? 'var(--ok)' : 'var(--bad)') + ';min-width:64px">' + (pos ? '+' : '') + op.delta + ' ж.</span>' +
        '<span class="grow">' + esc(op.reason) + '</span><span class="time">' + fmtDate(op.created_at) + '</span></div>';
    });
  } else html += '<div class="empty-box">Операций пока нет.</div>';
  html += '</div></div>';
  return html;
}

// ---------------------------------------------------------------- contracts / craft / profile
async function claimContract(id) {
  try {
    const r = await api('/api/contracts/' + id + '/claim', { method: 'POST', body: {} });
    S.contracts = { contracts: r.contracts };
    if (S.me) S.me.tokens = r.tokens;
    const extra = (r.rewards && r.rewards.length) ? ' + ' + r.rewards.map(x => x.name).join(', ') : '';
    showToast('Награда: ' + (r.reward_tokens ? r.reward_tokens + ' жетонов' : '') + extra);
    await Promise.all([loadMe(), loadInventory(), loadDrops(), loadWallet(), loadContracts(), loadStats()]);
    render();
  } catch (e) { showToast(e.message); }
}

async function dismantleItem(id) {
  try {
    const r = await api('/api/inventory/' + id + '/dismantle', { method: 'POST', body: {} });
    showToast('Разобрано: ' + r.item_name + ' → +' + r.tokens_gained + ' жетонов');
    await Promise.all([loadInventory(), loadMe(), loadWallet(), loadStats()]);
    render();
  } catch (e) { showToast(e.message); }
}

function craftFiltered() {
  const q = (S.craftSearch || '').trim().toLowerCase();
  return (S.inventory || []).filter(i => !i.locked && (!q || (i.name || '').toLowerCase().includes(q)));
}
function openCraftModal() {
  S.craftOpen = true; S.craftSel = []; S.craftSearch = '';
  renderCraftModal();
}
function closeCraftModal() {
  S.craftOpen = false; S.craftSel = [];
  $('modalRoot').innerHTML = '';
}
function craftApplySearch() {
  const el = $('craftSearch');
  S.craftSearch = el ? el.value.trim() : '';
  renderCraftModal();
}
function toggleCraftPick(id) {
  if (S.craftSel.includes(id)) S.craftSel = S.craftSel.filter(x => x !== id);
  else if (S.craftSel.length < 3) S.craftSel.push(id);
  else { showToast('Можно выбрать только 3 предмета'); return; }
  renderCraftModal();
}
function renderCraftModal() {
  if (!S.craftOpen) return;
  const selItems = S.craftSel.map(id => (S.inventory || []).find(x => x.id === id)).filter(Boolean);
  const list = craftFiltered().slice(0, 250);
  let html = '<div class="modal-back" onclick="if(event.target===this)closeCraftModal()"><div class="modal" style="max-width:720px">' +
    '<div class="row" style="justify-content:space-between"><h3 style="margin:0">Крафт: 3 предмета → 1</h3>' +
    '<button class="btn btn-ghost btn-sm" onclick="closeCraftModal()">Закрыть</button></div>' +
    '<div class="muted small" style="margin:6px 0 10px">Выбери 3 свободных предмета. Результат — случайный предмет следующего уровня редкости.</div>' +
    '<div class="row" style="margin-bottom:8px"><input id="craftSearch" placeholder="Поиск по названию" value="' + esc(S.craftSearch || '') + '" style="flex:1;min-width:160px" onkeydown="if(event.key===\'Enter\')craftApplySearch()">' +
    '<button class="btn btn-sm" onclick="craftApplySearch()">Найти</button><span class="pill">Выбрано: ' + S.craftSel.length + '/3</span></div>' +
    '<div class="row" style="margin-bottom:8px">' +
    (selItems.length ? selItems.map(it => '<button class="btn btn-sm" onclick="toggleCraftPick(' + it.id + ')">' + esc(it.name) + ' ×</button>').join('') : '<span class="muted small">Ничего не выбрано</span>') +
    '</div><div style="max-height:340px;overflow:auto;border:1px solid var(--line);border-radius:8px;padding:6px">';
  if (!list.length) html += '<div class="empty-box">Ничего не найдено.</div>';
  list.forEach(it => {
    const sel = S.craftSel.includes(it.id);
    html += '<div class="list-row" style="cursor:pointer;border-radius:6px;padding:6px 8px;background:' + (sel ? 'rgba(207,106,50,.22)' : 'transparent') + '" onclick="toggleCraftPick(' + it.id + ')">' +
      miniImg(it) + '<span><b>' + esc(it.name) + '</b> <span class="muted small">' + esc(KIND[it.kind] || it.kind) + ' · ' + esc(RARITY[it.rarity] || it.rarity) + '</span></span>' +
      '<span class="time">' + (sel ? 'выбран' : '') + '</span></div>';
  });
  html += '</div><div class="row" style="margin-top:12px;justify-content:flex-end">' +
    '<button class="btn btn-primary" ' + (S.craftSel.length === 3 ? '' : 'disabled') + ' onclick="submitCraft()">Перековать 3 → 1</button></div></div></div>';
  $('modalRoot').innerHTML = html;
}
async function submitCraft() {
  try {
    const r = await api('/api/craft', { method: 'POST', body: { inv_ids: S.craftSel } });
    showToast('Скрафчено: ' + r.crafted.name + ' (' + (RARITY[r.rarity] || r.rarity) + ')');
    closeCraftModal();
    await Promise.all([loadInventory(), loadMe(), loadWallet(), loadStats()]);
    render();
  } catch (e) { showToast(e.message); }
}

// ---------------------------------------------------------------- profile editing
function profHuePreview() {
  const hv = $('profHue'); const val = hv ? parseInt(hv.value, 10) || 0 : 0;
  const lbl = $('profHueVal'); if (lbl) lbl.textContent = val + '°';
  const pv = $('profAvatarBig'); if (!pv) return;
  if (!pv.querySelector('img')) {
    pv.style.background = hue(val);
    const dn = $('profDisplay');
    pv.textContent = ((dn && dn.value.trim()) || (S.me && (S.me.display_name || S.me.username)) || '?').charAt(0).toUpperCase();
  }
}
async function saveProfile() {
  const display_name = ($('profDisplay') ? $('profDisplay').value : '').trim();
  const username = ($('profUsername') ? $('profUsername').value : '').trim();
  const avatar_hue = parseInt($('profHue') ? $('profHue').value : (S.me.avatar_hue || 0), 10) || 0;
  const bio = $('profBio') ? $('profBio').value : (S.me.bio || '');
  try {
    const me = await api('/api/me/profile', { method: 'POST', body: { display_name, username, avatar_hue, bio } });
    S.me = me; S.profDirty = false;
    showToast('Профиль сохранён');
    render();
    loadStats().catch(() => {});
    loadUsersDirectory().catch(() => {});
    loadFriends().catch(() => {});
  } catch (e) { showToast(e.message); }
}
function profPickAvatar() {
  const el = $('profAvatarFile');
  if (el) el.click();
}
async function uploadProfileAvatar(input) {
  const f = input.files && input.files[0];
  if (!f) return;
  if (f.size > 12 * 1024 * 1024) { showToast('Файл слишком большой (максимум 12 МБ)'); input.value = ''; return; }
  try {
    const res = await fetch('/api/me/avatar', {
      method: 'POST',
      headers: { 'Authorization': 'Bearer ' + S.token, 'Content-Type': f.type || 'application/octet-stream' },
      body: f,
    });
    const data = await res.json().catch(() => null);
    if (res.status === 401) { S.token = null; localStorage.removeItem('mcl_token'); showLogin(); throw new Error('Требуется вход'); }
    if (!res.ok) throw new Error((data && data.detail) || ('Ошибка ' + res.status));
    S.me = data; S.profDirty = false;
    showToast('Аватарка обновлена');
    render();
    loadStats().catch(() => {});
    loadUsersDirectory().catch(() => {});
    loadFriends().catch(() => {});
    loadTrades().catch(() => {});
  } catch (e) { showToast(e.message); }
  input.value = '';
}
async function resetProfileAvatar() {
  try {
    S.me = await api('/api/me/avatar', { method: 'DELETE' });
    S.profDirty = false;
    showToast('Аватарка сброшена');
    render();
    loadStats().catch(() => {});
    loadUsersDirectory().catch(() => {});
    loadFriends().catch(() => {});
    loadTrades().catch(() => {});
  } catch (e) { showToast(e.message); }
}
async function changePassword() {
  const cur = $('profCurPw') ? $('profCurPw').value : '';
  const n1 = $('profNewPw') ? $('profNewPw').value : '';
  const n2 = $('profNewPw2') ? $('profNewPw2').value : '';
  if (!cur) { showToast('Введи текущий пароль'); return; }
  if (n1.length < 4) { showToast('Новый пароль минимум 4 символа'); return; }
  if (n1 !== n2) { showToast('Новые пароли не совпадают'); return; }
  try {
    await api('/api/me/password', { method: 'POST', body: { current_password: cur, new_password: n1 } });
    if ($('profCurPw')) $('profCurPw').value = '';
    if ($('profNewPw')) $('profNewPw').value = '';
    if ($('profNewPw2')) $('profNewPw2').value = '';
    showToast('Пароль изменён');
  } catch (e) { showToast(e.message); }
}

// ---------------------------------------------------------------- client download / android
function setClientOS(os) {
  S.clientOS = os === 'linux' ? 'linux' : 'windows';
  localStorage.setItem('mcl_client_os', S.clientOS);
  const linux = S.clientOS === 'linux';
  document.querySelectorAll('.js-dl-link').forEach(a => {
    a.href = linux ? '/files/mannco/launcher/MannCoLegacy-linux-x86_64.tar.gz' : '/files/mannco/launcher/MannCoLegacy.exe?v=20261255';
    a.textContent = linux ? 'Скачать лаунчер для Linux (x86_64)' : 'Скачать лаунчер для Windows';
  });
  document.querySelectorAll('.js-dl-hint').forEach(el => {
    el.innerHTML = linux
      ? 'Linux: <code>tar xzf MannCoLegacy-linux-x86_64.tar.gz</code>, затем <code>cd MannCoLegacy && ./install.sh</code>. Нативный клиент <b>hl2_linux</b> + Goldberg, без Wine.'
      : 'Windows: лаунчер сам скачает игру и настроит <b>hl2.exe</b> + Goldberg.';
  });
  document.querySelectorAll('.js-dl-win').forEach(b => b.classList.toggle('btn-primary', !linux));
  document.querySelectorAll('.js-dl-linux').forEach(b => b.classList.toggle('btn-primary', linux));
}
function androidTab() {
  const apk = '/files/mannco/android/MannCoLegacy.apk?v=20261255';
  const feats = [
    ['🎮', 'Играть', 'Публичные серверы, приватные серверы админов, приглашения (принять / отклонить) и команда connect в один тап'],
    ['🎒', 'Предметы', 'Инвентарь с поиском и сортировкой, магазин, дропы с таймером и маркет (покупка, продажа, снятие лотов)'],
    ['👥', 'Люди', 'Друзья и заявки, обмены, личные чаты (ЛС) и форум, автообновление приложения, профили с био, статой и инвентарём'],
    ['🖼️', 'Профиль', 'Ник, логин, био, цвет и загрузка аватарки, смена пароля, достижения, таблица лидеров и история жетонов'],
    ['🛠️', 'Админка', 'Запуск и остановка серверов, режим / карта / боты / приватность, приглашения по логинам, управление игроками'],
  ];
  let html = '<h2 class="page-title">Android <small>нативный клиент лаунчера MannCo Legacy</small></h2>';
  html += '<div class="card" style="padding:22px 18px;margin-bottom:14px">' +
    '<div class="row" style="align-items:flex-start;gap:16px">' +
    '<div class="grow" style="min-width:220px">' +
    '<div style="font-size:20px;font-weight:600">MannCo Legacy для Android</div>' +
    '<div class="row" style="margin:8px 0"><span class="pill">v1.2.0</span><span class="pill">Android 7.0+</span><span class="pill">ARM64 / x86_64</span><span class="pill">нативный Kotlin</span></div>' +
    '<div class="muted small" style="margin-bottom:12px">Полноценный мобильный клиент: тёмная тема, нижняя навигация и большие кнопки — интерфейс оптимизирован под телефоны. Та же учётная запись, что на сайте и в лаунчере.</div>' +
    '<a class="btn btn-primary" href="' + apk + '" download style="display:inline-flex">⬇ Скачать APK для Android</a>' +
    '<div class="muted small" style="margin-top:8px">Скачай файл на телефон и установи (разреши установку из неизвестных источников). Сама TF2 2015 остаётся на ПК — приложение является нативным клиентом лаунчера и серверов.</div>' +
    '</div></div></div>';
  html += '<h3 class="section">Что умеет приложение</h3><div class="grid cards">';
  feats.forEach(f => {
    html += '<div class="card"><div class="row"><span style="font-size:24px">' + f[0] + '</span><b>' + esc(f[1]) + '</b></div>' +
      '<div class="muted small" style="margin-top:6px">' + esc(f[2]) + '</div></div>';
  });
  html += '</div>';
  html += '<h3 class="section">Установка</h3><div class="card"><ol class="steps" style="margin:0">' +
    '<li>Нажми «Скачать APK для Android» на телефоне (или скачай на ПК и перекинь на телефон).</li>' +
    '<li>Открой скачанный <code>MannCoLegacy.apk</code> и разреши установку из неизвестных источников.</li>' +
    '<li>Войди тем же логином и паролем, что на сайте. Серверы, инвентарь, приглашения и админка уже будут внутри.</li></ol></div>';
  return html;
}


// ---------------------------------------------------------------- FORUM
async function openForumThread(id) {
  S.forumOpenId = id;
  S.forum.thread = null;
  render();
  await loadForumThread(id);
}
function closeForumThread() { S.forumOpenId = null; S.forum.thread = null; render(); }
async function createForumThread() {
  const title = ($('forumTitle') && $('forumTitle').value || '').trim();
  const body = ($('forumBody') && $('forumBody').value || '').trim();
  if (title.length < 3) { showToast('Заголовок темы: минимум 3 символа'); return; }
  if (!body) { showToast('Напиши текст темы'); return; }
  try {
    const r = await api('/api/forum/threads', { method: 'POST', body: { title, body } });
    showToast('Тема создана');
    await loadForum();
    S.forumOpenId = r.id;
    S.forum.thread = r;
    await loadForumThread(r.id);
  } catch (e) { showToast(e.message); }
}
async function sendForumReply() {
  const id = S.forumOpenId;
  const body = ($('forumReply') && $('forumReply').value || '').trim();
  if (!body) { showToast('Напиши текст ответа'); return; }
  if (!id) return;
  try {
    await api('/api/forum/threads/' + id + '/replies', { method: 'POST', body: { body } });
    await loadForumThread(id, true);
    await loadForum();
    render();
  } catch (e) { showToast(e.message); }
}
async function deleteForumThread(id) {
  if (!confirm('Удалить тему вместе с ответами?')) return;
  try {
    await api('/api/forum/threads/' + id, { method: 'DELETE' });
    showToast('Тема удалена');
    S.forumOpenId = null; S.forum.thread = null;
    await loadForum();
    render();
  } catch (e) { showToast(e.message); }
}
async function deleteForumReply(id) {
  if (!confirm('Удалить ответ?')) return;
  const tid = S.forumOpenId;
  try {
    await api('/api/forum/replies/' + id, { method: 'DELETE' });
    showToast('Ответ удалён');
    if (tid) await loadForumThread(tid, true);
    await loadForum();
    render();
  } catch (e) { showToast(e.message); }
}
function forumTab() {
  if (S.forumOpenId) {
    const t = S.forum.thread;
    const id = S.forumOpenId;
    let html = '<h2 class="page-title">Форум <small>тема</small></h2>' +
      '<div class="row" style="margin-bottom:12px"><button class="btn btn-ghost btn-sm" onclick="closeForumThread()">← К списку тем</button></div>';
    if (!t || String(t.id) !== String(id)) {
      return html + '<div class="empty-box">Загрузка темы…</div>';
    }
    html += '<div class="card" style="margin-bottom:12px">' +
      '<div class="row" style="justify-content:space-between;align-items:flex-start"><div style="font-size:18px;font-weight:600">' + esc(t.title) + '</div>' +
      (t.can_delete ? '<button class="btn btn-red btn-sm" onclick="deleteForumThread(' + t.id + ')">Удалить</button>' : '') + '</div>' +
      '<div class="row" style="margin:8px 0;gap:6px">' + (t.author ? userAvaHtml(t.author) + '<span>' + userNameHtml(t.author) + '</span>' : '') +
      '<span class="muted small">создано ' + fmtDate(t.created_at) + '</span></div>' +
      '<div style="white-space:pre-wrap;word-break:break-word;line-height:1.55">' + esc(t.body) + '</div></div>';
    const replies = t.replies || [];
    html += '<h3 class="section">Ответы <span class="count">' + replies.length + '</span></h3>';
    if (!replies.length) html += '<div class="empty-box">Ответов пока нет — будь первым!</div>';
    else {
      html += '<div class="list" style="margin-bottom:12px">';
      replies.forEach(r => {
        html += '<div class="card" style="padding:12px 14px">' +
          '<div class="row" style="justify-content:space-between;align-items:center;margin-bottom:6px">' +
          '<div class="row" style="gap:6px">' + (r.author ? userAvaHtml(r.author) + '<span>' + userNameHtml(r.author) + '</span>' : '') + '<span class="muted small">' + fmtDate(r.created_at) + '</span></div>' +
          (r.can_delete ? '<button class="btn btn-ghost btn-sm" onclick="deleteForumReply(' + r.id + ')">Удалить</button>' : '') + '</div>' +
          '<div style="white-space:pre-wrap;word-break:break-word;line-height:1.5">' + esc(r.body) + '</div></div>';
      });
      html += '</div>';
    }
    html += '<div class="card"><label>Ответить в теме<textarea id="forumReply" rows="3" maxlength="5000" placeholder="Текст ответа…" style="resize:vertical"></textarea></label>' +
      '<div class="row" style="margin-top:8px"><button class="btn btn-primary btn-sm" onclick="sendForumReply()">Ответить</button></div></div>';
    return html;
  }
  const list = (S.forum.list && S.forum.list.threads) || [];
  let html = '<h2 class="page-title">Форум <small>обсуждения, гайды и вопросы по MannCo Legacy</small></h2>';
  html += '<div class="card" style="margin-bottom:14px"><h3 class="section" style="margin-top:0">Новая тема</h3>' +
    '<div class="row" style="align-items:stretch"><input id="forumTitle" maxlength="120" placeholder="Заголовок темы" style="flex:1;min-width:200px"></div>' +
    '<textarea id="forumBody" rows="3" maxlength="5000" placeholder="О чём хочешь рассказать или спросить?" style="margin-top:8px;resize:vertical"></textarea>' +
    '<div class="row" style="margin-top:8px"><button class="btn btn-primary btn-sm" onclick="createForumThread()">Создать тему</button></div></div>';
  html += '<h3 class="section">Темы <span class="count">' + ((S.forum.list && S.forum.list.total) || list.length) + '</span></h3>';
  if (!list.length) {
    html += '<div class="empty-box">Тем пока нет. Создай первую!</div>';
  } else {
    html += '<div class="grid cards">';
    list.forEach(t => {
      const preview = String(t.body || '').replace(/\s+/g, ' ').slice(0, 140);
      html += '<div class="card" style="cursor:pointer" onclick="openForumThread(' + t.id + ')">' +
        '<div class="row" style="justify-content:space-between"><b style="font-size:13.5px">' + esc(t.title) + '</b>' +
        '<span class="pill">' + (t.replies_count || 0) + ' отв.</span></div>' +
        '<div class="muted small" style="margin:6px 0">' + esc(preview) + (String(t.body || '').length > 140 ? '…' : '') + '</div>' +
        '<div class="row" style="gap:6px">' + (t.author ? userAvaHtml(t.author) + '<span class="small">' + esc(t.author.display_name) + '</span>' : '') +
        '<span class="muted small">' + ago(t.updated_at || t.created_at) + '</span></div></div>';
    });
    html += '</div>';
  }
  return html;
}

// ---------------------------------------------------------------- CHATS (ЛС)
async function openChat(userId, userObj) {
  S.chats.withUser = Number(userId);
  S.chats.other = userObj || null;
  S.chats.messages = [];
  render();
  await loadChatThread(Number(userId));
  await loadChats();
  renderNav();
}
function closeChat() { S.chats.withUser = null; S.chats.other = null; S.chats.messages = []; loadChats().then(() => render()); render(); }
async function openChatByUsername() {
  const q = ($('chatNewUser') && $('chatNewUser').value || '').trim();
  if (!q) { showToast('Введи логин игрока'); return; }
  try {
    const list = await api('/api/users/search?q=' + encodeURIComponent(q));
    const exact = (list || []).find(u => (u.username || '').toLowerCase() === q.toLowerCase()) || (list || [])[0];
    if (!exact) { showToast('Игрок не найден'); return; }
    openChat(exact.id, exact);
  } catch (e) { showToast(e.message); }
}
async function sendChat() {
  const el = $('chatInput');
  const body = (el && el.value || '').trim();
  const uid = S.chats.withUser;
  if (!uid) return;
  if (!body) return;
  try {
    const m = await api('/api/chats/' + uid + '/messages', { method: 'POST', body: { body } });
    S.chats.messages.push(m);
    el.value = '';
    await loadChats();
    render();
    const inp = $('chatInput'); if (inp) inp.focus();
  } catch (e) { showToast(e.message); }
}
function chatsTab() {
  if (S.chats.withUser) {
    const uid = S.chats.withUser;
    const other = S.chats.other;
    let html = '<h2 class="page-title">Чаты <small>личные сообщения</small></h2>' +
      '<div class="row" style="margin-bottom:10px"><button class="btn btn-ghost btn-sm" onclick="closeChat()">← Все чаты</button>' +
      (other ? '<span class="row" style="gap:6px;cursor:pointer" onclick="openUserProfile(' + other.id + ')">' + avatarHtml(other) + '<b>' + esc(other.display_name) + '</b> <span class="muted small">@' + esc(other.username) + '</span></span>' : '') +
      '</div>';
    html += '<div class="card" style="padding:10px 12px">' +
      '<div id="chatScroll" style="max-height:56vh;overflow-y:auto;display:flex;flex-direction:column;gap:6px;padding:4px 2px">';
    const msgs = S.chats.messages || [];
    if (!msgs.length) html += '<div class="empty-box">Сообщений пока нет — напиши первым!</div>';
    msgs.forEach(m => {
      const mine = m.from_me;
      html += '<div class="chat-row ' + (mine ? 'mine' : 'theirs') + '"><div class="chat-bubble ' + (mine ? 'mine' : 'theirs') + '">' + esc(m.body) + '</div>' +
        '<div class="chat-time">' + fmtDate(m.created_at) + (mine && m.read ? ' · прочитано' : '') + '</div></div>';
    });
    html += '</div>' +
      '<div class="row" style="margin-top:8px;align-items:stretch"><input id="chatInput" maxlength="2000" placeholder="Сообщение…" style="flex:1;min-width:160px" onkeydown="if(event.key===\'Enter\'){event.preventDefault();sendChat();}">' +
      '<button class="btn btn-primary btn-sm" onclick="sendChat()">Отправить</button></div></div>';
    return html;
  }
  const convs = S.chats.conversations || [];
  let html = '<h2 class="page-title">Чаты <small>личные сообщения между игроками</small></h2>';
  html += '<div class="card" style="margin-bottom:14px"><div class="row" style="align-items:stretch">' +
    '<input id="chatNewUser" placeholder="Логин игрока, чтобы начать чат" style="flex:1;min-width:180px" onkeydown="if(event.key===\'Enter\')openChatByUsername()">' +
    '<button class="btn btn-primary btn-sm" onclick="openChatByUsername()">Написать</button></div></div>';
  html += '<h3 class="section">Диалоги <span class="count">' + convs.length + '</span>' + ((S.chats.unread_total || 0) > 0 ? ' <span class="pill" style="color:var(--accent)">' + S.chats.unread_total + ' новых</span>' : '') + '</h3>';
  if (!convs.length) {
    html += '<div class="empty-box">Диалогов пока нет — найди игрока по логину выше и напиши первым.</div>';
  } else {
    html += '<div class="card"><div class="list">';
    convs.forEach(c => {
      const u = c.user || {};
      const last = c.last_message || {};
      html += '<div class="list-row" style="cursor:pointer" onclick="openChat(' + c.user_id + ', ' + esc(JSON.stringify(u)) + ')">' +
        avatarHtml(u) + '<span class="grow" style="min-width:0"><b>' + esc(u.display_name || ('id ' + c.user_id)) + '</b> <span class="muted small">@' + esc(u.username || '') + '</span>' +
        '<div class="muted small" style="white-space:nowrap;overflow:hidden;text-overflow:ellipsis;max-width:100%">' + (last.from_me ? 'Ты: ' : '') + esc(last.body || '') + '</div></span>' +
        (c.unread ? '<span class="pill" style="color:var(--accent)">' + c.unread + '</span>' : '') +
        '<span class="time">' + ago(last.created_at || 0) + '</span></div>';
    });
    html += '</div></div>';
  }
  return html;
}

// ---------------------------------------------------------------- boot
async function boot() {
  $('authForm').addEventListener('submit', submitAuth);
  setClientOS(S.clientOS);
  if (!S.token) { showLogin(); return; }
  try {
    S.me = await api('/api/me');
    await loadAll();
    enterApp();
  } catch (e) {
    showLogin();
  }
}
boot();
