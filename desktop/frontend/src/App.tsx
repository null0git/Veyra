import { useCallback, useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import type {
  LiveSlotInfo,
  MacroDefinition,
  RecorderStatus,
  ServerOverview,
  SlotCalibration,
  SlotDiagnostics,
  StudioControl,
  StudioStore,
  VeyraProfile,
} from './types/veyra';

type TabId = 'dashboard' | 'controllers' | 'profiles' | 'macros' | 'studio' | 'diagnostics';

const MODES = [
  'gamepad',
  'racing_wheel',
  'aircraft_cockpit',
  'horse_riding',
  'truck_sim',
  'space_panel',
  'custom',
];

const BUTTON_OPTIONS = [
  { label: 'A', mask: 1 << 12 },
  { label: 'B', mask: 1 << 13 },
  { label: 'X', mask: 1 << 14 },
  { label: 'Y', mask: 1 << 15 },
  { label: 'LB', mask: 1 << 8 },
  { label: 'RB', mask: 1 << 9 },
  { label: 'START', mask: 1 << 4 },
  { label: 'UP', mask: 1 << 0 },
];

export default function App() {
  const [tab, setTab] = useState<TabId>('dashboard');
  const [overview, setOverview] = useState<ServerOverview | null>(null);
  const [slots, setSlots] = useState<LiveSlotInfo[]>([]);
  const [profiles, setProfiles] = useState<VeyraProfile[]>([]);
  const [macros, setMacros] = useState<MacroDefinition[]>([]);
  const [recorder, setRecorder] = useState<RecorderStatus | null>(null);
  const [studio, setStudio] = useState<StudioStore | null>(null);
  const [diags, setDiags] = useState<SlotDiagnostics[]>([]);
  const [selectedSlot, setSelectedSlot] = useState(1);
  const [cal, setCal] = useState<SlotCalibration | null>(null);
  const [btPort, setBtPort] = useState('');
  const [rumbleStrength, setRumbleStrength] = useState(210);
  const [statusMsg, setStatusMsg] = useState<string | null>(null);
  const [bridgeError, setBridgeError] = useState<string | null>(null);

  const [newProfileName, setNewProfileName] = useState('');
  const [newProfileMatch, setNewProfileMatch] = useState('');
  const [newProfileMode, setNewProfileMode] = useState('racing_wheel');

  const [newMacroName, setNewMacroName] = useState('');
  const [newMacroBtn, setNewMacroBtn] = useState(BUTTON_OPTIONS[0].label);
  const [newMacroHold, setNewMacroHold] = useState(90);

  const [newCtrlLabel, setNewCtrlLabel] = useState('Boost');
  const [newCtrlBinding, setNewCtrlBinding] = useState('SOUTH_A');

  const refreshAll = useCallback(async () => {
    try {
      const [ov, pr, mc, st, dg, rc] = await Promise.all([
        invoke<ServerOverview>('get_server_overview'),
        invoke<VeyraProfile[]>('list_profiles'),
        invoke<MacroDefinition[]>('list_macros'),
        invoke<StudioStore>('get_studio'),
        invoke<SlotDiagnostics[]>('get_diagnostics'),
        invoke<RecorderStatus>('get_recorder_status'),
      ]);
      setOverview(ov);
      setProfiles(pr);
      setMacros(mc);
      setStudio(st);
      setDiags(dg);
      setRecorder(rc);
      if (!btPort && ov.bluetooth_ports.length > 0) setBtPort(ov.bluetooth_ports[0]);
      setBridgeError(null);
    } catch (err) {
      setBridgeError(
        err instanceof Error ? err.message : 'Launch the compiled Veyra Desktop executable to connect to the Rust server.',
      );
    }
  }, [btPort]);

  const refreshSlots = useCallback(async () => {
    try {
      const data = await invoke<LiveSlotInfo[]>('get_live_slots');
      setSlots(data);
    } catch {
      // handled by bridgeError
    }
  }, []);

  useEffect(() => {
    void refreshAll();
    void refreshSlots();
    const sTimer = window.setInterval(() => void refreshSlots(), 50);
    const mTimer = window.setInterval(() => void refreshAll(), 2000);
    return () => {
      window.clearInterval(sTimer);
      window.clearInterval(mTimer);
    };
  }, [refreshAll, refreshSlots]);

  useEffect(() => {
    invoke<SlotCalibration>('get_calibration', { slot: selectedSlot })
      .then(setCal)
      .catch(() => setCal(null));
  }, [selectedSlot]);

  const notify = (msg: string) => setStatusMsg(msg);
  const connectedCount = slots.filter((s) => s.connected).length;

  const saveCal = async (next: SlotCalibration) => {
    setCal(next);
    await invoke('set_calibration', { slot: selectedSlot, cal: next });
    notify(`Saved live calibration for Player ${selectedSlot}.`);
  };

  const addStudioControl = async () => {
    if (!studio) return;
    const ctrl: StudioControl = {
      id: `c${Date.now()}`,
      label: newCtrlLabel.trim() || 'Btn',
      kind: 'button',
      binding: newCtrlBinding,
      x_pct: 50,
      y_pct: 50,
      size: 60,
    };
    const next = [...studio.custom_controls, ctrl];
    await invoke('save_studio_controls', { controls: next });
    setStudio({ ...studio, custom_controls: next });
    notify('Added control and saved studio.json for Android sync.');
  };

  const removeStudioControl = async (id: string) => {
    if (!studio) return;
    const next = studio.custom_controls.filter((c) => c.id !== id);
    await invoke('save_studio_controls', { controls: next });
    setStudio({ ...studio, custom_controls: next });
  };

  return (
    <div className="min-h-screen flex bg-[#0B1020] text-[#E8EDF7]">
      <aside className="w-60 shrink-0 border-r border-slate-800 bg-[#0D1426] p-4 flex flex-col gap-1.5">
        <div className="px-2 py-2 mb-3">
          <div className="text-xl font-semibold tracking-tight">Veyra</div>
          <div className="text-xs text-slate-400">v{overview?.version ?? '1.0.0'} · {connectedCount}/8 connected</div>
        </div>
        {(
          [
            ['dashboard', 'Dashboard'],
            ['controllers', 'Controllers & Cal'],
            ['profiles', 'Profiles & Auto'],
            ['macros', 'Macros & Record'],
            ['studio', 'Studio & Themes'],
            ['diagnostics', 'Diagnostics & API'],
          ] as Array<[TabId, string]>
        ).map(([id, label]) => (
          <button
            key={id}
            type="button"
            onClick={() => setTab(id)}
            className={`text-left px-3 py-2 rounded-lg text-sm cursor-pointer ${
              tab === id ? 'bg-[#3478F6] text-white font-medium' : 'text-slate-400 hover:text-white hover:bg-slate-800/60'
            }`}
          >
            {label}
          </button>
        ))}
      </aside>

      <main className="flex-1 p-6 overflow-y-auto">
        {bridgeError && (
          <div className="mb-4 rounded-xl border border-rose-500/40 bg-rose-950/40 p-3 text-sm text-rose-200">{bridgeError}</div>
        )}
        {statusMsg && (
          <div className="mb-4 rounded-lg border border-slate-700 bg-[#151D32] px-4 py-2 text-sm flex justify-between items-center">
            <span>{statusMsg}</span>
            <button type="button" onClick={() => setStatusMsg(null)} className="text-xs text-slate-400 cursor-pointer">Close</button>
          </div>
        )}

        {tab === 'dashboard' && overview && (
          <div className="space-y-5">
            <h1 className="text-2xl font-semibold">Dashboard</h1>
            <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
              <div className="rounded-xl border border-slate-800 bg-[#151D32] p-4">
                <div className="text-xs uppercase text-slate-400">PC LAN IP (Wi-Fi / Hotspot)</div>
                <div className="font-mono text-lg text-cyan-300 mt-1">{overview.local_ips.join(', ') || 'Check ipconfig'}</div>
                <div className="text-xs text-slate-400 mt-2">UDP {overview.udp_port} · TCP {overview.tcp_port} · API 127.0.0.1:{overview.integration_port}</div>
              </div>
              <div className="rounded-xl border border-slate-800 bg-[#151D32] p-4 flex items-center justify-between">
                <div>
                  <div className="text-xs uppercase text-slate-400">Pairing PIN</div>
                  <div className="font-mono text-2xl font-semibold tracking-widest mt-1">{overview.pairing_pin}</div>
                </div>
                <button
                  type="button"
                  onClick={async () => {
                    const pin = await invoke<string>('regenerate_pin');
                    setOverview({ ...overview, pairing_pin: pin });
                    notify(`Generated new PIN: ${pin}`);
                  }}
                  className="px-3 py-2 rounded-lg bg-[#3478F6] text-xs font-medium cursor-pointer"
                >
                  New PIN
                </button>
              </div>
              <div className="rounded-xl border border-slate-800 bg-[#151D32] p-4">
                <div className="text-xs uppercase text-slate-400">Virtual Gamepad Driver</div>
                <div className="font-semibold text-sm mt-1 text-emerald-300">{overview.backend_name}</div>
                <div className="text-xs text-slate-400 mt-1">{overview.driver_note}</div>
              </div>
            </div>

            <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
              <div className="rounded-xl border border-slate-800 bg-[#151D32] p-4 space-y-3">
                <div className="font-medium">Bluetooth Classic SPP Transport (1 max)</div>
                <div className="text-xs text-slate-400">
                  Add an incoming Bluetooth COM port in Windows Bluetooth Settings, select it below, then connect from Android Bluetooth tab.
                </div>
                <div className="flex gap-2">
                  <select
                    value={btPort}
                    onChange={(e) => setBtPort(e.target.value)}
                    className="flex-1 rounded-lg bg-[#0B1020] border border-slate-700 px-3 py-2 text-sm"
                  >
                    {overview.bluetooth_ports.length === 0 && <option value="">No COM ports found</option>}
                    {overview.bluetooth_ports.map((p) => (
                      <option key={p} value={p}>{p}</option>
                    ))}
                  </select>
                  <button
                    type="button"
                    disabled={!btPort}
                    onClick={async () => {
                      await invoke('start_bluetooth_port', { port: btPort });
                      notify(`Listening for Bluetooth SPP controller on ${btPort}.`);
                    }}
                    className="px-4 py-2 rounded-lg bg-[#3478F6] disabled:opacity-40 text-sm cursor-pointer"
                  >
                    Listen
                  </button>
                </div>
                {overview.bt_active_port && <div className="text-xs text-cyan-300">Active BT port: {overview.bt_active_port}</div>}
              </div>

              <div className="rounded-xl border border-slate-800 bg-[#151D32] p-4 space-y-3">
                <div className="flex items-center justify-between">
                  <span className="font-medium">Foreground Game Auto-Switch</span>
                  <button
                    type="button"
                    onClick={async () => {
                      const next = !overview.auto_switch_enabled;
                      await invoke('set_auto_switch', { enabled: next });
                      setOverview({ ...overview, auto_switch_enabled: next });
                    }}
                    className={`px-3 py-1 rounded text-xs cursor-pointer ${overview.auto_switch_enabled ? 'bg-emerald-600' : 'bg-slate-700'}`}
                  >
                    {overview.auto_switch_enabled ? 'ON' : 'OFF'}
                  </button>
                </div>
                <div className="text-xs text-slate-400 font-mono truncate">Active window: {overview.active_window || 'Detecting...'}</div>
              </div>
            </div>
          </div>
        )}

        {tab === 'controllers' && (
          <div className="space-y-5">
            <div className="flex items-center justify-between">
              <h1 className="text-2xl font-semibold">Controllers & Live Calibration</h1>
              <div className="flex items-center gap-2 text-xs">
                <span>Rumble Strength: {rumbleStrength}</span>
                <input type="range" min={20} max={255} value={rumbleStrength} onChange={(e) => setRumbleStrength(Number(e.target.value))} />
              </div>
            </div>
            <div className="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-4 gap-3">
              {slots.map((s) => (
                <div
                  key={s.slot}
                  onClick={() => setSelectedSlot(s.slot)}
                  className={`rounded-xl border p-3 cursor-pointer space-y-2 ${
                    selectedSlot === s.slot ? 'border-cyan-400 bg-[#151D32]' : s.connected ? 'border-[#3478F6]/60 bg-[#151D32]' : 'border-slate-800 bg-[#101729]'
                  }`}
                >
                  <div className="flex justify-between text-sm font-semibold">
                    <span>Player {s.slot}</span>
                    <span className="text-[11px] uppercase text-slate-400">{s.backend_type}</span>
                  </div>
                  {!s.connected ? (
                    <div className="text-xs text-slate-500">Waiting for pairing...</div>
                  ) : (
                    <>
                      <div className="text-xs text-white">{s.display_name} · {s.transport?.toUpperCase()}</div>
                      <select
                        value={s.active_mode}
                        onClick={(e) => e.stopPropagation()}
                        onChange={async (e) => {
                          await invoke('set_slot_mode', { slot: s.slot, mode: e.target.value });
                          notify(`Pushed mode ${e.target.value} to Player ${s.slot}.`);
                        }}
                        className="w-full rounded bg-[#0B1020] border border-slate-700 px-2 py-1 text-xs"
                      >
                        {MODES.map((m) => <option key={m} value={m}>{m}</option>)}
                      </select>
                      {s.input && (
                        <div className="text-[11px] font-mono text-slate-300 space-y-0.5">
                          <div>LX:{s.input.left_stick_x} LY:{s.input.left_stick_y}</div>
                          <div>LT:{s.input.left_trigger} RT:{s.input.right_trigger} · Pkts:{s.input.packets_received}</div>
                          {s.input.has_imu && <div className="text-cyan-300">Gyro:{s.input.gyro_x},{s.input.gyro_y},{s.input.gyro_z}</div>}
                        </div>
                      )}
                      <div className="flex gap-1.5">
                        <button
                          type="button"
                          onClick={async (e) => {
                            e.stopPropagation();
                            try {
                              await invoke('send_rumble', { slot: s.slot, strong: rumbleStrength, weak: Math.round(rumbleStrength * 0.6), durationMs: 280 });
                              notify(`Rumble sent to P${s.slot}`);
                            } catch (err) { notify(String(err)); }
                          }}
                          className="flex-1 px-2 py-1 rounded bg-indigo-600 text-[11px] cursor-pointer"
                        >
                          Rumble
                        </button>
                        <button
                          type="button"
                          onClick={async (e) => {
                            e.stopPropagation();
                            await invoke('disconnect_slot', { slot: s.slot });
                          }}
                          className="px-2 py-1 rounded bg-slate-800 hover:bg-rose-700 text-[11px] cursor-pointer"
                        >
                          Kick
                        </button>
                      </div>
                    </>
                  )}
                </div>
              ))}
            </div>

            {cal && (
              <div className="rounded-xl border border-slate-800 bg-[#151D32] p-4 grid grid-cols-1 md:grid-cols-3 gap-4 text-xs">
                <div className="space-y-2">
                  <div className="font-semibold text-sm">P{selectedSlot} Left Stick</div>
                  <label className="block">Deadzone: {cal.left_stick.deadzone.toFixed(2)}
                    <input className="w-full" type="range" min={0} max={0.4} step={0.01} value={cal.left_stick.deadzone}
                      onChange={(e) => saveCal({ ...cal, left_stick: { ...cal.left_stick, deadzone: Number(e.target.value) } })} />
                  </label>
                  <label className="block">Sensitivity: {cal.left_stick.sensitivity.toFixed(2)}
                    <input className="w-full" type="range" min={0.4} max={2.2} step={0.05} value={cal.left_stick.sensitivity}
                      onChange={(e) => saveCal({ ...cal, left_stick: { ...cal.left_stick, sensitivity: Number(e.target.value) } })} />
                  </label>
                  <label className="block">Curve Exp: {cal.left_stick.curve_exponent.toFixed(2)}
                    <input className="w-full" type="range" min={0.5} max={2.5} step={0.05} value={cal.left_stick.curve_exponent}
                      onChange={(e) => saveCal({ ...cal, left_stick: { ...cal.left_stick, curve_exponent: Number(e.target.value) } })} />
                  </label>
                </div>
                <div className="space-y-2">
                  <div className="font-semibold text-sm">Gyro Tilt-to-Steering</div>
                  <label className="flex items-center gap-2">
                    <input type="checkbox" checked={cal.gyro.enabled_as_steering}
                      onChange={(e) => saveCal({ ...cal, gyro: { ...cal.gyro, enabled_as_steering: e.target.checked } })} />
                    Steer Left Stick with Phone Tilt
                  </label>
                  <label className="block">Gyro Sens: {cal.gyro.sensitivity.toFixed(2)}
                    <input className="w-full" type="range" min={0.4} max={3.5} step={0.1} value={cal.gyro.sensitivity}
                      onChange={(e) => saveCal({ ...cal, gyro: { ...cal.gyro, sensitivity: Number(e.target.value) } })} />
                  </label>
                  <label className="flex items-center gap-2">
                    <input type="checkbox" checked={cal.gyro.invert}
                      onChange={(e) => saveCal({ ...cal, gyro: { ...cal.gyro, invert: e.target.checked } })} />
                    Invert Steering Direction
                  </label>
                </div>
                <div className="space-y-2">
                  <div className="font-semibold text-sm">Accessibility</div>
                  <label className="flex items-center gap-2">
                    <input type="checkbox" checked={cal.accessibility.swap_sticks}
                      onChange={(e) => saveCal({ ...cal, accessibility: { ...cal.accessibility, swap_sticks: e.target.checked } })} />
                    Swap Left / Right Sticks
                  </label>
                  <label className="flex items-center gap-2">
                    <input type="checkbox" checked={cal.accessibility.one_handed_mirror}
                      onChange={(e) => saveCal({ ...cal, accessibility: { ...cal.accessibility, one_handed_mirror: e.target.checked } })} />
                    Mirror LB/RB to A/B (One-Handed)
                  </label>
                  <label className="block">Trigger Boost: {cal.accessibility.trigger_boost.toFixed(2)}x
                    <input className="w-full" type="range" min={0.5} max={2.0} step={0.1} value={cal.accessibility.trigger_boost}
                      onChange={(e) => saveCal({ ...cal, accessibility: { ...cal.accessibility, trigger_boost: Number(e.target.value) } })} />
                  </label>
                </div>
              </div>
            )}
          </div>
        )}

        {tab === 'profiles' && (
          <div className="space-y-4">
            <h1 className="text-2xl font-semibold">Profiles & Auto-Switching</h1>
            <div className="rounded-xl border border-slate-800 bg-[#151D32] p-4 flex flex-wrap gap-2">
              <input value={newProfileName} onChange={(e) => setNewProfileName(e.target.value)} placeholder="Profile name (e.g. Assetto Corsa)" className="rounded bg-[#0B1020] border border-slate-700 px-3 py-2 text-sm flex-1" />
              <input value={newProfileMatch} onChange={(e) => setNewProfileMatch(e.target.value)} placeholder="Window keyword (e.g. assetto)" className="rounded bg-[#0B1020] border border-slate-700 px-3 py-2 text-sm flex-1" />
              <select value={newProfileMode} onChange={(e) => setNewProfileMode(e.target.value)} className="rounded bg-[#0B1020] border border-slate-700 px-3 py-2 text-sm">
                {MODES.map((m) => <option key={m} value={m}>{m}</option>)}
              </select>
              <button
                type="button"
                onClick={async () => {
                  if (!newProfileName.trim()) return;
                  await invoke('save_profile', {
                    profile: {
                      profile_id: newProfileName.toLowerCase().replace(/[^a-z0-9]+/g, '-'),
                      application_name: newProfileName.trim(),
                      window_match: newProfileMatch.trim(),
                      theme: 'midnight',
                      default_mode: newProfileMode,
                      deadzone: 0.06,
                    },
                  });
                  setNewProfileName('');
                  setNewProfileMatch('');
                  void refreshAll();
                }}
                className="px-4 py-2 rounded bg-[#3478F6] text-sm cursor-pointer"
              >
                Save Profile
              </button>
            </div>
            <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
              {profiles.map((p) => (
                <div key={p.profile_id} className="rounded-xl border border-slate-800 bg-[#151D32] p-4 flex justify-between items-center">
                  <div>
                    <div className="font-medium">{p.application_name}</div>
                    <div className="text-xs text-slate-400">Mode: {p.default_mode} · Match: {p.window_match || 'manual'} · Theme: {p.theme}</div>
                  </div>
                  <div className="flex gap-2">
                    <button type="button" onClick={async () => { await invoke('apply_profile_all', { profileId: p.profile_id }); notify(`Applied ${p.application_name} to all connected phones.`); }} className="px-3 py-1.5 rounded bg-[#3478F6] text-xs cursor-pointer">Apply</button>
                    <button type="button" onClick={async () => { await invoke('delete_profile', { id: p.profile_id }); void refreshAll(); }} className="px-2 py-1.5 rounded bg-slate-800 text-xs cursor-pointer">Del</button>
                  </div>
                </div>
              ))}
            </div>
          </div>
        )}

        {tab === 'macros' && (
          <div className="space-y-5">
            <h1 className="text-2xl font-semibold">Macros & Session Recorder</h1>
            <div className="rounded-xl border border-slate-800 bg-[#151D32] p-4 space-y-3">
              <div className="flex flex-wrap gap-2 items-center">
                <input value={newMacroName} onChange={(e) => setNewMacroName(e.target.value)} placeholder="Macro name" className="rounded bg-[#0B1020] border border-slate-700 px-3 py-1.5 text-sm" />
                <select value={newMacroBtn} onChange={(e) => setNewMacroBtn(e.target.value)} className="rounded bg-[#0B1020] border border-slate-700 px-3 py-1.5 text-sm">
                  {BUTTON_OPTIONS.map((b) => <option key={b.label} value={b.label}>{b.label}</option>)}
                </select>
                <input type="number" min={20} max={2000} value={newMacroHold} onChange={(e) => setNewMacroHold(Number(e.target.value))} className="w-24 rounded bg-[#0B1020] border border-slate-700 px-2 py-1.5 text-sm" />
                <button
                  type="button"
                  onClick={async () => {
                    const opt = BUTTON_OPTIONS.find((b) => b.label === newMacroBtn) ?? BUTTON_OPTIONS[0];
                    await invoke('save_macro', {
                      def: {
                        id: `m-${Date.now()}`,
                        name: newMacroName.trim() || `Tap ${opt.label}`,
                        steps: [{ label: opt.label, buttons_mask: opt.mask, hold_ms: newMacroHold, delay_ms: 80 }],
                      },
                    });
                    setNewMacroName('');
                    void refreshAll();
                  }}
                  className="px-3 py-1.5 rounded bg-[#3478F6] text-sm cursor-pointer"
                >
                  Save Macro
                </button>
                <button type="button" onClick={async () => { await invoke('stop_macros'); notify('Emergency stop sent to all macros.'); }} className="px-3 py-1.5 rounded bg-rose-700 text-sm cursor-pointer">
                  Emergency Stop
                </button>
              </div>
              <div className="space-y-2">
                {macros.map((m) => (
                  <div key={m.id} className="rounded-lg bg-[#0B1020] border border-slate-800 px-3 py-2 flex justify-between items-center text-sm">
                    <span>{m.name} <span className="text-xs text-slate-400">({m.steps.map((st) => st.label).join(' → ')})</span></span>
                    <div className="flex gap-2">
                      <button type="button" onClick={async () => { await invoke('run_macro', { id: m.id, slot: selectedSlot }); notify(`Running "${m.name}" on Player ${selectedSlot}.`); }} className="px-3 py-1 rounded bg-emerald-700 text-xs cursor-pointer">Run P{selectedSlot}</button>
                      <button type="button" onClick={async () => { await invoke('delete_macro', { id: m.id }); void refreshAll(); }} className="px-2 py-1 rounded bg-slate-800 text-xs cursor-pointer">Del</button>
                    </div>
                  </div>
                ))}
              </div>
            </div>

            <div className="rounded-xl border border-slate-800 bg-[#151D32] p-4 space-y-3">
              <div className="font-medium">Session Input Recorder (Slot P{selectedSlot})</div>
              <div className="text-xs text-slate-400 font-mono">
                {recorder ? `${recorder.recording ? 'RECORDING' : 'IDLE'} · Frames: ${recorder.frame_count} · Duration: ${recorder.duration_ms}ms` : 'Ready'}
              </div>
              <div className="flex gap-2">
                <button type="button" onClick={async () => setRecorder(await invoke('start_recording', { slot: selectedSlot }))} className="px-3 py-1.5 rounded bg-rose-600 text-xs cursor-pointer">Start Record</button>
                <button type="button" onClick={async () => setRecorder(await invoke('stop_recording'))} className="px-3 py-1.5 rounded bg-slate-700 text-xs cursor-pointer">Stop</button>
                <button type="button" onClick={async () => { const n = await invoke<number>('replay_recording', { slot: selectedSlot }); notify(`Replaying ${n} real frames on Player ${selectedSlot}.`); }} className="px-3 py-1.5 rounded bg-[#3478F6] text-xs cursor-pointer">Replay P{selectedSlot}</button>
                <button type="button" onClick={async () => { await invoke('clear_recording'); void refreshAll(); }} className="px-3 py-1.5 rounded bg-slate-800 text-xs cursor-pointer">Clear</button>
              </div>
            </div>
          </div>
        )}

        {tab === 'studio' && studio && (
          <div className="space-y-5">
            <h1 className="text-2xl font-semibold">Design Studio & Theme Library</h1>
            <div className="rounded-xl border border-slate-800 bg-[#151D32] p-4">
              <div className="font-medium mb-3">Active Theme (pushed live to Android)</div>
              <div className="grid grid-cols-2 md:grid-cols-4 gap-3">
                {studio.themes.map((t) => (
                  <button
                    key={t.id}
                    type="button"
                    onClick={async () => {
                      await invoke('set_active_theme', { themeId: t.id });
                      setStudio({ ...studio, active_theme_id: t.id });
                      notify(`Pushed theme "${t.name}" to connected Android controllers.`);
                    }}
                    className={`rounded-lg border p-3 text-left cursor-pointer ${studio.active_theme_id === t.id ? 'border-cyan-400' : 'border-slate-700'}`}
                    style={{ background: t.panel_hex }}
                  >
                    <div className="w-6 h-6 rounded mb-2" style={{ background: t.accent_hex }} />
                    <div className="text-sm font-medium">{t.name}</div>
                  </button>
                ))}
              </div>
            </div>

            <div className="rounded-xl border border-slate-800 bg-[#151D32] p-4 space-y-3">
              <div className="font-medium">Custom Layout Controls (saved to studio.json)</div>
              <div className="flex gap-2">
                <input value={newCtrlLabel} onChange={(e) => setNewCtrlLabel(e.target.value)} placeholder="Label" className="rounded bg-[#0B1020] border border-slate-700 px-3 py-1.5 text-sm" />
                <select value={newCtrlBinding} onChange={(e) => setNewCtrlBinding(e.target.value)} className="rounded bg-[#0B1020] border border-slate-700 px-3 py-1.5 text-sm">
                  <option value="SOUTH_A">A</option>
                  <option value="EAST_B">B</option>
                  <option value="WEST_X">X</option>
                  <option value="NORTH_Y">Y</option>
                  <option value="RIGHT_TRIGGER">RT</option>
                  <option value="LEFT_TRIGGER">LT</option>
                </select>
                <button type="button" onClick={addStudioControl} className="px-3 py-1.5 rounded bg-[#3478F6] text-sm cursor-pointer">Add Control</button>
              </div>
              <div className="space-y-2">
                {studio.custom_controls.map((c) => (
                  <div key={c.id} className="flex justify-between items-center rounded bg-[#0B1020] border border-slate-800 px-3 py-2 text-xs font-mono">
                    <span>{c.label} · {c.kind} → {c.binding} ({Math.round(c.x_pct)}%, {Math.round(c.y_pct)}%)</span>
                    <button type="button" onClick={() => removeStudioControl(c.id)} className="text-rose-400 cursor-pointer">Remove</button>
                  </div>
                ))}
              </div>
            </div>
          </div>
        )}

        {tab === 'diagnostics' && (
          <div className="space-y-4">
            <h1 className="text-2xl font-semibold">Diagnostics & Integration API</h1>
            <div className="rounded-xl border border-slate-800 bg-[#151D32] p-4 overflow-x-auto">
              <table className="w-full text-sm text-left">
                <thead className="text-xs uppercase text-slate-400 border-b border-slate-800">
                  <tr>
                    <th className="py-2">Slot</th>
                    <th>Rate (Hz)</th>
                    <th>Jitter (ms)</th>
                    <th>Total Pkts</th>
                    <th>Dropped</th>
                    <th>Stale Releases</th>
                  </tr>
                </thead>
                <tbody className="font-mono text-xs">
                  {diags.length === 0 ? (
                    <tr><td colSpan={6} className="py-4 text-slate-500">No packets received yet. Connect an Android controller to see live metrics.</td></tr>
                  ) : diags.map((d) => (
                    <tr key={d.player_slot} className="border-b border-slate-800/50">
                      <td className="py-2">P{d.player_slot}</td>
                      <td>{d.input_hz}</td>
                      <td>{d.jitter_ms}</td>
                      <td>{d.packets_total}</td>
                      <td>{d.dropped_packets}</td>
                      <td>{d.stale_releases}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
            <div className="rounded-xl border border-slate-800 bg-[#151D32] p-4 text-xs text-slate-300 space-y-2">
              <div className="font-semibold text-sm">Live Local Game/Emulator Integration API</div>
              <p>Any game, emulator script, or Python telemetry bridge can switch controller modes live via:</p>
              <pre className="rounded bg-[#0B1020] p-3 font-mono text-cyan-300 overflow-x-auto">{`curl -X POST http://127.0.0.1:48152/event -H "Content-Type: application/json" -d '{"application":"GTA V","player_state":"driving"}'`}</pre>
            </div>
          </div>
        )}
      </main>
    </div>
  );
}
