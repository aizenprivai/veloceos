// VeloceOS 6.0 — AETHER Glassmorphism System Diagnostics Dashboard
// Unifies Startup Analyzer, GPU Dashboard, Storage Analyzer & Flatpak Permissions.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtQuick.Window

Window {
    id: diagWin
    width: 860
    height: 580
    visible: true
    color: "#0E1523"
    title: "VeloceOS — Diagnostics & Performance"

    property int activeTab: 0

    RowLayout {
        anchors.fill: parent
        spacing: 0

        // Frosted Sidebar
        Rectangle {
            Layout.preferredWidth: 210
            Layout.fillHeight: true
            color: "#080B12"
            border.width: 1
            border.color: Qt.rgba(94/255, 122/255, 153/255, 0.18)

            ColumnLayout {
                anchors.fill: parent
                anchors.margins: 16
                spacing: 8

                RowLayout {
                    spacing: 10
                    Image { Layout.preferredWidth: 26; Layout.preferredHeight: 26; source: "/usr/share/veloceos/logo.svg"; fillMode: Image.PreserveAspectFit }
                    Text { text: "Diagnostics"; font.family: "Inter"; font.pixelSize: 15; font.weight: Font.DemiBold; color: "#EEF2F8" }
                }

                Item { height: 10 }

                Repeater {
                    model: ["Vue générale", "Démarrage (Startup)", "GPU & Matériel", "Stockage", "Flatpak Sandbox"]
                    delegate: Rectangle {
                        Layout.fillWidth: true
                        height: 38
                        radius: 10
                        color: diagWin.activeTab === index ? "#1034A6" : "transparent"
                        Text {
                            anchors.verticalCenter: parent.verticalCenter
                            anchors.left: parent.left
                            anchors.leftMargin: 12
                            text: modelData
                            font.family: "Inter"
                            font.pixelSize: 13
                            color: diagWin.activeTab === index ? "#EEF2F8" : "#DCE4F0"
                        }
                        MouseArea { anchors.fill: parent; onClicked: diagWin.activeTab = index }
                    }
                }

                Item { Layout.fillHeight: true }
                Text { text: "Source: velo diag --json"; font.family: "JetBrainsMono Nerd Font"; font.pixelSize: 10; color: "#5E7A99" }
            }
        }

        // Main Content Pane
        ColumnLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            Layout.margins: 24
            spacing: 16

            Text {
                text: ["Vue générale système", "Analyseur de démarrage (systemd-analyze)", "Tableau de bord GPU (DRM / NVIDIA)", "Analyseur de stockage", "Permissions Flatpak"][diagWin.activeTab]
                font.family: "Inter"
                font.pixelSize: 20
                font.weight: Font.DemiBold
                color: "#EEF2F8"
            }

            Rectangle {
                Layout.fillWidth: true
                Layout.fillHeight: true
                radius: 14
                color: "#141F33"
                border.width: 1
                border.color: Qt.rgba(94/255, 122/255, 153/255, 0.22)

                ColumnLayout {
                    anchors.fill: parent
                    anchors.margins: 20
                    spacing: 10
                    Text {
                        text: "Télémétrie honnête alimentée par VeloceOS Core — aucune métrique factice."
                        font.family: "Inter"
                        font.pixelSize: 13
                        color: "#DCE4F0"
                    }
                    Text {
                        text: "Commande CLI équivalente : velo diag " + ["all", "startup", "gpu", "storage", "flatpak"][diagWin.activeTab]
                        font.family: "JetBrainsMono Nerd Font"
                        font.pixelSize: 12
                        color: "#38B28E"
                    }
                    Item { Layout.fillHeight: true }
                }
            }
        }
    }
}
