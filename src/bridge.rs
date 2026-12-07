// Objects exposed to QML (module Fili.Cinema): Fili, the environment of the window (live theme, translations, window management,
// the log, the files given at start, the context for the assistant), like Casier's and Cassette's. The player is in player.rs.
#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qml_singleton]
        #[qproperty(bool, light, READ, NOTIFY = theme_changed)]
        #[qproperty(QString, accent, READ, NOTIFY = theme_changed)]
        // Counts the changes of the settings files (fili-video.toml, theme.toml): bindings that read it, and the headless
        // header (Main.qml, onThemeChanged), follow a change made while the window is open
        #[qproperty(i32, settings_rev, cxx_name = "settingsRev", READ, NOTIFY = theme_changed)]
        #[qproperty(bool, key_nav, cxx_name = "keyNav")]
        type Fili = super::FiliRust;

        #[qsignal]
        #[cxx_name = "themeChanged"]
        fn theme_changed(self: Pin<&mut Fili>);
        // Command of `fili-video ctl` (the menu of the fili-bar, the assistant, a second launch): number to reply with, verb,
        // argument
        #[qsignal]
        fn command(self: Pin<&mut Fili>, id: i32, verb: &QString, arg: &QString);
        // Answer to a command (see Main.qml, onCommand)
        #[qinvokable]
        fn reply(self: &Fili, id: i32, answer: &QString);

        #[qinvokable]
        #[cxx_name = "themeJson"]
        fn theme_json(self: &Fili) -> QString;
        #[qinvokable]
        fn tr(self: &Fili, text: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "windowControl"]
        fn window_control(self: &Fili) -> bool;
        #[qinvokable]
        #[cxx_name = "windowState"]
        fn window_state(self: &Fili) -> QString;
        #[qinvokable]
        fn header(self: &Fili) -> bool;
        #[qinvokable]
        fn footer(self: &Fili) -> bool;
        #[qinvokable]
        fn attention(self: &Fili) -> bool;
        #[qinvokable]
        #[cxx_name = "windowButtons"]
        fn window_buttons(self: &Fili) -> bool;
        #[qinvokable]
        #[cxx_name = "setWindowButtons"]
        fn set_window_buttons(self: &Fili, on: bool);
        #[qinvokable]
        #[cxx_name = "windowAction"]
        fn window_action(self: &Fili, name: &QString) -> bool;
        // Small interface state kept between two launches, value as text, empty when absent
        #[qinvokable]
        #[cxx_name = "uiState"]
        fn ui_state(self: &Fili, key: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "setUiState"]
        fn set_ui_state(self: &Fili, key: &QString, value: &QString);
        // About card: rows [[label, value]] as JSON
        #[qinvokable]
        #[cxx_name = "aboutRows"]
        fn about_rows(self: &Fili) -> QString;
        #[qinvokable]
        #[cxx_name = "copyText"]
        fn copy_text(self: &Fili, text: &QString);
        // Debug panel (src/logs.rs): the log entries after number `since` as JSON {"seq": last number, "entries": [[level,
        // text], ...]}, the file of the log, a way to empty the panel, the file opened by its application, and "Ask Lia"
        #[qinvokable]
        fn logs(self: &Fili, since: i32) -> QString;
        #[qinvokable]
        #[cxx_name = "logFile"]
        fn log_file(self: &Fili) -> QString;
        #[qinvokable]
        #[cxx_name = "clearLogs"]
        fn clear_logs(self: &Fili);
        #[qinvokable]
        #[cxx_name = "openPath"]
        fn open_path(self: &Fili, path: &QString);
        // "Ask Lia" header button: `fili-ai here` shows the small field of Lia scoped to this application; the button shows
        // only where the assistant (`fili-ai-daemon`) is installed
        #[qinvokable]
        #[cxx_name = "askLia"]
        fn ask_lia(self: &Fili);
        #[qinvokable]
        #[cxx_name = "liaAvailable"]
        fn lia_available(self: &Fili) -> bool;
        #[qinvokable]
        #[cxx_name = "reportProblem"]
        fn report_problem(self: &Fili, text: &QString) -> QString;
        // The Share sheet of the kit (docs/host-contract.md): `fili_ui::share` runs `fili-share`
        #[qinvokable]
        #[cxx_name = "shareAvailable"]
        fn share_available(self: &Fili) -> bool;
        #[qinvokable]
        #[cxx_name = "shareProtocols"]
        fn share_protocols(self: Pin<&mut Fili>);
        #[qsignal]
        #[cxx_name = "shareProtocolsReady"]
        fn share_protocols_ready(self: Pin<&mut Fili>, json: &QString);
        #[qinvokable]
        #[cxx_name = "sharePeers"]
        fn share_peers(self: Pin<&mut Fili>, proto: &QString, tag: &QString);
        #[qsignal]
        #[cxx_name = "sharePeersReady"]
        fn share_peers_ready(self: Pin<&mut Fili>, proto: &QString, tag: &QString, json: &QString);
        #[qinvokable]
        #[cxx_name = "shareSend"]
        fn share_send(self: &Fili, proto: &QString, id: &QString, name: &QString, paths: &QString);
        // Opens the options file in the default editor (written with its comments the first time)
        #[qinvokable]
        #[cxx_name = "openSettings"]
        fn open_settings(self: &Fili);
        // The files given on the command line, as a JSON list of absolute paths
        #[qinvokable]
        #[cxx_name = "startFiles"]
        fn start_files(self: &Fili) -> QString;
        // "video", "audio", "sub" (a subtitle file) or "" by the extension of a path
        #[qinvokable]
        #[cxx_name = "kindOf"]
        fn kind_of(self: &Fili, path: &QString) -> QString;
        #[qinvokable]
        fn exists(self: &Fili, path: &QString) -> bool;
        // The path of a file:// URL (dropped files, the file dialog)
        #[qinvokable]
        #[cxx_name = "pathOf"]
        fn path_of(self: &Fili, url: &QString) -> QString;
        // The videos left on the way (their position is remembered), most recent first: JSON [{path, name, position}]
        #[qinvokable]
        fn recent(self: &Fili) -> QString;
        // Forgets the position of a video (it starts from the beginning next time)
        #[qinvokable]
        fn forget(self: &Fili, path: &QString);
        // Casier shows the file in its folder
        #[qinvokable]
        fn reveal(self: &Fili, path: &QString);
        // The context of the window for the assistant ($XDG_RUNTIME_DIR/fili/context/<pid>.json); "" removes it
        #[qinvokable]
        #[cxx_name = "publishContext"]
        fn publish_context(self: &Fili, json: &QString);
    }

    impl cxx_qt::Threading for Fili {}
    impl cxx_qt::Initialize for Fili {}
}

