# VeloceOS 6.0 — AETHER KDE

> **Built with intention. Designed to move.**

**VeloceOS 6.0 — AETHER KDE** is a cohesive, crash-proof **Arch Linux** operating system powered by **KDE Plasma 6 (Wayland)**, a centralized **AETHER Glassmorphism** design system, a shared **Rust Core (`veloce-core`)**, a native **`velo` CLI**, and an integrated suite of desktop surfaces and applications.

---

## Visual Identity — AETHER Glassmorphism

All themes (KDE Plasma 6, KWin, Qt6, GTK3/4, SDDM, Plymouth, Konsole, Dolphin, and Veloce apps) are generated deterministically from one source of truth: [`design-system/aether-tokens.json`](design-system/aether-tokens.json).

- **Egyptian Blue:** `#1034A6` (highlight `#1B45C4`) — primary brand identity & active focus
- **Stone Blue:** `#080B12` → `#0E1523` → `#141F33` → `#2D4363` → `#5E7A99` — frosted-glass surfaces & hierarchy
- **Scarlet:** `#E62E2D` (highlight `#F24443`) — focal alerts, destructive hover & boot progress
- **Semantic Status:** Success `#38B28E` · Warning `#E5A93C` · Error `#E62E2D`
- **Aesthetic & Motion:** macOS-inspired frosted glassmorphism + kinetic animations (`140–180 ms`), `Inter` UI typography, `JetBrainsMono Nerd Font` monospace, `Papirus-Dark` icons, and the **Orbital Wing** emblem.

---

## Desktop Experience

- **KDE Plasma 6 + KWin (Wayland) + SDDM** — single floating frosted-glass bottom dock, 100% unobstructed top edge, discreet frosted-glass desktop widgets, right-side minimalist window controls, and full Plymouth → SDDM → KScreenLocker continuity.
- **Veloce Command Palette (`Super + Space`)** — Spotlight/Raycast-style frosted-glass launcher for apps, `velo` commands, Smart Workspaces, settings, and inline calculations.
- **Veloce Center (`Super + N`)** — bottom-right frosted-glass Quick Settings & Notifications hub.
- **Veloce Overlay (`Super + O`)** — top-center retractable Dynamic Pill / Island for transient OSD, live status, and 1-click contextual actions.
- **Veloce Explorer (Dolphin)** — advanced mode with full toolbar, split view, integrated Konsole terminal, previews, and custom VeloceOS KIO contextual actions.
- **Konsole** — default terminal everywhere with frosted KWin blur, AETHER palette, Zsh, Starship, and `velo` shell completions.

---

## Unified `velo` CLI & Application Ecosystem

Powered by `crates/veloce-core`, `crates/veloce-apps`, and `crates/velo-cli`:

- **Applications:** `velo launch <app>`, `open`, `run`, `search`, `where`, `kill`, `history`, `alias`
- **System & Diagnostics:** `velo sys`, `perf`, `monitor`, `diag <startup|gpu|storage|flatpak|all>`, `services`, `devices`, `net`, `ports`, `update`, `clean`, `pkg`, `snapshot`
- **Desktop & Queries:** `velo theme`, `desktop`, `workspace <status|list|switch>`, `ask <question>` (offline VeloceOS Core answers + Ollama/external AI), `completions <zsh|bash|fish>`
- **Native Ecosystem (`velo app <name>`):** `vault`, `sync`, `rescue`, `snapshot`, `hub`, `share`, `clipboard`, `connect`, `focus`, `studio`

---

## Build & Test

### Run Rust Core, Apps & CLI tests locally
```bash
cargo test --workspace
python3 design-system/generate_tokens.py --check
```

### Build the Hybrid UEFI + BIOS ArchISO
```bash
# Native Arch Linux
sudo pacman -S --needed archiso grub libisoburn dosfstools squashfs-tools rust python git
sudo ./build.sh

# Any Linux / WSL2 host with Docker or Podman
./build.sh --docker   # or --podman
```

Output: `out/veloceos-aether-kde-6.0-x86_64.iso` and `.sha256`.

See [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) and [`docs/RELEASE_NOTES.md`](docs/RELEASE_NOTES.md) for technical documentation and validation status.

## License

MIT — see [LICENSE](LICENSE).
