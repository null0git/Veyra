export type ControllerModeId =
  | 'gamepad'
  | 'racing_wheel'
  | 'aircraft_cockpit'
  | 'horse_riding'
  | 'truck_sim'
  | 'space_panel'
  | 'custom';

export interface PlayerSlot {
  slot: 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8;
  connected: boolean;
  deviceName?: string;
  transport?: 'wifi' | 'hotspot' | 'bluetooth';
  backendType: 'xinput' | 'generic_hid' | 'directinput' | 'ds4' | 'dualsense';
  activeMode: ControllerModeId;
  batteryPct?: number;
  rttMs?: number;
}

export interface ProfileSummary {
  profileId: string;
  name: string;
  category: 'game' | 'emulator' | 'simulation';
  defaultMode: ControllerModeId;
  modes: ControllerModeId[];
  theme: string;
}
