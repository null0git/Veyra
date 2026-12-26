import { useState } from 'react';
import type { PlayerSlot } from './types/veyra';

const initialSlots: PlayerSlot[] = Array.from({ length: 8 }, (_, idx) => ({
  slot: (idx + 1) as PlayerSlot['slot'],
  connected: false,
  backendType: idx < 4 ? 'xinput' : 'generic_hid',
  activeMode: 'gamepad',
}));

export default function App() {
  const [slots, setSlots] = useState<PlayerSlot[]>(initialSlots);
  const [activeTab, setActiveTab] = useState<'dashboard' | 'controllers' | 'profiles' | 'studio'>('dashboard');

  const toggleSlot = (slotNum: number) => {
    setSlots((prev) =>
      prev.map((s) =>
        s.slot === slotNum
          ? {
              ...s,
              connected: !s.connected,
              deviceName: !s.connected ? `Android P${slotNum}` : undefined,
              transport: !s.connected ? 'wifi' : undefined,
              batteryPct: !s.connected ? 92 : undefined,
              rttMs: !s.connected ? 4.2 : undefined,
            }
          : s,
      ),
    );
  };

  const connectedCount = slots.filter((s) => s.connected).length;

  return (
    <div className="min-h-screen flex bg-[#0B1020] text-[#E8EDF7]">
      <aside className="w-60 border-r border-slate-800/80 p-5 flex flex-col gap-2">
        <div className="text-xl font-semibold tracking-tight mb-6">Veyra</div>
        {(['dashboard', 'controllers', 'profiles', 'studio'] as const).map((tab) => (
          <button
            key={tab}
            type="button"
            onClick={() => setActiveTab(tab)}
            className={`text-left px-3 py-2 rounded-lg text-sm capitalize transition-colors ${
              activeTab === tab
                ? 'bg-[#3478F6] text-white'
                : 'text-slate-400 hover:text-white hover:bg-slate-800/60'
            }`}
          >
            {tab}
          </button>
        ))}
      </aside>
      <main className="flex-1 p-8">
        <header className="mb-8">
          <h1 className="text-2xl font-semibold">Controller Overview</h1>
          <p className="text-sm text-slate-400 mt-1">
            {connectedCount} of 8 virtual controller slots active · UDP 48150 · TCP 48151
          </p>
        </header>
        <section className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-4">
          {slots.map((slot) => (
            <div key={slot.slot} className="rounded-xl border border-slate-800 bg-[#151D32] p-4 flex flex-col gap-3">
              <div className="flex items-center justify-between">
                <span className="font-medium">Player {slot.slot}</span>
                <span className="text-xs text-slate-400 uppercase">{slot.backendType}</span>
              </div>
              <p className="text-sm text-slate-300">
                {slot.connected ? slot.deviceName : 'Slot available'}
              </p>
              <button
                type="button"
                onClick={() => toggleSlot(slot.slot)}
                className="mt-auto px-3 py-1.5 rounded-lg text-xs font-medium bg-slate-800 hover:bg-slate-700 text-slate-100"
              >
                {slot.connected ? 'Disconnect' : 'Simulate connect'}
              </button>
            </div>
          ))}
        </section>
      </main>
    </div>
  );
}
