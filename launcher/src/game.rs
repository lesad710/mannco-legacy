use crate::api;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

pub const BASE: &str = "https://mannco.lesad710.duckdns.org";
#[cfg(target_os = "windows")]
pub const MANIFEST_URL: &str = "https://mannco.lesad710.duckdns.org/files/mannco/manifest.json";
#[cfg(not(target_os = "windows"))]
pub const MANIFEST_URL: &str = "https://mannco.lesad710.duckdns.org/files/mannco/manifest_linux.json";
pub const SERVER_ADDR: &str = "178.20.46.39:27117";
pub const UA: &str = "MannCoLegacyLauncher/1.0 (Rust)";
#[cfg(target_os = "windows")]
pub const DEFAULT_GAME_DIR: &str = r"E:\Team Fortress 2";
#[cfg(not(target_os = "windows"))]
pub const DEFAULT_GAME_DIR: &str = "/opt/mannco-legacy/game";

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Pack {
    pub name: String,
    pub size: u64,
    pub sha256: String,
    pub files: u64,
    pub uncompressed: u64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct MFile {
    pub path: String,
    pub size: u64,
    pub sha256: String,
    pub pack: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Manifest {
    pub version: String,
    pub total_size: u64,
    pub game_version: String,
    pub packs: Vec<Pack>,
    pub files: Vec<MFile>,
}

#[derive(Clone, Debug, Default)]
pub struct JobResult {
    pub up_to_date: bool,
    pub checked: usize,
    pub need: usize,
    pub missing: usize,
    pub corrupt: usize,
    pub installed: usize,
    pub packs: Vec<String>,
    pub version: String,
    pub need_bytes: u64,
    pub full: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Job {
    pub active: bool,
    pub jtype: String,
    pub phase: String,
    pub message: String,
    pub current: usize,
    pub total: usize,
    pub file: String,
    pub bytes_done: u64,
    pub bytes_total: u64,
    pub error: Option<String>,
    pub done: bool,
    pub result: Option<JobResult>,
    pub seq: u64,
}

pub fn now_ts() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

pub fn data_dir() -> PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("MannCoLegacy")
}

pub fn cache_dir() -> PathBuf {
    data_dir().join("cache").join("packs")
}

pub fn manifest_cache_path() -> PathBuf {
    data_dir().join("manifest.json")
}

pub fn config_path() -> PathBuf {
    data_dir().join("config.json")
}

pub fn load_game_dir() -> String {
    if let Ok(s) = fs::read_to_string(config_path()) {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&s) {
            if let Some(d) = v.get("game_dir").and_then(|x| x.as_str()) {
                if !d.trim().is_empty() {
                    return d.to_string();
                }
            }
        }
    }
    #[cfg(target_os = "windows")]
    { DEFAULT_GAME_DIR.to_string() }
    #[cfg(not(target_os = "windows"))]
    { data_dir().join("game").display().to_string() }
}

pub fn save_game_dir(dir: &str) {
    let _ = fs::create_dir_all(data_dir());
    let v = serde_json::json!({ "game_dir": dir, "dxlevel": load_dxlevel() });
    let tmp = config_path().with_extension("json.tmp");
    if fs::write(&tmp, serde_json::to_string_pretty(&v).unwrap_or_default()).is_ok() {
        let _ = fs::rename(&tmp, config_path());
    }
}

pub fn load_dxlevel() -> String {
    if let Ok(s) = fs::read_to_string(config_path()) {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&s) {
            if let Some(d) = v.get("dxlevel").and_then(|x| x.as_str()) {
                if ["80", "81", "90", "95", "98"].contains(&d) {
                    return d.to_string();
                }
            }
        }
    }
    String::new()
}

pub fn save_dxlevel(dx: &str) {
    let _ = fs::create_dir_all(data_dir());
    let dx = if ["80", "81", "90", "95", "98"].contains(&dx) { dx } else { "" };
    let v = serde_json::json!({ "game_dir": load_game_dir(), "dxlevel": dx });
    let tmp = config_path().with_extension("json.tmp");
    if fs::write(&tmp, serde_json::to_string_pretty(&v).unwrap_or_default()).is_ok() {
        let _ = fs::rename(&tmp, config_path());
    }
}

pub fn cached_manifest() -> Option<Manifest> {
    let s = fs::read_to_string(manifest_cache_path()).ok()?;
    serde_json::from_str::<Manifest>(&s).ok()
}

pub fn fetch_manifest() -> Result<Manifest, String> {
    let url = format!("{}?t={}", MANIFEST_URL, now_ts() as u64);
    let ag = crate::api::agent_builder()
        .timeout_connect(std::time::Duration::from_secs(10))
        .timeout_read(std::time::Duration::from_secs(25))
        .user_agent(UA)
        .build();
    let res = (|| -> Result<Manifest, String> {
        let r = ag.get(&url).call().map_err(|e| format!("Не удалось получить список файлов: {}", e))?;
        let m: Manifest = r.into_json().map_err(|e| format!("Некорректный манифест: {}", e))?;
        Ok(m)
    })();
    match res {
        Ok(m) => {
            let _ = fs::create_dir_all(data_dir());
            let tmp = manifest_cache_path().with_extension("json.tmp");
            if let Ok(s) = serde_json::to_string(&m) {
                if fs::write(&tmp, s).is_ok() {
                    let _ = fs::rename(&tmp, manifest_cache_path());
                }
            }
            Ok(m)
        }
        Err(e) => {
            if let Some(m) = cached_manifest() {
                Ok(m)
            } else {
                Err(e)
            }
        }
    }
}

pub fn sha256_file(path: &Path) -> Result<String, String> {
    let mut f = File::open(path).map_err(|e| e.to_string())?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1024 * 1024];
    loop {
        let n = f.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(hex::encode(h.finalize()))
}

fn job_set(job: &Arc<Mutex<Job>>, f: impl FnOnce(&mut Job)) {
    if let Ok(mut j) = job.lock() {
        f(&mut j);
    }
}

fn job_reset(job: &Arc<Mutex<Job>>, jtype: &str) {
    job_set(job, |j| {
        let seq = j.seq;
        *j = Job {
            active: true,
            jtype: jtype.to_string(),
            phase: "manifest".into(),
            message: "Получаю список файлов…".into(),
            seq,
            ..Default::default()
        };
    });
}

fn job_finish(job: &Arc<Mutex<Job>>, result: JobResult, message: &str) {
    job_set(job, |j| {
        j.active = false;
        j.done = true;
        j.phase = "done".into();
        j.result = Some(result);
        j.message = message.to_string();
        j.seq += 1;
    });
}

fn job_fail(job: &Arc<Mutex<Job>>, err: &str) {
    job_set(job, |j| {
        j.active = false;
        j.done = true;
        j.phase = "error".into();
        j.error = Some(err.to_string());
        j.message = format!("Ошибка: {}", err);
        j.seq += 1;
    });
}

fn check_loop(job: &Arc<Mutex<Job>>, manifest: &Manifest, game_dir: &str, full: bool) -> JobResult {
    let files = &manifest.files;
    job_set(job, |j| {
        j.phase = "check".into();
        j.message = "Проверяю файлы…".into();
        j.current = 0;
        j.total = files.len();
        j.file.clear();
    });
    let mut need: Vec<MFile> = Vec::new();
    let mut missing = 0usize;
    let mut corrupt = 0usize;
    for (i, f) in files.iter().enumerate() {
        let target = Path::new(game_dir).join(f.path.replace('/', std::path::MAIN_SEPARATOR_STR));
        let meta = fs::metadata(&target).ok();
        let exists = meta.is_some();
        // bin/steam_api.dll is intentionally replaced by the bundled Goldberg-based emulator.
        let skip = f.path.eq_ignore_ascii_case("bin/steam_api.dll");
        let ok = skip || match &meta {
            Some(m) if m.is_file() && m.len() == f.size => {
                if full {
                    sha256_file(&target).map(|h| h == f.sha256).unwrap_or(false)
                } else {
                    true
                }
            }
            _ => false,
        };
        if !ok {
            if exists {
                corrupt += 1;
            } else {
                missing += 1;
            }
            need.push(f.clone());
        }
        if i % 4 == 0 || i + 1 == files.len() {
            job_set(job, |j| {
                j.current = i + 1;
                j.file = f.path.clone();
            });
        }
    }
    let mut packs: Vec<String> = need.iter().map(|f| f.pack.clone()).collect();
    packs.sort();
    packs.dedup();
    JobResult {
        up_to_date: need.is_empty(),
        checked: files.len(),
        need: need.len(),
        missing,
        corrupt,
        installed: 0,
        need_bytes: need.iter().map(|f| f.size).sum(),
        packs,
        version: manifest.version.clone(),
        full,
    }
}

