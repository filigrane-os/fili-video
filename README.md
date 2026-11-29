# Cinema (fili-video)

The video player of Filigrane: **libmpv** draws the picture under a Qt Quick window (Rust, cxx-qt, the `fili-ui` kit) with the
anatomy of every Filigrane application: header, footer, menu in the fili-bar, `ctl` commands, Lia.

- Open a file (argument, File > Open, drag and drop), play / pause, a seek bar with the chapters on it and the time under the
  pointer, volume, full screen (the controls and the pointer go away), frame by frame, speed, audio and subtitle tracks (a
  subtitle file dropped on the window joins the video), chapters, several files in a row.
- **Picks up where you stopped**: the position of each video is remembered (`~/.local/state/filigrane/fili-video/positions`),
  and the empty window lists the videos left on the way.
- Hardware decoding (VA-API, zero copy) by default; the footer says when the processor decodes instead.
- This window renders on the GPU (OpenGL); the Filigrane session renders every other Qt Quick window in software.
- Keyboard: Space, ← / → (5 s), Shift+← / → (1 min), ↑ / ↓ volume, M, F, `,` / `.` frame by frame, PgUp / PgDown chapters,
  `[` / `]` speed, A / S tracks, F1 the whole list.
- Menu in the fili-bar (`shell/appmenu/fili-video.json`) driven by `fili-video ctl --pid PID action NAME`; `fili-video ctl state`.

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

For comparison, `mpv` alone on the same video: 161 MB, 8 %. The difference is Qt Quick and its GPU context.
