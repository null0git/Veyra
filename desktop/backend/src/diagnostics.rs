use serde::Serialize;
use std::collections::HashMap;
use std::time::Instant;

#[derive(Debug, Clone, Default, Serialize)]
pub struct SlotDiagnostics {
    pub player_slot: u8,
    pub input_hz: f32,
    pub jitter_ms: f32,
    pub packets_total: u64,
    pub dropped_packets: u64,
    pub stale_releases: u64,
}

struct SlotTrack {
    last_time: Option<Instant>,
    last_seq: u32,
    avg_interval_ms: f32,
    jitter_ms: f32,
    packets_total: u64,
    dropped_packets: u64,
    stale_releases: u64,
}

#[derive(Default)]
pub struct DiagnosticsTracker {
    tracks: HashMap<u8, SlotTrack>,
}

impl DiagnosticsTracker {
    pub fn record_packet(&mut self, slot: u8, sequence: u32) {
        let now = Instant::now();
        let tr = self.tracks.entry(slot).or_insert(SlotTrack {
            last_time: None,
            last_seq: 0,
            avg_interval_ms: 8.0,
            jitter_ms: 0.0,
            packets_total: 0,
            dropped_packets: 0,
            stale_releases: 0,
        });
        if tr.last_seq != 0 && sequence > tr.last_seq + 1 {
            tr.dropped_packets += (sequence - tr.last_seq - 1) as u64;
        }
        tr.last_seq = sequence;
        tr.packets_total += 1;

        if let Some(prev) = tr.last_time {
            let dt_ms = now.duration_since(prev).as_secs_f32() * 1000.0;
            let diff = (dt_ms - tr.avg_interval_ms).abs();
            tr.avg_interval_ms = tr.avg_interval_ms * 0.85 + dt_ms * 0.15;
            tr.jitter_ms = tr.jitter_ms * 0.85 + diff * 0.15;
        }
        tr.last_time = Some(now);
    }

    pub fn record_stale_release(&mut self, slot: u8) {
        let tr = self.tracks.entry(slot).or_insert(SlotTrack {
            last_time: None,
            last_seq: 0,
            avg_interval_ms: 8.0,
            jitter_ms: 0.0,
            packets_total: 0,
            dropped_packets: 0,
            stale_releases: 0,
        });
        tr.stale_releases += 1;
    }

    pub fn snapshot(&self) -> Vec<SlotDiagnostics> {
        let mut out = Vec::new();
        for slot in 1..=8u8 {
            if let Some(tr) = self.tracks.get(&slot) {
                let hz = if tr.avg_interval_ms > 0.5 {
                    (1000.0 / tr.avg_interval_ms).clamp(0.0, 500.0)
                } else {
                    0.0
                };
                out.push(SlotDiagnostics {
                    player_slot: slot,
                    input_hz: (hz * 10.0).round() / 10.0,
                    jitter_ms: (tr.jitter_ms * 100.0).round() / 100.0,
                    packets_total: tr.packets_total,
                    dropped_packets: tr.dropped_packets,
                    stale_releases: tr.stale_releases,
                });
            }
        }
        out
    }
}
