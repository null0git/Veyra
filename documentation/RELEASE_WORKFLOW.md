# Release Workflow Guide

Trigger a release by pushing a semantic tag:

```bash
git tag v1.0.0
git push origin v1.0.0
```

## Partial-Success Behavior

Each build target runs independently with `continue-on-error: true`:

1. Windows Desktop Installer (MSI & NSIS via Tauri)
2. Windows Headless Server CLI (portable ZIP)
3. Android APK (signed if keystore secrets are set, otherwise unsigned)
4. Android App Bundle (AAB)
5. Profiles, Themes & SDK Bundle

The final `publish-release` job uses `if: always()`, collects **only the succeeded artifacts**, generates `SHA256SUMS.txt`, and publishes the GitHub Release with a clear pass/skip status table. It fails only if zero artifacts succeeded.