pub fn spawn_check(job: Arc<Mutex<Job>>, full: bool) {
    std::thread::spawn(move || {
        job_reset(&job, "check");
        let manifest = match fetch_manifest() {
            Ok(m) => m,
            Err(e) => {
                job_fail(&job, &e);
                return;
            }
        };
        let game_dir = load_game_dir();
        let res = check_loop(&job, &manifest, &game_dir, full);
        let msg = if res.up_to_date {
            "Все файлы на месте".to_string()
        } else {
            format!("Требуется восстановить файлов: {}", res.need)
        };
        job_finish(&job, res, &msg);
    });
}

fn download_pack(p: &Pack, dest: &Path, job: &Arc<Mutex<Job>>, base_done: u64) -> Result<(), String> {
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let part = PathBuf::from(format!("{}.part", dest.display()));
    let url = format!("{}/files/mannco/packs/{}", BASE, p.name);
    let ag = crate::api::agent_builder()
        .timeout_connect(std::time::Duration::from_secs(15))
        .timeout_read(std::time::Duration::from_secs(60))
        .user_agent(UA)
        .build();
    let mut last_err = String::from("неизвестная ошибка");
    for _attempt in 1..=4 {
        let have = fs::metadata(&part).map(|m| m.len()).unwrap_or(0);
        if have >= p.size && p.size > 0 {
            let _ = fs::remove_file(&part);
        }
        let have = fs::metadata(&part).map(|m| m.len()).unwrap_or(0);
        let mut req = ag.get(&url);
        if have > 0 {
            req = req.set("Range", &format!("bytes={}-", have));
        }
        let resp = match req.call() {
            Ok(r) => r,
            Err(e) => {
                last_err = e.to_string();
                continue;
            }
        };
        let status = resp.status();
        let append = have > 0 && status == 206;
        let start = if append { have } else { 0 };
        let mut file = match if append {
            OpenOptions::new().append(true).open(&part)
        } else {
            File::create(&part)
        } {
            Ok(f) => f,
            Err(e) => {
                last_err = e.to_string();
                continue;
            }
        };
        let mut reader = resp.into_reader();
        let mut buf = vec![0u8; 256 * 1024];
        let mut done = start;
        let mut io_err: Option<String> = None;
        loop {
            match reader.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => {
                    if let Err(e) = file.write_all(&buf[..n]) {
                        io_err = Some(e.to_string());
                        break;
                    }
                    done += n as u64;
                    job_set(job, |j| j.bytes_done = base_done + done);
                }
                Err(e) => {
                    io_err = Some(e.to_string());
                    break;
                }
            }
        }
        drop(file);
        if let Some(e) = io_err {
            last_err = e;
            continue;
        }
        if done == p.size || (p.size == 0 && done > 0) {
            match sha256_file(&part) {
                Ok(h) if h == p.sha256 => {
                    let _ = fs::remove_file(dest);
                    fs::rename(&part, dest).map_err(|e| e.to_string())?;
                    return Ok(());
                }
                Ok(_) => {
                    last_err = "хеш пака не совпал".into();
                    let _ = fs::remove_file(&part);
                }
                Err(e) => {
                    last_err = e;
                }
            }
        } else {
            last_err = format!("скачано {} из {} байт", done, p.size);
        }
    }
    Err(format!("Не удалось скачать {}: {}", p.name, last_err))
}

pub fn spawn_install(job: Arc<Mutex<Job>>) {
    std::thread::spawn(move || {
        job_reset(&job, "install");
        let manifest = match fetch_manifest() {
            Ok(m) => m,
            Err(e) => {
                job_fail(&job, &e);
                return;
            }
        };
        let game_dir = load_game_dir();
        let gd = Path::new(&game_dir);
        if let Err(e) = fs::create_dir_all(gd) {
            job_fail(&job, &format!("Не удалось создать папку игры: {}", e));
            return;
        }
        // проверка
        job_set(&job, |j| {
            j.phase = "check".into();
            j.message = "Проверяю файлы…".into();
            j.total = manifest.files.len();
        });
        let mut need: Vec<MFile> = Vec::new();
        for (i, f) in manifest.files.iter().enumerate() {
            let target = gd.join(f.path.replace('/', std::path::MAIN_SEPARATOR_STR));
            let ok = match fs::metadata(&target) {
                Ok(m) if m.is_file() && m.len() == f.size => sha256_file(&target).map(|h| h == f.sha256).unwrap_or(false),
                _ => false,
            };
            if !ok {
                need.push(f.clone());
            }
            if i % 4 == 0 || i + 1 == manifest.files.len() {
                job_set(&job, |j| {
                    j.current = i + 1;
                    j.file = f.path.clone();
                });
            }
        }
        if need.is_empty() {
            job_finish(
                &job,
                JobResult {
                    up_to_date: true,
                    checked: manifest.files.len(),
                    version: manifest.version.clone(),
                    full: true,
                    ..Default::default()
                },
                "Обновлений нет — всё актуально",
            );
            return;
        }
        let mut by_pack: HashMap<String, Vec<MFile>> = HashMap::new();
        for f in need {
            by_pack.entry(f.pack.clone()).or_default().push(f);
        }
        let packs: Vec<Pack> = manifest.packs.iter().filter(|p| by_pack.contains_key(&p.name)).cloned().collect();
        // кэш паков
        fs::create_dir_all(cache_dir()).ok();
        let mut to_download: Vec<(&Pack, PathBuf)> = Vec::new();
        for p in &packs {
            let short = if p.sha256.len() >= 10 { &p.sha256[..10] } else { &p.sha256 };
            let dest = cache_dir().join(format!("{}.{}.zip", p.name, short));
            let ok = fs::metadata(&dest).map(|m| m.len() == p.size).unwrap_or(false);
            if !ok {
                to_download.push((p, dest));
            }
        }
        let bytes_total: u64 = to_download.iter().map(|(p, _)| p.size).sum();
        job_set(&job, |j| {
            j.bytes_total = bytes_total;
            j.bytes_done = 0;
        });
        let mut base_done = 0u64;
        for (idx, (p, dest)) in to_download.iter().enumerate() {
            job_set(&job, |j| {
                j.phase = "download".into();
                j.message = format!("Скачиваю {} ({}/{})", p.name, idx + 1, to_download.len());
                j.current = idx + 1;
                j.total = to_download.len();
                j.file = p.name.clone();
            });
            if let Err(e) = download_pack(p, dest, &job, base_done) {
                job_fail(&job, &e);
                return;
            }
            base_done += p.size;
            job_set(&job, |j| j.bytes_done = base_done);
        }
        // распаковка
        let total_files: usize = by_pack.values().map(|v| v.len()).sum();
        let mut done_cnt = 0usize;
        let mut installed = 0usize;
        for p in &packs {
            let short = if p.sha256.len() >= 10 { &p.sha256[..10] } else { &p.sha256 };
            let zip_path = cache_dir().join(format!("{}.{}.zip", p.name, short));
            let entries = match by_pack.get(&p.name) {
                Some(v) => v,
                None => continue,
            };
            job_set(&job, |j| {
                j.phase = "extract".into();
                j.message = format!("Устанавливаю файлы из {}", p.name);
                j.total = total_files;
                j.current = done_cnt;
            });
            let file = match File::open(&zip_path) {
                Ok(f) => f,
                Err(e) => {
                    job_fail(&job, &format!("Не открыть пак {}: {}", p.name, e));
                    return;
                }
            };
            let mut archive = match zip::ZipArchive::new(file) {
                Ok(a) => a,
                Err(e) => {
                    job_fail(&job, &format!("Повреждён архив {}: {}", p.name, e));
                    return;
                }
            };
            for mf in entries {
                let target = gd.join(mf.path.replace('/', std::path::MAIN_SEPARATOR_STR));
                if let Some(parent) = target.parent() {
                    let _ = fs::create_dir_all(parent);
                }
                let tmp = PathBuf::from(format!("{}.mcltmp", target.display()));
                let copy_res: Result<(), String> = (|| {
                    let mut entry = archive
                        .by_name(&mf.path)
                        .map_err(|e| format!("В паке {} нет файла {}: {}", p.name, mf.path, e))?;
                    let mut out = File::create(&tmp).map_err(|e| e.to_string())?;
                    std::io::copy(&mut entry, &mut out).map_err(|e| e.to_string())?;
                    Ok(())
                })();
                if let Err(e) = copy_res {
                    job_fail(&job, &e);
                    return;
                }
                match sha256_file(&tmp) {
                    Ok(h) if h == mf.sha256 => {}
                    Ok(_) => {
                        let _ = fs::remove_file(&tmp);
                        job_fail(&job, &format!("Хеш файла не совпал после распаковки: {}", mf.path));
                        return;
                    }
                    Err(e) => {
                        let _ = fs::remove_file(&tmp);
                        job_fail(&job, &format!("Ошибка проверки {}: {}", mf.path, e));
                        return;
                    }
                }
                if target.exists() {
                    let _ = fs::remove_file(&target);
                }
                if let Err(e) = fs::rename(&tmp, &target) {
                    job_fail(&job, &format!("Не удалось записать {}: {}", mf.path, e));
                    return;
                }
                installed += 1;
                done_cnt += 1;
                job_set(&job, |j| {
                    j.current = done_cnt;
                    j.file = mf.path.clone();
                });
            }
        }
        job_finish(
            &job,
            JobResult {
                up_to_date: false,
                checked: manifest.files.len(),
                installed,
                packs: packs.iter().map(|p| p.name.clone()).collect(),
                version: manifest.version.clone(),
                full: true,
                ..Default::default()
            },
            &format!("Установлено файлов: {}", installed),
        );
    });
}

