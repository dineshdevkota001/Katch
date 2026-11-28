import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.kirigamiaddons.formcard as FormCard

Kirigami.ScrollablePage {
    id: page
    required property var settings
    required property var app
    title: app.i18n("Settings")

    ColumnLayout {
        width: parent.width
        spacing: Kirigami.Units.smallSpacing

        FormCard.FormHeader {
            title: app.i18n("Downloads")
        }
        FormCard.FormCard {
            FormCard.FormTextFieldDelegate {
                label: app.i18n("Download folder")
                text: settings.stringValue("download-dir")
                onEditingFinished: settings.setStringValue("download-dir", text)
            }
            FormCard.FormSwitchDelegate {
                text: app.i18n("Restrict filenames to ASCII")
                checked: settings.boolValue("restrict-filenames")
                onToggled: settings.setBoolValue("restrict-filenames", checked)
            }
            FormCard.FormSwitchDelegate {
                text: app.i18n("Enable scheduled downloads")
                checked: settings.boolValue("enable-scheduled-downloads")
                onToggled: settings.setBoolValue("enable-scheduled-downloads", checked)
            }
            FormCard.FormSwitchDelegate {
                text: app.i18n("Add browser downloads automatically")
                checked: settings.boolValue("auto-add-downloads")
                onToggled: settings.setBoolValue("auto-add-downloads", checked)
            }
            FormCard.FormSpinBoxDelegate {
                label: app.i18n("Simultaneous downloads")
                from: 1
                to: 10
                value: settings.intValue("max-concurrent")
                onValueChanged: settings.setIntValue("max-concurrent", value)
            }
            FormCard.FormSpinBoxDelegate {
                label: app.i18n("Connections per download")
                from: 1
                to: 16
                value: settings.intValue("connections")
                onValueChanged: settings.setIntValue("connections", value)
            }
            FormCard.FormTextFieldDelegate {
                label: app.i18n("Speed limit")
                text: settings.stringValue("speed-limit")
                onEditingFinished: settings.setStringValue("speed-limit", text)
            }
            FormCard.FormSwitchDelegate {
                text: app.i18n("Keep server date")
                checked: settings.boolValue("keep-server-date")
                onToggled: settings.setBoolValue("keep-server-date", checked)
            }
        }

        FormCard.FormHeader {
            title: app.i18n("Media")
        }
        FormCard.FormCard {
            ComboDelegate {
                label: app.i18n("Video quality")
                settingKey: "video-quality"
                settings: page.settings
            }
            ComboDelegate {
                label: app.i18n("Codec priority")
                settingKey: "video-codec-priority"
                settings: page.settings
            }
            ComboDelegate {
                label: app.i18n("Subtitles")
                settingKey: "subtitle-language"
                settings: page.settings
            }
            FormCard.FormSwitchDelegate {
                text: app.i18n("Embed subtitles")
                checked: settings.boolValue("embed-subs")
                onToggled: settings.setBoolValue("embed-subs", checked)
            }
            ComboDelegate {
                label: app.i18n("Browser cookies")
                settingKey: "cookies-browser"
                settings: page.settings
            }
            ComboDelegate {
                label: app.i18n("Impersonate")
                settingKey: "impersonate-browser"
                settings: page.settings
            }
            FormCard.FormTextFieldDelegate {
                label: app.i18n("yt-dlp extractor args")
                text: settings.stringValue("yt-dlp-extractor-args")
                onEditingFinished: settings.setStringValue("yt-dlp-extractor-args", text)
            }
            FormCard.FormSwitchDelegate {
                text: app.i18n("Remove sponsor segments")
                checked: settings.boolValue("sponsorblock-remove")
                onToggled: settings.setBoolValue("sponsorblock-remove", checked)
            }
            FormCard.FormSwitchDelegate {
                text: app.i18n("Mark sponsor segments")
                checked: settings.boolValue("sponsorblock-mark")
                onToggled: settings.setBoolValue("sponsorblock-mark", checked)
            }
            ComboDelegate {
                label: app.i18n("Remux")
                settingKey: "remux-video"
                settings: page.settings
            }
            FormCard.FormSwitchDelegate {
                text: app.i18n("Embed chapters")
                checked: settings.boolValue("embed-chapters")
                onToggled: settings.setBoolValue("embed-chapters", checked)
            }
            FormCard.FormSwitchDelegate {
                text: app.i18n("Record live streams from the start")
                checked: settings.boolValue("live-from-start")
                onToggled: settings.setBoolValue("live-from-start", checked)
            }
            FormCard.FormButtonDelegate {
                text: app.i18n("Install support tools")
                onClicked: app.installTools()
            }
        }

        FormCard.FormHeader {
            title: app.i18n("Network")
        }
        FormCard.FormCard {
            ComboDelegate {
                label: app.i18n("Proxy")
                settingKey: "proxy-mode"
                settings: page.settings
            }
            ComboDelegate {
                label: app.i18n("Type")
                settingKey: "proxy-type"
                settings: page.settings
            }
            FormCard.FormTextFieldDelegate {
                label: app.i18n("Host")
                text: settings.stringValue("proxy-host")
                onEditingFinished: settings.setStringValue("proxy-host", text)
            }
            FormCard.FormSpinBoxDelegate {
                label: app.i18n("Port")
                from: 1
                to: 65535
                value: settings.intValue("proxy-port")
                onValueChanged: settings.setIntValue("proxy-port", value)
            }
        }

        FormCard.FormHeader {
            title: app.i18n("Advanced")
        }
        FormCard.FormCard {
            FormCard.FormSwitchDelegate {
                text: app.i18n("Show notifications")
                checked: settings.boolValue("show-notifications")
                onToggled: settings.setBoolValue("show-notifications", checked)
            }
            FormCard.FormSwitchDelegate {
                text: app.i18n("Notify when downloads continue in the background")
                checked: settings.boolValue("notify-background")
                onToggled: settings.setBoolValue("notify-background", checked)
            }
            FormCard.FormSwitchDelegate {
                text: app.i18n("Prevent sleep while downloading")
                checked: settings.boolValue("inhibit-suspend")
                onToggled: settings.setBoolValue("inhibit-suspend", checked)
            }
        }
    }

    component ComboDelegate: FormCard.FormComboBoxDelegate {
        required property string settingKey
        required property var settings
        text: label
        model: settings.comboLabels(settingKey).split("\n").filter(function (item) { return item.length > 0 })
        currentIndex: settings.comboIndex(settingKey)
        onCurrentIndexChanged: settings.setComboIndex(settingKey, currentIndex)
    }
}
