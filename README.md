# Cinema (fili-video)

<p align="center"><img src="docs/screenshot.png" alt="Cinema: a video playing" width="820"></p>

The video player of Filigrane: **libmpv** draws the picture under a Qt Quick window (Rust, cxx-qt, the `fili-ui` kit) with the
anatomy of every Filigrane application: header, footer, menu in the fili-bar, `ctl` commands, Lia.

## Features

- Open a file (argument, File > Open, drag and drop); a second launch plays in the open window; several files in a row.
- Play, pause, from the beginning, 5 s and 1 min jumps, frame by frame, speed, volume and mute.
- Seek bar with the chapters on it and, under the pointer, the picture, the time and the chapter.
- Full screen, where the controls and the pointer go away.
- Audio and subtitle tracks, chapters; a subtitle file dropped on the window joins the video.
- **Picks up where you stopped**: each position is remembered (`~/.local/state/filigrane/fili-video/positions`) and the empty
  window lists the videos left on the way.
- Hardware decoding (VA-API, zero copy) by default; the footer says when the processor decodes instead.
- Share, Show in Casier, Copy Path. Videos of Carnet notes open here.
- Keyboard: Space, ← / → (5 s), Shift+← / → (1 min), ↑ / ↓ volume, M, F, `,` / `.` frame by frame, PgUp / PgDown chapters,
  `[` / `]` speed, A / S tracks, F1 the whole list.
- `fili-video ctl state` says what plays and where.

This window renders on the GPU (OpenGL); the Filigrane session renders the other Qt Quick windows in software.

## On the Filigrane desktop

- The whole menu of the window, shortcuts included, in the global menu of the fili-bar.
- **`ctl`**: `fili-video ctl …` drives the open window with named commands, listed in `shell/ctl/` (`fili-api show fili-video`) and
  checked against the code by the CI. Scripts and the assistant call a command by its name instead of reading screenshots or
  simulating keystrokes: faster, more reliable, and far fewer tokens.
- **Lia** (optional): the button of the header, "Ask Lia…" in the menu or Mod+Ctrl+Y opens a session scoped to this
  application, which already knows its commands.
- Named themes, light, dark and accent followed live; header and status bar can be hidden; window buttons, window actions
  panel and Minimize.
- Debug panel (Ctrl+Shift+L) and log; a real bug becomes an incident (nothing is reported without your agreement).
- About card, French translation, optional settings in `~/.config/filigrane/fili-video.toml`.

Settings: `~/.config/filigrane/fili-video.toml` (`[video] hwdec`, theme keys), opened by Cinema > Settings….

## Build

Needs Qt 6 (Quick), and the `mpv` package for `libmpv.so.2` (no development package: the few calls of libmpv are declared in
`src/mpv.rs`).

```
make            # release binary
make dev run    # fast build, QML read from the source folders
make check      # formatting, tests, translations, bar menu, ctl catalog
```

Lives in filigrane-os/fili-video; the Filigrane distribution pins a tag (`apps/fili-video/upstream`). Everything it brings to the
desktop (the fallback menu, the catalog of its commands, the brief of Lia, the launcher and the icon) lives here (`shell/`,
`data/`, `icons/`) and is installed by `make install`. License GPL-3.0-or-later.

## Weight

Measured on each release, a 1080p H.264 video playing with VA-API (resident memory, CPU averaged over 15 s, % of one core).

| Version | RAM (RSS) | CPU playing |
|---|---|---|
| 0.1.0 | 240 MB | 7 % |
| 0.6.1 | 243 MB | 11 % |

0.6.1 (2026-12-27, kit fili-ui 0.42.1) was measured on a generated 1080p30 test pattern, not the video of 0.1.0; 0.6.0 gives the
same figures on it (246 MB, 11 %). The seek bar previews were not on screen.

For comparison, `mpv` alone on the same video: 161 MB, 8 %. The difference is Qt Quick and its GPU context.
