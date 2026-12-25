// VeloceOS 6.0 — AETHER Glassmorphism SDDM Login Theme (Qt 6 / Plasma 6)
// macOS-inspired continuity: blurred AETHER wallpaper, large slim centered Inter clock,
// frosted-glass user & password capsule with Egyptian Blue focus & Scarlet error feedback.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtQuick.Effects
import SddmComponents 2.0

Rectangle {
    id: root
    width: 1920
    height: 1080
    color: "#080B12"

    property int userIndex: userModel.lastIndex >= 0 ? userModel.lastIndex : 0
    property int sessionIndex: sessionModel.lastIndex >= 0 ? sessionModel.lastIndex : 0
    property string errorMessage: ""
    property bool hasError: false

    // 1. Blurred AETHER Wallpaper Backdrop
    Image {
        id: wallpaper
        anchors.fill: parent
        source: config.background || "/usr/share/backgrounds/veloceos/01-aether-horizon.png"
        fillMode: Image.PreserveAspectCrop
        smooth: true
        visible: false
    }

    MultiEffect {
        anchors.fill: wallpaper
        source: wallpaper
        blurEnabled: true
        blur: 0.55
        blurMax: 48
        brightness: -0.12
    }

    // Subtle Stone Blue vignette overlay
    Rectangle {
        anchors.fill: parent
        gradient: Gradient {
            GradientStop { position: 0.0; color: Qt.rgba(8/255, 11/255, 18/255, 0.35) }
            GradientStop { position: 0.5; color: Qt.rgba(14/255, 21/255, 35/255, 0.25) }
            GradientStop { position: 1.0; color: Qt.rgba(8/255, 11/255, 18/255, 0.65) }
        }
    }

    // 2. Top Centered macOS-style Slim Inter Clock & Date
    ColumnLayout {
        anchors.top: parent.top
        anchors.topMargin: Math.max(64, parent.height * 0.11)
        anchors.horizontalCenter: parent.horizontalCenter
        spacing: 6

        Text {
            id: dateText
            Layout.alignment: Qt.AlignHCenter
            font.family: config.font || "Inter"
            font.pixelSize: 20
            font.weight: Font.Medium
            color: "#DCE4F0"
            text: Qt.formatDate(new Date(), "dddd d MMMM")
        }

        Text {
            id: clockText
            Layout.alignment: Qt.AlignHCenter
            font.family: config.font || "Inter"
            font.pixelSize: 92
            font.weight: Font.Light
            color: "#EEF2F8"
            text: Qt.formatTime(new Date(), "HH:mm")
        }

        Timer {
            interval: 1000
            running: true
            repeat: true
            onTriggered: {
                var now = new Date();
                clockText.text = Qt.formatTime(now, "HH:mm");
                dateText.text = Qt.formatDate(now, "dddd d MMMM");
            }
        }
    }

    // 3. Bottom-Centered Frosted-Glass Login Capsule
    Rectangle {
        id: loginCapsule
        width: 340
        implicitHeight: capsuleCol.implicitHeight + 44
        anchors.bottom: parent.bottom
        anchors.bottomMargin: Math.max(88, parent.height * 0.13)
        anchors.horizontalCenter: parent.horizontalCenter
        radius: 18
        color: Qt.rgba(20/255, 31/255, 51/255, 0.78)
        border.width: 1
        border.color: hasError ? "#E62E2D" : Qt.rgba(94/255, 122/255, 153/255, 0.28)

        Behavior on border.color {
            ColorAnimation { duration: 150 }
        }

        ColumnLayout {
            id: capsuleCol
            anchors.centerIn: parent
            width: parent.width - 48
            spacing: 14

            // Orbital Wing Emblem
            Image {
                Layout.alignment: Qt.AlignHCenter
                Layout.preferredWidth: 52
                Layout.preferredHeight: 52
                source: config.logo || "/usr/share/veloceos/logo.svg"
                fillMode: Image.PreserveAspectFit
                smooth: true
            }

            // Active Username
            Text {
                id: userLabel
                Layout.alignment: Qt.AlignHCenter
                font.family: config.font || "Inter"
                font.pixelSize: 16
                font.weight: Font.DemiBold
                color: "#EEF2F8"
                text: userModel.data(userModel.index(root.userIndex, 0), Qt.DisplayRole) || "VeloceOS"
            }

            // Password Input Field
            TextField {
                id: passwordInput
                Layout.fillWidth: true
                Layout.preferredHeight: 40
                echoMode: TextInput.Password
                placeholderText: "Mot de passe"
                placeholderTextColor: "#5E7A99"
                color: "#EEF2F8"
                font.family: config.font || "Inter"
                font.pixelSize: 14
                horizontalAlignment: TextInput.AlignHCenter
                focus: true

                background: Rectangle {
                    radius: 10
                    color: Qt.rgba(8/255, 11/255, 18/255, 0.72)
                    border.width: passwordInput.activeFocus ? 2 : 1
                    border.color: root.hasError ? "#E62E2D" : (passwordInput.activeFocus ? "#1034A6" : "#2D4363")
                    Behavior on border.color { ColorAnimation { duration: 140 } }
                }

                Keys.onReturnPressed: root.doLogin()
                Keys.onEnterPressed: root.doLogin()
                onTextChanged: root.hasError = false
            }

            // Error Feedback (Scarlet)
            Text {
                Layout.alignment: Qt.AlignHCenter
                visible: root.errorMessage.length > 0
                text: root.errorMessage
                font.family: config.font || "Inter"
                font.pixelSize: 12
                color: "#F24443"
            }

            // Primary Egyptian Blue Sign-In Button
            Button {
                Layout.fillWidth: true
                Layout.preferredHeight: 38
                text: "Se connecter"
                onClicked: root.doLogin()

                contentItem: Text {
                    text: parent.text
                    font.family: config.font || "Inter"
                    font.pixelSize: 13
                    font.weight: Font.Medium
                    color: "#EEF2F8"
                    horizontalAlignment: Text.AlignHCenter
                    verticalAlignment: Text.AlignVCenter
                }

                background: Rectangle {
                    radius: 10
                    color: parent.hovered ? "#1B45C4" : "#1034A6"
                    Behavior on color { ColorAnimation { duration: 130 } }
                }
            }
        }
    }

    // 4. Discreet Power Controls (Bottom-Right Corner)
    RowLayout {
        anchors.right: parent.right
        anchors.bottom: parent.bottom
        anchors.margins: 28
        spacing: 10

        Repeater {
            model: [
                { label: "Veille", action: "suspend", enabled: sddm.canSuspend },
                { label: "Redémarrer", action: "reboot", enabled: sddm.canReboot },
                { label: "Éteindre", action: "poweroff", enabled: sddm.canPowerOff }
            ]

            delegate: Button {
                visible: modelData.enabled
                text: modelData.label
                height: 32
                onClicked: {
                    if (modelData.action === "suspend") sddm.suspend();
                    else if (modelData.action === "reboot") sddm.reboot();
                    else if (modelData.action === "poweroff") sddm.powerOff();
                }

                contentItem: Text {
                    text: parent.text
                    font.family: config.font || "Inter"
                    font.pixelSize: 12
                    color: parent.hovered ? "#EEF2F8" : "#DCE4F0"
                    horizontalAlignment: Text.AlignHCenter
                    verticalAlignment: Text.AlignVCenter
                    leftPadding: 12
                    rightPadding: 12
                }

                background: Rectangle {
                    radius: 999
                    color: parent.hovered
                        ? (modelData.action === "poweroff" ? Qt.rgba(230/255, 46/255, 45/255, 0.80) : Qt.rgba(20/255, 31/255, 51/255, 0.85))
                        : Qt.rgba(14/255, 21/255, 35/255, 0.65)
                    border.width: 1
                    border.color: Qt.rgba(94/255, 122/255, 153/255, 0.25)
                }
            }
        }
    }

    function doLogin() {
        var user = userModel.data(userModel.index(root.userIndex, 0), Qt.UserRole + 1) || userLabel.text;
        sddm.login(user, passwordInput.text, root.sessionIndex);
    }

    Connections {
        target: sddm
        function onLoginFailed() {
            root.hasError = true;
            root.errorMessage = "Mot de passe incorrect";
            passwordInput.text = "";
            passwordInput.focus = true;
        }
    }
}
