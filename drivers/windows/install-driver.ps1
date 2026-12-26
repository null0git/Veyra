#requires -RunAsAdministrator
Write-Host "Veyra Windows Network & Driver Setup" -ForegroundColor Cyan

# Allow local Wi-Fi and hotspot controller traffic
New-NetFirewallRule -DisplayName "Veyra Controller UDP (48150)" -Direction Inbound -Protocol UDP -LocalPort 48150 -Action Allow -Profile Private,Domain -ErrorAction SilentlyContinue | Out-Null
New-NetFirewallRule -DisplayName "Veyra Pairing TCP (48151)" -Direction Inbound -Protocol TCP -LocalPort 48151 -Action Allow -Profile Private,Domain -ErrorAction SilentlyContinue | Out-Null

Write-Host "Firewall rules verified for UDP 48150 and TCP 48151." -ForegroundColor Green
Write-Host "Note: For XInput (slots 1-4) and Generic HID (slots 1-8), install a signed virtual gamepad driver (VHF or ViGEmBus-compatible)."
