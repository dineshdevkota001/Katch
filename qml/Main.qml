import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import com.dineshdevkota001.katch

Kirigami.ApplicationWindow {
    id: root
    title: "Katch"
    minimumWidth: 640
    minimumHeight: 480
    width: 900
    height: 600

    AppController {
        id: app
    }
    QueueModel {
        id: queue
    }
    AddController {
        id: adder
    }
    SettingsStore {
        id: settings
    }

    Timer {
        interval: 16
        running: true
        repeat: true
        onTriggered: {
            app.pollTasks()
            queue.refresh()
            if (app.pendingAddUrl.length > 0) {
                adder.url = app.pendingAddUrl
                pageStack.push(addPage)
            }
            if (app.confirmUrl.length > 0 && !confirmDialog.opened) {
                confirmDialog.open()
            }
            if (app.toast.length > 0) {
                showPassiveNotification(app.toast)
                app.clearToast()
            }
        }
    }

    globalDrawer: Kirigami.GlobalDrawer {
        isMenu: true
        actions: [
            Kirigami.Action {
                text: app.i18n("Add Download")
                icon.name: "list-add"
                shortcut: "Ctrl+N"
                onTriggered: pageStack.push(addPage)
            },
            Kirigami.Action {
                text: app.i18n("Retry Failed")
                icon.name: "view-refresh"
                onTriggered: app.retryFailed()
            },
            Kirigami.Action {
                text: app.i18n("Cancel All")
                icon.name: "process-stop"
                onTriggered: app.cancelAll()
            },
            Kirigami.Action {
                text: app.i18n("Clear Finished")
                icon.name: "edit-clear-history"
                onTriggered: app.clearFinished()
            },
            Kirigami.Action {
                text: app.i18n("Settings")
                icon.name: "settings-configure"
                shortcut: "Ctrl+,"
                onTriggered: pageStack.push(settingsPage)
            },
            Kirigami.Action {
                text: app.i18n("About Katch")
                icon.name: "help-about"
                onTriggered: aboutDialog.open()
            },
            Kirigami.Action {
                text: app.i18n("Quit")
                icon.name: "application-exit"
                shortcut: "Ctrl+Q"
                onTriggered: app.quit()
            }
        ]
    }

    pageStack.initialPage: downloadsPage

    Component {
        id: downloadsPage
        DownloadsPage {
            queue: queue
            app: app
        }
    }
    Component {
        id: addPage
        AddPage {
            adder: adder
            app: app
        }
    }
    Component {
        id: settingsPage
        SettingsPage {
            settings: settings
            app: app
        }
    }

    Kirigami.Dialog {
        id: confirmDialog
        title: app.i18n("Add this download?")
        padding: Kirigami.Units.largeSpacing
        standardButtons: Kirigami.Dialog.Ok | Kirigami.Dialog.Cancel
        Controls.Label {
            text: app.confirmUrl
            wrapMode: Text.Wrap
        }
        onAccepted: app.confirmHandoff()
        onRejected: app.declineHandoff()
    }

    Kirigami.Dialog {
        id: aboutDialog
        title: app.i18n("About Katch")
        padding: Kirigami.Units.largeSpacing
        standardButtons: Kirigami.Dialog.Close
        Controls.Label {
            text: app.aboutText()
            wrapMode: Text.Wrap
        }
    }
}
