# Veyra Architecture

## Data Flow

1. **Android Client (Kotlin / Jetpack Compose)** samples multitouch, analog controls, and optional IMU data.
2. Frames are encoded into a compact **48-byte little-endian binary packet** with magic bytes `VY`, sequence number, and FNV-1a checksum.
3. Packets travel over **UDP port 48150** (pairing & config over **TCP port 48151**).
4. **Rust Windows Backend** validates the session token, rejects out-of-order datagrams, and submits state to the **VirtualControllerBackend** trait.
5. Slots 1–4 bind via **XInput**; slots 5–8 promote automatically to **Generic HID / VHF**.
6. A watchdog releases every held button/axis if a client stops transmitting beyond `stale_timeout_ms`.
7. Game rumble commands flow back to the phone as **12-byte RumblePacket** frames (`PKT_RUMBLE_FEEDBACK = 0x10`).