pub fn is_game_running() -> bool {
    if std::env::var_os("MCL_FAKE_NO_GAME").is_some() {
        return false;
    }
    if std::env::var_os("MCL_FAKE_GAME").is_some() {
        return true;
    }
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        match std::process::Command::new("tasklist")
            .args(["/FI", "IMAGENAME eq hl2.exe", "/NH"])
            .creation_flags(0x08000000)
            .output()
        {
            Ok(o) => String::from_utf8_lossy(&o.stdout).to_lowercase().contains("hl2.exe"),
            Err(_) => false,
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        if let Ok(rd) = fs::read_dir("/proc") {
            for e in rd.flatten() {
                let name = e.file_name();
                let s = name.to_string_lossy();
                if !s.chars().all(|c| c.is_ascii_digit()) {
                    continue;
                }
                if let Ok(comm) = fs::read_to_string(e.path().join("comm")) {
                    let c = comm.trim();
                    if c == "hl2_linux" || c == "hl2.sh" {
                        return true;
                    }
                }
            }
        }
        false
    }
}

pub fn launcher_info_path() -> &'static str {
    #[cfg(target_os = "windows")]
    { "/api/launcher/version" }
    #[cfg(not(target_os = "windows"))]
    { "/api/launcher/version?platform=linux" }
}

pub fn game_exe_exists(dir: &str) -> bool {
    #[cfg(target_os = "windows")]
    { Path::new(dir).join("hl2.exe").is_file() }
    #[cfg(not(target_os = "windows"))]
    { Path::new(dir).join("hl2_linux").is_file() }
}

#[cfg(target_os = "windows")]
const EMBED_GC_DLL: &[u8] = include_bytes!("../assets/mcl_gc.dll");
#[cfg(target_os = "windows")]
const EMBED_LAUNCH_EXE: &[u8] = include_bytes!("../assets/mcl_launch.exe");
#[cfg(target_os = "windows")]
const EMBED_STEAM_API: &[u8] = include_bytes!("../assets/steam_api_goldberg.dll");
/// Windows 7 compatibility shim: Goldberg's steam_api.dll imports XINPUT1_4.dll (by ordinal),
/// which only exists on Windows 8+. On Windows 7 this stub provides the exports (no gamepads).
#[cfg(target_os = "windows")]
const EMBED_XINPUT_SHIM: &[u8] = include_bytes!("../assets/xinput1_4.dll");
#[cfg(target_os = "linux")]
const EMBED_STEAM_API: &[u8] = include_bytes!("../assets/linux/libsteam_api.so");
pub const EMBED_ICON_PNG: &[u8] = include_bytes!("../assets/app_icon.png");

fn write_bytes_if_diff(path: &Path, data: &[u8]) -> bool {
    if let Ok(cur) = fs::read(path) {
        if cur == data {
            return true;
        }
    }
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let tmp = path.with_extension("mcltmp");
    if fs::write(&tmp, data).is_ok() {
        return fs::rename(&tmp, path).is_ok();
    }
    false
}

