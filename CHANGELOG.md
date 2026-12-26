# Changelog

## [1.0.0] - 2026-12-26

- Initial complete Veyra monorepo architecture (Kotlin Android, Rust Windows backend, React + TypeScript + Tauri desktop UI, optional C Windows VHF interface).
- Compact 48-byte little-endian binary UDP protocol shared byte-for-byte between Rust and Kotlin.
- 8-slot virtual controller abstraction with automatic XInput (slots 1-4) to Generic HID (slots 5-8) promotion and stale-input timeout release.
- Starter game & emulator JSON profiles (GTA V, Forza Horizon 5, EA Sports FC 25, RDR2, Euro Truck Simulator 2, MSFS, PPSSPP, RetroArch, Dolphin, PCSX2, RPCS3).
- Reusable themes, Python telemetry bridge example, and Integration SDK specification.
- Production GitHub Actions CI workflow and partial-success multi-platform Release workflow.
- Professional Veyra geometric V brand icon suite (SVG master, tray mark, Android adaptive XML, high-res app icon).
