import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

Kirigami.AbstractCard {
    id: root
    required property var queue
    required property var app
    required property int row

    contentItem: RowLayout {
        spacing: Kirigami.Units.smallSpacing

        Kirigami.Icon {
            source: queue.iconName(root.row)
            Layout.preferredWidth: Kirigami.Units.iconSizes.medium
            Layout.preferredHeight: Kirigami.Units.iconSizes.medium
        }

        ColumnLayout {
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing / 2
            Controls.Label {
                text: queue.filename(root.row)
                elide: Text.ElideMiddle
                font.bold: true
                Layout.fillWidth: true
            }
            Controls.Label {
                text: queue.statusLabel(root.row) + (queue.detail(root.row).length ? " • " + queue.detail(root.row) : "")
                opacity: 0.7
                elide: Text.ElideRight
                Layout.fillWidth: true
            }
            Controls.ProgressBar {
                Layout.fillWidth: true
                from: 0
                to: 1
                value: queue.progress(root.row)
                indeterminate: queue.progress(root.row) <= 0 && queue.canPause(root.row)
            }
        }

        Controls.ToolButton {
            icon.name: "media-playback-pause"
            visible: queue.canPause(root.row)
            text: app.i18n("Pause")
            display: Controls.AbstractButton.IconOnly
            onClicked: queue.pause(root.row)
        }
        Controls.ToolButton {
            icon.name: "media-playback-start"
            visible: queue.canResume(root.row)
            text: app.i18n("Resume")
            display: Controls.AbstractButton.IconOnly
            onClicked: queue.resume(root.row)
        }
        Controls.ToolButton {
            icon.name: "process-stop"
            visible: queue.canCancel(root.row)
            text: app.i18n("Cancel")
            display: Controls.AbstractButton.IconOnly
            onClicked: queue.cancel(root.row)
        }
        Controls.ToolButton {
            icon.name: "view-refresh"
            visible: queue.canRetry(root.row)
            text: app.i18n("Retry")
            display: Controls.AbstractButton.IconOnly
            onClicked: queue.retry(root.row)
        }
        Controls.ToolButton {
            icon.name: "folder-open"
            visible: queue.canOpen(root.row)
            text: app.i18n("Open Folder")
            display: Controls.AbstractButton.IconOnly
            onClicked: queue.openFolder(root.row)
        }
        Controls.ToolButton {
            icon.name: "user-trash"
            visible: queue.canTrash(root.row)
            text: app.i18n("Move to Trash")
            display: Controls.AbstractButton.IconOnly
            onClicked: queue.trash(root.row)
        }
    }
}
