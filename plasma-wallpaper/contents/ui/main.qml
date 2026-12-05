import QtQuick
import QtWebEngine
import org.kde.plasma.plasmoid

WallpaperItem {
    id: root

    WebEngineView {
        id: eye
        anchors.fill: parent
        url: Qt.resolvedUrl("index.html")
        backgroundColor: "#030306"
        settings.javascriptEnabled: true
        settings.webGLEnabled: true
        settings.accelerated2dCanvasEnabled: true
        settings.localContentCanAccessFileUrls: true
        settings.localContentCanAccessRemoteUrls: false
    }
}
