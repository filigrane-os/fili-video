// QML interface compiled into the binary (module Fili.Cinema, qrc:/qt/qml/Fili/Cinema/qml/), Rust objects of src/bridge.rs and
// src/player.rs. libmpv is linked as the `mpv` package ships it (libmpv.so.2, no development package needed), with EGL (the
// OpenGL functions mpv asks for) and libwayland-client (the display handed to mpv for zero-copy VA-API).
use cxx_qt_build::{CxxQtBuilder, QmlModule};

fn main() {
    println!("cargo:rustc-link-lib=dylib:+verbatim=libmpv.so.2");
    println!("cargo:rustc-link-lib=EGL");
    println!("cargo:rustc-link-lib=wayland-client");
    // Tokens of the shared kit (Fili.UI), for the test that checks the FiliTheme.* names used in the QML
    if let Ok(p) = std::env::var("DEP_FILI_UI_THEME_QML") {
        println!("cargo::rustc-env=FILI_UI_THEME_QML={p}");
    }
    // Version of the About card: tag or commit of the repository (absent outside a repository)
    if let Ok(o) = std::process::Command::new("git").args(["describe", "--tags", "--always", "--dirty"]).output()
        && o.status.success()
    {
        println!("cargo:rustc-env=FILI_VIDEO_GIT={}", String::from_utf8_lossy(&o.stdout).trim());
    }
    CxxQtBuilder::new_qml_module(
        QmlModule::new("Fili.Cinema")
            .qml_files(["qml/Main.qml", "qml/Transport.qml"])
            .depend("Fili.UI")
            .depend("QtQuick")
            .depend("QtQuick.Controls"),
    )
    // Fonts of the interface travel with the binary: the application looks the same on any distribution
    .qrc_resources(["fonts/Jost-Variable.ttf", "fonts/JetBrainsMono-Variable.ttf", "fonts/FiliIcons.ttf", "icons/fili-video.svg"])
    .qt_module("Quick")
    .files(["src/bridge.rs", "src/player.rs"])
    .build();
}
