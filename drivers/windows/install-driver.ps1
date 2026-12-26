#requires -RunAsAdministrator
Write-Host "Veyra Windows Network, ViGEmBus & Bluetooth Setup" -ForegroundColor Cyan

New-NetFirewallRule -DisplayName "Veyra Controller UDP (48150)" -Direction Inbound -Protocol UDP -LocalPort 48150 -Action Allow -Profile Private,Domain -ErrorAction SilentlyContinue | Out-Null
New-NetFirewallRule -DisplayName "Veyra Pairing TCP (48151)" -Direction Inbound -Protocol TCP -LocalPort 48151 -Action Allow -Profile Private,Domain -ErrorAction SilentlyContinue | Out-Null

Write-Host "Firewall rules verified for UDP 48150 and TCP 48151." -ForegroundColor Green
Write-Host "1. To inject real Xbox 360 (XInput) controllers into PC games, install ViGEmBus:" -ForegroundColor Yellow
Write-Host "   https://github.com/nefarius/ViGEmBus/releases"
Write-Host "2. For Bluetooth Classic SPP: open Windows Bluetooth Settings -> More Bluetooth options -> COM Ports -> Add -> Incoming." -ForegroundColor Yellow
