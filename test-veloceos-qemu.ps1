<#
.SYNOPSIS
  Launch VeloceOS 6.0 ISO in hardware-accelerated UEFI QEMU (KVM + OVMF + WSLg).
  Uses standard virtio-vga + GTK (no broken WSLg EGL/ZINK gl=on).
#>
$ErrorActionPreference = "Stop"

$IsoWin = Join-Path $PSScriptRoot "out\veloceos-aether-6.0-x86_64.iso"
if (-not (Test-Path $IsoWin)) {
    Write-Host "ERREUR : ISO introuvable : $IsoWin" -ForegroundColor Red
    exit 1
}

Write-Host "==> Lancement de VeloceOS 6.0 dans QEMU (UEFI + KVM + WSLg)..." -ForegroundColor Cyan

wsl -d Ubuntu -u root -- env LIBGL_ALWAYS_SOFTWARE=1 qemu-system-x86_64 `
    -enable-kvm `
    -cpu host `
    -m 4G `
    -smp 4 `
    -bios /usr/share/ovmf/OVMF.fd `
    -device virtio-vga,xres=1280,yres=720 `
    -display gtk `
    -netdev user,id=net0 `
    -device virtio-net-pci,netdev=net0 `
    -drive file=/mnt/c/Users/carbo/.gemini/antigravity/scratch/veloceos/out/veloceos-aether-6.0-x86_64.iso,media=cdrom,readonly=on,if=none,id=cd0 `
    -device virtio-scsi-pci `
    -device scsi-cd,drive=cd0
