use serde::Serialize;

#[derive(Debug, Clone, Default, Serialize)]
pub struct SlotDiagnostics {
    pub player_slot: u8,
    pub input_hz: f32,
    pub rtt_ms: f32,
    pub jitter_ms: f32,
    pub packet_loss_pct: f32,
    pub stale_releases: u64,
}