fn hue_to_rgb(hue: f64) -> (u8, u8, u8) {
    let h = ((hue % 360.0) + 360.0) % 360.0 / 60.0;
    let x = 1.0 - (h % 2.0 - 1.0).abs();
    let (r, g, b) = match h as i32 {
        0 => (1.0, x, 0.0),
        1 => (x, 1.0, 0.0),
        2 => (0.0, 1.0, x),
        3 => (0.0, x, 1.0),
        4 => (x, 0.0, 1.0),
        _ => (1.0, 0.0, x),
    };
    ((r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8)
}

/// Generates a simple colored avatar (gradient background + person silhouette) for Goldberg's
/// `account_avatar.png`, so the in-game Steam avatar matches the profile color on the site/launcher.
pub fn avatar_png_bytes(avatar_hue: f64, size: u32) -> Option<Vec<u8>> {
    use image::{Rgba, RgbaImage};
    let size = size.max(32);
    let (br, bg, bb) = hue_to_rgb(avatar_hue);
    let mut img = RgbaImage::new(size, size);
    let c = (size as f32 - 1.0) / 2.0;
    let s = size as f32;
    for y in 0..size {
        for x in 0..size {
            let fx = x as f32;
            let fy = y as f32;
            let dx = (fx - c) / c;
            let dy = (fy - c) / c;
            let dist = (dx * dx + dy * dy).sqrt().clamp(0.0, 1.4) / 1.4;
            let k = 1.08 - 0.42 * dist - 0.08 * (dy * 0.5 + 0.5);
            let mut r = (br as f32 * k).clamp(0.0, 255.0) as u8;
            let mut g = (bg as f32 * k).clamp(0.0, 255.0) as u8;
            let mut b = (bb as f32 * k).clamp(0.0, 255.0) as u8;
            let head = ((fx - c).powi(2) + (fy - s * 0.40).powi(2)).sqrt() < s * 0.17;
            let body = ((fx - c) / (s * 0.36)).powi(2) + ((fy - s * 0.98) / (s * 0.40)).powi(2) < 1.0;
            if head || body {
                let mix = 0.82;
                r = (r as f32 * (1.0 - mix) + 255.0 * mix) as u8;
                g = (g as f32 * (1.0 - mix) + 255.0 * mix) as u8;
                b = (b as f32 * (1.0 - mix) + 255.0 * mix) as u8;
            }
            img.put_pixel(x, y, Rgba([r, g, b, 255]));
        }
    }
    let mut out = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(img)
        .write_to(&mut out, image::ImageFormat::Png)
        .ok()?;
    Some(out.into_inner())
}

/// Per-account Goldberg save folder: `<game_dir>/gse_saves/<steamid64>`.
/// Using a separate save path per account prevents one player's `items.json`
/// (inventory + equip states) from leaking into another account on the same PC.
pub fn save_root(game_dir: &str, steam_id: &str) -> PathBuf {
    let sid: String = steam_id.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    let sid = if sid.is_empty() { "default".to_string() } else { sid };
    Path::new(game_dir).join("gse_saves").join(sid)
}

/// Writes the generated avatar into `<save_root>/settings/account_avatar.png`.
pub fn write_avatar(game_dir: &str, steam_id: &str, avatar_hue: f64) -> bool {
    let dir = save_root(game_dir, steam_id).join("settings");
    if fs::create_dir_all(&dir).is_err() {
        return false;
    }
    let Some(png) = avatar_png_bytes(avatar_hue, 128) else { return false; };
    write_bytes_if_diff(&dir.join("account_avatar.png"), &png)
}

/// Writes a custom uploaded avatar PNG as the in-game Goldberg avatar.
pub fn write_avatar_custom(game_dir: &str, steam_id: &str, png: &[u8]) -> bool {
    if png.is_empty() {
        return false;
    }
    let dir = save_root(game_dir, steam_id).join("settings");
    if fs::create_dir_all(&dir).is_err() {
        return false;
    }
    write_bytes_if_diff(&dir.join("account_avatar.png"), png)
}

/// Refreshes `account_avatar.png`: uses the uploaded custom avatar when present,
/// otherwise falls back to the generated gradient avatar for `avatar_hue`.
pub fn refresh_game_avatar(game_dir: &str, user_id: i64, steam_id: &str, avatar_hue: f64, avatar_updated: i64) {
    if avatar_updated > 0 {
        let url = format!("{}/api/avatar/{}?v={}", BASE, user_id, avatar_updated);
        if let Ok(bytes) = api::fetch_bytes(&url, 15) {
            if write_avatar_custom(game_dir, steam_id, &bytes) {
                return;
            }
        }
    }
    let _ = write_avatar(game_dir, steam_id, avatar_hue);
}

#[derive(Deserialize)]
struct AvatarManifest {
    #[serde(default)]
    avatars: Vec<AvatarManifestEntry>,
}

#[derive(Deserialize)]
struct AvatarManifestEntry {
    user_id: i64,
    steam_id: String,
    avatar_updated: i64,
}

/// Downloads custom avatars of all MannCo Legacy players into
/// `<save_root>/settings/avatars/<steamid64>.png`. Our Goldberg fork reads these
/// per-steamid files for remote players in-game (`account_avatar.png` stays the
/// local player's own avatar). Versions are tracked in `avatars/versions.json`
/// so files are only re-downloaded when someone changes their avatar.
pub fn sync_game_avatars(game_dir: &str, local_steam_id: &str) {
    let dir = save_root(game_dir, local_steam_id).join("settings").join("avatars");
    if fs::create_dir_all(&dir).is_err() {
        return;
    }
    let manifest = match api::get_json::<AvatarManifest>(None, "/api/avatars") {
        Ok(m) => m,
        Err(_) => return,
    };
    let versions_path = dir.join("versions.json");
    let old: serde_json::Map<String, serde_json::Value> = fs::read_to_string(&versions_path).ok()
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default();
    let mut next = serde_json::Map::new();
    let mut keep: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut dirty = false;
    for a in &manifest.avatars {
        let sid: String = a.steam_id.chars().filter(|c| c.is_ascii_digit()).collect();
        if sid.len() != 17 || a.avatar_updated <= 0 || sid == local_steam_id {
            continue;
        }
        let fname = format!("{}.png", sid);
        keep.insert(fname.clone());
        let path = dir.join(&fname);
        let fresh = path.is_file() && old.get(&sid).and_then(|v| v.as_i64()) == Some(a.avatar_updated);
        if fresh {
            next.insert(sid, json!(a.avatar_updated));
            continue;
        }
        let url = format!("{}/api/avatar/{}?v={}", BASE, a.user_id, a.avatar_updated);
        if let Ok(bytes) = api::fetch_bytes(&url, 10) {
            if !bytes.is_empty() && write_bytes_if_diff(&path, &bytes) {
                next.insert(sid, json!(a.avatar_updated));
                dirty = true;
            }
        }
    }
    if let Ok(rd) = fs::read_dir(&dir) {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if name.ends_with(".png") && !keep.contains(&name) {
                let _ = fs::remove_file(e.path());
                dirty = true;
            }
        }
    }
    let next_val = serde_json::Value::Object(next);
    if dirty || next_val != serde_json::Value::Object(old) {
        if let Ok(s) = serde_json::to_string(&next_val) {
            let _ = fs::write(&versions_path, s);
        }
    }
}

/// Writes the embedded emulator/config files into the game folder so the launcher
/// stays a single self-contained exe.
pub fn ensure_gc_setup(game_dir: &str) {
    ensure_gc_setup_for(game_dir, None, None, None, 20.0);
}

