# VeloceOS 6.0 — AETHER KDE Release Notes & Verification Matrix

## Highlights

- Complete migration from Hyprland / wlroots / `greetd` / Thunar / Kitty to **KDE Plasma 6 (Wayland)**, **KWin**, **SDDM**, **Dolphin (Veloce Explorer)**, **Konsole**, and **Spectacle**.
- Approved **AETHER Glassmorphism** visual identity (macOS-inspired frosted glass + kinetic motion) preserving exact **Egyptian Blue (`#1034A6`)**, **Stone Blue (`#080B12`–`#5E7A99`)**, and **Scarlet (`#E62E2D`)** values, plus approved semantic tokens (**Success `#38B28E`**, **Warning `#E5A93C`**).
- Shared Rust architecture (`veloce-core`, `veloce-apps`, `velo-cli`) powering unified app discovery, `velo` CLI, `ask` (local + AI), Smart Workspaces, Diagnostics (Startup, GPU, Storage, Flatpak), and all 10 ecosystem apps.
- Fixed upstream audit bugs: broken `greetd` `/usr/local/bin/quick-session` path, installer `veloce-live` vs `veloceos-live` sudoers cleanup mismatch, and stale `__QUICKOS_*` / lowercase `__veloceos_*` placeholders.

---

## Honest Verification Matrix

| Area | Implemented | Built Successfully | Static / Unit Tested | VM Tested (QEMU) | Physical Hardware Tested |
|---|:---:|:---:|:---:|:---:|:---:|
| Centralized Design Tokens & Generator | Yes | Yes | Yes (`--check` 7/7) | Pending | Pending |
| `veloce-core` Rust Library | Yes | Yes (`release` & `debug`) | Yes (8/8 tests) | N/A | N/A |
| `veloce-apps` 10-App Ecosystem | Yes | Yes (`release` & `debug`) | Yes (6/6 tests) | Pending | Pending |
| `velo-cli` Native `velo` Binary | Yes | Yes (`release` & `debug`) | Yes (2/2 + live smoke) | Pending | Pending |
| KDE Plasma 6 / SDDM / KWin / Dolphin / Konsole Configs | Yes | N/A (config) | Yes (19/19 INI + JSON) | Pending | Pending |
| QML Surfaces (Palette, Center, Overlay, Diagnostics, SDDM) | Yes | N/A (QML) | Static syntax/token check | Pending | Pending |
| ArchISO `.iso` Image (`build.sh`) | Yes | Pending Linux/Docker host | CI + `profiledef.sh` check | Pending | Pending |
| Offline PC Installer (Btrfs + Snapper + LUKS2 + Dual-Boot) | Yes | N/A (Python) | Python compile OK | Pending | Pending |

## Known Limitations & Next Validation Steps

1. **ISO Build & VM Boot:** The development host used for Milestones 0–9 runs Windows without WSL2/Docker/QEMU installed. Building the `.iso` via `./build.sh --docker` (or native Arch) and booting it in QEMU UEFI + BIOS is the next required validation step before tagging a public release.
2. **QML Runtime Interactive Bindings:** The QML surfaces (`CommandPalette.qml`, `VeloceOverlayCenter.qml`, `VeloceOverlay.qml`, `VeloceDiagnostics.qml`) define the full AETHER frosted-glass visual layouts and are backed by `velo bridge`; live process-invocation wiring in Plasma 6 (via a lightweight Qt6 C++/PySide6 QML runner or Plasma Applet DataSource) should be verified during VM testing.
3. **Physical Hardware Matrix:** GPU acceleration (Intel/AMD/NVIDIA-open), Wi-Fi (`iwd`), Bluetooth (`bluedevil`), audio (`pipewire`), multi-monitor (`kscreen`), and sleep/resume require physical hardware validation after VM sign-off.
