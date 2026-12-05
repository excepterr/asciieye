import QtQuick
import org.kde.plasma.plasmoid

WallpaperItem {
    id: root

    property real elapsed: 0.0
    property vector2d pointer: Qt.vector2d(0.5, 0.5)
    readonly property real renderScale: 0.60
    readonly property int selectedTheme: Math.max(0, Math.min(5, Number(wallpaper.configuration.Theme || 0)))
    readonly property var palettes: [
        { bg: Qt.vector3d(0.012, 0.012, 0.016), env: Qt.vector3d(1.0, 0.15, 0.18), iris: Qt.vector3d(1.0, 0.12, 0.16), sclera: Qt.vector3d(1.0, 0.24, 0.27), vein: Qt.vector3d(1.0, 0.12, 0.10), pattern: Qt.vector3d(1.0, 0.95, 0.96), seal: Qt.vector3d(1.0, 0.93, 0.95) },
        { bg: Qt.vector3d(0.008, 0.028, 0.018), env: Qt.vector3d(0.25, 1.0, 0.45), iris: Qt.vector3d(0.25, 1.0, 0.45), sclera: Qt.vector3d(0.35, 1.0, 0.52), vein: Qt.vector3d(0.20, 0.95, 0.45), pattern: Qt.vector3d(0.80, 1.0, 0.88), seal: Qt.vector3d(0.85, 1.0, 0.90) },
        { bg: Qt.vector3d(0.008, 0.016, 0.035), env: Qt.vector3d(0.45, 0.75, 1.0), iris: Qt.vector3d(0.45, 0.75, 1.0), sclera: Qt.vector3d(0.58, 0.82, 1.0), vein: Qt.vector3d(0.45, 0.75, 1.0), pattern: Qt.vector3d(0.85, 0.95, 1.0), seal: Qt.vector3d(0.90, 0.97, 1.0) },
        { bg: Qt.vector3d(0.020, 0.020, 0.022), env: Qt.vector3d(0.85, 0.85, 0.88), iris: Qt.vector3d(0.85, 0.85, 0.88), sclera: Qt.vector3d(0.88, 0.88, 0.92), vein: Qt.vector3d(0.80, 0.80, 0.85), pattern: Qt.vector3d(1.0, 1.0, 1.0), seal: Qt.vector3d(1.0, 1.0, 1.0) },
        { bg: Qt.vector3d(0.020, 0.010, 0.040), env: Qt.vector3d(0.62, 0.30, 1.0), iris: Qt.vector3d(0.62, 0.28, 1.0), sclera: Qt.vector3d(0.70, 0.45, 0.95), vein: Qt.vector3d(0.65, 0.30, 1.0), pattern: Qt.vector3d(0.82, 0.55, 1.0), seal: Qt.vector3d(0.93, 0.86, 1.0) },
        { bg: Qt.vector3d(0.040, 0.010, 0.028), env: Qt.vector3d(1.0, 0.35, 0.62), iris: Qt.vector3d(1.0, 0.35, 0.62), sclera: Qt.vector3d(1.0, 0.48, 0.65), vein: Qt.vector3d(1.0, 0.38, 0.62), pattern: Qt.vector3d(1.0, 0.60, 0.80), seal: Qt.vector3d(1.0, 0.90, 0.95) }
    ]
    readonly property var glyphs: [" ", ".", ",", ":", ";", "!", "/", "|", "\\", "~", "+", "-", "=", "?", "*", "#", "%", "@", "M", "W", "&", "8", "$"]

    Timer {
        interval: 55
        repeat: true
        running: root.visible
        onTriggered: root.elapsed += interval / 1000.0
    }

    Canvas {
        id: glyphAtlas
        width: 64 * 8
        height: 96
        visible: false
        renderTarget: Canvas.FramebufferObject

        onPaint: {
            const ctx = getContext("2d");
            ctx.reset();
            ctx.clearRect(0, 0, width, height);
            ctx.fillStyle = "white";
            ctx.font = "bold 88px monospace";
            ctx.textAlign = "center";
            ctx.textBaseline = "middle";
            for (let i = 0; i < root.glyphs.length; ++i)
                ctx.fillText(root.glyphs[i], (i % 8) * 64 + 32, (Math.floor(i / 8) + 0.53) * 96);
        }

        Component.onCompleted: requestPaint()
    }

    ShaderEffect {
        anchors.centerIn: parent
        width: parent.width * root.renderScale
        height: parent.height * root.renderScale
        scale: 1.0 / root.renderScale

        property vector2d uRes: Qt.vector2d(width, height)
        property vector2d uCell: Qt.vector2d(6, 9)
        property vector2d uGrid: Qt.vector2d(width / 6, height / 9)
        property real uAspect: (width / Math.max(height, 1)) * 1.1117
        property real uTime: root.elapsed
        property real uYaw: (root.pointer.x * 2.0 - 1.0) * 0.56
        property real uPitch: (root.pointer.y * 2.0 - 1.0) * 0.44
        property real uPupil: 1.0
        property real uLid: 0.72
        property real uThreat: 0.0
        property real uGlitch: 0.0
        property real uEyeScale: 0.70
        property vector2d uEyeOff: Qt.vector2d(0, 0)
        property vector3d uBg: root.palettes[root.selectedTheme].bg
        property vector3d uEnv: root.palettes[root.selectedTheme].env
        property vector3d uIris: root.palettes[root.selectedTheme].iris
        property vector3d uSclera: root.palettes[root.selectedTheme].sclera
        property vector3d uVeinCol: root.palettes[root.selectedTheme].vein
        property vector3d uPatCol: root.palettes[root.selectedTheme].pattern
        property vector3d uSealCol: root.palettes[root.selectedTheme].seal
        property real uEnvMix: 1.0
        property real uIrisDepth: 1.0
        property real uVeinAmt: 1.0
        property int uPatMode: 0
        property real uPatScale: 1.0
        property real uPatRot: 0.0
        property real uPatGain: 0.72
        property real uPatTex: 0.88
        property real uPatRim: 0.78
        property real uSealSize: 0.19
        property real uSealRot: 0.0
        property real uSealOp: 0.95
        property real uSealGlowAmt: 0.55
        property int uSealOn: 0
        property int uSealRGB: 0
        property real uGrain: 1.0
        property real uGamma: 1.0
        property real uVignette: 0.25
        property int uInvert: 0
        property vector2d uAtlasGrid: Qt.vector2d(8, 3)
        property variant uSealTex: glyphAtlas
        property variant uSealGlow: glyphAtlas
        property variant uAtlas: glyphAtlas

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