pub fn ensure_gc_setup_for(
    game_dir: &str,
    steam_id: Option<&str>,
    account_name: Option<&str>,
    display_name: Option<&str>,
    avatar_hue: f64,
) {
    let gd = Path::new(game_dir);
    #[cfg(target_os = "windows")]
    {
        let _ = write_bytes_if_diff(&gd.join("bin").join("steam_api.dll"), EMBED_STEAM_API);
        let _ = write_bytes_if_diff(&gd.join("mcl_gc.dll"), EMBED_GC_DLL);
        let _ = write_bytes_if_diff(&gd.join("mcl_launch.exe"), EMBED_LAUNCH_EXE);
        // Windows 7: Goldberg's steam_api.dll statically imports XINPUT1_4.dll (Windows 8+).
        // If the OS has no xinput1_4.dll, drop our stub next to hl2.exe (and in bin/).
        let sys_root = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".to_string());
        let has_system_xinput = Path::new(&sys_root).join("System32").join("xinput1_4.dll").is_file();
        let shim_root = gd.join("xinput1_4.dll");
        let shim_bin = gd.join("bin").join("xinput1_4.dll");
        if has_system_xinput {
            for p in [shim_root, shim_bin] {
                if fs::read(&p).ok().as_deref() == Some(EMBED_XINPUT_SHIM) {
                    let _ = fs::remove_file(&p);
                }
            }
        } else {
            let _ = write_bytes_if_diff(&shim_root, EMBED_XINPUT_SHIM);
            let _ = write_bytes_if_diff(&shim_bin, EMBED_XINPUT_SHIM);
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = write_bytes_if_diff(&gd.join("bin").join("libsteam_api.so"), EMBED_STEAM_API);
    }
    let gc_json = r#"{"gc_profile":"tf2","gc_version":20150818}"#;
    // enable_account_avatar=1 is required by Goldberg: since a recent version the avatar
    // feature is disabled by default and returns blank images for every player.
    let main_ini = "[main::connectivity]\ndisable_lan_only=1\n[main::general]\nmatchmaking_server_list_actual_type=1\nmatchmaking_server_details_via_source_query=1\nenable_account_avatar=1\n";
    let sid = steam_id.filter(|s| !s.is_empty()).unwrap_or("76561198000000440");
    let root = save_root(game_dir, sid);
    let save_path = root.display().to_string().replace('\\', "/");
    // In-game persona name: display name from the profile (falls back to login).
    let aname = display_name
        .filter(|s| !s.trim().is_empty())
        .or_else(|| account_name.filter(|s| !s.is_empty()))
        .unwrap_or("MannCoPlayer");
    let user_ini = format!(
        "[user::general]\naccount_name={}\naccount_steamid={}\nlanguage=russian\n[user::saves]\nlocal_save_path={}\n",
        aname.replace(['\r', '\n'], " ").trim(),
        sid,
        save_path
    );
    for sd in [gd.join("steam_settings"), gd.join("bin").join("steam_settings")] {
        let _ = fs::create_dir_all(&sd);
        let _ = fs::write(sd.join("steam_appid.txt"), "440");
        let _ = fs::write(sd.join("gc.json"), gc_json);
        let _ = fs::write(sd.join("configs.main.ini"), main_ini);
        let _ = fs::write(sd.join("configs.user.ini"), &user_ini);
        #[cfg(not(target_os = "windows"))]
        {
            // TF2 2015 asks for the old ISteamClient017 vtable layout; Goldberg's default
            // export is SteamClient023, which shifts methods and crashes the game.
            let _ = fs::write(sd.join("steam_interfaces.txt"), "SteamClient017\n");
        }
        // Old installs might have a stale copy here -> GSE would LoadLibrary it and the
        // hook DLL would be loaded twice (second copy swallows GC hooks). Remove it.
        let stale = sd.join("load_dlls").join("mcl_gc.dll");
        if stale.exists() {
            let _ = fs::remove_file(&stale);
        }
    }
    let _ = fs::create_dir_all(root.join("440"));
    let _ = fs::create_dir_all(root.join("7").join("remote"));
    let _ = fs::create_dir_all(root.join("settings"));
    let _ = write_avatar(game_dir, sid, avatar_hue);
    // Default avatar for other players (Goldberg's `account_avatar_default.png`):
    // shown for players who have not uploaded a custom avatar.
    if let Some(png) = avatar_png_bytes(26.0, 128) {
        let _ = write_bytes_if_diff(&root.join("settings").join("account_avatar_default.png"), &png);
    }
}

const GC_DEFINDEX: &[(&str, u32)] = &[
    ("force-a-nature", 45), ("direct-hit", 127), ("backburner", 40), ("natascha", 41),
    ("scottish-resistance", 130), ("huntsman", 56), ("kritzkrieg", 35), ("ambassador", 61),
    ("frontier-justice", 141), ("degreaser", 215), ("market-gardener", 416), ("axtinguisher", 38),
    ("ubersaw", 37), ("black-box", 228), ("reserve-shooter", 415), ("tomislav", 424),
    ("soda-popper", 448), ("shortstop", 220), ("widowmaker", 527), ("loose-cannon", 996),
    ("iron-bomber", 1151), ("holiday-punch", 656), ("mann-co-cap", 261), ("ghastly-gibus", 116),
    ("pyrovision-goggles", 744), ("googly-gazer", 389), ("tough-guys-toque", 97), ("ebenezer", 675),
    ("alien-swarm-parasite", 189), ("camera-beard", 103), ("physicians-procedure-mask", 144),
    ("professors-peculiarity", 384), ("team-captain", 378), ("bills-hat", 126), ("killers-kabuto", 359),
    ("modest-pile-of-hat", 139), ("soldiers-stash", 54), ("hound-dog", 145), ("officers-ushanka", 96),
    ("prussian-pickelhaube", 50), ("vintage-tyrolean", 101), ("masters-yellow-belt", 110),
];

/// Sync the account inventory from the backend into Goldberg's GC items file
/// (`gse_saves/<steamid>/440/items.json`). Equip states come from the backend profile
/// (`/api/loadout/sync`), so every account gets only its own loadout.
pub fn sync_gc_items(game_dir: &str, token: Option<&str>, steam_id: &str) {
    let root = save_root(game_dir, steam_id);
    // In-game server browser list (Goldberg reads these files for Internet/Favorites/History tabs).
    let sdir = root.join("7").join("remote");
    let _ = fs::create_dir_all(&sdir);
    let servers = "178.20.46.39:27117\n178.20.46.39:27130\n178.20.46.39:27118\n178.20.46.39:27131\n178.20.46.39:27132\n178.20.46.39:27119\n178.20.46.39:27133\n178.20.46.39:27134\n";
    for name in ["serverbrowser.txt", "serverbrowser_favorites.txt", "serverbrowser_history.txt"] {
        let _ = fs::write(sdir.join(name), servers);
    }
    let token = match token { Some(t) if !t.is_empty() => t, _ => return };
    let inv = match api::get_json::<Vec<api::InvItem>>(Some(token), "/api/inventory") {
        Ok(v) => v,
        Err(_) => return,
    };
    let equip_map: serde_json::Map<String, serde_json::Value> =
        api::get_json::<serde_json::Value>(Some(token), "/api/loadout/sync").ok()
            .and_then(|v| v.get("equip").and_then(|e| e.as_object()).cloned())
            .unwrap_or_default();
    let dir = root.join("440");
    let _ = fs::create_dir_all(&dir);
    let path = dir.join("items.json");
    let old: serde_json::Map<String, serde_json::Value> = fs::read_to_string(&path).ok()
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default();
    let mut next_pos = 1u64;
    let mut out = serde_json::Map::new();
    // TF2 2015 shows at most 40 backpack pages = 2000 slots. Put weapons, taunts,
    // tools, hats and misc first so every non-cosmetic item is visible; excess
    // cosmetic variants go past slot 2000.
    let kind_rank = |k: &str| -> u8 {
        match k {
            "weapon" => 0,
            "taunt" => 1,
            "tool" => 2,
            "hat" => 3,
            "other" => 4,
            "cosmetic" => 5,
            _ => 6,
        }
    };
    let mut ordered: Vec<&api::InvItem> = inv.iter().collect();
    ordered.sort_by_key(|it| (kind_rank(&it.kind), it.id));
    for it in ordered.iter() {
        let def = match it.defindex {
            Some(d) => d as u64,
            None => match GC_DEFINDEX.iter().find(|(k, _)| *k == it.item_key) {
                Some((_, d)) => *d as u64,
                None => continue,
            },
        };
        let key = it.id.to_string();
        let same = old.get(&key).and_then(|v| v.as_object())
            .filter(|m| m.get("definition").and_then(|x| x.as_u64()) == Some(def))
            .cloned();
        let mut e = same.unwrap_or_default();
        e.entry("definition").or_insert(json!(def));
        e.entry("level").or_insert(json!(1));
        e.insert("quality".into(), json!(6)); // TF2 quality 6 = Unique
        e.entry("quantity").or_insert(json!(1));
        e.entry("flags").or_insert(json!(0));
        e.entry("origin").or_insert(json!(0));
        e.entry("original_id").or_insert(json!(0));
        e.entry("style").or_insert(json!(0));
        e.entry("custom_name").or_insert(json!(""));
        e.entry("custom_desc").or_insert(json!(""));
        // Equip states: backend profile is the source of truth for this account.
        if let Some(st) = equip_map.get(&key) {
            if st.as_array().map(|a| !a.is_empty()).unwrap_or(false) {
                e.insert("equip_states".into(), st.clone());
            } else {
                e.remove("equip_states");
            }
        } else {
            e.remove("equip_states");
        }
        // IMPORTANT: Goldberg drops the whole inventory if inventory_pos has the high bit set.
        e.insert("inventory_pos".into(), json!(next_pos));
        next_pos += 1;
        out.insert(key, serde_json::Value::Object(e));
    }
    if let Ok(s) = serde_json::to_string_pretty(&serde_json::Value::Object(out)) {
        let _ = fs::write(&path, s);
    }
}

pub fn launch_game(game_dir: &str, token: Option<&str>) -> Result<(), String> {
    launch_game_at(game_dir, token, SERVER_ADDR)
}

pub fn launch_game_at(game_dir: &str, token: Option<&str>, server_addr: &str) -> Result<(), String> {
    let gd = PathBuf::from(game_dir);
    if !gd.is_dir() {
        return Err("Папка игры не найдена".into());
    }
    if is_game_running() {
        return Err("Игра уже запущена".into());
    }
    let me = token.and_then(|t| api::get_json::<api::Me>(Some(t), "/api/me").ok());
    ensure_gc_setup_for(
        game_dir,
        me.as_ref().map(|m| m.steam_id.as_str()),
        me.as_ref().map(|m| m.username.as_str()),
        me.as_ref().map(|m| m.display_name.as_str()),
        me.as_ref().map(|m| m.avatar_hue).unwrap_or(20.0),
    );
    let sid = me.as_ref().map(|m| m.steam_id.clone()).unwrap_or_else(|| "76561198000000440".to_string());
    sync_gc_items(game_dir, token, &sid);
    if let Some(m) = &me {
        refresh_game_avatar(game_dir, m.id, &sid, m.avatar_hue, m.avatar_updated);
    }
    sync_game_avatars(game_dir, &sid);

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        let helper = gd.join("mcl_launch.exe");
        let hl2 = gd.join("hl2.exe");
        let dx = load_dxlevel();
        let args = if dx.is_empty() {
            "-appid 440 -game tf -steam -novid".to_string()
        } else {
            format!("-appid 440 -game tf -steam -novid -dxlevel {}", dx)
        };
        let (exe, args) = if helper.is_file() && hl2.is_file() {
            (helper, args)
        } else if hl2.is_file() {
            (hl2, args)
        } else {
            return Err("В папке нет hl2.exe — скачай файлы игры".into());
        };
        let q = |s: &str| s.replace('\'', "''");
        let ps = format!(
            "try {{ Start-Process -FilePath '{}' -ArgumentList '{}' -WorkingDirectory '{}' -ErrorAction Stop; exit 0 }} catch {{ Write-Output $_.Exception.Message; exit 1 }}",
            q(&exe.display().to_string()),
            q(&args),
            q(&gd.display().to_string())
        );
        let out = std::process::Command::new("powershell")
            .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &ps])
            .creation_flags(0x08000000)
            .output()
            .map_err(|e| e.to_string())?;
        if !out.status.success() {
            return Err(format!(
                "Не удалось запустить игру: {}",
                String::from_utf8_lossy(&out.stdout).trim()
            ));
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        use std::os::unix::fs::PermissionsExt;
        let script = gd.join("hl2.sh");
        let exe = gd.join("hl2_linux");
        if !script.is_file() && !exe.is_file() {
            return Err("В папке нет hl2_linux — скачай файлы игры".into());
        }
        ensure_linux_x11_display()?;
        if script.is_file() {
            let _ = fs::set_permissions(&script, fs::Permissions::from_mode(0o755));
        }
        if exe.is_file() {
            let _ = fs::set_permissions(&exe, fs::Permissions::from_mode(0o755));
        }
        let use_bundled = !system_linux32_usable(&gd);
        let mut cmd;
        if use_bundled {
            let loader = extract_linux32_runtime().ok_or_else(|| {
                "Не удалось распаковать встроенный 32-битный runtime (linux32) в папку данных лаунчера".to_string()
            })?;
            let base = loader.parent().unwrap().to_path_buf();
            let libpath = format!("{}:{}", base.join("libs").display(), gd.join("bin").display());
            cmd = std::process::Command::new("bash");
            cmd.arg("-c")
                .arg("ulimit -n 2048 2>/dev/null; exec \"$0\" --inhibit-cache --library-path \"$1\" \"$2\" -game tf -steam -novid")
                .arg(&loader)
                .arg(&libpath)
                .arg(&exe);
            cmd.env("LIBGL_ALWAYS_SOFTWARE", "1");
            cmd.env("GALLIUM_DRIVER", "llvmpipe");
            cmd.env("LIBGL_DRIVERS_PATH", base.join("dri").display().to_string());
            cmd.env("MESA_LOADER_DRIVER_OVERRIDE", "swrast");
        } else if script.is_file() {
            cmd = std::process::Command::new("bash");
            cmd.arg(&script);
            cmd.args(["-game", "tf", "-steam", "-novid"]);
        } else {
            cmd = std::process::Command::new(&exe);
            let old_ld = std::env::var("LD_LIBRARY_PATH").unwrap_or_default();
            let bin_dir = gd.join("bin");
            cmd.env("LD_LIBRARY_PATH", format!("{}:{}", bin_dir.display(), old_ld));
            cmd.args(["-game", "tf", "-steam", "-novid"]);
        }
        cmd.current_dir(&gd);
        cmd.env("SteamAppId", "440");
        cmd.env("SteamGameId", "440");
        cmd.env("SDL_VIDEODRIVER", "x11");
        cmd.env("__GL_THREADED_OPTIMIZATIONS", "1");
        cmd.stdin(std::process::Stdio::null());
        let log_path = data_dir().join("game_launch.log");
        if let Ok(f) = fs::File::create(&log_path) {
            if let Ok(f2) = f.try_clone() {
                cmd.stdout(std::process::Stdio::from(f2));
            }
            cmd.stderr(std::process::Stdio::from(f));
        }
        {
            use std::os::unix::process::CommandExt;
            cmd.process_group(0);
        }
        let mut child = cmd.spawn().map_err(|e| format!("Не удалось запустить игру: {}", e))?;
        std::thread::sleep(std::time::Duration::from_millis(1500));
        if let Ok(Some(status)) = child.try_wait() {
            let tail = fs::read_to_string(&log_path).unwrap_or_default();
            let lines: Vec<&str> = tail.lines().filter(|l| !l.trim().is_empty()).collect();
            let last = lines.iter().rev().take(6).cloned().collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join(" | ");
            return Err(format!(
                "Игра завершилась сразу после запуска ({}).{}",
                status,
                if last.is_empty() { String::new() } else { format!(" Лог: {}", last) }
            ));
        }
    }

    spawn_background_watcher();
    Ok(())
}

