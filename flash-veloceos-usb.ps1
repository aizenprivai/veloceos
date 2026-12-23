param(
    [switch]$AutoConfirm
)
$ErrorActionPreference = "Stop"

$LogPath = Join-Path $PSScriptRoot "flash-usb.log"
Start-Transcript -Path $LogPath -Force | Out-Null

try {
    $IsoPath = Join-Path $PSScriptRoot "out\veloceos-aether-6.0-x86_64.iso"
    if (-not (Test-Path $IsoPath)) {
        throw "ISO introuvable : $IsoPath"
    }

    Write-Host ""
    Write-Host "==============================================================" -ForegroundColor Cyan
    Write-Host "  VeloceOS 6.0 - AETHER · Flash USB & Verification Dual-Boot" -ForegroundColor Cyan
    Write-Host "==============================================================" -ForegroundColor Cyan

    # 1. Verifier / desactiver Fast Startup
    $pwrKey = "HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\Power"
    $hiber = (Get-ItemProperty -Path $pwrKey -Name HiberbootEnabled -ErrorAction SilentlyContinue).HiberbootEnabled
    if ($hiber -ne 0) {
        Set-ItemProperty -Path $pwrKey -Name HiberbootEnabled -Value 0
        Write-Host "[OK] Demarrage rapide Windows desactive." -ForegroundColor Green
    } else {
        Write-Host "[OK] Demarrage rapide Windows deja desactive." -ForegroundColor Green
    }

    # 2. Trouver la cle USB (refuse tout disque non-USB)
    $usbDisks = @(Get-Disk | Where-Object { $_.BusType -eq "USB" })
    if ($usbDisks.Count -eq 0) {
        throw "Aucune cle USB detectee."
    }

    $targetDisk = $usbDisks[0]
    $DiskNum = $targetDisk.Number
    $sizeGB = [math]::Round($targetDisk.Size / 1GB, 2)
    $isoGB = [math]::Round((Get-Item $IsoPath).Length / 1GB, 2)

    Write-Host "  ISO   : $IsoPath ($isoGB Go)" -ForegroundColor White
    Write-Host "  Cible : Disque $DiskNum - $($targetDisk.FriendlyName) ($sizeGB Go, USB)" -ForegroundColor Yellow

    if (-not $AutoConfirm) {
        Write-Host "`n  ATTENTION : Toutes les donnees du Disque $DiskNum seront effacees !" -ForegroundColor Red
        $confirm = Read-Host "Tapez OUI pour lancer le flash"
        if ($confirm -ne "OUI") {
            Write-Host "Annule." -ForegroundColor Yellow
            exit 0
        }
    } else {
        Write-Host "  Mode automatique (-AutoConfirm) active." -ForegroundColor Green
    }

    Write-Host "`n[1/3] Nettoyage du Disque $DiskNum (diskpart clean)..." -ForegroundColor Cyan
    $dpFile = Join-Path $env:TEMP "veloceos-clean-usb.txt"
    @(
        "select disk $DiskNum"
        "attributes disk clear readonly"
        "online disk noerr"
        "clean"
    ) | Set-Content -Path $dpFile -Encoding ASCII
    & diskpart.exe /s $dpFile | Out-Host
    Remove-Item -Force $dpFile -ErrorAction SilentlyContinue
    Start-Sleep -Seconds 3

    Write-Host "`n[2/3] Ecriture brute de l'ISO sur \\.\PhysicalDrive$DiskNum (blocs de 4 Mo)..." -ForegroundColor Cyan

    Add-Type -TypeDefinition @"
using System;
using System.IO;
using System.Runtime.InteropServices;
using Microsoft.Win32.SafeHandles;

public static class VeloceOsRawWriter3 {
    [DllImport("kernel32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
    private static extern SafeFileHandle CreateFile(
        string lpFileName,
        uint dwDesiredAccess,
        uint dwShareMode,
        IntPtr lpSecurityAttributes,
        uint dwCreationDisposition,
        uint dwFlagsAndAttributes,
        IntPtr hTemplateFile);

    [DllImport("kernel32.dll", SetLastError = true)]
    private static extern bool WriteFile(
        SafeFileHandle hFile,
        byte[] lpBuffer,
        uint nNumberOfBytesToWrite,
        out uint lpNumberOfBytesWritten,
        IntPtr lpOverlapped);

    [DllImport("kernel32.dll", SetLastError = true)]
    private static extern bool FlushFileBuffers(SafeFileHandle hFile);

    private const uint GENERIC_READ = 0x80000000;
    private const uint GENERIC_WRITE = 0x40000000;
    private const uint FILE_SHARE_READ = 0x00000001;
    private const uint FILE_SHARE_WRITE = 0x00000002;
    private const uint OPEN_EXISTING = 3;
    private const uint FILE_FLAG_WRITE_THROUGH = 0x80000000;

    public static void WriteIso(string isoPath, int diskNumber) {
        string target = @"\\.\PhysicalDrive" + diskNumber;
        using (SafeFileHandle handle = CreateFile(
            target,
            GENERIC_READ | GENERIC_WRITE,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            IntPtr.Zero,
            OPEN_EXISTING,
            FILE_FLAG_WRITE_THROUGH,
            IntPtr.Zero))
        {
            if (handle.IsInvalid) {
                throw new IOException("CreateFile echoue sur " + target + " (Win32 error " + Marshal.GetLastWin32Error() + ")");
            }
            using (FileStream src = new FileStream(isoPath, FileMode.Open, FileAccess.Read, FileShare.Read, 4 * 1024 * 1024)) {
                byte[] buf = new byte[4 * 1024 * 1024];
                long total = src.Length;
                long writtenTotal = 0;
                int lastPct = -1;
                int read;
                while ((read = src.Read(buf, 0, buf.Length)) > 0) {
                    int toWrite = read;
                    int rem = toWrite % 512;
                    if (rem != 0) {
                        int pad = 512 - rem;
                        Array.Clear(buf, toWrite, pad);
                        toWrite += pad;
                    }
                    uint writtenNow = 0;
                    if (!WriteFile(handle, buf, (uint)toWrite, out writtenNow, IntPtr.Zero) || writtenNow != (uint)toWrite) {
                        throw new IOException("WriteFile echoue a l'offset " + writtenTotal + " (Win32 error " + Marshal.GetLastWin32Error() + ")");
                    }
                    writtenTotal += read;
                    int pct = (int)((writtenTotal * 100) / total);
                    if (pct != lastPct) {
                        lastPct = pct;
                        Console.Write("\r  Progression : {0,3}% ({1:0.00} / {2:0.00} Go)   ", pct, writtenTotal / 1073741824.0, total / 1073741824.0);
                    }
                }
                FlushFileBuffers(handle);
                Console.WriteLine();
            }
        }
    }
}
"@

    [VeloceOsRawWriter3]::WriteIso($IsoPath, $DiskNum)

    Write-Host "`n[3/3] Rafraichissement des partitions..." -ForegroundColor Cyan
    Update-Disk -Number $DiskNum -ErrorAction SilentlyContinue

    Write-Host ""
    Write-Host "==============================================================" -ForegroundColor Green
    Write-Host "  SUCCES : VeloceOS 6.0 est flashe sur la cle USB (Disque $DiskNum) !" -ForegroundColor Green
    Write-Host "==============================================================" -ForegroundColor Green
    Write-Host "  Tu peux maintenant redemarrer sur la cle USB et lancer" -ForegroundColor White
    Write-Host "  'Installer VeloceOS 6.0 sur ce PC' -> Dual-Boot avec Windows." -ForegroundColor Cyan
} catch {
    Write-Host "`nERREUR : $($_.Exception.Message)" -ForegroundColor Red
} finally {
    Stop-Transcript | Out-Null
}
