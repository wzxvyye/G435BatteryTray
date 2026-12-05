use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Debug)]
pub struct PersistedSample {
    pub ts_ms: u64,
    pub percent: u8,
    pub mv: u16,
}

fn dir() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("g435-tray")
}

fn sample_path() -> PathBuf { dir().join("last.txt") }
fn config_path() -> PathBuf { dir().join("config.txt") }

pub fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as u64
}

pub fn load() -> Option<PersistedSample> {
    let s = fs::read_to_string(sample_path()).ok()?;
    let mut ts_ms = None;
    let mut percent = None;
    let mut mv = None;
    for line in s.lines() {
        let (k, v) = line.split_once('=')?;
        match k.trim() {
            "ts_ms" => ts_ms = v.trim().parse().ok(),
            "percent" => percent = v.trim().parse().ok(),
            "mv" => mv = v.trim().parse().ok(),
            _ => {}
        }
    }
    Some(PersistedSample { ts_ms: ts_ms?, percent: percent?, mv: mv? })
}

pub fn save(percent: u8, mv: u16) {
    let p = sample_path();
    if let Some(parent) = p.parent() { let _ = fs::create_dir_all(parent); }
    let _ = fs::write(p, format!("ts_ms={}\npercent={}\nmv={}\n", now_ms(), percent, mv));
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang { En, Ru }

impl Lang {
    pub fn code(self) -> &'static str { match self { Lang::En => "en", Lang::Ru => "ru" } }
    pub fn from_code(s: &str) -> Self { match s.trim().to_lowercase().as_str() { "ru" => Lang::Ru, _ => Lang::En } }
    pub fn label(self) -> &'static str { match self { Lang::En => "EN", Lang::Ru => "RU" } }
    pub fn toggle(self) -> Self { match self { Lang::En => Lang::Ru, Lang::Ru => Lang::En } }
}

pub fn load_lang() -> Lang {
    let s = match fs::read_to_string(config_path()) { Ok(s) => s, Err(_) => return Lang::En };
    for line in s.lines() {
        if let Some((k, v)) = line.split_once('=') {
            if k.trim() == "lang" { return Lang::from_code(v); }
        }
    }
    Lang::En
}

/// Low-battery notifications are on unless explicitly disabled.
pub fn load_notify() -> bool {
    let s = match fs::read_to_string(config_path()) { Ok(s) => s, Err(_) => return true };
    for line in s.lines() {
        if let Some((k, v)) = line.split_once('=') {
            if k.trim() == "notify" { return v.trim() != "0"; }
        }
    }
    true
}

pub fn save_config(lang: Lang, notify: bool) {
    let p = config_path();
    if let Some(parent) = p.parent() { let _ = fs::create_dir_all(parent); }
    let _ = fs::write(
        p,
        format!("lang={}\nnotify={}\n", lang.code(), if notify { 1 } else { 0 }),
    );
}

pub fn save_lang(lang: Lang) {
    save_config(lang, load_notify());
}

pub fn save_notify(notify: bool) {
    save_config(load_lang(), notify);
}
