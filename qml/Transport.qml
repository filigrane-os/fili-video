// Transport band of Cinema, under the picture: play / pause, the time, the seek bar (chapters marked on it, the picture and time under the
// pointer, a drag shows the picture at once and seeks exactly on release), the remaining time, the volume, the tracks and full
// screen. A band of the window (`background`, a line above) in a window; over the picture, translucent, in full screen.
import QtQuick
import Fili.Cinema
import Fili.UI

Rectangle {
    id: bar
    required property var player
    required property var host
    property bool overlay: false
    // The seek bar is being dragged, or the pointer is over the band (full screen keeps it shown)
    readonly property bool busy: seek.pressed || hover.hovered
    readonly property bool hasMedia: player.loaded
    readonly property var chapters: JSON.parse(player.chapters)

    implicitHeight: FiliTheme.tabBarHeight
    color: overlay ? FiliTheme.alpha(FiliTheme.backgroundDeep, 0.82) : FiliTheme.background
    HoverHandler { id: hover }
    // Clicks on the band do not reach the picture under it
    MouseArea { anchors.fill: parent; acceptedButtons: Qt.AllButtons; onWheel: w => w.accepted = true }

    Rectangle {
        visible: !bar.overlay
        anchors { left: parent.left; right: parent.right; top: parent.top }
        height: FiliTheme.borderWidth
        color: FiliTheme.divider
    }

    readonly property var g: ({ play: "", pause: "", vol: "", volLow: "", volOff: "",
        prev: String.fromCodePoint(0xf2f11), next: String.fromCodePoint(0xf2f12) })

    Row {
        id: left
        anchors { left: parent.left; leftMargin: FiliTheme.margin - FiliTheme.space2; verticalCenter: parent.verticalCenter }
        spacing: FiliTheme.space1
        FiliIconButton {
            visible: bar.player.entries > 1
            glyph: bar.g.prev
            tip: Fili.tr("Previous Video")
            enabledState: bar.player.entry > 0
            onClicked: bar.host.runAction("previous-file")
        }
        FiliIconButton {
            glyph: bar.player.paused || !bar.hasMedia ? bar.g.play : bar.g.pause
            size: 15
            tip: bar.player.paused ? Fili.tr("Play") : Fili.tr("Pause")
            hint: "Space"
            enabledState: bar.hasMedia
            onClicked: bar.host.runAction("play-pause")
        }
        FiliIconButton {
            visible: bar.player.entries > 1
            glyph: bar.g.next
            tip: Fili.tr("Next Video")
            enabledState: bar.player.entry + 1 < bar.player.entries
            onClicked: bar.host.runAction("next-file")
        }
    }
    Text {
        id: now
        anchors { left: left.right; leftMargin: FiliTheme.space3; verticalCenter: parent.verticalCenter }
        // As wide as the longest time of this video: the bar does not move while the digits change
        width: Math.max(implicitWidth, metrics.advanceWidth(bar.host.clock(bar.player.duration)))
        text: bar.host.clock(seek.pressed ? seek.dragTime : bar.player.position)
        font.family: FiliTheme.mono
        font.pixelSize: FiliTheme.sizeSmall
        color: bar.hasMedia ? FiliTheme.text : FiliTheme.muted
        FontMetrics { id: metrics; font: now.font }
    }

    // ---- Seek bar ----------------------------------------------------------------------------------------------------
    Item {
        id: seek
        anchors { left: now.right; leftMargin: FiliTheme.space3; right: rest.left; rightMargin: FiliTheme.space3; top: parent.top; bottom: parent.bottom }
        readonly property bool pressed: area.pressed
        property real dragTime: 0
        readonly property real duration: Math.max(bar.player.duration, 0.001)
        readonly property real shown: pressed ? dragTime : bar.player.position
        enabled: bar.hasMedia && bar.player.seekable
        activeFocusOnTab: false
        Accessible.role: Accessible.Slider
        Accessible.name: Fili.tr("Position")

        Rectangle {
            id: track
            anchors { left: parent.left; right: parent.right; verticalCenter: parent.verticalCenter }
            height: area.containsMouse || seek.pressed ? 6 : 4
            radius: height / 2
            color: FiliTheme.surfaceActive
            Rectangle {
                width: Math.max(0, Math.min(1, seek.shown / seek.duration)) * parent.width
                height: parent.height
                radius: parent.radius
                color: FiliTheme.accentColor
            }
            // Chapters: a notch at each start
            Repeater {
                model: bar.chapters
                Rectangle {
                    required property var modelData
                    visible: modelData.time > 0.5
                    x: modelData.time / seek.duration * track.width - 1
                    width: 2
                    height: track.height
                    color: FiliTheme.background
                }
            }
        }
        Rectangle {
            id: knob
            visible: bar.hasMedia && (area.containsMouse || seek.pressed)
            x: Math.max(0, Math.min(1, seek.shown / seek.duration)) * track.width - width / 2
            anchors.verticalCenter: parent.verticalCenter
            width: 14
            height: 14
            radius: 7
            color: FiliTheme.text
            border.width: FiliTheme.borderWidth
            border.color: FiliTheme.border
        }
        // Picture, time and chapter under the pointer
        Rectangle {
            id: bubble
            visible: bar.hasMedia && (area.containsMouse || seek.pressed)
            readonly property real at: seek.pressed ? seek.dragTime : area.timeAt(area.mouseX)
            readonly property string chapterName: {
                let name = "";
                for (const c of bar.chapters)
                    if (c.time <= at + 0.01)
                        name = c.title || "";
                return name;
            }
            readonly property bool pictured: picture.status === Image.Ready
            onAtChanged: if (visible) bar.player.requestPreview(at)
            onVisibleChanged: if (visible) bar.player.requestPreview(at)
            x: Math.max(-seek.x + FiliTheme.space1, Math.min(at / seek.duration * track.width - width / 2, bar.width - seek.x - width - FiliTheme.space1))
            y: -height - FiliTheme.space1
            // With a picture the bubble takes its width (the chapter name is elided), else the width of the text
            width: (pictured ? picture.width : Math.min(bubbleText.implicitWidth, bar.width - 4 * FiliTheme.space2)) + 2 * FiliTheme.space2
            height: bubbleText.implicitHeight + (pictured ? picture.height + FiliTheme.space2 : 0) + FiliTheme.space1 * 2
            radius: FiliTheme.radiusControl
            color: FiliTheme.surface
            border.width: FiliTheme.borderWidth
            border.color: FiliTheme.border
            Image {
                id: picture
                visible: bubble.pictured
                anchors { horizontalCenter: parent.horizontalCenter; top: parent.top; topMargin: FiliTheme.space2 }
                source: bar.player.preview
                // A small local file, read at once: loading it in the background would leave a frame without a picture
                // (status Loading hides it and shrinks the bubble, a flicker on every change)
                asynchronous: false
            }
            Text {
                id: bubbleText
                anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: FiliTheme.space1 }
                width: Math.min(implicitWidth, bubble.width - 2 * FiliTheme.space2)
                elide: Text.ElideRight
                text: bar.host.clock(bubble.at) + (bubble.chapterName !== "" ? "  ·  " + bubble.chapterName : "")
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.sizeSmall
                color: FiliTheme.text
            }
        }
        MouseArea {
            id: area
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: seek.enabled ? Qt.PointingHandCursor : Qt.ArrowCursor
            function timeAt(x) {
                return Math.max(0, Math.min(1, x / track.width)) * seek.duration;
            }
            // While dragging, the picture follows from the nearest keyframe (fast); the release seeks exactly
            onPressed: e => { seek.dragTime = timeAt(e.x); bar.player.seek(seek.dragTime, "keyframes"); }
            onPositionChanged: e => {
                if (pressed) {
                    seek.dragTime = timeAt(e.x);
                    bar.player.seek(seek.dragTime, "keyframes");
                }
            }
            onReleased: bar.player.seek(seek.dragTime, "absolute")
        }
    }

    Row {
        id: rest
        anchors { right: parent.right; rightMargin: FiliTheme.margin - FiliTheme.space2; verticalCenter: parent.verticalCenter }
        spacing: FiliTheme.space1
        Text {
            anchors.verticalCenter: parent.verticalCenter
            width: Math.max(implicitWidth, metrics.advanceWidth("-" + bar.host.clock(bar.player.duration)))
            horizontalAlignment: Text.AlignRight
            // The remaining time; a click shows the length instead
            text: bar.host.showRemaining ? "-" + bar.host.clock(Math.max(0, bar.player.duration - seek.shown)) : bar.host.clock(bar.player.duration)
            font.family: FiliTheme.mono
            font.pixelSize: FiliTheme.sizeSmall
            color: bar.hasMedia ? FiliTheme.textSecondary : FiliTheme.muted
            MouseArea { anchors.fill: parent; onClicked: bar.host.showRemaining = !bar.host.showRemaining }
        }
        Item { width: FiliTheme.space2; height: 1 }
        FiliIconButton {
            id: volButton
            glyph: bar.player.muted || bar.player.volume === 0 ? bar.g.volOff : bar.player.volume < 50 ? bar.g.volLow : bar.g.vol
            tip: bar.player.muted ? Fili.tr("Unmute") : Fili.tr("Mute")
            hint: "M"
            onClicked: bar.host.runAction("mute")
        }
        FiliSlider {
            anchors.verticalCenter: parent.verticalCenter
            width: 84
            value: bar.player.muted ? 0 : bar.player.volume / 100
            Accessible.name: Fili.tr("Volume")
            onMoved: v => bar.player.setVolume(v * 100)
        }
        Item { width: FiliTheme.space2; height: 1 }
        FiliIconButton {
            id: tracksButton
            name: "layers"
            tip: Fili.tr("Audio, Subtitles and Speed")
            enabledState: bar.hasMedia
            onClicked: {
                const p = tracksButton.mapToItem(bar.host.frameItem, 0, 0);
                bar.host.openTracksMenu(p.x, p.y);
            }
        }
        FiliIconButton {
            name: bar.host.fullScreen ? "minimize-2" : "maximize"
            tip: bar.host.fullScreen ? Fili.tr("Exit Full Screen") : Fili.tr("Full Screen")
            hint: "F"
            onClicked: bar.host.runAction("fullscreen")
        }
    }
}
