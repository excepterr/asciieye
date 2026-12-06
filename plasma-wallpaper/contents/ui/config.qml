import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

Item {
    id: root
    width: 520
    height: 180

    property int cfg_Theme: 0
    readonly property var themes: ["Blood", "Emerald", "Ice", "Ash", "Violet", "Rose"]

    Kirigami.FormLayout {
        anchors.fill: parent
        anchors.margins: Kirigami.Units.largeSpacing

        ComboBox {
            id: themeBox
            Kirigami.FormData.label: qsTr("Palette theme:")
            model: root.themes
            currentIndex: root.cfg_Theme
            onActivated: root.cfg_Theme = currentIndex
        }

        Label {
            Kirigami.FormData.label: qsTr("Cursor tracking:")
            text: qsTr("Enabled when Plasma provides wallpaper pointer events")
            opacity: 0.75
            wrapMode: Text.WordWrap
        }
    }
}
