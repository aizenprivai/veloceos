#!/usr/bin/env python3
"""VeloceOS 6.0 — AETHER Glassmorphism Centralized Design Token Generator.

Reads design-system/aether-tokens.json and deterministically generates all
platform theme outputs:
  - /usr/share/veloceos/aether-tokens.json (runtime copy)
  - /usr/share/veloceos/aether-tokens.css  (GTK / CSS)
  - /usr/share/veloceos/aether-tokens.sh   (Shell 24-bit ANSI)
  - /usr/share/veloceos/AetherTokens.qml   (QtQuick / Plasma / Kirigami)
  - /usr/share/color-schemes/VeloceAETHER.colors (KDE Plasma 6 / Qt6)
  - /usr/share/plasma/desktoptheme/veloce-aether/colors (Plasma 6 Desktop Theme)
  - /etc/skel/.local/share/konsole/VeloceAETHER.colorscheme (Konsole)

Use `--check` in CI to verify zero drift between source tokens and outputs.
"""
import argparse
import json
import os
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
TOKENS_SRC = os.path.join(ROOT, "design-system", "aether-tokens.json")
AIROOTFS = os.path.join(ROOT, "archiso", "airootfs")


def hex_to_rgb(h: str) -> tuple[int, int, int]:
    h = h.lstrip("#")
    return int(h[0:2], 16), int(h[2:4], 16), int(h[4:6], 16)


def rgb_csv(h: str) -> str:
    r, g, b = hex_to_rgb(h)
    return f"{r},{g},{b}"


def ansi_fg(h: str) -> str:
    r, g, b = hex_to_rgb(h)
    return f"\\033[38;2;{r};{g};{b}m"


def rgba_str(h: str, alpha: float) -> str:
    r, g, b = hex_to_rgb(h)
    return f"rgba({r}, {g}, {b}, {alpha:.2f})"


