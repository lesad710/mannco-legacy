/* MannCo Legacy — интеграция десктоп-лаунчера (pywebview). В обычном браузере неактивна. */
S.isLauncher = false;
S.local = null;
S.job = null;
let mclInited = false, mclLastStart = 0, mclDoneHandled = true;

function mclFmtBytes(b) {
  b = Number(b) || 0;
  if (b >= 1073741824) return (b / 1073741824).toFixed(2) + ' ГБ';
  if (b >= 1048576) return (b / 1048576).toFixed(0) + ' МБ';
  if (b >= 1024) return (b / 1024).toFixed(0) + ' КБ';
  return b + ' Б';
}

function mclJobInner(job) {
  if (!job || !job.started_at) return '<span class="muted small">Проверка файлов ещё не запускалась.</span>';
  let html = '';
  if (job.active) {
    let label = job.message || job.phase;
    let pct = 0;
    if (job.phase === 'check') { label = 'Проверка файлов: ' + (job.current || 0) + ' / ' + (job.total || 0); if (job.total) pct = 100 * job.current / job.total; }
    else if (job.phase === 'download') { label = (job.message || 'Скачивание…') + (job.bytes_total ? ' — ' + mclFmtBytes(job.bytes_done) + ' / ' + mclFmtBytes(job.bytes_total) : ''); if (job.bytes_total) pct = 100 * job.bytes_done / job.bytes_total; }
    else if (job.phase === 'extract') { label = 'Установка файлов: ' + (job.current || 0) + ' / ' + (job.total || 0); if (job.total) pct = 100 * job.current / job.total; }
    html += '<div class="small"><b>' + esc(label) + '</b>' + (job.file ? ' <span class="muted">· ' + esc(job.file) + '</span>' : '') + '</div>';
    html += '<div class="mcl-bar"><div style="width:' + Math.max(0, Math.min(100, pct)).toFixed(1) + '%"></div></div>';
    return html;
  }
  if (job.phase === 'error') return '<div class="small" style="color:var(--danger)">❌ ' + esc(job.error || 'Ошибка') + '</div>';
  if (job.done && job.result) {
    const r = job.result;
    if (job.type === 'check') {
      if (r.up_to_date) html += '<div class="small" style="color:var(--ok)">✅ Все файлы на месте — проверено ' + (r.checked || 0) + ' файлов, версия ' + esc(r.version) + (r.full ? ' (полная проверка по SHA-256)' : ' (быстрая проверка)') + '</div>';
      else html += '<div class="small" style="color:#e0b25a">⚠️ Не хватает файлов: ' + r.missing + ', повреждено: ' + r.corrupt + ' (нужно докачать ' + mclFmtBytes(r.need_bytes) + '). Нажми «Скачать / обновить игру».</div>';
    } else if (job.type === 'install') {
      if (r.up_to_date) html += '<div class="small" style="color:var(--ok)">✅ Обновлений нет — игра актуальна (версия ' + esc(r.version) + ')</div>';
      else html += '<div class="small" style="color:var(--ok)">✅ Установлено файлов: ' + r.installed + ' (обновлено из паков: ' + esc((r.packs || []).join(', ')) + ')</div>';
    }
    return html;
  }
  return '<span class="muted small">Готово к работе.</span>';
}

function mclPanelHtml() {
  const L = S.local;
  if (!L) return '<div class="card launcher-card" style="margin-bottom:14px"><div class="muted">Подключаюсь к лаунчеру…</div></div>';
  const job = S.job || L.job || {};
  const busy = !!job.active;
  const gameOk = L.has_game && L.game_dir_exists;
  let html = '<div class="card launcher-card" style="margin-bottom:16px">' +
    '<div class="row" style="justify-content:space-between">' +
    '<div><div class="srv-name">MannCo Legacy Launcher <span class="tag">v' + esc(L.launcher_version) + '</span></div>' +
    '<div class="muted small" style="margin-top:4px">Папка игры: <code>' + esc(L.game_dir) + '</code> · ' +
    (gameOk ? '<span style="color:var(--ok)">игра найдена</span>' : '<span style="color:var(--danger)">игра не найдена</span>') + '</div></div>' +
    '<div class="row"><button class="btn btn-sm" onclick="mclChooseDir()"' + (busy ? ' disabled' : '') + '>Сменить папку</button>' +
    '<button class="btn btn-sm" onclick="mclOpenFolder()">Открыть папку</button></div></div>' +
    '<div class="row" style="margin-top:14px">' +
    '<button class="btn btn-primary btn-big" onclick="mclPlay()"' + (busy || L.game_running ? ' disabled' : '') + '>' + (L.game_running ? '⏳ Игра запущена' : '▶ Играть') + '</button>' +
    '<button class="btn" onclick="mclCheck(true)"' + (busy ? ' disabled' : '') + '>🔍 Проверить файлы</button>' +
    '<button class="btn" onclick="mclInstall()"' + (busy ? ' disabled' : '') + '>⬇ Скачать / обновить игру</button>' +
    '<span class="muted small">Манифест: ' + (L.manifest_version ? esc(L.manifest_version) + ' · ' + L.manifest_files + ' файлов · ' + mclFmtBytes(L.manifest_size) : 'ещё не загружен') + '</span>' +
    '</div>' +
    '<div id="mclJobBox" class="mcl-job">' + mclJobInner(job) + '</div></div>';
  return html;
}