use std::{path::PathBuf, pin::Pin, process::Stdio};

use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;

use crate::{i18n, state, theme, window};

const ABOUT: &str = "Cinema (fili-video) plays videos: open, play, seek, tracks, chapters, full screen";

fn read_light() -> bool {
    std::fs::read_to_string(state::filigrane_dir().join("theme")).map(|t| t.trim() == "light").unwrap_or(false)
}

fn read_accent() -> String {
    std::fs::read_to_string(state::filigrane_dir().join("accent"))
        .map(|t| t.trim().to_string())
        .unwrap_or_else(|_| "default".into())
}

pub fn args() -> Vec<String> {
    std::env::args().skip(1).collect()
}

fn quiet(c: &mut std::process::Command) -> &mut std::process::Command {
    c.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null())
}

fn program_exists(name: &str) -> bool {
    std::env::var_os("PATH").is_some_and(|p| std::env::split_paths(&p).any(|d| d.join(name).is_file()))
}

/// Waits for changes in a directory (inotify, blocked on read: nothing wakes up while nothing changes) and calls `then`
/// until it returns false.
fn watch_dir(dir: PathBuf, then: impl Fn() -> bool + Send + 'static) {
    std::thread::spawn(move || {
        let _ = std::fs::create_dir_all(&dir);
        let Ok(c) = std::ffi::CString::new(dir.as_os_str().as_encoded_bytes()) else { return };
        let fd = unsafe { libc::inotify_init1(libc::IN_CLOEXEC) };
        if fd < 0
            || unsafe { libc::inotify_add_watch(fd, c.as_ptr(), libc::IN_CLOSE_WRITE | libc::IN_MOVED_TO | libc::IN_CREATE) } < 0
        {
            return;
        }
        let mut buf = [0u8; 4096];
        loop {
            if unsafe { libc::read(fd, buf.as_mut_ptr().cast(), buf.len()) } <= 0 || !then() {
                return;
            }
        }
    });
}

