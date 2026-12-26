use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VeyraProfile {
    pub schema_version: u32,
    pub profile_id: String,
    pub application_name: String,
    pub theme: String,
    pub default_mode: String,
    pub deadzone: f32,
    pub modes: Vec<String>,
}

#[derive(Default)]
pub struct ProfileManager {
    profiles: HashMap<String, VeyraProfile>,
}

impl ProfileManager {
    pub fn register(&mut self, profile: VeyraProfile) {
        self.profiles.insert(profile.profile_id.clone(), profile);
    }

    pub fn get(&self, id: &str) -> Option<&VeyraProfile> {
        self.profiles.get(id)
    }

    pub fn list(&self) -> Vec<&VeyraProfile> {
        self.profiles.values().collect()
    }
}
