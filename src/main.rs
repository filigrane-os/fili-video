// fili-video: Cinema, the video player of Filigrane. libmpv draws the picture under a Qt Quick window with the anatomy of every
// fili-* window (header, footer, menu in the fili-bar, `ctl`, Lia). This window renders on the GPU (the session renders Qt Quick
// in software for everything else). `fili-video FILE...` opens the files (in the open window when there is one); `fili-video ctl`
// sends a command to an open window.
use fili_ui as _;

// The cxx-qt bridge: its generated glue is unsafe by nature (cxx-qt-build accepts no attribute on the bridge itself, hence
// on the module); the hand-written code of the file has no unsafe block. The generated constructor returns a Box.
#[allow(unsafe_code, clippy::unnecessary_box_returns)]
mod bridge;
mod ctl;
mod i18n;
mod logs;
// libmpv, written by hand, and the player item (a cxx-qt bridge drawing mpv frames with OpenGL): FFI modules, each unsafe
// block with a SAFETY comment
#[allow(unsafe_code)]
mod mpv;
// dead_code: rustc sees the QQuickWindow signals of the bridge as unused, they are used through their generated connect_*
// functions (cxx-qt accepts no allow on them)
#[allow(unsafe_code, dead_code, clippy::unnecessary_box_returns)]
mod player;
mod state;
mod theme;
mod thumbs;
mod window;
// The FFI calls without a safe wrapper (libc, a Qt symbol): the only unsafe code outside the cxx-qt bridge
#[allow(unsafe_code)]
mod sys;

use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QString, QUrl};

// This window only: the scene graph on the GPU, through OpenGL (mpv draws into it). The session sets
// QT_QUICK_BACKEND=software for every other application. Qt reads these when the application is created.
#[allow(unsafe_code)]
fn gpu_scene_graph() {
    // SAFETY: called before Qt starts, while the process has a single thread (logs::init starts none), so nothing reads the
    // environment concurrently
    unsafe {
        std::env::remove_var("QT_QUICK_BACKEND");
        std::env::remove_var("QSG_RENDER_LOOP");
        std::env::set_var("QSG_RHI_BACKEND", "opengl");
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("-V" | "--version") => {
            println!("fili-video {}", env!("CARGO_PKG_VERSION"));
            return;
        }
        Some("-h" | "--help") => {
            println!(
                "fili-video {}: Cinema, the video player of Filigrane\n\nUsage: fili-video [--no-header] [--no-footer] [FILE...]   open the window (the files go to the open window when there is one)\n       fili-video ctl [--pid PID] action NAME [ARG] | state | actions | open JSON_PATHS",
                env!("CARGO_PKG_VERSION")
            );
            return;
        }
        Some("ctl") => {
            match ctl::client(&args[2..]) {
                Ok(answer) => println!("{answer}"),
                Err(e) => {
                    eprintln!("fili-video ctl: {e}");
                    std::process::exit(1);
                }
            }
            return;
        }
        _ => {}
    }
    // One window: a second launch gives its files to the open one and brings it to the front
    if let Some(pid) = ctl::windows().first() {
        let files = bridge::files_of(&args[1..]);
        let sent = files.is_empty()
            || ctl::client(&["--pid".into(), pid.to_string(), "open".into(), serde_json::to_string(&files).unwrap()])
                .is_ok_and(|a| a.contains("\"ok\":true"));
        if sent && (window::focus_pid(*pid) || !files.is_empty()) {
            return;
        }
    }
    // The log of the window (Debug panel, View > Debug Logs): ~/.local/state/filigrane/logs/fili-video.log, panics and QML
    // errors become incidents (fili-incident)
    logs::init("fili-video", "filigrane-os/fili-video", env!("CARGO_PKG_VERSION"), theme::incidents_on());
    logs::capture_qt();
    gpu_scene_graph();
    let mut app = QGuiApplication::new();
    // Wayland app-id (niri rules, fili-video.desktop)
    QGuiApplication::set_desktop_file_name(&QString::from("fili-video"));
    let mut engine = QQmlApplicationEngine::new();
    if let Some(mut engine) = engine.as_mut() {
        // Development (`make run`): the QML is read from the source folders instead of the binary, so a change of a .qml file
        // needs no build. FILI_QML_DIR holds Main.qml; FILI_UI_QML the kit's folder, searched before the compiled-in Fili.UI.
        if let Ok(dir) = std::env::var("FILI_UI_QML") {
            engine.as_mut().add_import_path(&QString::from(&dir));
        }
        match std::env::var("FILI_QML_DIR") {
            Ok(dir) => engine.load(&QUrl::from(&format!("file://{dir}/Main.qml"))),
            Err(_) => engine.load(&QUrl::from("qrc:/qt/qml/Fili/Cinema/qml/Main.qml")),
        }
    }
    if let Some(app) = app.as_mut() {
        std::process::exit(app.exec());
    }
}