const VIDEO: &[&str] = &[
    "mkv", "mp4", "m4v", "webm", "mov", "avi", "wmv", "flv", "mpg", "mpeg", "m2ts", "mts", "ts", "ogv", "3gp", "vob", "divx",
    "asf",
];
const AUDIO: &[&str] = &["mp3", "flac", "ogg", "oga", "opus", "m4a", "aac", "wav", "wma", "mka", "aiff", "ape", "wv"];
const SUBS: &[&str] = &["srt", "ass", "ssa", "vtt", "sub", "sup", "idx"];

pub fn kind_of(path: &str) -> &'static str {
    let ext = std::path::Path::new(path).extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    if VIDEO.contains(&ext.as_str()) {
        "video"
    } else if AUDIO.contains(&ext.as_str()) {
        "audio"
    } else if SUBS.contains(&ext.as_str()) {
        "sub"
    } else {
        ""
    }
}

/// The files of the command line (everything that is not an option)
pub fn files_of(args: &[String]) -> Vec<String> {
    let names: Vec<String> = args.iter().filter(|a| !a.starts_with("--")).cloned().collect();
    crate::player::absolute(&names)
}

const SETTINGS_TEMPLATE: &str =
    "# Cinema (fili-video): settings. The theme keys of theme.toml ([theme], [theme.dark], [theme.light]) can be set here too,
# for Cinema only. Changes apply to the next video opened.

[video]
# How videos are decoded: \"vaapi\" (the graphics chip, zero copy: the default), \"auto-safe\" (what mpv finds best), \"no\"
# (software only)
# hwdec = \"vaapi\"

[debug]
# A crash or a QML error becomes an incident (a notification, then Lia): \"off\" stops it
# incidents = \"on\"
";

#[derive(Default)]
pub struct FiliRust {
    light: bool,
    accent: QString,
    settings_rev: i32,
    key_nav: bool,
}

impl cxx_qt::Initialize for qobject::Fili {
    fn initialize(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().light = read_light();
        self.as_mut().rust_mut().accent = QString::from(&read_accent());
        // The settings directory (fili-video.toml, theme.toml written by `fili-theme font|header` or by hand)
        let qt = self.qt_thread();
        if let Some(dir) = theme::path().parent() {
            watch_dir(dir.to_path_buf(), move || {
                qt.queue(|mut f| {
                    let rev = f.settings_rev.wrapping_add(1);
                    f.as_mut().rust_mut().settings_rev = rev;
                    f.as_mut().theme_changed();
                })
                .is_ok()
            });
        }
        // The state directory of Filigrane (light or dark, accent)
        let qt = self.qt_thread();
        watch_dir(state::filigrane_dir(), move || {
            let (light, accent) = (read_light(), read_accent());
            qt.queue(move |mut f| {
                if f.light != light || f.accent.to_string() != accent {
                    f.as_mut().rust_mut().light = light;
                    f.as_mut().rust_mut().accent = QString::from(&accent);
                    f.as_mut().theme_changed();
                }
            })
            .is_ok()
        });
        // Commands from `fili-video ctl`
        let qt = self.qt_thread();
        crate::ctl::serve(move |id, verb, arg| {
            let _ = qt.queue(move |mut f| f.as_mut().command(id, &QString::from(&verb), &QString::from(&arg)));
        });
    }
}

