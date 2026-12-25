# VeloceOS 6.0 — AETHER KDE Technical Architecture

## 1. Layered Architecture

```
+-------------------------------------------------------------------+
|  User Interfaces (Qt6/QML · KDE Plasma 6 · Native CLI)            |
|  Command Palette | Veloce Center | Veloce Overlay | Diagnostics   |
|  Veloce Settings | Veloce Explorer (Dolphin) | `velo` CLI         |
+-------------------------------------------------------------------+
|  Application Ecosystem (`crates/veloce-apps`)                     |
|  Vault · Sync · Rescue · Snapshot · Hub · Share · Clipboard ·     |
|  Connect · Focus · Studio                                         |
+-------------------------------------------------------------------+
|  VeloceOS Core (`crates/veloce-core`)                             |
|  Identity · Config (TOML) · Design Tokens · .desktop Discovery ·  |
|  Command Registry · Safe Math · Honest Monitor · Diagnostics ·    |
|  Performance Profiles · Event Bus (JSONL)                         |
+-------------------------------------------------------------------+
|  Platform & Distribution Layer (`archiso/` + `design-system/`)    |
|  Arch Linux · Linux + LTS · Btrfs + Snapper · LUKS2 · Plymouth ·  |
|  SDDM (Wayland) · KWin · Plasma 6 · PipeWire · NetworkManager     |
+-------------------------------------------------------------------+
```

## 2. Single Source of Truth Guarantees

1. **Design Tokens (`design-system/aether-tokens.json`):**
   - `design-system/generate_tokens.py` generates KDE `.colors`, Plasma `desktoptheme` colors, Konsole `.colorscheme`, CSS, Shell 24-bit ANSI, QML `AetherTokens.qml`, and runtime JSON.
   - `crates/veloce-core/src/tokens.rs` embeds the exact JSON at compile time as fallback and loads `/usr/share/veloceos/aether-tokens.json` at runtime.
   - CI enforces `generate_tokens.py --check` on every push.
2. **Configuration & State (`~/.config/veloce/config.toml`):**
   - Shared across `velo` CLI, Command Palette, Veloce Center, Veloce Overlay, Veloce Settings, Smart Workspaces, and Veloce Studio.
   - Atomic write via temporary file + rename.
3. **Application Discovery & Command Registry:**
   - One implementation in `veloce_core::apps` and `veloce_core::commands`, exposed to QML surfaces via `velo bridge search` and `velo bridge state`.
4. **Honest Telemetry:**
   - Every hardware metric in `veloce_core::monitor` and `veloce_core::diagnostics` uses `MetricValue<T>::Available(v)` or `MetricValue<T>::Unavailable(reason)`. No placeholder or fabricated numbers are ever displayed.
