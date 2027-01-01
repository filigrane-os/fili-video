# Changelog

## 0.7.1

- Menus: one taller than the window scrolls, a submenu without room beside its menu takes its place with a row to go back,
  and the arrow keys skip separators and unavailable entries in submenus too (fili-ui kit v0.46.0).

## 0.7.0

- Themes may bring ornaments on dialogs, buttons and cards ([decor] of the theme file, see the noel theme). The window itself keeps its shape, for the picture (fili-ui kit v0.43.1).

## 0.6.1

- The picture under the pointer of the seek bar no longer flickers when it changes.

## 0.6.0

- The seek bar shows the picture under the pointer, above its time and chapter.

## 0.5.0

- Share…: send the file being played to an application (Facteur, Conversations), by Bluetooth or LocalSend.

## 0.4.0

- A Minimize button in the header (fili-ui 0.24.0): the window is put aside in the taskbar and comes back to its place (`fili-window`).

## v0.3.1

- Theme: fili-ui 0.20.0 (the theme's colours by name, secondary and info roles).

## v0.3.0

- Named themes (`fili-theme use`, Settings > Appearance) now apply to Cinema: the theme is read by the shared reader of the fili-ui kit.
- fili-ui kit v0.18.0.

## v0.2.0

- fili-ui kit v0.9.1 (night ink look): lighter dividers under the header, above the footer and the transport band; the rows of recent files use the kit's hover wash.

## v0.1.0

First version: the player (phase 1 of `docs/plan-fili-video.md` in filigrane-os/filigrane).

- libmpv under the Qt Quick scene (OpenGL, VA-API zero copy), in the window anatomy of the Filigrane applications.
- Open (argument, File > Open, drag and drop; a second launch plays in the open window), play / pause, seek bar with chapters
  and the time under the pointer, volume, full screen with controls that hide, frame by frame, speed, audio and subtitle tracks,
  subtitle files, chapters, several files in a row.
- The position of each video is remembered; the empty window lists the videos to continue.
- Menu of the fili-bar, `ctl` commands and their catalog, brief of Lia, Debug panel and incidents, About card, keyboard shortcuts card.