#[cfg(not(target_os = "windows"))]
const EMBED_XWAYLAND_ZIP: &[u8] = include_bytes!("../assets/linux/xwayland.zip");

/// Extracts the bundled Xwayland (with its libraries) into the launcher data folder.
#[cfg(not(target_os = "windows"))]
pub fn extract_bundled_xwayland() -> Option<PathBuf> {
    let dir = data_dir().join("xwayland");
    let bin = dir.join("Xwayland");
    if bin.is_file() {
        return Some(bin);
    }
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).ok()?;
    let cursor = std::io::Cursor::new(EMBED_XWAYLAND_ZIP);
    let mut archive = zip::ZipArchive::new(cursor).ok()?;
    for i in 0..archive.len() {
        let mut f = archive.by_index(i).ok()?;
        let name = f.name().to_string();
        if name.is_empty() || name.starts_with('/') || name.contains("..") {
            continue;
        }
        let out = dir.join(&name);
        if let Some(parent) = out.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let mut w = fs::File::create(&out).ok()?;
        std::io::copy(&mut f, &mut w).ok()?;
    }
    use std::os::unix::fs::PermissionsExt;
    let _ = fs::set_permissions(&bin, fs::Permissions::from_mode(0o755));
    if let Ok(rd) = fs::read_dir(dir.join("libs")) {
        for e in rd.flatten() {
            let _ = fs::set_permissions(e.path(), fs::Permissions::from_mode(0o644));
        }
    }
    if bin.is_file() {
        Some(bin)
    } else {
        None
    }
}

#[cfg(not(target_os = "windows"))]
fn try_start_xwayland(cand: &Path, bundled: bool, n: u32) -> bool {
    let sock = format!("/tmp/.X11-unix/X{}", n);
    if Path::new(&sock).exists() {
        return false;
    }
    let _ = fs::create_dir_all("/tmp/.X11-unix");
    let _ = fs::remove_file(format!("/tmp/.X{}-lock", n));
    let mut c = std::process::Command::new(cand);
    c.arg(format!(":{}", n))
        .arg("-rootless")
        .arg("-noreset")
        .stdin(std::process::Stdio::null());
    let log = data_dir().join("xwayland.log");
    if let Ok(f) = fs::OpenOptions::new().create(true).append(true).open(&log) {
        if let Ok(f2) = f.try_clone() {
            c.stdout(std::process::Stdio::from(f2));
        }
        c.stderr(std::process::Stdio::from(f));
    }
    if bundled {
        if let Some(libs) = cand.parent().map(|p| p.join("libs")) {
            let old = std::env::var("LD_LIBRARY_PATH").unwrap_or_default();
            let lp = if old.is_empty() {
                libs.display().to_string()
            } else {
                format!("{}:{}", libs.display(), old)
            };
            c.env("LD_LIBRARY_PATH", lp);
        }
    }
    if let Ok(mut child) = c.spawn() {
        for _ in 0..25 {
            std::thread::sleep(std::time::Duration::from_millis(100));
            if Path::new(&sock).exists() {
                std::mem::forget(child);
                return true;
            }
        }
        let _ = child.kill();
    }
    false
}

