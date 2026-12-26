export interface ServerOverview {
  version: string;
  running: boolean;
  server_error: string | null;
  local_ips: string[];
  pairing_pin: string;
  udp_port: number;
  tcp_port: number;
  integration_port: number;
  backend_name: string;
  driver_note: string;
  bluetooth_ports: string[];
  bt_active_port: string | null;
  auto_switch_enabled: boolean;
  active_window: string;
}

export interface SlotSnapshot {
  slot: number;
  kind: string;
  last_sequence: number;
  packets_received: number;
  stale_released: boolean;
  has_imu: boolean;
  mode_id: number;
  buttons: number;
  left_stick_x: number;
  left_stick_y: number;
  right_stick_x: number;
  right_stick_y: number;
  left_trigger: number;
  right_trigger: number;
  gyro_x: number;
  gyro_y: number;
  gyro_z: number;
  accel_x: number;
  accel_y: number;
  ms_since_update: number;
}

export interface LiveSlotInfo {
  slot: number;
  connected: boolean;
  display_name: string | null;
  transport: 'wifi' | 'hotspot' | 'bluetooth' | null;
  active_mode: string;
  udp_addr: string | null;
  backend_type: 'xinput' | 'generic_hid';
  input: SlotSnapshot | null;
}

export interface StickCalibration {
  deadzone: number;
  sensitivity: number;
  curve_exponent: number;
  invert_x: boolean;
  invert_y: boolean;
}

export interface SlotCalibration {
  left_stick: StickCalibration;
  right_stick: StickCalibration;
  gyro: {
    enabled_as_steering: boolean;
    sensitivity: number;
    deadzone: number;
    invert: boolean;
    bias_x: number;
  };
  accessibility: {
    one_handed_mirror: boolean;
    swap_sticks: boolean;
    trigger_boost: number;
    haptic_scale: number;
    high_contrast_hint: boolean;
  };
}

export interface VeyraProfile {
  profile_id: string;
  application_name: string;
  window_match: string;
  theme: string;
  default_mode: string;
  deadzone: number;
}

export interface MacroStep {
  label: string;
  buttons_mask: number;
  hold_ms: number;
  delay_ms: number;
}

export interface MacroDefinition {
  id: string;
  name: string;
  steps: MacroStep[];
}

export interface RecorderStatus {
  recording: boolean;
  target_slot: number;
  frame_count: number;
  duration_ms: number;
}

export interface ThemeDef {
  id: string;
  name: string;
  background_hex: string;
  panel_hex: string;
  accent_hex: string;
  secondary_hex: string;
}

export interface StudioControl {
  id: string;
  label: string;
  kind: string;
  binding: string;
  x_pct: number;
  y_pct: number;
  size: number;
}

export interface StudioStore {
  active_theme_id: string;
  themes: ThemeDef[];
  custom_controls: StudioControl[];
}

export interface SlotDiagnostics {
  player_slot: number;
  input_hz: number;
  jitter_ms: number;
  packets_total: number;
  dropped_packets: number;
  stale_releases: number;
}