async function mclRefreshState() {
  try {
    const r = await window.pywebview.api.get_state();
    if (r && r.ok) S.local = r.state;
  } catch (e) { /* ignore */ }
}

async function mclCheck(full) {
  try {
    const r = await window.pywebview.api.check_files(full !== false);
    if (!r.ok) showToast(r.error || 'Ошибка');
    else { const j = await window.pywebview.api.get_progress(); S.job = j; }
    render();
  } catch (e) { showToast(String(e)); }
}
async function mclInstall() {
  try {
    const r = await window.pywebview.api.install_update();
    if (!r.ok) showToast(r.error || 'Ошибка');
    else { const j = await window.pywebview.api.get_progress(); S.job = j; }
    render();
  } catch (e) { showToast(String(e)); }
}
async function mclPlay() {
  try {
    const r = await window.pywebview.api.launch_game();
    if (r.ok) showToast('Запускаю Team Fortress 2 и подключаю к серверу…');
    else showToast(r.error || 'Не удалось запустить игру');
    setTimeout(async () => { await mclRefreshState(); render(); }, 2500);
  } catch (e) { showToast(String(e)); }
}
async function mclChooseDir() {
  try {
    const r = await window.pywebview.api.choose_game_dir();
    if (r.ok) { S.local = r.state; render(); showToast('Папка игры изменена'); }
    else if (!r.cancelled) showToast(r.error || 'Ошибка');
  } catch (e) { showToast(String(e)); }
}
async function mclOpenFolder() {
  try {
    const r = await window.pywebview.api.open_game_folder();
    if (!r.ok) showToast(r.error || 'Ошибка');
  } catch (e) { showToast(String(e)); }
}

async function mclPoll() {
  if (!S.isLauncher || !window.pywebview) return;
  try {
    const job = await window.pywebview.api.get_progress();
    S.job = job;
    if (!mclInited) { mclInited = true; mclLastStart = job.started_at || 0; mclDoneHandled = true; }
    if (job.started_at && job.started_at !== mclLastStart) {
      mclLastStart = job.started_at; mclDoneHandled = false;
      if (job.active) render();
    }
    const box = document.getElementById('mclJobBox');
    if (box) box.innerHTML = mclJobInner(job);
    if (job.done && !mclDoneHandled && job.started_at) {
      mclDoneHandled = true;
      await mclRefreshState();
      if (job.phase === 'error') showToast(job.error || 'Ошибка');
      else if (job.type === 'check') { const r = job.result || {}; showToast(r.up_to_date ? '✅ Все файлы на месте!' : ('⚠️ Не хватает/повреждено файлов: ' + r.need)); }
      else if (job.type === 'install') { const r = job.result || {}; showToast(r.up_to_date ? 'Обновлений нет' : ('✅ Установлено файлов: ' + r.installed)); }
      render();
    }
    if (Date.now() - (S.lastLocalPoll || 0) > 4000) {
      S.lastLocalPoll = Date.now();
      const r = await window.pywebview.api.get_state();
      if (r && r.ok) {
        const prevRun = S.local && S.local.game_running;
        S.local = r.state;
        if (prevRun !== S.local.game_running) render();
      }
    }
  } catch (e) { /* ignore */ }
}

function mclLog(text) {
  try { if (window.pywebview && window.pywebview.api && window.pywebview.api.debug_log) window.pywebview.api.debug_log(text); } catch (e) { /* ignore */ }
}
async function mclInit() {
  if (S.isLauncher) return;
  mclLog('mclInit called: has=' + !!window.pywebview + ' api=' + !!(window.pywebview && window.pywebview.api));
  if (!window.pywebview || !window.pywebview.api) return;
  S.isLauncher = true;
  await mclRefreshState();
  mclLog('state loaded: ' + JSON.stringify(S.local).slice(0, 200));
  if (S.me) render();
  setInterval(mclPoll, 500);
}

(function () {
  const origPlayTab = playTab;
  playTab = function () { return (S.isLauncher ? mclPanelHtml() : '') + origPlayTab(); };
  document.addEventListener('pywebviewready', function () { mclLog('pywebviewready event'); mclInit(); });
  if (window.pywebview && window.pywebview.api) mclInit();
  setTimeout(function () {
    if (S.isLauncher) return;
    const keys = window.pywebview ? Object.keys(window.pywebview).join(',') : 'none';
    mclLog('timeout check: has=' + !!window.pywebview + ' keys=' + keys + ' api=' + !!(window.pywebview && window.pywebview.api));
    if (window.pywebview && window.pywebview.api) mclInit();
  }, 1800);
})();
