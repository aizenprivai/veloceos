// VeloceOS 6.0 — AETHER Glassmorphism Veloce Center (Super+N)
// Bottom-right frosted-glass Quick Settings & Notifications Hub above the dock.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtQuick.Window

Window {
    id: centerWin
    width: 380
    height: 500
    visible: true
    color: "transparent"
    flags: Qt.FramelessWindowHint | Qt.WindowStaysOnTopHint | Qt.Tool
    title: "Veloce Center"

    Rectangle {
        id: panel
        anchors.fill: parent
        radius: 16
        color: Qt.rgba(20/255, 31/255, 51/255, 0.82)
        border.width: 1
        border.color: Qt.rgba(94/255, 122/255, 153/255, 0.26)

        ColumnLayout {
            anchors.fill: parent
            anchors.margins: 18
            spacing: 14

            // Header
            RowLayout {
                Layout.fillWidth: true
                Image {
                    Layout.preferredWidth: 22
                    Layout.preferredHeight: 22
                    source: "/usr/share/veloceos/logo.svg"
                    fillMode: Image.PreserveAspectFit
                }
                Text {
                    text: "Veloce Center"
                    font.family: "Inter"
                    font.pixelSize: 15
                    font.weight: Font.DemiBold
                    color: "#EEF2F8"
                    Layout.fillWidth: true
                }
                Button {
                    text: "✕"
                    flat: true
                    onClicked: Qt.quit()
                    contentItem: Text { text: parent.text; color: "#5E7A99"; font.pixelSize: 13 }
                }
            }

            // Quick Settings 2x3 Grid (delegating to KDE native services)
            GridLayout {
                Layout.fillWidth: true
                columns: 2
                rowSpacing: 10
                columnSpacing: 10

                Repeater {
                    model: [
                        { title: "Wi-Fi", sub: "Plasma-NM", active: true },
                        { title: "Bluetooth", sub: "Bluedevil", active: false },
                        { title: "Mode Nuit", sub: "KWin 4200K", active: false },
                        { title: "Audio", sub: "PipeWire", active: true },
                        { title: "Écrans", sub: "KScreen", active: false },
                        { title: "Paramètres", sub: "VeloceOS", active: false }
                    ]

                    delegate: Rectangle {
                        Layout.fillWidth: true
                        height: 60
                        radius: 12
                        color: modelData.active
                            ? Qt.rgba(16/255, 52/255, 166/255, 0.78)
                            : Qt.rgba(14/255, 21/255, 35/255, 0.72)
                        border.width: 1
                        border.color: modelData.active ? "#1B45C4" : Qt.rgba(94/255, 122/255, 153/255, 0.22)

                        ColumnLayout {
                            anchors.fill: parent
                            anchors.margins: 10
                            spacing: 2
                            Text { text: modelData.title; font.family: "Inter"; font.pixelSize: 13; font.weight: Font.Medium; color: "#EEF2F8" }
                            Text { text: modelData.sub; font.family: "Inter"; font.pixelSize: 11; color: modelData.active ? "#DCE4F0" : "#5E7A99" }
                        }
                    }
                }
            }

            // Performance Profile Selector
            Rectangle {
                Layout.fillWidth: true
                height: 68
                radius: 12
                color: Qt.rgba(14/255, 21/255, 35/255, 0.72)
                border.width: 1
                border.color: Qt.rgba(94/255, 122/255, 153/255, 0.20)

                ColumnLayout {
                    anchors.fill: parent
                    anchors.margins: 10
                    spacing: 6
                    Text { text: "PROFIL DE PERFORMANCE"; font.family: "Inter"; font.pixelSize: 10; font.weight: Font.DemiBold; color: "#5E7A99" }
                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 6
                        Repeater {
                            model: ["Éco", "Équilibré", "Perf", "Gaming"]
                            delegate: Rectangle {
                                Layout.fillWidth: true
                                height: 28
                                radius: 8
                                color: index === 1 ? "#1034A6" : Qt.rgba(27/255, 39/255, 59/255, 0.75)
                                Text { anchors.centerIn: parent; text: modelData; font.family: "Inter"; font.pixelSize: 11; color: "#EEF2F8" }
                            }
                        }
                    }
                }
            }

            // Notifications Area
            Rectangle {
                Layout.fillWidth: true
                Layout.fillHeight: true
                radius: 12
                color: Qt.rgba(8/255, 11/255, 18/255, 0.55)
                border.width: 1
                border.color: Qt.rgba(94/255, 122/255, 153/255, 0.18)

                ColumnLayout {
                    anchors.fill: parent
                    anchors.margins: 12
                    Text { text: "NOTIFICATIONS"; font.family: "Inter"; font.pixelSize: 10; font.weight: Font.DemiBold; color: "#5E7A99" }
                    Item { Layout.fillHeight: true }
                    Text {
                        Layout.alignment: Qt.AlignHCenter
                        text: "Aucune nouvelle notification"
                        font.family: "Inter"
                        font.pixelSize: 12
                        color: "#5E7A99"
                    }
                    Item { Layout.fillHeight: true }
                }
            }
        }
    }
}
