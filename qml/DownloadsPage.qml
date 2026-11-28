import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

Kirigami.ScrollablePage {
    id: page
    required property var queue
    required property var app
    title: app.i18n("Downloads")

    header: ColumnLayout {
        spacing: 0
        Kirigami.SearchField {
            id: search
            Layout.fillWidth: true
            placeholderText: app.i18n("Search")
            onTextChanged: queue.search = text
        }
        Controls.TabBar {
            Layout.fillWidth: true
            Controls.TabButton {
                text: app.i18n("All")
                onClicked: queue.filter = 0
            }
            Controls.TabButton {
                text: app.i18n("Active")
                onClicked: queue.filter = 1
            }
            Controls.TabButton {
                text: app.i18n("Downloaded")
                onClicked: queue.filter = 2
            }
        }
    }

    actions: [
        Kirigami.Action {
            text: app.i18n("Add")
            icon.name: "list-add"
            onTriggered: page.Window.window.pageStack.push(page.Window.window.addPage)
        }
    ]

    Kirigami.PlaceholderMessage {
        anchors.centerIn: parent
        width: parent.width - Kirigami.Units.gridUnit * 4
        visible: queue.count === 0
        icon.name: "folder-download-symbolic"
        text: app.i18n("No downloads yet")
        explanation: app.i18n("Add a link to start downloading")
        helpfulAction: Kirigami.Action {
            text: app.i18n("Add Download")
            icon.name: "list-add"
            onTriggered: page.Window.window.pageStack.push(page.Window.window.addPage)
        }
    }

    ListView {
        id: list
        visible: queue.count > 0
        model: queue.count
        spacing: Kirigami.Units.smallSpacing
        delegate: DownloadRow {
            width: list.width
            queue: page.queue
            app: page.app
            row: index
        }
    }
}