impl qobject::Fili {
    pub fn reply(&self, id: i32, answer: &QString) {
        crate::ctl::reply(id, &answer.to_string());
    }

    pub fn theme_json(&self) -> QString {
        QString::from(&theme::theme_json())
    }

    pub fn tr(&self, text: &QString) -> QString {
        QString::from(i18n::tr(&text.to_string()))
    }

    pub fn window_control(&self) -> bool {
        window::available()
    }

    pub fn window_state(&self) -> QString {
        QString::from(&window::state())
    }

    pub fn header(&self) -> bool {
        theme::window_part("header", &args())
    }

    pub fn attention(&self) -> bool {
        theme::window_part("attention", &args())
    }

    pub fn footer(&self) -> bool {
        theme::window_part("footer", &args())
    }

    pub fn window_buttons(&self) -> bool {
        state::ui("window_buttons") != "0"
    }

    pub fn set_window_buttons(&self, on: bool) {
        state::set_ui("window_buttons", if on { "1" } else { "0" });
    }

    pub fn window_action(&self, name: &QString) -> bool {
        window::run(&name.to_string())
    }

    pub fn ui_state(&self, key: &QString) -> QString {
        QString::from(&state::ui(&key.to_string()))
    }

    pub fn set_ui_state(&self, key: &QString, value: &QString) {
        state::set_ui(&key.to_string(), &value.to_string());
    }

