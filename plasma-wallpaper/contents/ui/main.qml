import QtQuick
import org.kde.plasma.plasmoid

WallpaperItem {
    id: root

    property real elapsed: 0.0
    property vector2d pointer: Qt.vector2d(0.5, 0.5)
    readonly property real renderScale: 0.60
    readonly property int selectedTheme: Math.max(0, Math.min(5, Number(wallpaper.configuration.Theme || 0)))
    readonly property var palettes: [
        { accent: "#ff1f2d", background: "#030306", sclera: "#c7434f" },
        { accent: "#40ff72", background: "#021007", sclera: "#55c978" },
        { accent: "#73bfff", background: "#020811", sclera: "#8fcfff" },
        { accent: "#d9d9e0", background: "#050506", sclera: "#c6c6d0" },
        { accent: "#9e4dff", background: "#05020a", sclera: "#b18ad9" },
        { accent: "#ff5994", background: "#0a0207", sclera: "#e48aaa" }
    ]
    readonly property var glyphs: [" ", ".", ":", ";", "!", "/", "|", "~", "+", "=", "?", "*", "#", "%", "@", "M"]

    Timer {
        interval: 55
        repeat: true
        running: root.visible
        onTriggered: root.elapsed += interval / 1000.0
    }

    Canvas {
        id: glyphAtlas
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
        anchors.centerIn: parent
        width: parent.width * root.renderScale
        height: parent.height * root.renderScale
        scale: 1.0 / root.renderScale
        property size viewSize: Qt.size(width, height)
        property real time: root.elapsed
        property vector2d pointer: root.pointer
        property size glyphSize: Qt.size(6, 9)
        property real glyphCount: root.glyphs.length
        property color accentColor: root.palettes[root.selectedTheme].accent
        property color backgroundColor: root.palettes[root.selectedTheme].background
        property color scleraColor: root.palettes[root.selectedTheme].sclera
        property variant atlas: glyphAtlas

        vertexShader: "shaders/native.vert.qsb"
        fragmentShader: "shaders/native.frag.qsb"
    }

    MouseArea {
        anchors.fill: parent
        hoverEnabled: true
        acceptedButtons: Qt.NoButton
        onPositionChanged: root.pointer = Qt.vector2d(mouse.x / Math.max(width, 1), mouse.y / Math.max(height, 1))
    }
}
