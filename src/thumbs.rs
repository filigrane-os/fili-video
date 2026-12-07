// The picture under the pointer of the seek bar. A second libmpv, without sound or window, on its own thread: it seeks to the
// nearest keyframe and writes one small JPEG (about 25 ms on a 1080p file). It exists only while the bar is hovered: after
// IDLE without a request it is destroyed with its pictures. The playing instance is never touched.
use crate::mpv;
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::mpsc::{self, RecvTimeoutError, Sender},
    time::{Duration, Instant},
};

const IDLE: Duration = Duration::from_secs(20);
// A file that does not answer a seek is given up
const WAIT: Duration = Duration::from_secs(3);

/// The time whose picture stands for `seconds`: 200 pictures at most over the video, never closer than a second
pub fn bucket(seconds: f64, duration: f64) -> u32 {
    let step = (duration / 200.0).max(1.0);
    ((seconds.max(0.0) / step).floor() * step) as u32
}

/// Where this process writes its pictures (tmpfs of the session)
pub fn folder() -> PathBuf {
    let base = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    base.join(format!("fili-video-previews-{}", std::process::id()))
}

struct Engine {
    mpv: mpv::Handle,
    path: String,
    cache: HashMap<u32, PathBuf>,
}

// Waits for the picture after a load or a seek; false when the file ends or nothing comes
fn arrived(h: mpv::Handle) -> bool {
    let end = Instant::now() + WAIT;
    while Instant::now() < end {
        // SAFETY: the handle lives, and only this thread reads its events
        match unsafe { (*mpv::mpv_wait_event(h.0, 0.1)).event_id } {
            mpv::EVENT_PLAYBACK_RESTART => return true,
            mpv::EVENT_END_FILE | mpv::EVENT_SHUTDOWN => return false,
            _ => {}
        }
    }
    false
}

impl Engine {
    fn new(path: &str) -> Option<Engine> {
        // SAFETY: a new handle, destroyed in Drop
        let h = mpv::Handle(unsafe { mpv::mpv_create() });
        if h.0.is_null() {
            return None;
        }
        for (k, v) in [
            ("config", "no"),
            ("load-scripts", "no"),
            ("ytdl", "no"),
            ("vo", "null"),
            ("ao", "null"),
            ("aid", "no"),
            ("sid", "no"),
            ("sub-auto", "no"),
            ("audio-file-auto", "no"),
            ("pause", "yes"),
            ("keep-open", "yes"),
            ("hwdec", "no"),
            ("hr-seek", "no"),
            ("cache", "no"),
            ("vd-lavc-threads", "1"),
            ("vf", "lavfi=[scale=w=192:h=144:force_original_aspect_ratio=decrease]"),
        ] {
            h.option(k, v);
        }
        let engine = Engine { mpv: h, path: path.to_string(), cache: HashMap::new() };
        // SAFETY: the handle was just created
        if unsafe { mpv::mpv_initialize(h.0) } < 0 || h.command(&["loadfile", path]) < 0 || !arrived(h) {
            return None;
        }
        Some(engine)
    }

    fn picture(&mut self, at: u32, folder: &Path, serial: u32) -> Option<PathBuf> {
        if let Some(p) = self.cache.get(&at) {
            return Some(p.clone());
        }
        // A new name each time: Qt keeps the pictures it has read by their name
        let file = folder.join(format!("{serial}.jpg"));
        if self.mpv.command(&["seek", &at.to_string(), "absolute+keyframes"]) < 0
            || !arrived(self.mpv)
            || self.mpv.command(&["screenshot-to-file", file.to_str()?, "video"]) < 0
        {
            return None;
        }
        self.cache.insert(at, file.clone());
        Some(file)
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        // SAFETY: the only user of this handle
        unsafe { mpv::mpv_terminate_destroy(self.mpv.0) };
        for f in self.cache.values() {
            let _ = std::fs::remove_file(f);
        }
    }
}

/// Starts the thread: send it (path, bucket); `done` gets the file of each picture. It ends when the sender is dropped.
pub fn start(folder: PathBuf, done: impl Fn(&str, &Path) + Send + 'static) -> Sender<(String, u32)> {
    let (tx, rx) = mpsc::channel::<(String, u32)>();
    std::thread::spawn(move || {
        let mut engine: Option<Engine> = None;
        let mut serial = 0;
        loop {
            let mut wanted = match rx.recv_timeout(IDLE) {
                Ok(w) => w,
                Err(RecvTimeoutError::Timeout) => {
                    engine = None;
                    continue;
                }
                Err(RecvTimeoutError::Disconnected) => break,
            };
            // The pointer moved on while the last picture was made: only where it is now counts
            while let Ok(newer) = rx.try_recv() {
                wanted = newer;
            }
            let (path, at) = wanted;
            if engine.as_ref().is_none_or(|e| e.path != path) {
                engine = None;
                if std::fs::create_dir_all(&folder).is_ok() {
                    engine = Engine::new(&path);
                }
            }
            serial += 1;
            if let Some(file) = engine.as_mut().and_then(|e| e.picture(at, &folder, serial)) {
                done(&path, &file);
            }
        }
        drop(engine);
        let _ = std::fs::remove_dir(&folder);
    });
    tx
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_video_has_two_hundred_pictures_at_most() {
        assert_eq!(bucket(12.7, 60.0), 12);
        assert_eq!(bucket(100.0, 7200.0), 72);
        assert_eq!(bucket(-3.0, 60.0), 0);
        assert!((0..7200).map(|s| bucket(f64::from(s), 7200.0)).collect::<std::collections::BTreeSet<_>>().len() <= 200);
    }

    #[test]
    fn a_picture_is_written_and_removed() {
        // mpv wants the C locale for numbers
        // SAFETY: nothing here depends on another locale
        unsafe { libc::setlocale(libc::LC_NUMERIC, c"C".as_ptr()) };
        let folder = std::env::temp_dir().join(format!("fili-video-thumbs-test-{}", std::process::id()));
        let (tx, rx) = mpsc::channel();
        let ask = start(folder.clone(), move |_, file| {
            let _ = tx.send((file.to_path_buf(), std::fs::read(file).unwrap_or_default()));
        });
        ask.send(("av://lavfi:testsrc2=duration=60:size=640x360:rate=10".to_string(), 30)).unwrap();
        let (file, bytes) = rx.recv_timeout(Duration::from_secs(10)).expect("a picture");
        assert!(bytes.starts_with(&[0xff, 0xd8]), "a JPEG");
        drop(ask);
        for _ in 0..100 {
            if !folder.exists() {
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        assert!(!file.exists() && !folder.exists());
    }
}