#[cfg(not(target_os = "windows"))]
fn ensure_linux_x11_display() -> Result<(), String> {
    let socket_ok = |d: &str| -> bool {
        let d = d.trim();
        if d.is_empty() {
            return false;
        }
        if !d.starts_with(':') {
            return true;
        }
        let num = d.trim_start_matches(':').split('.').next().unwrap_or("");
        if num.is_empty() || !num.chars().all(|c| c.is_ascii_digit()) {
            return false;
        }
        Path::new(&format!("/tmp/.X11-unix/X{}", num)).exists()
    };
    if let Ok(d) = std::env::var("DISPLAY") {
        if socket_ok(&d) {
            return Ok(());
        }
    }
    let mut found: Option<u32> = None;
    if let Ok(rd) = fs::read_dir("/tmp/.X11-unix") {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if let Some(n) = name.strip_prefix('X').and_then(|s| s.parse::<u32>().ok()) {
                if found.map(|f| n < f).unwrap_or(true) {
                    found = Some(n);
                }
            }
        }
    }
    if let Some(n) = found {
        std::env::set_var("DISPLAY", format!(":{}", n));
        return Ok(());
    }
    // Wayland without an X11 display: start Xwayland ourselves (system one or the bundled copy).
    if std::env::var("WAYLAND_DISPLAY").ok().filter(|s| !s.is_empty()).is_some()
        || std::env::var("XDG_SESSION_TYPE").map(|s| s.eq_ignore_ascii_case("wayland")).unwrap_or(false)
    {
        let mut candidates: Vec<(PathBuf, bool)> = Vec::new();
        for p in ["/usr/bin/Xwayland", "/usr/libexec/Xwayland", "/usr/lib/Xwayland"] {
            if Path::new(p).is_file() {
                candidates.push((PathBuf::from(p), false));
            }
        }
        if let Some(b) = extract_bundled_xwayland() {
            candidates.push((b, true));
        }
        let mut free_n: Option<u32> = None;
        for n in 90u32..=120 {
            if !Path::new(&format!("/tmp/.X11-unix/X{}", n)).exists() {
                free_n = Some(n);
                break;
            }
        }
        if let Some(n) = free_n {
            for (cand, bundled) in candidates {
                if try_start_xwayland(&cand, bundled, n) {
                    std::env::set_var("DISPLAY", format!(":{}", n));
                    return Ok(());
                }
            }
        }
    }
    Err("Не найден X11/XWayland-дисплей (DISPLAY не задан). TF2 2015 работает только через X11: включите XWayland (пакет xorg-xwayland / xwayland / xorg-x11-server-Xwayland) или войдите в X11-сессию. Подробности запуска: xwayland.log и game_launch.log в папке данных лаунчера.".into())
}

#[cfg(not(target_os = "windows"))]
const EMBED_LINUX32_ZIP: &[u8] = include_bytes!("../assets/linux/linux32_runtime.zip");

/// Extracts the bundled 32-bit runtime (glibc loader, X11, Mesa llvmpipe, audio libs)
/// into the launcher data folder. Returns the path to the bundled `ld-linux.so.2`.
#[cfg(not(target_os = "windows"))]
pub fn extract_linux32_runtime() -> Option<PathBuf> {
    let base = data_dir().join("linux32");
    let loader = base.join("ld-linux.so.2");
    let libc = base.join("libs").join("libc.so.6");
    let swrast = base.join("dri").join("swrast_dri.so");
    if loader.is_file() && libc.is_file() && swrast.is_file() {
        return Some(loader);
    }
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).ok()?;
    let cursor = std::io::Cursor::new(EMBED_LINUX32_ZIP);
    let mut archive = zip::ZipArchive::new(cursor).ok()?;
    for i in 0..archive.len() {
        let mut f = archive.by_index(i).ok()?;
        let name = f.name().to_string();
        if name.is_empty() || name.starts_with('/') || name.contains("..") {
            continue;
        }
        let out = base.join(&name);
        if let Some(parent) = out.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let mut w = fs::File::create(&out).ok()?;
        std::io::copy(&mut f, &mut w).ok()?;
    }
    use std::os::unix::fs::PermissionsExt;
    let _ = fs::set_permissions(&loader, fs::Permissions::from_mode(0o755));
    for d in [base.join("libs"), base.join("dri")] {
        if let Ok(rd) = fs::read_dir(&d) {
            for e in rd.flatten() {
                let _ = fs::set_permissions(e.path(), fs::Permissions::from_mode(0o644));
            }
        }
    }
    if loader.is_file() && libc.is_file() && swrast.is_file() {
        Some(loader)
    } else {
        None
    }
}

/// True when the host already has a complete 32-bit runtime (glibc loader, X11, GL, etc.)
#[cfg(not(target_os = "windows"))]
fn system_linux32_usable(gd: &Path) -> bool {
    let loader_ok = [
        "/lib/ld-linux.so.2",
        "/lib32/ld-linux.so.2",
        "/lib/i386-linux-gnu/ld-linux.so.2",
        "/libx32/ld-linux.so.2",
    ]
    .iter()
    .any(|p| Path::new(p).exists());
    if !loader_ok {
        return false;
    }
    if !missing_linux_libs(gd).is_empty() {
        return false;
    }
    let dirs = [
        "/usr/lib/i386-linux-gnu",
        "/lib/i386-linux-gnu",
        "/usr/lib32",
        "/lib32",
        "/usr/lib",
        "/lib",
    ];
    let has = |name: &str| dirs.iter().any(|d| Path::new(d).join(name).exists());
    has("libGL.so.1") && has("libX11.so.6")
}

/// Spawns a detached `--watch` helper process that keeps syncing loadout and play
/// time even if the launcher window is closed while TF2 is running.
pub fn spawn_background_watcher() -> bool {
    let Ok(exe) = std::env::current_exe() else { return false; };
    let dir = data_dir();
    let _ = fs::create_dir_all(&dir);
    // Run the watcher from a copy in the data folder so the main launcher exe
    // is not locked and auto-update can still replace it.
    let helper = dir.join(format!("mcl-watch-{}{}", crate::LAUNCHER_VERSION, std::env::consts::EXE_SUFFIX));
    if !helper.exists() {
        if fs::copy(&exe, &helper).is_err() {
            return false;
        }
        #[cfg(not(target_os = "windows"))]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&helper, fs::Permissions::from_mode(0o755));
        }
    }
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        std::process::Command::new(&helper)
            .arg("--watch")
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .creation_flags(0x08000000)
            .spawn()
            .is_ok()
    }
    #[cfg(not(target_os = "windows"))]
    {
        use std::os::unix::process::CommandExt;
        std::process::Command::new(&helper)
            .arg("--watch")
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .process_group(0)
            .spawn()
            .is_ok()
    }
}

#[cfg(not(target_os = "windows"))]
fn elf32_interp(path: &Path) -> Option<String> {
    let data = fs::read(path).ok()?;
    if data.len() < 0x40 || &data[0..4] != b"\x7fELF" || data[4] != 1 {
        return None;
    }
    let phoff = u32::from_le_bytes(data[0x1C..0x20].try_into().ok()?) as usize;
    let phentsize = u16::from_le_bytes(data[0x2A..0x2C].try_into().ok()?) as usize;
    let phnum = u16::from_le_bytes(data[0x2C..0x2E].try_into().ok()?) as usize;
    for i in 0..phnum {
        let off = phoff + i * phentsize;
        if off + 32 > data.len() {
            break;
        }
        let p_type = u32::from_le_bytes(data[off..off + 4].try_into().ok()?);
        if p_type == 3 {
            let p_offset = u32::from_le_bytes(data[off + 4..off + 8].try_into().ok()?) as usize;
            let p_filesz = u32::from_le_bytes(data[off + 16..off + 20].try_into().ok()?) as usize;
            if p_offset + p_filesz <= data.len() {
                let bytes = &data[p_offset..p_offset + p_filesz];
                let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
                return Some(String::from_utf8_lossy(&bytes[..end]).to_string());
            }
        }
    }
    None
}