    pub fn about_rows(&self) -> QString {
        let version = option_env!("FILI_VIDEO_GIT").map(str::to_string).unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_string());
        let rows = [
            (i18n::tr("Also known as"), "fili-video".to_string()),
            (i18n::tr("Part of"), "Filigrane".to_string()),
            (i18n::tr("Version"), version),
            (i18n::tr("Engine"), "libmpv".to_string()),
            (i18n::tr("Settings"), "~/.config/filigrane/fili-video.toml".to_string()),
            (i18n::tr("License"), "GPL-3.0-or-later".to_string()),
        ];
        QString::from(&serde_json::to_string(&rows.iter().map(|(k, v)| [k.to_string(), v.clone()]).collect::<Vec<_>>()).unwrap())
    }

    pub fn logs(&self, since: i32) -> QString {
        let (seq, entries) = crate::logs::since(since.max(0) as u64);
        QString::from(&serde_json::json!({ "seq": seq, "entries": entries }).to_string())
    }

    pub fn log_file(&self) -> QString {
        QString::from(&crate::logs::path().display().to_string())
    }

    pub fn clear_logs(&self) {
        crate::logs::clear();
    }

    pub fn open_path(&self, path: &QString) {
        let _ = quiet(std::process::Command::new("xdg-open").arg(path.to_string())).spawn();
    }

    pub fn ask_lia(&self) {
        if let Ok(mut child) = quiet(std::process::Command::new("fili-ai").arg("here")).spawn() {
            std::thread::spawn(move || child.wait());
        }
    }

    pub fn lia_available(&self) -> bool {
        program_exists("fili-ai-daemon")
    }

    pub fn report_problem(&self, text: &QString) -> QString {
        let said = text.to_string();
        let message = if said.trim().is_empty() { "Problem reported from the Debug panel".to_string() } else { said };
        QString::from(&crate::logs::incident("manual", &message, true).unwrap_or_default())
    }

    pub fn share_available(&self) -> bool {
        fili_ui::share::available()
    }

    pub fn share_protocols(self: Pin<&mut Self>) {
        let qt = self.qt_thread();
        std::thread::spawn(move || {
            let json = fili_ui::share::protocols();
            let _ = qt.queue(move |mut f| f.as_mut().share_protocols_ready(&QString::from(&json)));
        });
    }

    pub fn share_peers(self: Pin<&mut Self>, proto: &QString, tag: &QString) {
        let (proto, tag) = (proto.to_string(), tag.to_string());
        let qt = self.qt_thread();
        std::thread::spawn(move || {
            let json = fili_ui::share::peers(&proto);
            let _ = qt.queue(move |mut f| {
                f.as_mut().share_peers_ready(&QString::from(&proto), &QString::from(&tag), &QString::from(&json))
            });
        });
    }

    pub fn share_send(&self, proto: &QString, id: &QString, name: &QString, paths: &QString) {
        fili_ui::share::send(&proto.to_string(), &id.to_string(), &name.to_string(), &paths.to_string());
    }

    pub fn open_settings(&self) {
        let path = theme::path();
        if !path.exists() {
            if let Some(dir) = path.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let _ = std::fs::write(&path, SETTINGS_TEMPLATE);
        }
        let _ = quiet(std::process::Command::new("xdg-open").arg(path)).spawn();
    }

    pub fn copy_text(&self, text: &QString) {
        use std::io::Write;
        if let Ok(mut c) =
            std::process::Command::new("wl-copy").stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn()
            && let Some(mut stdin) = c.stdin.take()
        {
            let _ = stdin.write_all(text.to_string().as_bytes());
            drop(stdin);
            std::thread::spawn(move || c.wait());
        }
    }

    pub fn start_files(&self) -> QString {
        QString::from(&serde_json::to_string(&files_of(&args())).unwrap())
    }

    pub fn kind_of(&self, path: &QString) -> QString {
        QString::from(kind_of(&path.to_string()))
    }

    pub fn exists(&self, path: &QString) -> bool {
        std::path::Path::new(&path.to_string()).exists()
    }

    pub fn path_of(&self, url: &QString) -> QString {
        let u = url.to_string();
        QString::from(&u.strip_prefix("file://").map(crate::player::percent_decode).unwrap_or(u))
    }

    pub fn recent(&self) -> QString {
        let list: Vec<serde_json::Value> = state::recent(6)
            .into_iter()
            .map(|(path, pos)| {
                let name = path.rsplit('/').next().unwrap_or(&path).to_string();
                serde_json::json!({ "path": path, "name": name, "position": pos })
            })
            .collect();
        QString::from(&serde_json::Value::Array(list).to_string())
    }

    pub fn forget(&self, path: &QString) {
        state::remember(&path.to_string(), None);
    }

    pub fn reveal(&self, path: &QString) {
        let path = path.to_string();
        // Casier selects the file in its folder; without Casier the folder opens with the default file manager
        if program_exists("fili-file") {
            let _ = quiet(std::process::Command::new("fili-file").args(["ctl", "reveal", &path])).spawn();
        } else if let Some(dir) = std::path::Path::new(&path).parent() {
            let _ = quiet(std::process::Command::new("xdg-open").arg(dir)).spawn();
        }
    }

    pub fn publish_context(&self, json: &QString) {
        let Some(dir) = std::env::var_os("XDG_RUNTIME_DIR").map(|d| PathBuf::from(d).join("fili/context")) else { return };
        let file = dir.join(format!("{}.json", std::process::id()));
        let own = json.to_string();
        if own.trim().is_empty() {
            let _ = std::fs::remove_file(file);
            return;
        }
        let _ = std::fs::create_dir_all(&dir);
        let mut v: serde_json::Value = serde_json::from_str(&own).unwrap_or_else(|_| serde_json::json!({}));
        let Some(o) = v.as_object_mut() else { return };
        o.insert("app".into(), "Cinema".into());
        o.insert("pid".into(), std::process::id().into());
        o.insert("about".into(), ABOUT.into());
        let tmp = file.with_extension("json.tmp");
        if std::fs::write(&tmp, v.to_string() + "\n").is_ok() {
            let _ = std::fs::rename(tmp, file);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds_by_extension() {
        assert_eq!(kind_of("/a/b.MKV"), "video");
        assert_eq!(kind_of("x.srt"), "sub");
        assert_eq!(kind_of("x.flac"), "audio");
        assert_eq!(kind_of("x.pdf"), "");
        assert_eq!(kind_of("noext"), "");
    }

    #[test]
    fn options_are_not_files() {
        let f = files_of(&["--no-header".into(), "/v.mkv".into()]);
        assert_eq!(f, vec!["/v.mkv".to_string()]);
    }
}
