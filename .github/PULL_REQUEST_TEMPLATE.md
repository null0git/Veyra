## Summary

Briefly describe what this PR changes and which subsystem(s) it touches.

## Subsystems Affected

- [ ] Rust Windows backend (`desktop/backend/`)
- [ ] Desktop UI / Tauri (`desktop/frontend/`, `desktop/src-tauri/`)
- [ ] Android Kotlin app (`android/`)
- [ ] Shared protocol / schemas (`shared/`)
- [ ] Profiles / themes (`profiles/`, `themes/`)
- [ ] CI / release workflows (`.github/workflows/`)

## Verification Checklist

- [ ] Shared binary protocol layout stays byte-compatible across Rust and Kotlin
- [ ] Stale-input timeout releases all held inputs on disconnect
- [ ] JSON schemas validated via `node scripts/validate-schemas.mjs`
- [ ] No secrets, tokens, or keystores committed
