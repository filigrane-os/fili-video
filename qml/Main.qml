// Window of Cinema (fili-video): header (title of the video, its picture and codec, open, Lia and window buttons), the picture
// (libmpv draws it under the scene, in the rectangle of `video`), the transport band and a footer: the anatomy of every fili-*
// window (app-window.md of the filigrane-ui skill). In full screen the bands go away and the transport floats over the picture,
// hidden with the pointer after a moment of stillness. Every command is in `actions` below: the menu of the fili-bar
// (shell/appmenu/fili-video.json) and `fili-video ctl` run them by name.
import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Dialogs
import Fili.Cinema
import Fili.UI

ApplicationWindow {
    id: win
    // The kit reads the theme through the application's object. Evaluated first: the tokens must be right from the first binding
    readonly property bool kitReady: { FiliHost.backend = Fili; return true; }
    FontLoader { source: "qrc:/qt/qml/Fili/Cinema/fonts/Jost-Variable.ttf" }
    FontLoader { source: "qrc:/qt/qml/Fili/Cinema/fonts/JetBrainsMono-Variable.ttf" }
    FontLoader { source: "qrc:/qt/qml/Fili/Cinema/fonts/FiliIcons.ttf" }
    width: 1120
    height: 700
    minimumWidth: 560
    minimumHeight: 360
    visible: true
    // Behind the picture: the letterbox of mpv is black, the window too
    color: "#000000"
    // No background item: it would cover the picture mpv draws under the scene
    background: null
    title: player.path !== "" ? videoTitle : "Cinema"

    Player { id: player }

    // ---- State ---------------------------------------------------------------------------------------------------------
    property bool showHeader: Fili.header()
    property bool showFooter: Fili.footer()
    property bool windowButtons: Fili.windowButtons()
    property bool showRemaining: Fili.uiState("remaining") !== "0"
    readonly property bool fullScreen: win.visibility === Window.FullScreen
    // Full screen: the pointer and the controls go away after a moment without moving
    property bool still: false
    readonly property bool headerShown: showHeader && !fullScreen
    readonly property bool footerShown: !fullScreen && (showFooter || notice !== "")
    readonly property bool transportShown: !fullScreen || !still || transport.busy || player.paused || !player.loaded || menu.visible
    readonly property bool empty: player.path === ""
    readonly property bool audioOnly: player.loaded && player.width === 0
    readonly property string fileName: player.path.split("/").pop()
    readonly property string videoTitle: player.title !== "" ? player.title : fileName
    // A line of the footer for a few seconds (a seek, the volume, a track), or an error until the next one
    property string notice: ""
    property bool noticeError: false
    property var recent: JSON.parse(Fili.recent())
    property var frameItem: frame

    function clock(s) {
        s = Math.max(0, Math.floor(s || 0));
        const p = v => (v < 10 ? "0" : "") + v, h = Math.floor(s / 3600), m = Math.floor(s / 60) % 60;
        return h > 0 ? h + ":" + p(m) + ":" + p(s % 60) : m + ":" + p(s % 60);
    }
    function notify(text, error) {
        notice = text;
        noticeError = !!error;
        noticeTimer.restart();
    }
    Timer { id: noticeTimer; interval: win.noticeError ? 8000 : 2500; onTriggered: win.notice = "" }
    onShowRemainingChanged: Fili.setUiState("remaining", showRemaining ? "1" : "0")

    function open(paths, append) {
        const videos = [], subs = [];
        for (const p of paths) {
            const kind = Fili.kindOf(p);
            if (kind === "sub")
                subs.push(p);
            else if (p.includes("://") || Fili.exists(p))
                videos.push(p);
            else
                notify(Fili.tr("No such file: %1").replace("%1", p), true);
        }
        if (videos.length > 0)
            player.open(JSON.stringify(videos), !!append);
        for (const s of subs) {
            if (player.loaded) {
                player.addSubtitles(s);
                notify(Fili.tr("Subtitles added: %1").replace("%1", s.split("/").pop()));
            }
        }
        return videos.length > 0 || (subs.length > 0 && player.loaded);
    }
    function quit() {
        player.shutdown();
        Fili.publishContext("");
        Qt.quit();
    }
    onClosing: close => { player.shutdown(); Fili.publishContext(""); }
    function toggleFullScreen() {
        win.visibility = fullScreen ? Window.Windowed : Window.FullScreen;
    }
    function seekBy(s) {
        if (!player.loaded)
            return;
        player.seek(s, "relative");
        notify((s < 0 ? "−" : "+") + Math.abs(s) + " s  ·  " + clock(Math.max(0, Math.min(player.duration, player.position + s))));
    }
    function volumeBy(d) {
        const v = Math.max(0, Math.min(130, Math.round(player.volume + d)));
        player.setVolume(v);
        notify(Fili.tr("Volume %1 %").replace("%1", v));
    }
    function setSpeed(s) {
        player.setSpeed(s);
        notify(Fili.tr("Speed ×%1").replace("%1", Number(s).toLocaleString(Qt.locale(), "f", s * 100 % 10 === 0 ? 1 : 2)));
    }
    readonly property var speeds: [0.25, 0.5, 0.75, 1, 1.25, 1.5, 1.75, 2, 3, 4]
    function speedStep(d) {
        let i = speeds.findIndex(s => Math.abs(s - player.speed) < 0.01);
        if (i < 0)
            i = speeds.findIndex(s => s > player.speed) - (d > 0 ? 1 : 0);
        setSpeed(speeds[Math.max(0, Math.min(speeds.length - 1, i + d))]);
    }
    function chapterStep(d) {
        const list = JSON.parse(player.chapters);
        if (list.length === 0)
            return;
        // Back: to the start of this chapter first, unless it just started
        let i = player.chapter + d;
        if (d < 0 && player.chapter >= 0 && player.position - list[player.chapter].time > 3)
            i = player.chapter;
        i = Math.max(0, Math.min(list.length - 1, i));
        player.setChapter(i);
        notify(Fili.tr("Chapter %1").replace("%1", i + 1) + (list[i].title ? "  ·  " + list[i].title : ""));
    }
    function tracksOf(kind) {
        return JSON.parse(player.tracks).filter(t => t.type === kind);
    }
    function trackLabel(t) {
        const parts = [];
        if (t.title)
            parts.push(t.title);
        if (t.lang)
            parts.push(t.lang);
        if (t.codec)
            parts.push(t.codec);
        if (t.type === "audio" && t["demux-channel-count"])
            parts.push(t["demux-channel-count"] + " ch");
        if (t.external)
            parts.push(Fili.tr("file"));
        return parts.length > 0 ? parts.join(" · ") : Fili.tr("Track %1").replace("%1", t.id);
    }
    function cycle(kind) {
        player.cycleTrack(kind);
        Qt.callLater(() => {
            const on = tracksOf(kind === "audio" ? "audio" : "sub").find(t => t.selected);
            notify((kind === "audio" ? Fili.tr("Audio") : Fili.tr("Subtitles")) + ": " + (on ? trackLabel(on) : Fili.tr("Off")));
        });
    }
    function openTracksMenu(x, y) {
        const audio = tracksOf("audio"), subs = tracksOf("sub"), chapters = JSON.parse(player.chapters);
        const items = [];
        items.push({ id: "audio", label: Fili.tr("Audio"), children: audio.length > 0
            ? audio.map(t => ({ id: "audio:" + t.id, label: trackLabel(t), checked: t.selected }))
            : [{ id: "none", label: Fili.tr("No sound"), enabled: false }] });
        items.push({ id: "subs", label: Fili.tr("Subtitles"), children: [{ id: "sub:0", label: Fili.tr("Off"), checked: !subs.some(t => t.selected) }]
            .concat(subs.map(t => ({ id: "sub:" + t.id, label: trackLabel(t), checked: t.selected })))
            .concat([{ id: "add-subtitles", label: Fili.tr("Add Subtitles File…") }]) });
        items.push({ id: "speed", label: Fili.tr("Speed"), children: speeds.map(s => ({ id: "speed:" + s, label: "×" + s, checked: Math.abs(s - player.speed) < 0.01 })) });
        if (chapters.length > 0)
            items.push({ id: "chapters", label: Fili.tr("Chapters"), children: chapters.map((c, i) => ({ id: "chapter:" + i, label: (i + 1) + ". " + (c.title || clock(c.time)), checked: i === player.chapter })) });
        if (actions["share"].on())
            items.push({ id: "share", label: Fili.tr("Share…") });
        menu.open(x, y, items);
    }

    // ---- Commands: the menu of the fili-bar and the assistant (fili-video ctl) ------------------------------------------
    readonly property var actions: ({
        "about": { on: () => true, run: () => aboutCard.show() },
        "settings": { on: () => true, run: () => Fili.openSettings() },
        "open": { on: () => true, run: () => openDialog.open() },
        "add-subtitles": { on: () => player.loaded, run: () => subtitlesDialog.open() },
        "show-in-casier": { on: () => player.path !== "" && !player.path.includes("://"), run: () => Fili.reveal(player.path) },
        "share": { on: () => player.path !== "" && !player.path.includes("://") && Fili.shareAvailable(), run: () => shareSheet.open([player.path]) },
        "copy-path": { on: () => player.path !== "", run: () => { Fili.copyText(player.path); win.notify(Fili.tr("Path copied")); } },
        "close": { on: () => true, run: () => win.quit() },
        "play-pause": { on: () => player.loaded, run: () => player.togglePause() },
        "seek-back": { on: () => player.loaded, run: () => win.seekBy(-5) },
        "seek-forward": { on: () => player.loaded, run: () => win.seekBy(5) },
        "seek-back-long": { on: () => player.loaded, run: () => win.seekBy(-60) },
        "seek-forward-long": { on: () => player.loaded, run: () => win.seekBy(60) },
        "seek-to": { on: () => player.loaded, run: arg => player.seek(Number(arg) || 0, "absolute") },
        "frame-back": { on: () => player.loaded, run: () => player.frameStep(false) },
        "frame-forward": { on: () => player.loaded, run: () => player.frameStep(true) },
        "restart": { on: () => player.loaded, run: () => player.restart() },
        "previous-chapter": { on: () => player.loaded && JSON.parse(player.chapters).length > 0, run: () => win.chapterStep(-1) },
        "next-chapter": { on: () => player.loaded && JSON.parse(player.chapters).length > 0, run: () => win.chapterStep(1) },
        "previous-file": { on: () => player.entry > 0, run: () => player.stepEntry(-1) },
        "next-file": { on: () => player.entry + 1 < player.entries, run: () => player.stepEntry(1) },
        "volume-up": { on: () => true, run: () => win.volumeBy(5) },
        "volume-down": { on: () => true, run: () => win.volumeBy(-5) },
        "mute": { on: () => true, run: () => { const m = !player.muted; player.setMuted(m); win.notify(m ? Fili.tr("Muted") : Fili.tr("Sound on")); } },
        "next-audio": { on: () => win.tracksOf("audio").length > 1, run: () => win.cycle("audio") },
        "next-subtitle": { on: () => win.tracksOf("sub").length > 0, run: () => win.cycle("sub") },
        "speed-down": { on: () => player.loaded, run: () => win.speedStep(-1) },
        "speed-up": { on: () => player.loaded, run: () => win.speedStep(1) },
        "speed-reset": { on: () => player.loaded, run: () => win.setSpeed(1) },
        "fullscreen": { on: () => true, run: () => win.toggleFullScreen() },
        "shortcuts": { on: () => true, run: () => shortcutsCard.visible ? shortcutsCard.close() : shortcutsCard.show() },
        "toggle-header": { on: () => true, run: () => win.showHeader = !win.showHeader },
        "toggle-footer": { on: () => true, run: () => win.showFooter = !win.showFooter },
        "debug": { on: () => true, run: () => debug.open = !debug.open },
        "toggle-window-buttons": { on: () => true, run: () => { win.windowButtons = !win.windowButtons; Fili.setWindowButtons(win.windowButtons); } },
        "window-actions": { on: () => win.windowButtons, run: () => windowPanel.visible ? windowPanel.close() : windowPanel.open() }
    })
    function runAction(name, arg) {
        const a = actions[name];
        if (!a)
            return { ok: false, error: "unknown action: " + name + " (fili-video ctl actions lists them)" };
        if (!a.on())
            return { ok: false, error: "action disabled now: " + name };
        a.run(arg);
        return { ok: true };
    }
    function stateJson() {
        return {
            path: player.path, title: videoTitle, loaded: player.loaded, paused: player.paused, position: player.position,
            duration: player.duration, volume: player.volume, muted: player.muted, speed: player.speed, fullscreen: fullScreen,
            width: player.width, height: player.height, codec: player.codec, hwdec: player.hwdec, chapter: player.chapter,
            chapters: JSON.parse(player.chapters).length, entry: player.entry, entries: player.entries,
            audio: tracksOf("audio").map(t => ({ id: t.id, label: trackLabel(t), selected: t.selected })),
            subtitles: tracksOf("sub").map(t => ({ id: t.id, label: trackLabel(t), selected: t.selected }))
        };
    }
    Connections {
        target: Fili
        function onCommand(id, verb, arg) {
            let answer;
            if (verb === "action") {
                const at = arg.indexOf(" ");
                answer = at < 0 ? win.runAction(arg, "") : win.runAction(arg.substring(0, at), arg.substring(at + 1));
            } else if (verb === "actions")
                answer = { ok: true, actions: Object.keys(win.actions).map(n => ({ name: n, enabled: win.actions[n].on() })) };
            else if (verb === "state")
                answer = Object.assign({ ok: true }, win.stateJson());
            else if (verb === "open") {
                let list = [];
                try { list = JSON.parse(arg); } catch (e) { list = [arg]; }
                answer = win.open(list, false) ? { ok: true } : { ok: false, error: "nothing to play in " + arg };
            } else
                answer = { ok: false, error: "unknown command: " + verb };
            Fili.reply(id, JSON.stringify(answer));
        }
        function onThemeChanged() {
            win.showHeader = Fili.header();
            win.showFooter = Fili.footer();
        }
    }
    Connections {
        target: player
        function onFailed(message) { win.notify(Fili.tr("Cannot play this file: %1").replace("%1", message), true); }
        function onChanged() {
            if (player.resumed > 0 && player.loaded && !win.resumeShown) {
                win.resumeShown = true;
                win.notify(Fili.tr("Resumed at %1 · Home starts from the beginning").replace("%1", win.clock(player.resumed)));
            }
            if (!player.loaded)
                win.resumeShown = false;
        }
    }
    property bool resumeShown: false
    // The list "Continue watching" of the empty window follows what was just watched
    onEmptyChanged: if (empty) recent = JSON.parse(Fili.recent())

    // Context for the assistant (fili-context): the video and where it is
    Timer {
        id: contextTimer
        interval: 1000
        repeat: true
        running: true
        onTriggered: Fili.publishContext(JSON.stringify(win.empty ? {} : {
            location: player.path, title: win.videoTitle, position: Math.round(player.position), duration: Math.round(player.duration),
            paused: player.paused
        }))
    }

    // ---- Shortcuts -----------------------------------------------------------------------------------------------------
    readonly property bool typing: menu.visible || aboutCard.visible || shortcutsCard.visible
    Shortcut { sequence: "Ctrl+O"; onActivated: win.runAction("open") }
    Shortcut { sequence: "Ctrl+W"; onActivated: win.quit() }
    Shortcut { sequence: "Ctrl+Q"; onActivated: win.quit() }
    Shortcut { sequence: "Space"; enabled: !win.typing; onActivated: win.runAction("play-pause") }
    Shortcut { sequence: "Left"; enabled: !win.typing; onActivated: win.runAction("seek-back") }
    Shortcut { sequence: "Right"; enabled: !win.typing; onActivated: win.runAction("seek-forward") }
    Shortcut { sequence: "Shift+Left"; enabled: !win.typing; onActivated: win.runAction("seek-back-long") }
    Shortcut { sequence: "Shift+Right"; enabled: !win.typing; onActivated: win.runAction("seek-forward-long") }
    Shortcut { sequence: ","; enabled: !win.typing; onActivated: win.runAction("frame-back") }
    Shortcut { sequence: "."; enabled: !win.typing; onActivated: win.runAction("frame-forward") }
    Shortcut { sequence: "Home"; enabled: !win.typing; onActivated: win.runAction("restart") }
    Shortcut { sequence: "PgUp"; enabled: !win.typing; onActivated: win.runAction("previous-chapter") }
    Shortcut { sequence: "PgDown"; enabled: !win.typing; onActivated: win.runAction("next-chapter") }
    Shortcut { sequence: "Ctrl+Left"; enabled: !win.typing; onActivated: win.runAction("previous-file") }
    Shortcut { sequence: "Ctrl+Right"; enabled: !win.typing; onActivated: win.runAction("next-file") }
    Shortcut { sequence: "Up"; enabled: !win.typing; onActivated: win.runAction("volume-up") }
    Shortcut { sequence: "Down"; enabled: !win.typing; onActivated: win.runAction("volume-down") }
    Shortcut { sequence: "M"; enabled: !win.typing; onActivated: win.runAction("mute") }
    Shortcut { sequence: "A"; enabled: !win.typing; onActivated: win.runAction("next-audio") }
    Shortcut { sequence: "S"; enabled: !win.typing; onActivated: win.runAction("next-subtitle") }
    Shortcut { sequence: "["; enabled: !win.typing; onActivated: win.runAction("speed-down") }
    Shortcut { sequence: "]"; enabled: !win.typing; onActivated: win.runAction("speed-up") }
    Shortcut { sequence: "Backspace"; enabled: !win.typing; onActivated: win.runAction("speed-reset") }
    Shortcut { sequence: "F"; enabled: !win.typing; onActivated: win.runAction("fullscreen") }
    Shortcut { sequence: "F11"; onActivated: win.runAction("fullscreen") }
    Shortcut { sequence: "F1"; onActivated: win.runAction("shortcuts") }
    Shortcut { sequence: "Ctrl+Shift+L"; onActivated: win.runAction("debug") }
    Shortcut { sequence: "Ctrl+Shift+W"; enabled: win.windowButtons; onActivated: win.runAction("window-actions") }
    Shortcut {
        sequence: "Escape"
        onActivated: {
            if (menu.visible)
                menu.close();
            else if (aboutCard.visible)
                aboutCard.close();
            else if (win.fullScreen)
                win.toggleFullScreen();
        }
    }

    Item {
        id: frame
        anchors.fill: parent

        // ---- Header -----------------------------------------------------------------------------------------------------
        Rectangle {
            id: toolbar
            anchors { left: parent.left; right: parent.right; top: parent.top }
            height: win.headerShown ? FiliTheme.toolbarHeight : 0
            visible: win.headerShown
            color: FiliTheme.background
            Rectangle {
                anchors.bottom: parent.bottom
                width: parent.width
                height: FiliTheme.borderWidth
                color: FiliTheme.divider
            }
            FiliIconButton {
                id: openButton
                anchors { left: parent.left; leftMargin: FiliTheme.margin - FiliTheme.space2; verticalCenter: parent.verticalCenter }
                name: "folder"
                tip: Fili.tr("Open…")
                hint: "Ctrl+O"
                onClicked: win.runAction("open")
            }
            // Title over a second line: the picture, the codec, the decoder
            Item {
                id: titleBlock
                anchors { left: openButton.right; leftMargin: FiliTheme.space3; right: liaButton.visible ? liaButton.left : windowButton.visible ? windowButton.left : closeButton.visible ? closeButton.left : parent.right; rightMargin: FiliTheme.space3; verticalCenter: parent.verticalCenter }
                height: titleText.height + (subText.visible ? subText.height : 0)
                Text {
                    id: titleText
                    width: parent.width
                    text: win.empty ? "Cinema" : win.videoTitle
                    elide: Text.ElideMiddle
                    font.family: FiliTheme.font
                    font.pixelSize: subText.visible ? FiliTheme.sizeList : FiliTheme.size
                    font.weight: FiliTheme.weightAccent
                    color: FiliTheme.text
                }
                Text {
                    id: subText
                    anchors.top: titleText.bottom
                    width: parent.width
                    visible: text !== ""
                    text: {
                        if (win.empty || !player.loaded)
                            return "";
                        const parts = [];
                        if (player.entries > 1)
                            parts.push(Fili.tr("%1 of %2").replace("%1", player.entry + 1).replace("%2", player.entries));
                        if (player.width > 0)
                            parts.push(player.width + " × " + player.height);
                        if (player.codec !== "")
                            parts.push(player.codec.split(" ")[0].toUpperCase());
                        if (player.duration > 0)
                            parts.push(win.clock(player.duration));
                        return parts.join("  ·  ");
                    }
                    elide: Text.ElideRight
                    font.family: FiliTheme.font
                    font.pixelSize: FiliTheme.sizeSmall
                    color: FiliTheme.textSecondary
                }
            }
            FiliLiaButton {
                id: liaButton
                visible: Fili.liaAvailable()
                anchors { right: windowButton.visible ? windowButton.left : closeButton.visible ? closeButton.left : parent.right; rightMargin: windowButton.visible || closeButton.visible ? FiliTheme.space1 : FiliTheme.margin; verticalCenter: parent.verticalCenter }
                ink: FiliTheme.text
            }
            FiliWindowButton {
                id: windowButton
                visible: win.windowButtons
                panel: windowPanel
                anchors { right: closeButton.left; rightMargin: FiliTheme.space1; verticalCenter: parent.verticalCenter }
                ink: FiliTheme.text
                hoverColor: FiliTheme.hoverFill
            }
            Rectangle {
                id: closeButton
                visible: win.windowButtons
                anchors { right: parent.right; rightMargin: (FiliTheme.toolbarHeight - height) / 2; verticalCenter: parent.verticalCenter }
                width: 28
                height: 24
                radius: FiliTheme.radiusControl
                color: closeArea.pressed ? FiliTheme.danger : closeArea.containsMouse ? FiliTheme.alpha(FiliTheme.danger, 0.75) : "transparent"
                WindowGlyph {
                    anchors.centerIn: parent
                    kind: "close"
                    width: 16
                    height: 16
                    color: closeArea.containsMouse ? "#ffffff" : FiliTheme.text
                }
                MouseArea {
                    id: closeArea
                    anchors.fill: parent
                    hoverEnabled: true
                    onClicked: win.quit()
                }
                Accessible.role: Accessible.Button
                Accessible.name: Fili.tr("Close window")
            }
        }

        // ---- Picture ------------------------------------------------------------------------------------------------------
        // mpv draws under the scene in this rectangle (its margins are set from it); everything else of the window covers the rest
        Item {
            id: video
            anchors { left: parent.left; right: parent.right; top: toolbar.bottom; bottom: win.fullScreen ? parent.bottom : transport.top }
            readonly property var margins: [y / win.height, (win.height - y - height) / win.height]
            onMarginsChanged: player.setMargins(margins[0], margins[1], 0, 0)

            MouseArea {
                anchors.fill: parent
                enabled: !win.empty
                hoverEnabled: true
                cursorShape: win.fullScreen && win.still ? Qt.BlankCursor : Qt.ArrowCursor
                acceptedButtons: Qt.LeftButton | Qt.RightButton
                onPositionChanged: win.wake()
                // One click pauses, a double click goes full screen: the click waits to know which
                onClicked: e => {
                    if (e.button === Qt.RightButton)
                        win.openTracksMenu(e.x, e.y + video.y);
                    else
                        clickTimer.restart();
                }
                onDoubleClicked: { clickTimer.stop(); win.toggleFullScreen(); }
                onWheel: w => win.volumeBy(w.angleDelta.y > 0 ? 5 : -5)
                Timer { id: clickTimer; interval: 220; onTriggered: win.runAction("play-pause") }
            }

            // Sound without a picture: its title in the middle
            Column {
                visible: win.audioOnly
                anchors.centerIn: parent
                width: parent.width - 2 * FiliTheme.margin
                spacing: FiliTheme.space2
                Text {
                    width: parent.width
                    horizontalAlignment: Text.AlignHCenter
                    text: win.videoTitle
                    elide: Text.ElideMiddle
                    font.family: FiliTheme.font
                    font.pixelSize: FiliTheme.sizeTitle
                    font.weight: FiliTheme.weightAccent
                    color: "#ffffff"
                }
                Text {
                    width: parent.width
                    horizontalAlignment: Text.AlignHCenter
                    text: Fili.tr("Sound only")
                    font.family: FiliTheme.font
                    font.pixelSize: FiliTheme.size
                    color: "#b0b0b0"
                }
            }

            // Nothing open: open a file, drop one, or continue a video left on the way
            Rectangle {
                id: welcome
                visible: win.empty
                anchors.fill: parent
                color: FiliTheme.background
                Column {
                    anchors.centerIn: parent
                    width: Math.min(440, parent.width - 2 * FiliTheme.margin)
                    spacing: FiliTheme.space3
                    Image {
                        anchors.horizontalCenter: parent.horizontalCenter
                        width: 72
                        height: 72
                        source: "qrc:/qt/qml/Fili/Cinema/icons/fili-video.svg"
                        sourceSize: Qt.size(144, 144)
                    }
                    Text {
                        anchors.horizontalCenter: parent.horizontalCenter
                        text: drop.containsDrag ? Fili.tr("Drop to play") : Fili.tr("Open a video, or drop it here")
                        font.family: FiliTheme.font
                        font.pixelSize: FiliTheme.size
                        color: FiliTheme.textSecondary
                    }
                    FiliButton {
                        anchors.horizontalCenter: parent.horizontalCenter
                        label: Fili.tr("Open…")
                        primary: true
                        onClicked: win.runAction("open")
                    }
                    Item { width: 1; height: FiliTheme.space3; visible: win.recent.length > 0 }
                    Text {
                        visible: win.recent.length > 0
                        text: Fili.tr("Continue watching")
                        font.family: FiliTheme.font
                        font.pixelSize: FiliTheme.sizeSmall
                        font.weight: FiliTheme.weightAccent
                        color: FiliTheme.muted
                    }
                    Repeater {
                        model: win.recent
                        Rectangle {
                            id: row
                            required property var modelData
                            width: parent.width
                            height: FiliTheme.sideRowHeight
                            radius: FiliTheme.radiusControl
                            color: rowArea.containsMouse ? FiliTheme.hoverFill : "transparent"
                            Text {
                                anchors { left: parent.left; leftMargin: FiliTheme.space2; right: when.left; rightMargin: FiliTheme.space3; verticalCenter: parent.verticalCenter }
                                text: row.modelData.name
                                elide: Text.ElideMiddle
                                font.family: FiliTheme.font
                                font.pixelSize: FiliTheme.size
                                color: FiliTheme.text
                            }
                            Text {
                                id: when
                                anchors { right: forget.left; rightMargin: FiliTheme.space2; verticalCenter: parent.verticalCenter }
                                text: win.clock(row.modelData.position)
                                font.family: FiliTheme.mono
                                font.pixelSize: FiliTheme.sizeSmall
                                color: FiliTheme.textSecondary
                            }
                            MouseArea {
                                id: rowArea
                                anchors.fill: parent
                                hoverEnabled: true
                                onClicked: win.open([row.modelData.path], false)
                            }
                            FiliIconButton {
                                id: forget
                                anchors { right: parent.right; verticalCenter: parent.verticalCenter }
                                visible: rowArea.containsMouse || containsMouse
                                name: "x"
                                iconSize: 14
                                tip: Fili.tr("Forget")
                                onClicked: { Fili.forget(row.modelData.path); win.recent = JSON.parse(Fili.recent()); }
                            }
                        }
                    }
                }
            }
        }

        // ---- Transport ----------------------------------------------------------------------------------------------------
        Transport {
            id: transport
            player: player
            host: win
            overlay: win.fullScreen
            anchors { left: parent.left; right: parent.right; bottom: win.fullScreen ? parent.bottom : debug.top }
            visible: win.transportShown && !(win.empty && win.fullScreen)
            height: implicitHeight
        }

        // Debug panel (View > Debug Logs): the log of the window above the footer
        FiliDebugPanel {
            id: debug
            anchors { bottom: statusbar.top; left: parent.left; right: parent.right }
        }

        // ---- Footer -------------------------------------------------------------------------------------------------------
        Rectangle {
            id: statusbar
            anchors.bottom: parent.bottom
            width: parent.width
            height: win.footerShown ? FiliTheme.statusHeight : 0
            visible: height > 0
            color: FiliTheme.backgroundDeep
            Rectangle {
                width: parent.width
                height: FiliTheme.borderWidth
                color: FiliTheme.divider
            }
            Text {
                anchors { left: parent.left; leftMargin: FiliTheme.margin; right: right.left; rightMargin: FiliTheme.space3; verticalCenter: parent.verticalCenter }
                text: {
                    if (win.notice !== "")
                        return win.notice;
                    if (win.empty)
                        return Fili.tr("No video");
                    if (!player.loaded)
                        return Fili.tr("Opening…");
                    const parts = [player.ended ? Fili.tr("Ended") : player.paused ? Fili.tr("Paused") : Fili.tr("Playing")];
                    if (Math.abs(player.speed - 1) > 0.01)
                        parts.push("×" + Number(player.speed).toLocaleString(Qt.locale(), "f", 2).replace(/0$/, ""));
                    const chapters = JSON.parse(player.chapters);
                    if (player.chapter >= 0 && player.chapter < chapters.length)
                        parts.push(chapters[player.chapter].title || Fili.tr("Chapter %1").replace("%1", player.chapter + 1));
                    return parts.join("  ·  ");
                }
                elide: Text.ElideRight
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.sizeSmall
                font.weight: win.noticeError ? FiliTheme.weightAccent : Font.Normal
                color: win.noticeError ? FiliTheme.danger : FiliTheme.text
            }
            Text {
                id: right
                anchors { right: parent.right; rightMargin: FiliTheme.margin; verticalCenter: parent.verticalCenter }
                // Which decoder: the graphics chip (VA-API) or the processor, said plainly
                text: !player.loaded || player.width === 0 ? "" : player.hwdec === "" || player.hwdec === "no" ? Fili.tr("Software decoding") : Fili.tr("Hardware decoding (%1)").replace("%1", player.hwdec.toUpperCase())
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.sizeSmall
                color: FiliTheme.textSecondary
            }
        }

        // Files dropped on the window: videos play, a subtitle file joins the video playing
        DropArea {
            id: drop
            anchors.fill: parent
            onEntered: d => d.accept(Qt.CopyAction)
            onDropped: d => {
                if (!d.hasUrls)
                    return;
                const paths = d.urls.map(u => Fili.pathOf(String(u)));
                win.open(paths, false);
                win.requestActivate();
            }
        }

        // ---- Menus, dialogs, About ----------------------------------------------------------------------------------------
        FiliWindowPanel {
            id: windowPanel
            anchorRight: width - (toolbar.height - closeButton.height) / 2
            anchorTop: toolbar.height + 1
        }
        FiliMenu {
            id: menu
            onActivated: id => {
                const [kind, value] = id.split(":");
                if (kind === "audio")
                    player.setTrack("audio", parseInt(value));
                else if (kind === "sub")
                    player.setTrack("sub", parseInt(value));
                else if (kind === "speed")
                    win.setSpeed(parseFloat(value));
                else if (kind === "chapter")
                    player.setChapter(parseInt(value));
                else
                    win.runAction(id);
            }
        }
        FiliShareSheet { id: shareSheet }
        FiliAboutCard {
            id: aboutCard
            appName: "Cinema"
            tagline: Fili.tr("Plays your videos and picks up where you stopped")
            iconSource: "qrc:/qt/qml/Fili/Cinema/icons/fili-video.svg"
        }
        FiliShortcutsCard {
            id: shortcutsCard
            groups: [
                { title: Fili.tr("Playback"), rows: [["Space", Fili.tr("Play or Pause")], ["← / →", Fili.tr("Back / forward 5 seconds")], ["Shift+← / Shift+→", Fili.tr("Back / forward 1 minute")], [", / .", Fili.tr("Previous / next frame")], ["Home", Fili.tr("From the Beginning")], ["PgUp / PgDown", Fili.tr("Previous / next chapter")], ["Ctrl+← / Ctrl+→", Fili.tr("Previous / next video")]] },
                { title: Fili.tr("Sound and tracks"), rows: [["↑ / ↓", Fili.tr("Volume")], ["M", Fili.tr("Mute")], ["A", Fili.tr("Next Audio Track")], ["S", Fili.tr("Next Subtitles")], ["[ / ]", Fili.tr("Slower / faster")], ["Backspace", Fili.tr("Normal Speed")]] },
                { title: Fili.tr("Window"), rows: [["F / F11", Fili.tr("Full Screen")], [Fili.tr("Double click"), Fili.tr("Full Screen")], ["Esc", Fili.tr("Exit Full Screen")], ["Ctrl+O", Fili.tr("Open…")], ["Ctrl+W", Fili.tr("Close")], ["Ctrl+Shift+L", Fili.tr("Debug Logs")]] }
            ]
        }
        FileDialog {
            id: openDialog
            title: Fili.tr("Open")
            fileMode: FileDialog.OpenFiles
            nameFilters: [Fili.tr("Videos") + " (*.mkv *.mp4 *.m4v *.webm *.mov *.avi *.wmv *.flv *.mpg *.mpeg *.m2ts *.mts *.ts *.ogv *.3gp)", Fili.tr("All files") + " (*)"]
            onAccepted: win.open(selectedFiles.map(u => Fili.pathOf(String(u))), false)
        }
        FileDialog {
            id: subtitlesDialog
            title: Fili.tr("Add Subtitles File")
            fileMode: FileDialog.OpenFile
            nameFilters: [Fili.tr("Subtitles") + " (*.srt *.ass *.ssa *.vtt *.sub *.sup)", Fili.tr("All files") + " (*)"]
            onAccepted: {
                player.addSubtitles(Fili.pathOf(String(selectedFile)));
                win.notify(Fili.tr("Subtitles added: %1").replace("%1", Fili.pathOf(String(selectedFile)).split("/").pop()));
            }
        }
        // Button labels of the kit (showTip / hideTip): drawn by the window
        FiliTooltip { id: tooltip }
    }

    // Full screen: still for a moment, the controls and the pointer go away
    function wake() {
        still = false;
        stillTimer.restart();
    }
    Timer { id: stillTimer; interval: 2500; onTriggered: win.still = true }
    onFullScreenChanged: wake()

    function showTip(owner, text) { tooltip.show(owner, { text: text }); }
    function hideTip(owner) { tooltip.hide(owner); }

    Component.onCompleted: {
        player.attach(win);
        const files = JSON.parse(Fili.startFiles());
        if (files.length > 0)
            open(files, false);
    }
}
