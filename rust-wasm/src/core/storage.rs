use serde::{de::DeserializeOwned, Deserialize, Serialize};

pub const KEY_SEEN: &str = "kz.seen";
pub const KEY_WELCOME: &str = "kz.welcome";
pub const KEY_VOLUME: &str = "kz.volume";
pub const KEY_TOD: &str = "kz.tod";
pub const KEY_EGGS: &str = "kz.room.eggs";
pub const KEY_MINES_BEST: &str = "khush-mines-best";
pub const KEY_SNAKE_BEST: &str = "khush-snake-best";
pub const KEY_TYPER_BEST: &str = "khush-typer-best";
pub const KEY_INBOX_BEST: &str = "khush-inbox-best";
pub const KEY_PINBALL_HI: &str = "khush-pinball-hi";
pub const KEY_SOLITAIRE_STATS: &str = "khush-solitaire-stats";
pub const KEY_REVERSI_STATS: &str = "khush-reversi-stats";

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct VolumePrefs {
    pub v: f64,
    pub m: bool,
}

impl Default for VolumePrefs {
    fn default() -> Self {
        Self { v: 0.7, m: false }
    }
}

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

pub fn get_str(key: &str) -> Option<String> {
    storage()?.get_item(key).ok().flatten()
}

pub fn set_str(key: &str, value: &str) {
    if let Some(s) = storage() {
        let _ = s.set_item(key, value);
    }
}

pub fn get_json<T: DeserializeOwned>(key: &str) -> Option<T> {
    let raw = get_str(key)?;
    serde_json::from_str(&raw).ok()
}

pub fn set_json<T: Serialize>(key: &str, value: &T) {
    if let Ok(raw) = serde_json::to_string(value) {
        set_str(key, &raw);
    }
}

pub fn get_u32(key: &str) -> u32 {
    get_str(key)
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(0)
}

pub fn set_u32_max(key: &str, val: u32) -> u32 {
    let cur = get_u32(key);
    let best = cur.max(val);
    set_str(key, &best.to_string());
    best
}

pub fn get_eggs() -> Vec<String> {
    get_json::<Vec<String>>(KEY_EGGS).unwrap_or_default()
}

pub fn record_egg(id: &str) -> Vec<String> {
    let mut eggs = get_eggs();
    if !eggs.iter().any(|e| e == id) {
        eggs.push(id.to_string());
        set_json(KEY_EGGS, &eggs);
    }
    eggs
}