def build_outputs(tokens: dict) -> dict[str, str]:
    c = tokens["colors"]
    g = tokens["glass"]
    r = tokens["radii"]
    t = tokens["typography"]
    m = tokens["motion"]

    egyptian = c["brand"]["egyptian"]
    egyptian_hi = c["brand"]["egyptian_hi"]
    void = c["surface"]["void"]
    base = c["surface"]["base"]
    elevated = c["surface"]["elevated"]
    stone_deep = c["surface"]["stone_deep"]
    stone = c["surface"]["stone"]
    stone_ml = c["surface"]["stone_mid_light"]
    stone_lt = c["surface"]["stone_light"]
    scarlet = c["accent"]["scarlet"]
    scarlet_hi = c["accent"]["scarlet_hi"]
    txt_pri = c["text"]["primary"]
    txt_sec = c["text"]["secondary"]
    txt_mut = c["text"]["muted"]
    st_ok = c["status"]["success"]
    st_warn = c["status"]["warning"]
    st_err = c["status"]["error"]

    outputs: dict[str, str] = {}

    # 1. Runtime JSON copy
    outputs["usr/share/veloceos/aether-tokens.json"] = json.dumps(tokens, indent=2) + "\n"

    # 2. CSS tokens (GTK3/4 + shared web/app styling)
    outputs["usr/share/veloceos/aether-tokens.css"] = f"""/* ============================================================================
 * VeloceOS 6.0 — AETHER Glassmorphism Design Tokens (Auto-generated)
 * Source: design-system/aether-tokens.json
 * Official Palette:
 *   - Egyptian Blue : {egyptian} / {egyptian_hi}
 *   - Stone Blue    : {void} .. {stone_lt}
 *   - Scarlet       : {scarlet} / {scarlet_hi}
 *   - Semantic      : Success {st_ok} · Warning {st_warn} · Error {st_err}
 * ============================================================================ */

@define-color aether_void           {void};
@define-color aether_surface        {base};
@define-color aether_surface_hi     {elevated};
@define-color aether_stone_deep     {stone_deep};
@define-color aether_stone          {stone};
@define-color aether_stone_light    {stone_lt};
@define-color aether_egyptian       {egyptian};
@define-color aether_egyptian_hi    {egyptian_hi};
@define-color aether_scarlet        {scarlet};
@define-color aether_scarlet_hi     {scarlet_hi};
@define-color aether_text_primary   {txt_pri};
@define-color aether_text_secondary {txt_sec};
@define-color aether_text_muted     {txt_mut};
@define-color aether_success        {st_ok};
@define-color aether_warning        {st_warn};
@define-color aether_error          {st_err};
@define-color aether_glass_panel    {rgba_str(base, g["panel_opacity"])};
@define-color aether_glass_overlay  {rgba_str(elevated, g["overlay_opacity"])};
@define-color aether_glass_rim      {g["rim_rgba"]};
"""

    # 3. Shell 24-bit ANSI tokens
    outputs["usr/share/veloceos/aether-tokens.sh"] = f"""#!/usr/bin/env bash
# VeloceOS 6.0 — AETHER Glassmorphism 24-bit ANSI Shell Tokens (Auto-generated)
# Source: design-system/aether-tokens.json

export AETHER_RESET='\\033[0m'
export AETHER_BOLD='\\033[1m'
export AETHER_DIM='\\033[2m'
export AETHER_EGYPTIAN='{ansi_fg(egyptian)}'
export AETHER_EGYPTIAN_HI='{ansi_fg(egyptian_hi)}'
export AETHER_STONE='{ansi_fg(stone)}'
export AETHER_STONE_LIGHT='{ansi_fg(stone_lt)}'
export AETHER_SCARLET='{ansi_fg(scarlet)}'
export AETHER_SUCCESS='{ansi_fg(st_ok)}'
export AETHER_WARNING='{ansi_fg(st_warn)}'
export AETHER_ERROR='{ansi_fg(st_err)}'
export AETHER_TEXT='{ansi_fg(txt_pri)}'
"""

    # 4. QtQuick / QML tokens (for SDDM, Plasma widgets, Command Palette, Center, Overlay, Apps)
    outputs["usr/share/veloceos/AetherTokens.qml"] = f"""// VeloceOS 6.0 — AETHER Glassmorphism QML Design Tokens (Auto-generated)
// Source: design-system/aether-tokens.json
pragma Singleton
import QtQuick

QtObject {{
    // Official AETHER Palette
    readonly property color egyptian: "{egyptian}"
    readonly property color egyptianHi: "{egyptian_hi}"
    readonly property color voidBg: "{void}"
    readonly property color surface: "{base}"
    readonly property color surfaceElevated: "{elevated}"
    readonly property color stoneDeep: "{stone_deep}"
    readonly property color stone: "{stone}"
    readonly property color stoneLight: "{stone_lt}"
    readonly property color scarlet: "{scarlet}"
    readonly property color scarletHi: "{scarlet_hi}"

    // Text & Semantic Status
    readonly property color textPrimary: "{txt_pri}"
    readonly property color textSecondary: "{txt_sec}"
    readonly property color textMuted: "{txt_mut}"
    readonly property color statusSuccess: "{st_ok}"
    readonly property color statusWarning: "{st_warn}"
    readonly property color statusError: "{st_err}"

    // Frosted Glass Surfaces
    readonly property real panelOpacity: {g["panel_opacity"]}
    readonly property real overlayOpacity: {g["overlay_opacity"]}
    readonly property color glassPanel: Qt.rgba({hex_to_rgb(base)[0]/255:.4f}, {hex_to_rgb(base)[1]/255:.4f}, {hex_to_rgb(base)[2]/255:.4f}, {g["panel_opacity"]})
    readonly property color glassOverlay: Qt.rgba({hex_to_rgb(elevated)[0]/255:.4f}, {hex_to_rgb(elevated)[1]/255:.4f}, {hex_to_rgb(elevated)[2]/255:.4f}, {g["overlay_opacity"]})
    readonly property color glassRim: Qt.rgba({hex_to_rgb(stone_lt)[0]/255:.4f}, {hex_to_rgb(stone_lt)[1]/255:.4f}, {hex_to_rgb(stone_lt)[2]/255:.4f}, 0.22)

    // Radii & Motion
    readonly property int radiusControl: {r["control"]}
    readonly property int radiusWindow: {r["window"]}
    readonly property int radiusCard: {r["card"]}
    readonly property int radiusDock: {r["dock"]}
    readonly property int radiusPill: {r["pill"]}
    readonly property int durationMicro: {m["micro_ms"]}
    readonly property int durationOverlay: {m["overlay_ms"]}
    readonly property int durationWindow: {m["window_ms"]}

    // Typography
    readonly property string fontUi: "{t["ui_family"]}"
    readonly property string fontMono: "{t["mono_family"]}"
}}
"""

    # 5. KDE Plasma 6 / Qt6 Color Scheme (VeloceAETHER.colors)
    kde_colors = f"""[ColorEffects:Disabled]
Color={rgb_csv(stone_deep)}
ColorAmount=0
ColorEffect=0
ContrastAmount=0.65
ContrastEffect=1
IntensityAmount=0.1
IntensityEffect=2

[ColorEffects:Inactive]
ChangeSelectionColor=true
Color={rgb_csv(void)}
ColorAmount=0.025
ColorEffect=2
ContrastAmount=0.1
ContrastEffect=2
Enable=false
IntensityAmount=0
IntensityEffect=0

[Colors:Button]
BackgroundAlternate={rgb_csv(stone_deep)}
BackgroundNormal={rgb_csv(elevated)}
DecorationFocus={rgb_csv(egyptian)}
DecorationHover={rgb_csv(egyptian_hi)}
ForegroundActive={rgb_csv(egyptian_hi)}
ForegroundInactive={rgb_csv(txt_mut)}
ForegroundLink={rgb_csv(egyptian_hi)}
ForegroundNegative={rgb_csv(st_err)}
ForegroundNeutral={rgb_csv(st_warn)}
ForegroundNormal={rgb_csv(txt_pri)}
ForegroundPositive={rgb_csv(st_ok)}
ForegroundVisited={rgb_csv(stone_lt)}

[Colors:Complementary]
BackgroundAlternate={rgb_csv(base)}
BackgroundNormal={rgb_csv(void)}
DecorationFocus={rgb_csv(egyptian)}
DecorationHover={rgb_csv(egyptian_hi)}
ForegroundActive={rgb_csv(egyptian_hi)}
ForegroundInactive={rgb_csv(txt_mut)}
ForegroundLink={rgb_csv(egyptian_hi)}
ForegroundNegative={rgb_csv(st_err)}
ForegroundNeutral={rgb_csv(st_warn)}
ForegroundNormal={rgb_csv(txt_pri)}
ForegroundPositive={rgb_csv(st_ok)}
ForegroundVisited={rgb_csv(stone_lt)}

[Colors:Header]
BackgroundAlternate={rgb_csv(void)}
BackgroundNormal={rgb_csv(base)}
DecorationFocus={rgb_csv(egyptian)}
DecorationHover={rgb_csv(egyptian_hi)}
ForegroundActive={rgb_csv(egyptian_hi)}
ForegroundInactive={rgb_csv(txt_mut)}
ForegroundLink={rgb_csv(egyptian_hi)}
ForegroundNegative={rgb_csv(st_err)}
ForegroundNeutral={rgb_csv(st_warn)}
ForegroundNormal={rgb_csv(txt_pri)}
ForegroundPositive={rgb_csv(st_ok)}
ForegroundVisited={rgb_csv(stone_lt)}

[Colors:Header][Inactive]
BackgroundAlternate={rgb_csv(void)}
BackgroundNormal={rgb_csv(void)}
DecorationFocus={rgb_csv(stone)}
DecorationHover={rgb_csv(egyptian)}
ForegroundActive={rgb_csv(txt_sec)}
ForegroundInactive={rgb_csv(txt_mut)}
ForegroundLink={rgb_csv(egyptian_hi)}
ForegroundNegative={rgb_csv(st_err)}
ForegroundNeutral={rgb_csv(st_warn)}
ForegroundNormal={rgb_csv(txt_sec)}
ForegroundPositive={rgb_csv(st_ok)}
ForegroundVisited={rgb_csv(stone_lt)}

[Colors:Selection]
BackgroundAlternate={rgb_csv(egyptian_hi)}
BackgroundNormal={rgb_csv(egyptian)}
DecorationFocus={rgb_csv(egyptian_hi)}
DecorationHover={rgb_csv(egyptian_hi)}
ForegroundActive={rgb_csv(txt_pri)}
ForegroundInactive={rgb_csv(txt_sec)}
ForegroundLink={rgb_csv(txt_pri)}
ForegroundNegative={rgb_csv(scarlet_hi)}
ForegroundNeutral={rgb_csv(st_warn)}
ForegroundNormal={rgb_csv(txt_pri)}
ForegroundPositive={rgb_csv(st_ok)}
ForegroundVisited={rgb_csv(txt_sec)}

[Colors:Tooltip]
BackgroundAlternate={rgb_csv(stone_deep)}
BackgroundNormal={rgb_csv(elevated)}
DecorationFocus={rgb_csv(egyptian)}
DecorationHover={rgb_csv(egyptian_hi)}
ForegroundActive={rgb_csv(egyptian_hi)}
ForegroundInactive={rgb_csv(txt_mut)}
ForegroundLink={rgb_csv(egyptian_hi)}
ForegroundNegative={rgb_csv(st_err)}
ForegroundNeutral={rgb_csv(st_warn)}
ForegroundNormal={rgb_csv(txt_pri)}
ForegroundPositive={rgb_csv(st_ok)}
ForegroundVisited={rgb_csv(stone_lt)}

[Colors:View]
BackgroundAlternate={rgb_csv(base)}
BackgroundNormal={rgb_csv(void)}
DecorationFocus={rgb_csv(egyptian)}
DecorationHover={rgb_csv(egyptian_hi)}
ForegroundActive={rgb_csv(egyptian_hi)}
ForegroundInactive={rgb_csv(txt_mut)}
ForegroundLink={rgb_csv(egyptian_hi)}
ForegroundNegative={rgb_csv(st_err)}
ForegroundNeutral={rgb_csv(st_warn)}
ForegroundNormal={rgb_csv(txt_pri)}
ForegroundPositive={rgb_csv(st_ok)}
ForegroundVisited={rgb_csv(stone_lt)}

[Colors:Window]
BackgroundAlternate={rgb_csv(elevated)}
BackgroundNormal={rgb_csv(base)}
DecorationFocus={rgb_csv(egyptian)}
DecorationHover={rgb_csv(egyptian_hi)}
ForegroundActive={rgb_csv(egyptian_hi)}
ForegroundInactive={rgb_csv(txt_mut)}
ForegroundLink={rgb_csv(egyptian_hi)}
ForegroundNegative={rgb_csv(st_err)}
ForegroundNeutral={rgb_csv(st_warn)}
ForegroundNormal={rgb_csv(txt_pri)}
ForegroundPositive={rgb_csv(st_ok)}
ForegroundVisited={rgb_csv(stone_lt)}

[General]
ColorScheme=VeloceAETHER
Name=VeloceOS AETHER
shadeSortColumn=true

[KDE]
contrast=4

[WM]
activeBackground={rgb_csv(base)}
activeBlend={rgb_csv(egyptian)}
activeForeground={rgb_csv(txt_pri)}
inactiveBackground={rgb_csv(void)}
inactiveBlend={rgb_csv(stone)}
inactiveForeground={rgb_csv(txt_mut)}
"""
    outputs["usr/share/color-schemes/VeloceAETHER.colors"] = kde_colors
    outputs["usr/share/plasma/desktoptheme/veloce-aether/colors"] = kde_colors

    # 6. Konsole color scheme
    outputs["etc/skel/.local/share/konsole/VeloceAETHER.colorscheme"] = f"""[Background]
Color={rgb_csv(void)}

[BackgroundFaint]
Color={rgb_csv(base)}

[BackgroundIntense]
Color={rgb_csv(elevated)}

[Color0]
Color={rgb_csv(base)}

[Color0Intense]
Color={rgb_csv(stone)}

[Color1]
Color={rgb_csv(scarlet)}

[Color1Intense]
Color={rgb_csv(scarlet_hi)}

[Color2]
Color={rgb_csv(st_ok)}

[Color2Intense]
Color={rgb_csv(stone_ml)}

[Color3]
Color={rgb_csv(st_warn)}

[Color3Intense]
Color={rgb_csv(txt_sec)}

[Color4]
Color={rgb_csv(egyptian)}

[Color4Intense]
Color={rgb_csv(egyptian_hi)}

[Color5]
Color={rgb_csv(stone_deep)}

[Color5Intense]
Color={rgb_csv(stone_lt)}

[Color6]
Color={rgb_csv(stone)}

[Color6Intense]
Color={rgb_csv(stone_lt)}

[Color7]
Color={rgb_csv(txt_sec)}

[Color7Intense]
Color={rgb_csv(txt_pri)}

[Foreground]
Color={rgb_csv(txt_pri)}

[ForegroundFaint]
Color={rgb_csv(txt_mut)}

[ForegroundIntense]
Color=255,255,255

[General]
Anchor=0.5,0.5
Blur=true
ColorRandomization=false
Description=VeloceOS AETHER
FillStyle=Tile
Opacity={g["konsole_opacity"]:.2f}
Wallpaper=
WallpaperFlipType=NoFlip
WallpaperOpacity=1
"""

    return outputs


def main():
    parser = argparse.ArgumentParser(description="Generate VeloceOS AETHER design token targets.")
    parser.add_argument("--check", action="store_true", help="Verify generated files are up to date (CI mode).")
    args = parser.parse_args()

    with open(TOKENS_SRC, encoding="utf-8") as f:
        tokens = json.load(f)

    outputs = build_outputs(tokens)
    drifted = []

    for rel, content in outputs.items():
        dst = os.path.join(AIROOTFS, rel)
        if args.check:
            if not os.path.isfile(dst) or open(dst, encoding="utf-8").read() != content:
                drifted.append(rel)
        else:
            os.makedirs(os.path.dirname(dst), exist_ok=True)
            with open(dst, "w", encoding="utf-8", newline="\n") as f:
                f.write(content)
            print(f"Generated: {rel}")

    if args.check:
        if drifted:
            print("ERROR: Design token outputs out of sync with design-system/aether-tokens.json:", file=sys.stderr)
            for d in drifted:
                print(f"  - {d}", file=sys.stderr)
            sys.exit(1)
        print(f"OK: All {len(outputs)} design token targets are in sync.")


if __name__ == "__main__":
    main()
