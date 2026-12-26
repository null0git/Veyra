use crate::protocol::InputPacket;
use crate::storage::{load_json, save_json};
use crate::virtual_controller::VirtualControllerPool;
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;

pub const MAX_MACRO_STEPS: usize = 32;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MacroStep {
    pub label: String,
    pub buttons_mask: u32,
    pub hold_ms: u64,
    pub delay_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MacroDefinition {
    pub id: String,
    pub name: String,
    pub steps: Vec<MacroStep>,
}

pub struct MacroStore {
    macros: Vec<MacroDefinition>,
    emergency_stop: Arc<AtomicBool>,
}

impl Default for MacroStore {
    fn default() -> Self {
        let macros = load_json::<Vec<MacroDefinition>>("macros.json").unwrap_or_else(|| {
            vec![MacroDefinition {
                id: "double-jump".to_string(),
                name: "Quick Jump Combo".to_string(),
                steps: vec![
                    MacroStep { label: "A".to_string(), buttons_mask: 1 << 12, hold_ms: 80, delay_ms: 90 },
                    MacroStep { label: "A".to_string(), buttons_mask: 1 << 12, hold_ms: 80, delay_ms: 40 },
                ],
            }]
        });
        Self {
            macros,
            emergency_stop: Arc::new(AtomicBool::new(false)),
        }
    }
}

impl MacroStore {
    pub fn list(&self) -> Vec<MacroDefinition> {
        self.macros.clone()
    }

    pub fn save(&mut self, def: MacroDefinition) -> Result<(), String> {
        if def.steps.is_empty() || def.steps.len() > MAX_MACRO_STEPS {
            return Err("Macro must contain between 1 and 32 steps".to_string());
        }
        if let Some(existing) = self.macros.iter_mut().find(|m| m.id == def.id) {
            *existing = def;
        } else {
            self.macros.push(def);
        }
        save_json("macros.json", &self.macros)
    }

    pub fn delete(&mut self, id: &str) {
        self.macros.retain(|m| m.id != id);
        let _ = save_json("macros.json", &self.macros);
    }

    pub fn stop_all(&self) {
        self.emergency_stop.store(true, Ordering::SeqCst);
    }

    pub fn stop_flag(&self) -> Arc<AtomicBool> {
        self.emergency_stop.clone()
    }

    pub fn find(&self, id: &str) -> Option<MacroDefinition> {
        self.macros.iter().find(|m| m.id == id).cloned()
    }
}

/// Executes a macro sequence live on the selected virtual controller slot.
pub async fn run_macro_on_slot(
    def: MacroDefinition,
    slot: u8,
    pool: Arc<RwLock<VirtualControllerPool>>,
    stop_flag: Arc<AtomicBool>,
) {
    stop_flag.store(false, Ordering::SeqCst);
    for step in def.steps {
        if stop_flag.load(Ordering::SeqCst) {
            break;
        }
        let down = InputPacket {
            player_slot: slot,
            buttons: step.buttons_mask,
            ..InputPacket::default()
        };
        let _ = pool.write().await.inject_override(&down);
        tokio::time::sleep(Duration::from_millis(step.hold_ms.clamp(10, 5000))).await;

        let up = InputPacket::neutral(slot);
        let _ = pool.write().await.inject_override(&up);
        if step.delay_ms > 0 && !stop_flag.load(Ordering::SeqCst) {
            tokio::time::sleep(Duration::from_millis(step.delay_ms.min(5000))).await;
        }
    }
    let _ = pool.write().await.inject_override(&InputPacket::neutral(slot));
}
