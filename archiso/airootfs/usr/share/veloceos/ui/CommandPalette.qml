// VeloceOS 6.0 — AETHER Glassmorphism Command Palette (Super+Space)
// Spotlight/Raycast-style centered frosted glass backed by VeloceOS Core (`velo bridge`).
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtQuick.Window

Window {
    id: win
    width: 640
    height: Math.min(520, 88 + resultsList.count * 56)
    visible: true
    color: "transparent"
    flags: Qt.FramelessWindowHint | Qt.WindowStaysOnTopHint | Qt.Tool
    title: "Veloce Command Palette"

    property int selectedIndex: 0

    Rectangle {
        id: surface
        anchors.fill: parent
        radius: 16
        color: Qt.rgba(20/255, 31/255, 51/255, 0.84)
        border.width: 1
        border.color: Qt.rgba(94/255, 122/255, 153/255, 0.28)

        scale: 0.96
        opacity: 0.0
        Component.onCompleted: {
            enterAnim.start();
            searchField.forceActiveFocus();
        }

        ParallelAnimation {
            id: enterAnim
            NumberAnimation { target: surface; property: "scale"; from: 0.96; to: 1.0; duration: 150; easing.type: Easing.OutBack }
            NumberAnimation { target: surface; property: "opacity"; from: 0.0; to: 1.0; duration: 140; easing.type: Easing.OutCubic }
        }

        ColumnLayout {
            anchors.fill: parent
            anchors.margins: 16
            spacing: 12

            // Search Bar Row
            RowLayout {
                Layout.fillWidth: true
                spacing: 12

                Image {
                    Layout.preferredWidth: 26
                    Layout.preferredHeight: 26
                    source: "/usr/share/veloceos/logo.svg"
                    fillMode: Image.PreserveAspectFit
                }

                TextField {
                    id: searchField
                    Layout.fillWidth: true
                    placeholderText: "Rechercher apps, commandes velo, réglages, calculs..."
                    placeholderTextColor: "#5E7A99"
                    color: "#EEF2F8"
                    font.family: "Inter"
                    font.pixelSize: 16
                    background: Item {}

                    Keys.onEscapePressed: Qt.quit()
                    Keys.onDownPressed: {
                        if (resultsList.count > 0)
                            win.selectedIndex = (win.selectedIndex + 1) % resultsList.count;
                    }
                    Keys.onUpPressed: {
                        if (resultsList.count > 0)
                            win.selectedIndex = (win.selectedIndex - 1 + resultsList.count) % resultsList.count;
                    }
                }

                Rectangle {
                    radius: 6
                    color: Qt.rgba(16/255, 52/255, 166/255, 0.35)
                    border.width: 1
                    border.color: "#1034A6"
                    implicitWidth: badgeText.implicitWidth + 14
                    implicitHeight: 24
                    Text {
                        id: badgeText
                        anchors.centerIn: parent
                        text: "AETHER"
                        font.family: "Inter"
                        font.pixelSize: 10
                        font.weight: Font.DemiBold
                        color: "#EEF2F8"
                    }
                }
            }

            Rectangle {
                Layout.fillWidth: true
                height: 1
                color: Qt.rgba(94/255, 122/255, 153, 0.18)
            }

            // Results List (populated by VeloceOS Core bridge)
            ListView {
                id: resultsList
                Layout.fillWidth: true
                Layout.fillHeight: true
                clip: true
                spacing: 4
                model: ListModel {
                    id: resultsModel
                    ListElement { kind: "app"; title: "Veloce Explorer (Dolphin)"; subtitle: "Gestionnaire de fichiers avancé"; exec: "dolphin" }
                    ListElement { kind: "app"; title: "Konsole Terminal"; subtitle: "Terminal AETHER · Zsh + velo CLI"; exec: "konsole" }
                    ListElement { kind: "command"; title: "velo perf set gaming"; subtitle: "Activer le profil Performance / Gaming"; exec: "velo perf set gaming" }
                    ListElement { kind: "command"; title: "velo theme tokens"; subtitle: "Inspecter la palette AETHER officielle"; exec: "velo theme tokens" }
                    ListElement { kind: "workspace"; title: "Workspace: Development"; subtitle: "Profil Performance · Code + Konsole"; exec: "velo workspace switch development" }
                }

                delegate: Rectangle {
                    width: resultsList.width
                    height: 50
                    radius: 10
                    color: index === win.selectedIndex
                        ? Qt.rgba(16/255, 52/255, 166/255, 0.82)
                        : (mouseArea.containsMouse ? Qt.rgba(45/255, 67/255, 99/255, 0.45) : "transparent")

                    Behavior on color { ColorAnimation { duration: 120 } }

                    RowLayout {
                        anchors.fill: parent
                        anchors.leftMargin: 14
                        anchors.rightMargin: 14
                        spacing: 12

                        ColumnLayout {
                            Layout.fillWidth: true
                            spacing: 2
                            Text {
                                text: model.title
                                font.family: "Inter"
                                font.pixelSize: 14
                                font.weight: Font.Medium
                                color: "#EEF2F8"
                                elide: Text.ElideRight
                                Layout.fillWidth: true
                            }
                            Text {
                                text: model.subtitle
                                font.family: "Inter"
                                font.pixelSize: 11
                                color: index === win.selectedIndex ? "#DCE4F0" : "#5E7A99"
                                elide: Text.ElideRight
                                Layout.fillWidth: true
                            }
                        }

                        Rectangle {
                            radius: 6
                            color: Qt.rgba(8/255, 11/255, 18/255, 0.55)
                            implicitWidth: kindLbl.implicitWidth + 12
                            implicitHeight: 22
                            Text {
                                id: kindLbl
                                anchors.centerIn: parent
                                text: model.kind.toUpperCase()
                                font.family: "JetBrainsMono Nerd Font"
                                font.pixelSize: 10
                                color: "#DCE4F0"
                            }
                        }
                    }

                    MouseArea {
                        id: mouseArea
                        anchors.fill: parent
                        hoverEnabled: true
                        onEntered: win.selectedIndex = index
                        onClicked: Qt.quit()
                    }
                }
            }
        }
    }
}
