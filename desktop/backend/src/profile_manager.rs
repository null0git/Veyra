use crate::storage::{load_json, save_json};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VeyraProfile {
    pub profile_id: String,
    pub application_name: String,
    pub window_match: String,
    pub theme: String,
    pub default_mode: String,
    pub deadzone: f32,
}

#[derive(Default)]
pub struct ProfileManager {
    profiles: HashMap<String, VeyraProfile>,
}

impl ProfileManager {
    pub fn load_or_default() -> Self {
        if let Some(list) = load_json::<Vec<VeyraProfile>>("profiles.json") {
            let mut map = HashMap::new();
            for p in list {
                map.insert(p.profile_id.clone(), p);
            }
            if !map.is_empty() {
                return Self { profiles: map };
            }
        }
        let mut mgr = Self::default();
        for p in starter_profiles() {
            mgr.register(p);
        }
        mgr
    }

    pub fn register(&mut self, profile: VeyraProfile) {
        self.profiles.insert(profile.profile_id.clone(), profile);
        let _ = self.persist();
    }

    pub fn remove(&mut self, id: &str) {
        self.profiles.remove(id);
        let _ = self.persist();
    }

    pub fn get(&self, id: &str) -> Option<&VeyraProfile> {
        self.profiles.get(id)
    }

    pub fn list(&self) -> Vec<VeyraProfile> {
        let mut out: Vec<VeyraProfile> = self.profiles.values().cloned().collect();
        out.sort_by(|a, b| a.application_name.cmp(&b.application_name));
        out
    }

    pub fn match_window(&self, title: &str) -> Option<VeyraProfile> {
        let lower = title.to_lowercase();
        self.profiles.values().find(|p| {
            !p.window_match.is_empty() && lower.contains(&p.window_match.to_lowercase())
        }).cloned()
    }

    fn persist(&self) -> Result<(), String> {
        save_json("profiles.json", &self.list())
    }
}

pub fn starter_profiles() -> Vec<VeyraProfile> {
    vec![
        VeyraProfile {
            profile_id: "default-gamepad".to_string(),
            application_name: "Universal Gamepad".to_string(),
            window_match: String::new(),
            theme: "midnight".to_string(),
            default_mode: "gamepad".to_string(),
            deadzone: 0.08,
        },
        VeyraProfile {
            profile_id: "forza-horizon".to_string(),
            application_name: "Forza Horizon / Racing".to_string(),
            window_match: "forza".to_string(),
            theme: "cyber".to_string(),
            default_mode: "racing_wheel".to_string(),
            deadzone: 0.04,
        },
        VeyraProfile {
            profile_id: "gta-v".to_string(),
            application_name: "Grand Theft Auto V".to_string(),
            window_match: "grand theft auto".to_string(),
            theme: "midnight".to_string(),
            default_mode: "gamepad".to_string(),
            deadzone: 0.08,
        },
        VeyraProfile {
            profile_id: "msfs".to_string(),
            application_name: "Flight Simulator".to_string(),
            window_match: "flight simulator".to_string(),
            theme: "tactical".to_string(),
            default_mode: "aircraft_cockpit".to_string(),
            deadzone: 0.05,
        },
        VeyraProfile {
            profile_id: "rdr2".to_string(),
            application_name: "Red Dead Redemption 2".to_string(),
            window_match: "red dead".to_string(),
            theme: "tactical".to_string(),
            default_mode: "horse_riding".to_string(),
            deadzone: 0.07,
        },
        VeyraProfile {
            profile_id: "ets2".to_string(),
            application_name: "Euro Truck Simulator 2".to_string(),
            window_match: "truck simulator".to_string(),
            theme: "midnight".to_string(),
            default_mode: "truck_sim".to_string(),
            deadzone: 0.03,
        },
        VeyraProfile {
            profile_id: "ppsspp".to_string(),
            application_name: "PPSSPP Emulator".to_string(),
            window_match: "ppsspp".to_string(),
            theme: "cyber".to_string(),
            default_mode: "gamepad".to_string(),
            deadzone: 0.10,
        },
        VeyraProfile {
            profile_id: "retroarch".to_string(),
            application_name: "RetroArch Emulator".to_string(),
            window_match: "retroarch".to_string(),
            theme: "midnight".to_string(),
            default_mode: "gamepad".to_string(),
            deadzone: 0.10,
        },
    ]
}

/// Reads the real active foreground window title on Windows for auto-switching profiles.
pub fn active_window_title() -> Option<String> {
    #[cfg(target_os = "windows")]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowTextW};
        unsafe {
            let hwnd = GetForegroundWindow();
            if hwnd.is_null() {
                return None;
            }
            let mut buf = [0u16; 256];
            let len = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
            if len > 0 {
                return Some(String::from_utf16_lossy(&buf[..len as usize]));
            }
        }
        None
    }
    #[cfg(not(target_os = "windows"))]
    {
        None
    }
}
