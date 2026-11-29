# Cinema (`fili-video`)

Cinema plays videos (libmpv in a Filigrane window) and remembers where each one stopped.
- `fili-video ctl [--pid PID] action NAME [ARG]`: the same actions as its menu (play-pause, seek-back, next-chapter, next-audio, next-subtitle, add-subtitles, fullscreen, show-in-casier…); `action seek-to SECONDS` goes to a time; `ctl state` gives the video, the position, the tracks and the decoder; `ctl open '["/path/a.mkv"]'` plays files.
- Fast path: `ctl action NAME` directly when the name is listed above; `ctl actions` only for an unknown one.
- Playing, pausing or seeking is the user's: do it only when asked. The files are the user's: never move, rename or delete a video on your own (with their consent, `fili-tx`).
- Slow or choppy playback: `ctl state` says the decoder (`hwdec`: "vaapi" is the graphics chip, "no" is software); the log is in View > Debug Logs (`~/.local/state/filigrane/logs/fili-video.log`).
- Settings: `~/.config/filigrane/fili-video.toml` (`[video] hwdec`); positions remembered in `~/.local/state/filigrane/fili-video/positions`.
