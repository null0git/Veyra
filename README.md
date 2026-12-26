# Veyra — Universal Virtual Gaming Controller Platform

**One phone. Eight players. Unlimited controller designs.**

Veyra turns Android smartphones into customizable, low-latency virtual gaming controllers for Windows PCs over Wi-Fi, mobile hotspot, or Bluetooth.

## Technology Stack

- **Android App (`android/`)**: Kotlin + Jetpack Compose + custom Canvas controller rendering + coroutines UDP/TCP networking + haptics & IMU sensors.
- **Windows Backend (`desktop/backend/`)**: Rust (Tokio async UDP/TCP, 48-byte binary protocol, 8-slot virtual controller abstraction, pairing auth, stale-input watchdog, haptics router, macro safety engine).
- **Desktop Interface (`desktop/frontend/` + `desktop/src-tauri/`)**: React + TypeScript + Tauri v2.
- **Optional Windows Driver (`drivers/windows/`)**: C/C++ Virtual HID Framework (VHF) report interface and setup helper.
- **Shared Contracts (`shared/`)**: Binary protocol spec, Protocol Buffers definition, and JSON schemas for profiles, themes, layouts, and integration telemetry.

## CI & Resilient Partial-Success Releases

- **`.github/workflows/ci.yml`**: Runs on every push and pull request. Validates JSON schemas & workflow YAML, checks Rust formatting/clippy/tests on Linux & Windows, typechecks/builds the React desktop UI, and tests/compiles the Android Kotlin APK.
- **`.github/workflows/release.yml`**: Triggered by `v*.*.*` tags or manual dispatch. Builds Windows Desktop (NSIS & MSI), Windows Server CLI ZIP, Android APK, Android AAB, and Profiles/SDK Bundle independently. **If one platform build fails, the workflow still creates the GitHub Release with all successful artifacts** and posts a clear status table plus `SHA256SUMS.txt`.

## Quick Verification

```bash
# Validate shared schemas, game profiles, and themes
node scripts/validate-schemas.mjs

# Run Rust protocol & controller-pool tests
cd desktop/backend && cargo test

# Build desktop frontend
cd desktop/frontend && npm install && npm run build

# Test Android Kotlin packet encoding
cd android && ./gradlew testDebugUnitTest
```

## License

Apache-2.0
"# Veyra" 
