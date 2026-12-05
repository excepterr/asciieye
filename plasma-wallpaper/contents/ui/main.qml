import QtQuick
import org.kde.plasma.plasmoid

WallpaperItem {
    id: root

    property real elapsed: 0.0
    property vector2d pointer: Qt.vector2d(0.5, 0.5)
    readonly property var glyphs: [" ", ".", ":", ";", "!", "/", "|", "~", "+", "=", "?", "*", "#", "%", "@", "M"]

    Timer {
        interval: 55
        repeat: true
        running: true
        onTriggered: root.elapsed += interval / 1000.0
    }

    Canvas {
        id: atlas
        width: root.glyphs.length * 32
        height: 48
        visible: false
        renderTarget: Canvas.FramebufferObject

        onPaint: {
            const ctx = getContext("2d");
            ctx.reset();
            ctx.clearRect(0, 0, width, height);
            ctx.fillStyle = "white";
            ctx.font = "bold 42px monospace";
            ctx.textAlign = "center";
            ctx.textBaseline = "middle";
            for (let i = 0; i < root.glyphs.length; ++i)
                ctx.fillText(root.glyphs[i], i * 32 + 16, height / 2 + 1);
        }

        Component.onCompleted: requestPaint()
    }

    ShaderEffect {
        anchors.fill: parent
        property size viewSize: Qt.size(width, height)
        property real time: root.elapsed
        property vector2d pointer: root.pointer
        property size glyphSize: Qt.size(9, 14)
        property real glyphCount: root.glyphs.length
        property variant atlas: atlas

        vertexShader: "shaders/native.vert.qsb"
        fragmentShader: "shaders/native.frag.qsb"
    }

    MouseArea {
        anchors.fill: parent
        hoverEnabled: true
        onPositionChanged: root.pointer = Qt.vector2d(mouse.x / Math.max(width, 1), mouse.y / Math.max(height, 1))
    }
}
