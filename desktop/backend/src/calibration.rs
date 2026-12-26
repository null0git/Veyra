use crate::protocol::{buttons, InputPacket};
use crate::storage::{load_json, save_json};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StickCalibration {
    pub deadzone: f32,
    pub sensitivity: f32,
    pub curve_exponent: f32,
    pub invert_x: bool,
    pub invert_y: bool,
}

impl Default for StickCalibration {
    fn default() -> Self {
        Self {
            deadzone: 0.08,
            sensitivity: 1.0,
            curve_exponent: 1.0,
            invert_x: false,
            invert_y: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GyroCalibration {
    pub enabled_as_steering: bool,
    pub sensitivity: f32,
    pub deadzone: f32,
    pub invert: bool,
    pub bias_x: i16,
}

impl Default for GyroCalibration {
    fn default() -> Self {
        Self {
            enabled_as_steering: false,
            sensitivity: 1.4,
            deadzone: 0.03,
            invert: false,
            bias_x: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccessibilityConfig {
    pub one_handed_mirror: bool,
    pub swap_sticks: bool,
    pub trigger_boost: f32,
    pub haptic_scale: f32,
    pub high_contrast_hint: bool,
}

impl Default for AccessibilityConfig {
    fn default() -> Self {
        Self {
            one_handed_mirror: false,
            swap_sticks: false,
            trigger_boost: 1.0,
            haptic_scale: 1.0,
            high_contrast_hint: false,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SlotCalibration {
    pub left_stick: StickCalibration,
    pub right_stick: StickCalibration,
    pub gyro: GyroCalibration,
    pub accessibility: AccessibilityConfig,
}

impl SlotCalibration {
    fn apply_axis(raw: i16, cal: &StickCalibration, invert: bool) -> i16 {
        let mut v = (raw as f32) / 32767.0;
        let mag = v.abs();
        let dz = cal.deadzone.clamp(0.0, 0.45);
        if mag < dz {
            return 0;
        }
        let rescaled = ((mag - dz) / (1.0 - dz)).clamp(0.0, 1.0);
        let curved = rescaled.powf(cal.curve_exponent.clamp(0.4, 3.0));
        v = v.signum() * (curved * cal.sensitivity.clamp(0.2, 2.5)).clamp(0.0, 1.0);
        if invert {
            v = -v;
        }
        (v * 32767.0).round().clamp(-32768.0, 32767.0) as i16
    }

    pub fn process(&self, mut p: InputPacket) -> InputPacket {
        if self.accessibility.swap_sticks {
            std::mem::swap(&mut p.left_stick_x, &mut p.right_stick_x);
            std::mem::swap(&mut p.left_stick_y, &mut p.right_stick_y);
        }

        p.left_stick_x = Self::apply_axis(p.left_stick_x, &self.left_stick, self.left_stick.invert_x);
        p.left_stick_y = Self::apply_axis(p.left_stick_y, &self.left_stick, self.left_stick.invert_y);
        p.right_stick_x = Self::apply_axis(p.right_stick_x, &self.right_stick, self.right_stick.invert_x);
        p.right_stick_y = Self::apply_axis(p.right_stick_y, &self.right_stick, self.right_stick.invert_y);

        if p.has_imu && self.gyro.enabled_as_steering {
            let accel_norm = ((p.accel_y as i32 - self.gyro.bias_x as i32) as f32) / 980.0;
            let mut steer = accel_norm * self.gyro.sensitivity.clamp(0.2, 4.0);
            if steer.abs() < self.gyro.deadzone.clamp(0.0, 0.3) {
                steer = 0.0;
            }
            if self.gyro.invert {
                steer = -steer;
            }
            let blended = (p.left_stick_x as f32 / 32767.0 + steer).clamp(-1.0, 1.0);
            p.left_stick_x = (blended * 32767.0) as i16;
        }

        let trig_scale = self.accessibility.trigger_boost.clamp(0.5, 2.0);
        p.left_trigger = ((p.left_trigger as f32) * trig_scale).clamp(0.0, 255.0) as u8;
        p.right_trigger = ((p.right_trigger as f32) * trig_scale).clamp(0.0, 255.0) as u8;

        if self.accessibility.one_handed_mirror {
            if p.buttons & buttons::LEFT_SHOULDER != 0 {
                p.buttons |= buttons::SOUTH_A;
            }
            if p.buttons & buttons::RIGHT_SHOULDER != 0 {
                p.buttons |= buttons::EAST_B;
            }
        }

        p
    }
}

pub struct CalibrationStore {
    slots: HashMap<u8, SlotCalibration>,
}

impl Default for CalibrationStore {
    fn default() -> Self {
        let slots = load_json::<HashMap<u8, SlotCalibration>>("calibration.json").unwrap_or_default();
        Self { slots }
    }
}

impl CalibrationStore {
    pub fn get(&self, slot: u8) -> SlotCalibration {
        self.slots.get(&slot).cloned().unwrap_or_default()
    }

    pub fn set(&mut self, slot: u8, cal: SlotCalibration) {
        self.slots.insert(slot, cal);
        let _ = save_json("calibration.json", &self.slots);
    }

    pub fn apply(&self, packet: InputPacket) -> InputPacket {
        match self.slots.get(&packet.player_slot) {
            Some(cal) => cal.process(packet),
            None => packet,
        }
    }
}
