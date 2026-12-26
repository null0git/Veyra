use crate::protocol::RumblePacket;

pub struct HapticsRouter {
    pub global_gain: f32,
}

impl Default for HapticsRouter {
    fn default() -> Self {
        Self { global_gain: 1.0 }
    }
}

impl HapticsRouter {
    pub fn build_rumble(&self, player_slot: u8, strong: u8, weak: u8, duration_ms: u16) -> RumblePacket {
        let scale = self.global_gain.clamp(0.0, 1.0);
        RumblePacket {
            player_slot,
            strong_motor: (strong as f32 * scale) as u8,
            weak_motor: (weak as f32 * scale) as u8,
            duration_ms,
        }
    }
}
