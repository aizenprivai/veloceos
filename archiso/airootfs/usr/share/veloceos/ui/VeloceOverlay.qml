// VeloceOS 6.0 — AETHER Glassmorphism Veloce Overlay (Super+O)
// Top-center retractable Dynamic Pill / Island for transient OSD, live status & 1-click actions.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtQuick.Window

Window {
    id: islandWin
    width: 460
    height: 54
    visible: true
    color: "transparent"
    flags: Qt.FramelessWindowHint | Qt.WindowStaysOnTopHint | Qt.Tool
    title: "Veloce Overlay"

    Rectangle {
        id: pill
        anchors.fill: parent
        radius: 27
        color: Qt.rgba(14/255, 21/255, 35/255, 0.84)
        border.width: 1
        border.color: Qt.rgba(94/255, 122/255, 153/255, 0.28)

        scale: 0.92
        opacity: 0.0
        Component.onCompleted: popIn.start()

        ParallelAnimation {
            id: popIn
            NumberAnimation { target: pill; property: "scale"; from: 0.92; to: 1.0; duration: 150; easing.type: Easing.OutBack }
            NumberAnimation { target: pill; property: "opacity"; from: 0.0; to: 1.0; duration: 130; easing.type: Easing.OutCubic }
        }

        RowLayout {
            anchors.fill: parent
            anchors.leftMargin: 16
            anchors.rightMargin: 16
            spacing: 12

            Image {
                Layout.preferredWidth: 22
                Layout.preferredHeight: 22
                source: "/usr/share/veloceos/logo.svg"
                fillMode: Image.PreserveAspectFit
            }

            Text {
                text: "AETHER · Équilibré"
                font.family: "Inter"
                font.pixelSize: 12
                font.weight: Font.Medium
                color: "#EEF2F8"
                Layout.fillWidth: true
            }

            Repeater {
                model: [
                    { label: "Capture", accent: false },
                    { label: "Focus", accent: false },
                    { label: "Boost", accent: true }
                ]
                delegate: Rectangle {
                    height: 28
                    width: actLbl.implicitWidth + 18
                    radius: 14
                    color: modelData.accent ? "#1034A6" : Qt.rgba(27/255, 39/255, 59/255, 0.85)
                    border.width: 1
                    border.color: modelData.accent ? "#1B45C4" : Qt.rgba(94/255, 122/255, 153/255, 0.25)
                    Text {
                        id: actLbl
                        anchors.centerIn: parent
                        text: modelData.label
                        font.family: "Inter"
                        font.pixelSize: 11
                        color: "#EEF2F8"
                    }
                }
            }

            Button {
                text: "✕"
                flat: true
                onClicked: Qt.quit()
                contentItem: Text { text: parent.text; color: "#5E7A99"; font.pixelSize: 12 }
            }
        }
    }
}
