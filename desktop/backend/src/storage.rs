use serde::de::DeserializeOwned;
use serde::Serialize;
use std::fs;
use std::path::PathBuf;

/// Returns the local Veyra configuration directory (e.g. %APPDATA%\Veyra on Windows).
pub fn veyra_data_dir() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .or_else(|| std::env::var_os("XDG_CONFIG_HOME"))
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));
    let dir = base.join("Veyra");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn load_json<T: DeserializeOwned>(filename: &str) -> Option<T> {
    let path = veyra_data_dir().join(filename);
    let text = fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

pub fn save_json<T: Serialize>(filename: &str, value: &T) -> Result<(), String> {
    let path = veyra_data_dir().join(filename);
    let text = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    fs::write(path, text).map_err(|e| e.to_string())
}
