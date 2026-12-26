use crate::protocol::InputPacket;
use crate::virtual_controller::VirtualControllerPool;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordedFrame {
    pub offset_ms: u64,
    pub buttons: u32,
    pub left_stick_x: i16,
    pub left_stick_y: i16,
    pub right_stick_x: i16,
    pub right_stick_y: i16,
    pub left_trigger: u8,
    pub right_trigger: u8,
}

#[derive(Debug, Clone, Serialize)]
pub struct RecorderStatus {
    pub recording: bool,
    pub target_slot: u8,
    pub frame_count: usize,
    pub duration_ms: u64,
}

#[derive(Default)]
pub struct SessionRecorder {
    recording: bool,
    target_slot: u8,
    started_at: Option<Instant>,
    frames: Vec<RecordedFrame>,
}

impl SessionRecorder {
    pub fn start(&mut self, slot: u8) {
        self.frames.clear();
        self.target_slot = slot;
        self.started_at = Some(Instant::now());
        self.recording = true;
    }

    pub fn stop(&mut self) -> RecorderStatus {
        self.recording = false;
        self.status()
    }

    pub fn clear(&mut self) {
        self.recording = false;
        self.frames.clear();
        self.started_at = None;
    }

    pub fn record_if_active(&mut self, p: &InputPacket) {
        if !self.recording || p.player_slot != self.target_slot || self.frames.len() >= 15_000 {
            return;
        }
        let offset_ms = self
            .started_at
            .map(|s| s.elapsed().as_millis() as u64)
            .unwrap_or(0);
        self.frames.push(RecordedFrame {
            offset_ms,
            buttons: p.buttons,
            left_stick_x: p.left_stick_x,
            left_stick_y: p.left_stick_y,
            right_stick_x: p.right_stick_x,
            right_stick_y: p.right_stick_y,
            left_trigger: p.left_trigger,
            right_trigger: p.right_trigger,
        });
    }

    pub fn frames(&self) -> Vec<RecordedFrame> {
        self.frames.clone()
    }

    pub fn status(&self) -> RecorderStatus {
        RecorderStatus {
            recording: self.recording,
            target_slot: self.target_slot,
            frame_count: self.frames.len(),
            duration_ms: self.frames.last().map(|f| f.offset_ms).unwrap_or(0),
        }
    }
}

pub async fn replay_frames(
    frames: Vec<RecordedFrame>,
    slot: u8,
    pool: Arc<RwLock<VirtualControllerPool>>,
) {
    let mut prev_offset = 0u64;
    for f in frames {
        let delta = f.offset_ms.saturating_sub(prev_offset).min(1000);
        if delta > 0 {
            tokio::time::sleep(Duration::from_millis(delta)).await;
        }
        prev_offset = f.offset_ms;
        let pkt = InputPacket {
            player_slot: slot,
            buttons: f.buttons,
            left_stick_x: f.left_stick_x,
            left_stick_y: f.left_stick_y,
            right_stick_x: f.right_stick_x,
            right_stick_y: f.right_stick_y,
            left_trigger: f.left_trigger,
            right_trigger: f.right_trigger,
            ..InputPacket::default()
        };
        let _ = pool.write().await.inject_override(&pkt);
    }
    let _ = pool.write().await.inject_override(&InputPacket::neutral(slot));
}
