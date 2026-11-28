import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

Kirigami.ScrollablePage {
    id: page
    required property var adder
    required property var app
    title: app.i18n("Add Download")

    Kirigami.FormLayout {
        Controls.TextField {
            id: urlField
            Kirigami.FormData.label: app.i18n("URL")
            text: adder.url
            onTextChanged: adder.url = text
            placeholderText: "https://"
        }
        Controls.TextField {
            Kirigami.FormData.label: app.i18n("Save to")
            text: adder.destDir
            onTextChanged: adder.destDir = text
        }
        Controls.Label {
            text: adder.status
            visible: adder.status.length > 0
            wrapMode: Text.Wrap
            Layout.fillWidth: true
        }
        Controls.BusyIndicator {
            visible: adder.busy
            running: adder.busy
        }
        Repeater {
            model: adder.formatCount()
            Controls.RadioButton {
                required property int index
                text: adder.formatLabel(index)
                onClicked: adder.selectFormat(index)
            }
        }
        Controls.Label {
            visible: adder.galleryCount() > 0
            text: adder.title
            wrapMode: Text.Wrap
            Layout.fillWidth: true
        }
    }

    footer: Controls.ToolBar {
        RowLayout {
            anchors.fill: parent
            Controls.Button {
                text: app.i18n("Look Up")
                enabled: !adder.busy && urlField.text.length > 0
                onClicked: adder.lookup()
            }
            Item { Layout.fillWidth: true }
            Controls.Button {
                text: app.i18n("Audio only")
                visible: adder.status === app.i18n("Video")
                onClicked: adder.enqueueVideo(true)
            }
            Controls.Button {
                text: app.i18n("Add")
                highlighted: true
                enabled: !adder.busy && urlField.text.length > 0
                onClicked: {
                    if (adder.galleryCount() > 0 && adder.status === app.i18n("Gallery")) {
                        adder.enqueueGallery()
                    } else if (adder.status === app.i18n("Video") || adder.status.indexOf("item") >= 0) {
                        adder.enqueueVideo(false)
                    } else {
                        adder.enqueueFile()
                    }
                }
            }
        }
    }

    Connections {
        target: adder
        function onEnqueueFinished(ok, message) {
            app.toast = message
            if (ok) {
                page.Window.window.pageStack.pop()
            }
        }
    }
}
