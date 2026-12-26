use crate::storage::{load_json, save_json};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeDef {
    pub id: String,
    pub name: String,
    pub background_hex: String,
    pub panel_hex: String,
    pub accent_hex: String,
    pub secondary_hex: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudioControl {
    pub id: String,
    pub label: String,
    pub kind: String,
    pub binding: String,
    pub x_pct: f32,
    pub y_pct: f32,
    pub size: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudioStore {
    pub active_theme_id: String,
    pub themes: Vec<ThemeDef>,
    pub custom_controls: Vec<StudioControl>,
}

impl StudioStore {
    pub fn load_or_default() -> Self {
        load_json::<StudioStore>("studio.json").unwrap_or_else(|| Self {
            active_theme_id: "midnight".to_string(),
            themes: vec![
                ThemeDef {
                    id: "midnight".to_string(),
                    name: "Midnight Navy".to_string(),
                    background_hex: "#0B1020".to_string(),
                    panel_hex: "#151D32".to_string(),
                    accent_hex: "#3478F6".to_string(),
                    secondary_hex: "#22D3EE".to_string(),
                },
                ThemeDef {
                    id: "cyber".to_string(),
                    name: "Cyber Violet".to_string(),
                    background_hex: "#0D0B1E".to_string(),
                    panel_hex: "#1A1635".to_string(),
                    accent_hex: "#8B5CF6".to_string(),
                    secondary_hex: "#22D3EE".to_string(),
                },
                ThemeDef {
                    id: "tactical".to_string(),
                    name: "Tactical Slate".to_string(),
                    background_hex: "#0F1412".to_string(),
                    panel_hex: "#1A231F".to_string(),
                    accent_hex: "#10B981".to_string(),
                    secondary_hex: "#F59E0B".to_string(),
                },
                ThemeDef {
                    id: "minimal".to_string(),
                    name: "Stealth Graphite".to_string(),
                    background_hex: "#111318".to_string(),
                    panel_hex: "#1B1F27".to_string(),
                    accent_hex: "#E5E7EB".to_string(),
                    secondary_hex: "#60A5FA".to_string(),
                },
            ],
            custom_controls: vec![
                StudioControl { id: "c1".to_string(), label: "A".to_string(), kind: "button".to_string(), binding: "SOUTH_A".to_string(), x_pct: 82.0, y_pct: 68.0, size: 58.0 },
                StudioControl { id: "c2".to_string(), label: "B".to_string(), kind: "button".to_string(), binding: "EAST_B".to_string(), x_pct: 90.0, y_pct: 52.0, size: 54.0 },
                StudioControl { id: "c3".to_string(), label: "Gas".to_string(), kind: "trigger".to_string(), binding: "RIGHT_TRIGGER".to_string(), x_pct: 84.0, y_pct: 28.0, size: 68.0 },
                StudioControl { id: "c4".to_string(), label: "Steer".to_string(), kind: "stick".to_string(), binding: "LEFT_STICK".to_string(), x_pct: 18.0, y_pct: 58.0, size: 120.0 },
            ],
        })
    }

    pub fn active_theme_index(&self) -> u8 {
        match self.active_theme_id.as_str() {
            "cyber" => 1,
            "tactical" => 2,
            "minimal" => 3,
            _ => 0,
        }
    }

    pub fn save(&self) -> Result<(), String> {
        save_json("studio.json", self)
    }

    pub fn snapshot_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| "{}".to_string())
    }
}
