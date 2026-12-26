use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

pub const MAX_MACRO_STEPS: usize = 32;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MacroStep {
    pub action: String,
    pub delay_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MacroDefinition {
    pub id: String,
    pub name: String,
    pub steps: Vec<MacroStep>,
}

pub struct MacroRunner {
    emergency_stop: Arc<AtomicBool>,
}

impl Default for MacroRunner {
    fn default() -> Self {
        Self {
            emergency_stop: Arc::new(AtomicBool::new(false)),
        }
    }
}

impl MacroRunner {
    pub fn stop_all(&self) {
        self.emergency_stop.store(true, Ordering::SeqCst);
    }

    pub fn validate(def: &MacroDefinition) -> Result<(), &'static str> {
        if def.steps.is_empty() {
            return Err("macro contains no steps");
        }
        if def.steps.len() > MAX_MACRO_STEPS {
            return Err("macro exceeds MAX_MACRO_STEPS safety limit");
        }
        Ok(())
    }
}
