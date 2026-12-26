use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VehicleTelemetry {
    pub vehicle_type: String,
    pub speed_kmh: f32,
    pub gear: i32,
    pub rpm: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IntegrationEvent {
    pub application: String,
    pub player_state: String,
    pub vehicle: Option<VehicleTelemetry>,
}

impl IntegrationEvent {
    pub fn recommended_mode(&self) -> &'static str {
        match self.player_state.as_str() {
            "driving" => "racing_wheel",
            "flying" | "aircraft" => "aircraft_cockpit",
            "horse" | "riding" => "horse_riding",
            "truck" => "truck_sim",
            "spacecraft" => "space_panel",
            _ => "gamepad",
        }
    }
}
