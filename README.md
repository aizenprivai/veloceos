# VeloceOS 6.0 — AETHER

> **Built with intention. Designed to move.**

![VeloceOS desktop](docs/assets/desktop.png)

**VeloceOS** is an AI-first, crash-proof **Arch Linux** daily driver with its own visual identity, **AETHER**: a strict three-colour system (**Egyptian Blue**, **Stone Blue**, **Scarlet Red**), the **Orbital Wing** emblem, a kinetic Hyprland 0.57+ (Lua) desktop, and a unified `veloce` command suite.

Website: **https://aizenprivai.github.io/veloceos/**


## Highlights

- **AETHER identity** — Egyptian Blue (`#1034A6`) carries identity, Stone Blue (`#080B12`…`#5E7A99`) carries surfaces, Scarlet Red (`#E62E2D`) is reserved for what deserves attention (active workspace, focused selection, alerts). Design tokens live in `archiso/airootfs/usr/share/veloceos/aether-tokens.{css,sh}`.
- **Desktop** — Hyprland 0.57+ native Lua config, three floating Waybar blades with the Orbital Wing at top-left, an `AETHER // LAUNCH` Rofi launcher, SwayNC control centre, Kitty, GTK3 apps sharing one stylesheet, and a `labwc` safe-graphics fallback.
- **Boot animation** — Plymouth theme `veloce-aether` (Orbital Wing, orbital sweep, Scarlet Red progress bar, LUKS unlock dialog). Preview with `veloce boot-preview`.
- **`veloce` CLI** — `info`, `about`, `hw`, `disk`, `net`, `ps`, `top`, `pkg`, `update`, `snapshot`, `rollback`, `doctor`, `clean`, `ai`, `ask`, `llm`, `agent`, `game`, `keymap`, `wifi`, `wallpaper`, `settings`, `store`, `install`, `new-cmd`. Personal commands go in `~/.config/veloce/commands/`.
- **AI hub** — `Super+A` opens the VeloceOS AI Hub (Google Antigravity via AUR, Claude Code, Gemini CLI, Codex CLI, Ollama + Open WebUI); `Super+Shift+A` opens a floating scratchpad.
- **Crash-proof Arch** — Btrfs subvolumes (`@`, `@home`, `@log`, `@pkg`, `@snapshots`), Snapper + `snap-pac` + `grub-btrfs` bootable snapshots, `linux` + `linux-lts`, optional LUKS2, Windows Dual-Boot via `os-prober`.
- **Live USB that works out of the box** — 50 % RAM writable overlay (`cow_spacesize=50%`), preconfigured Arch mirrors, automatic pacman keyring init, Intel VMD/NVMe support.

## Keyboard shortcuts

| Keys | Action |
| --- | --- |
| `Super` (tap) / `Super+D` / `Alt+Space` | Launcher |
| `Super+W` / `Super+Return` | Terminal (Kitty) |
| `Super+B` / `Super+E` | Firefox / Files |
| `Super+A` / `Super+Shift+A` | AI Hub / AI scratchpad |
| `Super+Shift+B` | Wallpaper gallery |
| `Super+Shift+W` | Wi-Fi picker |
| `Super+I` / `Super+Shift+I` | Settings / About VeloceOS |
| `Super+H` | Shortcut cheatsheet |
| `Super+Space` | Control centre |
| `Super+G` | Performance / Eco mode |
| `Super+L` / `Super+Escape` | Lock / Power menu |
| `Super+Q`, `Super+F`, `Super+M` | Close / Float / Fullscreen |
| `Super+1…9` (+`Shift`) | Switch workspace (move window) |

## Project structure

- `build.sh` — builds the hybrid UEFI + BIOS ISO natively on Arch (`sudo ./build.sh`) or from any Linux/WSL2 host (`./build.sh --podman` / `--docker`).
- `archiso/` — the archiso profile (`profiledef.sh`, `packages.x86_64`, `pacman.conf`, `grub/`, `syslinux/`, `airootfs/`).
- `archiso/airootfs/usr/share/veloceos/` — logo, ASCII art, AETHER tokens, shared GTK stylesheet.
- `archiso/airootfs/usr/share/plymouth/themes/veloce-aether/` — boot animation.
- `archiso/airootfs/usr/local/bin/` — `veloce` CLI, desktop tools, and the offline installer (installer components).
- `flash-veloceos-usb.ps1` / `test-veloceos-qemu.ps1` — Windows helpers to flash a USB stick and test in QEMU.
- `.github/workflows/` — CI (ShellCheck, Python, Lua, `.desktop`, JSON/XML, Plymouth, Hyprland IPC) and GitHub Pages deployment.

## Build the ISO

```bash
# Native Arch Linux
sudo pacman -S --needed archiso grub libisoburn dosfstools squashfs-tools git
git clone https://github.com/aizenprivai/veloceos.git
cd veloceos
sudo ./build.sh

# Any Linux / WSL2 host
./build.sh --podman      # or --docker
```

Output: `out/veloceos-aether-6.0-x86_64.iso` and its `.sha256`.

Optional environment variables: `VELOCEOS_PACMAN_CACHE` (persistent package cache), `VELOCEOS_WORK_DIR`, `VELOCEOS_OUT_DIR`. 

## Flash to USB

On Windows, from an **Administrator** terminal:

```powershell
powershell -ExecutionPolicy Bypass -File .\flash-veloceos-usb.ps1 -AutoConfirm
```

On Linux, with optional LUKS2 persistence (replace `/dev/sdX`, check with `lsblk`):

```bash
sudo dd if=out/veloceos-aether-6.0-x86_64.iso of=/dev/sdX bs=4M status=progress conv=fsync
sudo sgdisk -e /dev/sdX
sudo sgdisk -n 0:0:0 -t 0:8300 -c 0:VELOCEOS_PERSIST /dev/sdX
sudo partprobe /dev/sdX
sudo cryptsetup luksFormat --type luks2 --label VELOCEOS_PERSIST /dev/sdX3
sudo cryptsetup open /dev/sdX3 veloceos_persist
sudo mkfs.ext4 -F -L VELOCEOS_PERSIST /dev/mapper/veloceos_persist
sudo cryptsetup close veloceos_persist
```

Then pick **Mode Persistant Chiffre (LUKS)** in GRUB.

## Install on a PC (Dual-Boot with Windows)

1. In Windows, disable Fast Startup and free at least 30 GB (or reuse an existing unallocated/Linux partition).
2. Boot the VeloceOS USB, press `Super`, launch **Installer VeloceOS 6.0**.
3. Choose **Full disk** (Btrfs + Snapper, optional LUKS2) or **Dual-Boot**: select the target partition and keep the existing Windows FAT32 EFI partition (it is not formatted).
4. GRUB is configured with **Windows Boot Manager** (via `os-prober` plus a guaranteed UEFI chainloader fallback).

## Test in QEMU

```bash
qemu-system-x86_64 -enable-kvm -cpu host -m 4G -smp 4 \
  -bios /usr/share/ovmf/OVMF.fd \
  -device virtio-scsi-pci,id=scsi0 \
  -drive file=out/veloceos-aether-6.0-x86_64.iso,media=cdrom,readonly=on,if=none,id=cd0 \
  -device scsi-cd,drive=cd0,bus=scsi0.0 -vga virtio
```

## License

MIT — see [LICENSE](LICENSE).
