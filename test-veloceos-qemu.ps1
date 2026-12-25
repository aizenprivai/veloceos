<#
.SYNOPSIS
  Launch VeloceOS 6.0 — AETHER KDE ISO in QEMU (auto-detects native Windows QEMU or WSL2 KVM QEMU).
.PARAMETER IsoPath
  Optional explicit path to the .iso file. Defaults to newest out\veloceos-aether-kde-*.iso.
.PARAMETER Memory
  RAM allocated to the VM (default: 4G).
.PARAMETER Cpus
  vCPU count (default: 4).
#>
param(
    [string]$IsoPath = "",
    [string]$Memory = "4G",
    [int]$Cpus = 4
)

$ErrorActionPreference = "Stop"

if (-not $IsoPath) {
    $OutDir = Join-Path $PSScriptRoot "out"
    $Found = Get-ChildItem -Path $OutDir -Filter "veloceos-aether-kde-*.iso" -ErrorAction SilentlyContinue |
        Sort-Object LastWriteTime -Descending |
        Select-Object -First 1
    if ($Found) {
        $IsoPath = $Found.FullName
    } else {
        $IsoPath = Join-Path $OutDir "veloceos-aether-kde-6.0-x86_64.iso"
    }
}

if (-not (Test-Path $IsoPath)) {
    Write-Host "ERREUR : ISO introuvable : $IsoPath" -ForegroundColor Red
    Write-Host "Construis d'abord l'ISO sous Linux ou WSL2 :" -ForegroundColor Yellow
    Write-Host "  ./build.sh --podman   (ou ./build.sh --docker, ou sudo ./build.sh sur Arch)" -ForegroundColor Cyan
    exit 1
}

# 1. Prefer native Windows QEMU if installed
$WinQemu = Get-Command qemu-system-x86_64 -ErrorAction SilentlyContinue
if (-not $WinQemu -and (Test-Path "C:\Program Files\qemu\qemu-system-x86_64.exe")) {
    $WinQemu = Get-Item "C:\Program Files\qemu\qemu-system-x86_64.exe"
}

if ($WinQemu) {
    Write-Host "==> Lancement de VeloceOS 6.0 — AETHER KDE dans QEMU Windows..." -ForegroundColor Cyan
    $Accel = @("-accel", "whpx,kernel-irqchip=off", "-accel", "tcg")
    & $WinQemu.FullName `
        @Accel `
        -m $Memory `
        -smp $Cpus `
        -vga virtio `
        -display sdl `
        -netdev user,id=net0 `
        -device virtio-net-pci,netdev=net0 `
        -cdrom $IsoPath `
        -boot d
    exit $LASTEXITCODE
}

# 2. Fallback to WSL2 QEMU + KVM + OVMF
$WslCheck = & wsl -l -q 2>$null
if ($LASTEXITCODE -eq 0 -and ($WslCheck -join "").Trim().Length -gt 0) {
    $IsoFull = (Resolve-Path $IsoPath).Path
    $Drive = $IsoFull.Substring(0, 1).ToLower()
    $WslIso = "/mnt/$Drive" + ($IsoFull.Substring(2) -replace "\\", "/")
    Write-Host "==> Lancement de VeloceOS 6.0 — AETHER KDE dans QEMU (WSL2 + KVM + OVMF)..." -ForegroundColor Cyan
    & wsl -u root -- env LIBGL_ALWAYS_SOFTWARE=1 qemu-system-x86_64 `
        -enable-kvm `
        -cpu host `
        -m $Memory `
        -smp $Cpus `
        -bios /usr/share/ovmf/OVMF.fd `
        -device virtio-vga,xres=1280,yres=720 `
        -display gtk `
        -netdev user,id=net0 `
        -device virtio-net-pci,netdev=net0 `
        -drive "file=$WslIso,media=cdrom,readonly=on,if=none,id=cd0" `
        -device virtio-scsi-pci `
        -device scsi-cd,drive=cd0
    exit $LASTEXITCODE
}

Write-Host "ERREUR : Aucun QEMU détecté (ni Windows, ni WSL2)." -ForegroundColor Red
Write-Host "Installe QEMU sur Windows avec : winget install SoftwareFreedomConservancy.QEMU" -ForegroundColor Yellow
exit 1
