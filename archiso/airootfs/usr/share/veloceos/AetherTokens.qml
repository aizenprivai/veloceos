// VeloceOS 6.0 — AETHER Glassmorphism QML Design Tokens (Auto-generated)
// Source: design-system/aether-tokens.json
pragma Singleton
import QtQuick

QtObject {
    // Official AETHER Palette
    readonly property color egyptian: "#1034A6"
    readonly property color egyptianHi: "#1B45C4"
    readonly property color voidBg: "#080B12"
    readonly property color surface: "#0E1523"
    readonly property color surfaceElevated: "#141F33"
    readonly property color stoneDeep: "#1B273B"
    readonly property color stone: "#2D4363"
    readonly property color stoneLight: "#5E7A99"
    readonly property color scarlet: "#E62E2D"
    readonly property color scarletHi: "#F24443"

    // Text & Semantic Status
    readonly property color textPrimary: "#EEF2F8"
    readonly property color textSecondary: "#DCE4F0"
    readonly property color textMuted: "#5E7A99"
    readonly property color statusSuccess: "#38B28E"
    readonly property color statusWarning: "#E5A93C"
    readonly property color statusError: "#E62E2D"

    // Frosted Glass Surfaces
    readonly property real panelOpacity: 0.72
    readonly property real overlayOpacity: 0.78
    readonly property color glassPanel: Qt.rgba(0.0549, 0.0824, 0.1373, 0.72)
    readonly property color glassOverlay: Qt.rgba(0.0784, 0.1216, 0.2000, 0.78)
    readonly property color glassRim: Qt.rgba(0.3686, 0.4784, 0.6000, 0.22)

    // Radii & Motion
    readonly property int radiusControl: 8
    readonly property int radiusWindow: 12
    readonly property int radiusCard: 14
    readonly property int radiusDock: 16
    readonly property int radiusPill: 999
    readonly property int durationMicro: 130
    readonly property int durationOverlay: 150
    readonly property int durationWindow: 160

    // Typography
    readonly property string fontUi: "Inter"
    readonly property string fontMono: "JetBrainsMono Nerd Font"
}