#[cfg(not(target_os = "windows"))]
fn missing_linux_libs(gd: &Path) -> Vec<String> {
    let mut missing_interp: Vec<String> = Vec::new();
    for b in [gd.join("hl2_linux"), gd.join("tf/bin/client.so"), gd.join("tf/bin/server.so")] {
        if b.is_file() {
            if let Some(interp) = elf32_interp(&b) {
                if !interp.is_empty() && !Path::new(&interp).exists() {
                    let label = if interp.contains("ld-linux") {
                        "ld-linux.so.2 (32-битная glibc)".to_string()
                    } else {
                        interp.clone()
                    };
                    if !missing_interp.contains(&label) {
                        missing_interp.push(label);
                    }
                }
            }
        }
    }
    let mut bins: Vec<PathBuf> = vec![gd.join("hl2_linux"), gd.join("tf/bin/client.so"), gd.join("tf/bin/server.so")];
    for dir in [gd.join("bin"), gd.join("tf/bin")] {
        if let Ok(rd) = fs::read_dir(&dir) {
            for e in rd.flatten() {
                let p = e.path();
                if p.extension().and_then(|x| x.to_str()) == Some("so") {
                    bins.push(p);
                }
            }
        }
    }
    let ld = gd.join("bin");
    let mut missing: Vec<String> = missing_interp;
    for b in bins {
        if !b.is_file() {
            continue;
        }
        let out = match std::process::Command::new("ldd")
            .arg(&b)
            .env("LD_LIBRARY_PATH", &ld)
            .output()
        {
            Ok(o) => o,
            Err(_) => return missing,
        };
        for line in String::from_utf8_lossy(&out.stdout).lines() {
            if line.contains("not found") {
                if let Some(name) = line.trim().split_whitespace().next() {
                    let name = name.to_string();
                    if !name.is_empty() && !missing.contains(&name) {
                        missing.push(name);
                    }
                }
            }
        }
    }
    missing
}

/// Extract current equip states from this account's Goldberg items.json.
pub fn equip_map_from_items_file(game_dir: &str, steam_id: &str) -> Option<serde_json::Value> {
    let path = save_root(game_dir, steam_id).join("440").join("items.json");
    let txt = fs::read_to_string(&path).ok()?;
    let v: serde_json::Value = serde_json::from_str(&txt).ok()?;
    let obj = v.as_object()?;
    let mut out = serde_json::Map::new();
    for (k, it) in obj {
        if let Some(states) = it.get("equip_states").and_then(|s| s.as_array()) {
            if !states.is_empty() {
                out.insert(k.clone(), serde_json::Value::Array(states.clone()));
            }
        }
    }
    Some(serde_json::Value::Object(out))
}

/// Reads account_steamid from the steam_settings that were written at the last game launch:
/// tells us which account the currently running hl2.exe actually belongs to.
pub fn active_game_steamid(game_dir: &str) -> Option<String> {
    let txt = fs::read_to_string(Path::new(game_dir).join("steam_settings").join("configs.user.ini")).ok()?;
    for line in txt.lines() {
        if let Some(v) = line.strip_prefix("account_steamid=") {
            let v = v.trim();
            if !v.is_empty() {
                return Some(v.to_string());
            }
        }
    }
    None
}

pub fn sync_loadout(game_dir: &str, token: &str, steam_id: &str) -> Result<usize, String> {
    let equip = equip_map_from_items_file(game_dir, steam_id).unwrap_or_else(|| serde_json::json!({}));
    let n = equip.as_object().map(|m| m.len()).unwrap_or(0);
    api::post_json::<serde_json::Value>(
        Some(token),
        "/api/loadout/sync",
        serde_json::json!({ "equip": equip }),
    )?;
    Ok(n)
}

static WATCHER_STARTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static WATCHER_TOKEN: std::sync::OnceLock<std::sync::Mutex<(Option<String>, Option<String>)>> = std::sync::OnceLock::new();

fn watcher_slot() -> &'static std::sync::Mutex<(Option<String>, Option<String>)> {
    WATCHER_TOKEN.get_or_init(|| std::sync::Mutex::new((None, None)))
}

pub fn set_watcher_token(token: Option<String>) {
    let slot = watcher_slot();
    if let Ok(mut g) = slot.lock() {
        g.0 = token.filter(|t| !t.is_empty());
    }
}

pub fn set_watcher_identity(token: Option<String>, steam_id: Option<String>) {
    let slot = watcher_slot();
    if let Ok(mut g) = slot.lock() {
        g.0 = token.filter(|t| !t.is_empty());
        if g.1.is_none() { g.1 = steam_id.filter(|s| !s.is_empty()); }
    }
}

pub fn clear_watcher_token() {
    let slot = watcher_slot();
    if let Ok(mut g) = slot.lock() {
        g.0 = None;
    }
}

/// Watches THIS account's items.json while TF2 runs and uploads equip states to the backend.
/// Only syncs when the running game's configs belong to the same SteamID as the launcher
/// session (so another account launched on the same PC cannot overwrite this profile's loadout).
pub fn spawn_loadout_watcher(token: Option<String>, _game_dir: String, steam_id: Option<String>) {
    set_watcher_identity(token, steam_id);
    if WATCHER_STARTED.swap(true, std::sync::atomic::Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(move || loop {
        while !is_game_running() {
            std::thread::sleep(std::time::Duration::from_millis(800));
        }
        let gd = load_game_dir();
        let mut cur_path: Option<PathBuf> = None;
        let mut last_sig: Option<(u128, u64)> = None;
        let mut last_sent: Option<(String, String, String)> = None;
        let mut next_hb = std::time::Instant::now() + std::time::Duration::from_secs(30);
        while is_game_running() {
            let (tk, sid): (Option<String>, Option<String>) = watcher_slot().lock().ok().map(|g| g.clone()).unwrap_or((None, None));
            // Is the running game actually launched for this launcher account?
            let mine = match (&tk, &sid) {
                (Some(_), Some(s)) => active_game_steamid(&gd).as_deref() == Some(s.as_str()),
                _ => false,
            };
            if !mine {
                std::thread::sleep(std::time::Duration::from_millis(700));
                continue;
            }
            let tk = tk.unwrap();
            let sid = sid.unwrap();
            let path = save_root(&gd, &sid).join("440").join("items.json");
            if cur_path.as_deref() != Some(path.as_path()) {
                cur_path = Some(path.clone());
                last_sig = None;
                last_sent = None;
            }
            // active play rewards: +10 tokens and a random drop per hour of play
            if std::time::Instant::now() >= next_hb {
                next_hb = std::time::Instant::now() + std::time::Duration::from_secs(30);
                let _ = api::post_json::<serde_json::Value>(
                    Some(&tk),
                    "/api/play/heartbeat",
                    serde_json::json!({ "seconds": 30 }),
                );
            }
            let sig = fs::metadata(&path).ok().and_then(|m| {
                let t = m.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_nanos();
                Some((t, m.len()))
            });
            if sig.is_some() && sig != last_sig {
                if let Some(equip) = equip_map_from_items_file(&gd, &sid) {
                    last_sig = sig;
                    let s = equip.to_string();
                    let already = last_sent.as_ref().map(|(t, id, e)| t == &tk && id == &sid && e == &s).unwrap_or(false);
                    if !already {
                        let res = api::post_json::<serde_json::Value>(
                            Some(&tk),
                            "/api/loadout/sync",
                            serde_json::json!({ "equip": equip }),
                        );
                        if res.is_ok() {
                            last_sent = Some((tk.clone(), sid.clone(), s));
                        }
                    }
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(700));
        }
        std::thread::sleep(std::time::Duration::from_millis(600));
    });
}

pub fn open_folder(path: &str) {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        let _ = std::process::Command::new("explorer")
            .arg(path)
            .creation_flags(0x08000000)
            .spawn();
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = std::process::Command::new("xdg-open").arg(path).spawn();
    }
}