#[cfg(test)]
mod tests {
    use std::{collections::HashMap, fs};

    fn read(rel: &str) -> String {
        fs::read_to_string(format!("{}/{rel}", env!("CARGO_MANIFEST_DIR"))).unwrap()
    }

    fn qml_files() -> Vec<std::path::PathBuf> {
        fs::read_dir(format!("{}/qml", env!("CARGO_MANIFEST_DIR"))).unwrap().map(|e| e.unwrap().path()).collect()
    }

    // A misspelled token does not fail at run time: the item just stays transparent
    #[test]
    fn every_theme_token_used_in_qml_is_defined() {
        let defined: Vec<String> = fs::read_to_string(env!("FILI_UI_THEME_QML"))
            .unwrap()
            .lines()
            .filter_map(|l| l.trim().strip_prefix("readonly property "))
            .filter_map(|l| Some(l.split(':').next()?.split_whitespace().last()?.to_string()))
            .chain(["alpha".to_string()])
            .collect();
        for path in qml_files() {
            let text = fs::read_to_string(&path).unwrap();
            for (i, _) in text.match_indices("FiliTheme.") {
                let name: String = text[i + 10..].chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
                assert!(defined.contains(&name), "{}: FiliTheme.{name} is not defined", path.display());
            }
        }
    }

    // Name used from QML -> exposed or not, for every `fn` declared in the extern block of a bridge
    fn exposed_in(source: &str) -> HashMap<String, bool> {
        let lines: Vec<&str> = source.lines().map(str::trim).collect();
        let mut exposed = HashMap::new();
        for (i, l) in lines.iter().enumerate() {
            let Some(rest) = l.strip_prefix("fn ").or_else(|| l.strip_prefix("unsafe fn ")).filter(|_| l.ends_with(';')) else {
                continue;
            };
            let rust_name = rest.split('(').next().unwrap_or("");
            let mut attrs = Vec::new();
            let mut j = i;
            while j > 0 && lines[j - 1].starts_with("#[") {
                j -= 1;
                attrs.push(lines[j]);
            }
            let cxx = attrs.iter().find_map(|a| a.strip_prefix("#[cxx_name = \"").and_then(|r| r.strip_suffix("\"]")));
            let mut camel = String::new();
            let mut up = false;
            for c in rust_name.chars() {
                if c == '_' {
                    up = true;
                } else if up {
                    camel.extend(c.to_uppercase());
                    up = false;
                } else {
                    camel.push(c);
                }
            }
            let ok = attrs.iter().any(|a| *a == "#[qinvokable]" || a.starts_with("#[qsignal"));
            exposed.insert(cxx.map(String::from).unwrap_or(camel), ok);
        }
        exposed
    }

    // A function the QML calls on Fili or player but that is not exposed (#[qinvokable]) is a run-time TypeError that no other
    // test sees: the button just does nothing
    #[test]
    fn every_function_called_by_the_qml_is_exposed() {
        for (obj, file) in [("Fili.", "src/bridge.rs"), ("player.", "src/player.rs")] {
            let exposed = exposed_in(&read(file));
            for path in qml_files() {
                let text = fs::read_to_string(&path).unwrap();
                for (i, _) in text.match_indices(obj) {
                    if i > 0 && text[..i].chars().last().is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '.') {
                        continue;
                    }
                    let name: String = text[i + obj.len()..].chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
                    if text[i + obj.len() + name.len()..].starts_with('(') {
                        assert!(
                            exposed.get(&name) == Some(&true),
                            "{}: {obj}{name}() is called but not exposed to QML (missing #[qinvokable])",
                            path.display()
                        );
                    }
                }
            }
        }
    }

    // A QML file that build.rs does not list is "type not found" at run time
    #[test]
    fn every_qml_file_is_listed_in_build_rs() {
        let build = read("build.rs");
        for path in qml_files() {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            assert!(build.contains(&format!("\"qml/{name}\"")), "{name} is not listed in build.rs");
        }
    }
}
