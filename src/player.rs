// The player of the window: libmpv drawn under the Qt Quick scene. The render context is made on the scene graph's render
// thread the first time it draws, mpv draws into the window's framebuffer before the scene graph records its items (the
// "OpenGL under QML" way: `beforeRenderPassRecording`, direct connection), the swaps are reported to mpv (`frameSwapped`) so it
// times its frames, and its update callback asks the window for a new frame from the interface thread. The video sits in the
// rectangle the QML gives (`setMargins`), the bands of the window are drawn over the rest. mpv's events (properties observed,
// file loaded, end of file, its log) are read on the interface thread after its wakeup callback.
use crate::thumbs;
use crate::{mpv, state};
use cxx_qt::{ConnectionType, CxxQtType, Threading};
use cxx_qt_lib::QString;
use std::ffi::{c_char, c_void};
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicPtr, Ordering};

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    unsafe extern "C++Qt" {
        include!(<QtQuick/QQuickWindow>);
        #[qobject]
        type QQuickWindow;

        #[qsignal]
        #[cxx_name = "beforeRenderPassRecording"]
        fn before_render_pass_recording(self: Pin<&mut QQuickWindow>);
        #[qsignal]
        #[cxx_name = "frameSwapped"]
        fn frame_swapped(self: Pin<&mut QQuickWindow>);
        #[qsignal]
        #[cxx_name = "afterRendering"]
        fn after_rendering(self: Pin<&mut QQuickWindow>);

        #[cxx_name = "beginExternalCommands"]
        fn begin_external_commands(self: Pin<&mut QQuickWindow>);
        #[cxx_name = "endExternalCommands"]
        fn end_external_commands(self: Pin<&mut QQuickWindow>);
        fn update(self: Pin<&mut QQuickWindow>);
        fn width(self: &QQuickWindow) -> i32;
        fn height(self: &QQuickWindow) -> i32;
        #[cxx_name = "effectiveDevicePixelRatio"]
        fn effective_device_pixel_ratio(self: &QQuickWindow) -> f64;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        // The file played (empty: nothing open), its title (the tag of the file, else its name), loaded (playing or paused)
        #[qproperty(QString, path, READ, NOTIFY = changed)]
        #[qproperty(QString, title, READ, NOTIFY = changed)]
        #[qproperty(bool, loaded, READ, NOTIFY = changed)]
        #[qproperty(bool, paused, READ, NOTIFY = changed)]
        // Seconds; `position` has its own signal (it moves all the time)
        #[qproperty(f64, position, READ, NOTIFY = position_changed)]
        #[qproperty(f64, duration, READ, NOTIFY = changed)]
        #[qproperty(bool, seekable, READ, NOTIFY = changed)]
        #[qproperty(bool, ended, READ, NOTIFY = changed)]
        // 0..130 like mpv, muted, speed (1 = normal)
        #[qproperty(f64, volume, READ, NOTIFY = changed)]
        #[qproperty(bool, muted, READ, NOTIFY = changed)]
        #[qproperty(f64, speed, READ, NOTIFY = changed)]
        // The picture: size, codec, the decoder in use ("vaapi", "no" = software)
        #[qproperty(i32, width, READ, NOTIFY = changed)]
        #[qproperty(i32, height, READ, NOTIFY = changed)]
        #[qproperty(QString, codec, READ, NOTIFY = changed)]
        #[qproperty(QString, hwdec, READ, NOTIFY = changed)]
        // mpv's track-list and chapter-list as JSON, the current chapter (-1: none)
        #[qproperty(QString, tracks, READ, NOTIFY = changed)]
        #[qproperty(QString, chapters, READ, NOTIFY = changed)]
        #[qproperty(i32, chapter, READ, NOTIFY = changed)]
        // The files opened together (a playlist): the one shown (0-based) and how many
        #[qproperty(i32, entry, READ, NOTIFY = changed)]
        #[qproperty(i32, entries, READ, NOTIFY = changed)]
        // Where the video started again (the position remembered from last time), 0 when it starts at the beginning
        #[qproperty(f64, resumed, READ, NOTIFY = changed)]
        // The picture asked for the seek bar (a file URL), empty when there is none
        #[qproperty(QString, preview, READ, NOTIFY = preview_changed)]
        type Player = super::PlayerRust;

        #[qsignal]
        fn changed(self: Pin<&mut Player>);
        #[qsignal]
        #[cxx_name = "positionChanged"]
        fn position_changed(self: Pin<&mut Player>);
        #[qsignal]
        #[cxx_name = "previewChanged"]
        fn preview_changed(self: Pin<&mut Player>);
        // A file could not be played (the text of mpv)
        #[qsignal]
        fn failed(self: Pin<&mut Player>, message: &QString);

        // Draws in this window (once, at start)
        #[qinvokable]
        unsafe fn attach(self: Pin<&mut Player>, window: *mut QQuickWindow);
        // Plays these files (a JSON list of paths) from the first one, or adds them after the current one
        #[qinvokable]
        fn open(self: Pin<&mut Player>, paths: &QString, append: bool);
        #[qinvokable]
        #[cxx_name = "addSubtitles"]
        fn add_subtitles(self: Pin<&mut Player>, path: &QString);
        #[qinvokable]
        #[cxx_name = "togglePause"]
        fn toggle_pause(self: Pin<&mut Player>);
        #[qinvokable]
        #[cxx_name = "setPaused"]
        fn set_paused(self: Pin<&mut Player>, on: bool);
        // `how`: "relative", "absolute" (exact), "keyframes" (absolute, to the nearest keyframe: fast, while dragging)
        #[qinvokable]
        fn seek(self: Pin<&mut Player>, seconds: f64, how: &QString);
        // The pointer is at `seconds` on the seek bar: `preview` follows (local files with a picture only)
        #[qinvokable]
        #[cxx_name = "requestPreview"]
        fn request_preview(self: Pin<&mut Player>, seconds: f64);
        #[qinvokable]
        #[cxx_name = "frameStep"]
        fn frame_step(self: Pin<&mut Player>, forward: bool);
        #[qinvokable]
        #[cxx_name = "setVolume"]
        fn set_volume(self: Pin<&mut Player>, volume: f64);
        #[qinvokable]
        #[cxx_name = "setMuted"]
        fn set_muted(self: Pin<&mut Player>, on: bool);
        #[qinvokable]
        #[cxx_name = "setSpeed"]
        fn set_speed(self: Pin<&mut Player>, speed: f64);
        // `kind`: "audio", "sub" or "video"; `id` the track's id, 0 for none
        #[qinvokable]
        #[cxx_name = "setTrack"]
        fn set_track(self: Pin<&mut Player>, kind: &QString, id: i32);
        #[qinvokable]
        #[cxx_name = "cycleTrack"]
        fn cycle_track(self: Pin<&mut Player>, kind: &QString);
        #[qinvokable]
        #[cxx_name = "setChapter"]
        fn set_chapter(self: Pin<&mut Player>, index: i32);
        #[qinvokable]
        #[cxx_name = "stepEntry"]
        fn step_entry(self: Pin<&mut Player>, delta: i32);
        // Starts the file again from the beginning (after a resume)
        #[qinvokable]
        fn restart(self: Pin<&mut Player>);
        // The rectangle of the video in the window, as parts of its size cut from each side
        #[qinvokable]
        #[cxx_name = "setMargins"]
        fn set_margins(self: Pin<&mut Player>, top: f64, bottom: f64, left: f64, right: f64);
        // The window closes: the position is remembered, the sound stops
        #[qinvokable]
        fn shutdown(self: Pin<&mut Player>);
    }

    impl cxx_qt::Threading for Player {}
}

// Independent properties shown in QML, not a state machine
#[allow(clippy::struct_excessive_bools)]
pub struct PlayerRust {
    path: QString,
    title: QString,
    loaded: bool,
    paused: bool,
    position: f64,
    duration: f64,
    seekable: bool,
    ended: bool,
    volume: f64,
    muted: bool,
    speed: f64,
    width: i32,
    height: i32,
    codec: QString,
    hwdec: QString,
    tracks: QString,
    chapters: QString,
    chapter: i32,
    entry: i32,
    entries: i32,
    resumed: f64,
    preview: QString,
    previews: Option<std::sync::mpsc::Sender<(String, u32)>>,
    window: *mut qobject::QQuickWindow,
    mpv: Option<mpv::Handle>,
    // Commands waiting for the render context: a file loaded before it exists would play without its picture
    ready: Arc<AtomicBool>,
    waiting: Vec<Vec<String>>,
    wake_queued: Arc<AtomicBool>,
    // The file whose position was last known (the path property is already the next one when mpv says the previous ended)
    playing_path: String,
}

impl Default for PlayerRust {
    fn default() -> Self {
        Self {
            path: QString::default(),
            title: QString::default(),
            loaded: false,
            paused: false,
            position: 0.0,
            duration: 0.0,
            seekable: false,
            ended: false,
            volume: 100.0,
            muted: false,
            speed: 1.0,
            width: 0,
            height: 0,
            codec: QString::default(),
            hwdec: QString::default(),
            tracks: QString::from("[]"),
            chapters: QString::from("[]"),
            chapter: -1,
            entry: -1,
            entries: 0,
            resumed: 0.0,
            preview: QString::default(),
            previews: None,
            window: std::ptr::null_mut(),
            mpv: None,
            ready: Arc::new(AtomicBool::new(false)),
            waiting: Vec::new(),
            wake_queued: Arc::new(AtomicBool::new(false)),
            playing_path: String::new(),
        }
    }
}

// Ids of the observed properties (the reply_userdata of their events)
const OBSERVED: &[(u64, &str, i32)] = &[
    (1, "time-pos", mpv::FORMAT_DOUBLE),
    (2, "duration", mpv::FORMAT_DOUBLE),
    (3, "pause", mpv::FORMAT_FLAG),
    (4, "volume", mpv::FORMAT_DOUBLE),
    (5, "mute", mpv::FORMAT_FLAG),
    (6, "speed", mpv::FORMAT_DOUBLE),
    (7, "media-title", mpv::FORMAT_STRING),
    (8, "track-list", mpv::FORMAT_NONE),
    (9, "chapter-list", mpv::FORMAT_NONE),
    (10, "chapter", mpv::FORMAT_INT64),
    (11, "hwdec-current", mpv::FORMAT_STRING),
    (12, "eof-reached", mpv::FORMAT_FLAG),
    (13, "playlist-pos", mpv::FORMAT_INT64),
    (14, "playlist-count", mpv::FORMAT_INT64),
    (15, "width", mpv::FORMAT_INT64),
    (16, "height", mpv::FORMAT_INT64),
    (17, "video-codec", mpv::FORMAT_STRING),
    (18, "seekable", mpv::FORMAT_FLAG),
    (19, "path", mpv::FORMAT_STRING),
];

// The value of a property event, read as the format it was observed with (None: not available now)
enum Value {
    None,
    Flag(bool),
    Int(i64),
    Double(f64),
    Text(String),
}

/// The value of a property change. Safety: `p` comes from a mpv event not yet released (the next `mpv_wait_event`).
unsafe fn value_of(p: &mpv::EventProperty) -> Value {
    if p.data.is_null() {
        return Value::None;
    }
    // SAFETY: mpv points `data` at a value of the type `format` names (client.h, mpv_event_property), alive until the next
    // wait; a string is NUL-terminated
    unsafe {
        match p.format {
            mpv::FORMAT_FLAG => Value::Flag(*(p.data as *const i32) != 0),
            mpv::FORMAT_INT64 => Value::Int(*(p.data as *const i64)),
            mpv::FORMAT_DOUBLE => Value::Double(*(p.data as *const f64)),
            mpv::FORMAT_STRING => Value::Text(mpv::text(*(p.data as *const *const c_char))),
            _ => Value::None,
        }
    }
}

/// How the files given to Cinema are decoded: `[video] hwdec` of fili-video.toml, VA-API by default (zero copy on the GPU);
/// mpv falls back to software decoding by itself when the machine cannot
fn hwdec_setting() -> String {
    let v = crate::theme::setting("video", "hwdec");
    if v.is_empty() { "vaapi".into() } else { v }
}

/// A size of the window in device pixels (`as` saturates: a window is far smaller than `i32::MAX`)
#[allow(clippy::cast_possible_truncation)]
fn device_pixels(logical: i32, dpr: f64) -> i32 {
    (f64::from(logical) * dpr).round() as i32
}

/// A number of mpv in a Qt property: out-of-range values saturate
fn saturate(i: i64) -> i32 {
    i32::try_from(i).unwrap_or(if i < 0 { i32::MIN } else { i32::MAX })
}

struct Render {
    mpv: mpv::Handle,
    ctx: *mut c_void,
    notify: Box<Box<dyn Fn() + Send>>,
    ready: Box<dyn Fn() + Send>,
    shared: Arc<AtomicPtr<c_void>>,
    gl: Option<GlReset>,
}
// SAFETY: the raw pointers are mpv's render context (only used on the render thread, mpv allows the move) and boxes the
// render thread owns; the handle is thread safe
unsafe impl Send for Render {}

extern "C" fn proc_address(_: *mut c_void, name: *const c_char) -> *mut c_void {
    // SAFETY: mpv passes a NUL-terminated function name; eglGetProcAddress only reads it
    unsafe { mpv::eglGetProcAddress(name) }
}

extern "C" fn call_back(data: *mut c_void) {
    // SAFETY: every callback is registered with a pointer to a Box<dyn Fn() + Send> that outlives the registration (leaked
    // for the wakeup callback, owned by Render for the update callback)
    unsafe { (*(data as *const Box<dyn Fn() + Send>))() }
}

// The state Qt Quick leaves in the OpenGL context from its previous frame (depth and stencil tests, scissor, masks, blending)
// would cut or hide what mpv draws: it is put back to what mpv expects before each picture
type GlEnable = unsafe extern "C" fn(u32);
type GlMask4 = unsafe extern "C" fn(u8, u8, u8, u8);
type GlMask1 = unsafe extern "C" fn(u8);
type GlBind = unsafe extern "C" fn(u32);
struct GlReset {
    disable: GlEnable,
    color_mask: GlMask4,
    depth_mask: GlMask1,
    bind_vertex_array: Option<GlBind>,
    use_program: Option<GlBind>,
}

impl GlReset {
    fn load() -> Option<GlReset> {
        // SAFETY (these blocks): NUL-terminated names; a non-null address from EGL is the OpenGL function of that name, whose
        // C signature the transmuted type matches
        let f = |name: &std::ffi::CStr| unsafe { mpv::eglGetProcAddress(name.as_ptr()) };
        let (d, c, m) = (f(c"glDisable"), f(c"glColorMask"), f(c"glDepthMask"));
        if d.is_null() || c.is_null() || m.is_null() {
            return None;
        }
        let opt = |p: *mut c_void| (!p.is_null()).then(|| unsafe { std::mem::transmute::<*mut c_void, GlBind>(p) });
        unsafe {
            Some(GlReset {
                disable: std::mem::transmute::<*mut c_void, GlEnable>(d),
                color_mask: std::mem::transmute::<*mut c_void, GlMask4>(c),
                depth_mask: std::mem::transmute::<*mut c_void, GlMask1>(m),
                bind_vertex_array: opt(f(c"glBindVertexArray")),
                use_program: opt(f(c"glUseProgram")),
            })
        }
    }

    fn apply(&self) {
        const DEPTH_TEST: u32 = 0x0B71;
        const STENCIL_TEST: u32 = 0x0B90;
        const SCISSOR_TEST: u32 = 0x0C11;
        const BLEND: u32 = 0x0BE2;
        const CULL_FACE: u32 = 0x0B44;
        // SAFETY: OpenGL functions loaded by `load`, called on the render thread with Qt's context current (between
        // begin/end_external_commands)
        unsafe {
            for cap in [DEPTH_TEST, STENCIL_TEST, SCISSOR_TEST, BLEND, CULL_FACE] {
                (self.disable)(cap);
            }
            (self.color_mask)(1, 1, 1, 1);
            (self.depth_mask)(1);
            if let Some(f) = self.use_program {
                f(0);
            }
            if let Some(f) = self.bind_vertex_array {
                f(0);
            }
        }
    }
}

impl Render {
    fn draw(&mut self, w: Pin<&mut qobject::QQuickWindow>) {
        let mut w = w;
        let dpr = w.effective_device_pixel_ratio();
        let mut fbo =
            mpv::GlFbo { fbo: 0, w: device_pixels(w.width(), dpr), h: device_pixels(w.height(), dpr), internal_format: 0 };
        w.as_mut().begin_external_commands();
        // SAFETY: render thread with the context current; every parameter array ends with a zero entry and points at locals
        // alive for the call; `ctx` is created once here and the update callback gets a Box Render owns
        unsafe {
            if self.ctx.is_null() {
                let mut init = mpv::GlInit { get_proc_address: proc_address, ctx: std::ptr::null_mut() };
                let api = c"opengl";
                let mut params = [
                    mpv::Param { kind: mpv::RENDER_API_TYPE, data: api.as_ptr() as *mut c_void },
                    mpv::Param { kind: mpv::RENDER_OPENGL_INIT, data: (&raw mut init).cast() },
                    // A Wayland display lets mpv map the VA-API surfaces straight into OpenGL (no copy)
                    mpv::Param { kind: mpv::RENDER_WL_DISPLAY, data: mpv::wl_display_connect(std::ptr::null()) },
                    mpv::Param { kind: 0, data: std::ptr::null_mut() },
                ];
                let r = mpv::mpv_render_context_create(&raw mut self.ctx, self.mpv.0, params.as_mut_ptr());
                if r < 0 {
                    log::error!("no video: mpv could not draw with OpenGL ({})", mpv::error_text(r));
                    self.ctx = std::ptr::null_mut();
                    w.end_external_commands();
                    return;
                }
                log::info!("video drawn by mpv with OpenGL");
                self.shared.store(self.ctx, Ordering::Release);
                mpv::mpv_render_context_set_update_callback(self.ctx, call_back, (&raw mut *self.notify).cast());
                (self.ready)();
            }
            if self.gl.is_none() {
                self.gl = GlReset::load();
            }
            if let Some(gl) = &self.gl {
                gl.apply();
            }
            mpv::mpv_render_context_update(self.ctx);
            let mut flip: i32 = 1;
            let mut params = [
                mpv::Param { kind: mpv::RENDER_OPENGL_FBO, data: (&raw mut fbo).cast() },
                mpv::Param { kind: mpv::RENDER_FLIP_Y, data: (&raw mut flip).cast() },
                mpv::Param { kind: 0, data: std::ptr::null_mut() },
            ];
            mpv::mpv_render_context_render(self.ctx, params.as_mut_ptr());
        }
        w.end_external_commands();
    }
}

fn json_list(text: &str) -> Vec<String> {
    serde_json::from_str::<Vec<String>>(text).unwrap_or_default()
}

impl qobject::Player {
    fn handle(&self) -> Option<mpv::Handle> {
        self.mpv
    }

    // A command now, or as soon as the render context exists
    fn run(mut self: Pin<&mut Self>, args: &[&str]) {
        let Some(h) = self.handle() else { return };
        if self.ready.load(Ordering::Acquire) {
            let r = h.command(args);
            if r < 0 {
                log::warn!("mpv {}: {}", args.join(" "), mpv::error_text(r));
            }
        } else {
            self.as_mut().rust_mut().waiting.push(args.iter().map(std::string::ToString::to_string).collect());
        }
    }

    fn set_prop(&self, name: &str, value: &str) {
        if let Some(h) = self.handle() {
            h.set(name, value);
        }
    }

    // One setup in order: mpv, its callbacks, then the window's signals (short names: handle, thread, window)
    #[allow(clippy::too_many_lines, clippy::many_single_char_names)]
    unsafe fn attach(mut self: Pin<&mut Self>, window: *mut qobject::QQuickWindow) {
        if self.mpv.is_some() {
            return;
        }
        let thread = self.qt_thread();
        self.as_mut().rust_mut().window = window;
        // mpv wants the C locale for numbers; Qt set the user's
        crate::sys::numeric_c_locale();
        let Some(h) = mpv::Handle::create() else {
            log::error!("mpv could not start");
            return;
        };
        let volume: f64 = state::ui("volume").parse().unwrap_or(100.0);
        let muted = state::ui("mute") == "1";
        for (k, v) in [
            ("vo", "libmpv"),
            ("hwdec", hwdec_setting().as_str()),
            ("keep-open", "yes"),
            ("idle", "yes"),
            ("input-default-bindings", "no"),
            ("input-vo-keyboard", "no"),
            ("osc", "no"),
            ("osd-level", "0"),
            ("config", "no"),
            ("ytdl", "no"),
            ("sub-auto", "fuzzy"),
            ("audio-file-auto", "no"),
            ("screenshot-directory", ""),
            ("volume-max", "130"),
            ("volume", &format!("{}", volume.clamp(0.0, 130.0))),
            ("mute", if muted { "yes" } else { "no" }),
        ] {
            if h.option(k, v) < 0 {
                log::warn!("mpv option {k}={v} refused");
            }
        }
        let r = h.initialize();
        if r < 0 {
            log::error!("mpv could not start: {}", mpv::error_text(r));
            return;
        }
        // SAFETY: a live handle and a static NUL-terminated level
        unsafe { mpv::mpv_request_log_messages(h.0, c"warn".as_ptr()) };
        for (id, name, format) in OBSERVED {
            h.observe(*id, name, *format);
        }
        {
            let mut me = self.as_mut().rust_mut();
            me.mpv = Some(h);
            me.volume = volume.clamp(0.0, 130.0);
            me.muted = muted;
        }
        // mpv's events: its wakeup callback (any thread) queues one reading of them on the interface thread
        let queued = self.wake_queued.clone();
        let t = thread.clone();
        let wake: Box<Box<dyn Fn() + Send>> = Box::new(Box::new(move || {
            if !queued.swap(true, Ordering::AcqRel) {
                let _ = t.queue(qobject::Player::drain);
            }
        }));
        // SAFETY: the box is leaked, so the pointer stays valid for as long as mpv may call back
        unsafe { mpv::mpv_set_wakeup_callback(h.0, call_back, Box::into_raw(wake).cast()) };

        // A new picture: the window draws again (on the interface thread)
        let t = thread.clone();
        let notify: Box<dyn Fn() + Send> = Box::new(move || {
            let _ = t.queue(|player| {
                // SAFETY: the window QML gave `attach` outlives the player item, and Qt objects are never moved
                if let Some(w) = unsafe { player.window.as_mut() } {
                    // SAFETY: as above
                    unsafe { Pin::new_unchecked(w) }.update();
                }
            });
        });
        // The render context exists: the commands that waited for it run
        let t = thread.clone();
        let ready_flag = self.ready.clone();
        let ready: Box<dyn Fn() + Send> = Box::new(move || {
            ready_flag.store(true, Ordering::Release);
            let _ = t.queue(|mut p| {
                let waiting = std::mem::take(&mut p.as_mut().rust_mut().waiting);
                for args in waiting {
                    let a: Vec<&str> = args.iter().map(String::as_str).collect();
                    p.as_mut().run(&a);
                }
            });
        });
        let mut render = Render {
            mpv: h,
            ctx: std::ptr::null_mut(),
            notify: Box::new(notify),
            ready,
            shared: Arc::new(AtomicPtr::default()),
            gl: None,
        };
        // SAFETY: `attach` is called from QML with the item's window (or null), which outlives the item
        let Some(w) = (unsafe { window.as_mut() }) else { return };
        // SAFETY: Qt objects are never moved
        let mut w = unsafe { Pin::new_unchecked(w) };
        // mpv times its frames from the swaps of the window
        let swap = render.shared.clone();
        w.as_mut()
            .connect_frame_swapped(
                move |_| {
                    let c = swap.load(Ordering::Acquire);
                    if !c.is_null() {
                        // SAFETY: a render context published once created (it lives as long as the window renders)
                        unsafe { mpv::mpv_render_context_report_swap(c) }
                    }
                },
                ConnectionType::DirectConnection,
            )
            .release();
        // FILI_VIDEO_TRACE: the colour at the middle of the finished frame, on stderr (a check of the composition without a screenshot)
        if std::env::var_os("FILI_VIDEO_TRACE").is_some() {
            type ReadPixels = unsafe extern "C" fn(i32, i32, i32, i32, u32, u32, *mut c_void);
            // SAFETY: a static NUL-terminated name
            let rp = unsafe { mpv::eglGetProcAddress(c"glReadPixels".as_ptr()) };
            if !rp.is_null() {
                // SAFETY: the address of glReadPixels, whose C signature ReadPixels matches
                let rp: ReadPixels = unsafe { std::mem::transmute(rp) };
                let mut n = 0u32;
                w.as_mut()
                    .connect_after_rendering(
                        move |w| {
                            n += 1;
                            if n.is_multiple_of(30) || n < 4 {
                                let dpr = w.effective_device_pixel_ratio();
                                let (x, y) = (device_pixels(w.width(), dpr) / 2, device_pixels(w.height(), dpr) / 2);
                                let mut px = [0u8; 4];
                                // SAFETY: render thread with the context current; 1x1 RGBA bytes fit `px`
                                unsafe { rp(x, y, 1, 1, 0x1908, 0x1401, px.as_mut_ptr().cast()) };
                                eprintln!("centre pixel {px:?}");
                            }
                        },
                        ConnectionType::DirectConnection,
                    )
                    .release();
            }
        }
        w.as_mut().connect_before_render_pass_recording(move |w| render.draw(w), ConnectionType::DirectConnection).release();
        w.as_mut().update();
    }

    // Reads every event mpv has for us
    fn drain(mut self: Pin<&mut Self>) {
        self.wake_queued.store(false, Ordering::Release);
        let Some(h) = self.handle() else { return };
        let mut changed = false;
        loop {
            // SAFETY: a live handle, events read on this thread only; the event lives until the next wait
            let ev = unsafe { &*mpv::mpv_wait_event(h.0, 0.0) };
            match ev.event_id {
                mpv::EVENT_NONE | mpv::EVENT_SHUTDOWN => break,
                mpv::EVENT_LOG_MESSAGE => {
                    // SAFETY: for this event id `data` is a mpv_event_log_message (client.h)
                    let m = unsafe { &*(ev.data as *const mpv::EventLogMessage) };
                    let text = format!("mpv/{}: {}", mpv::text(m.prefix), mpv::text(m.text).trim_end());
                    match mpv::text(m.level).as_str() {
                        "fatal" | "error" => log::error!("{text}"),
                        _ => log::warn!("{text}"),
                    }
                }
                mpv::EVENT_PROPERTY_CHANGE => {
                    // SAFETY: for this event id `data` is a mpv_event_property, alive until the next wait
                    let p = unsafe { &*(ev.data as *const mpv::EventProperty) };
                    // SAFETY: as above
                    let v = unsafe { value_of(p) };
                    if ev.reply_userdata == 1 {
                        self.as_mut().on_position(&v);
                    } else {
                        self.as_mut().on_property(ev.reply_userdata, v);
                        changed = true;
                    }
                }
                mpv::EVENT_FILE_LOADED => {
                    let path = h.get("path");
                    let resume = state::position(&path).filter(|s| *s > 0.0);
                    {
                        let mut me = self.as_mut().rust_mut();
                        me.loaded = true;
                        me.ended = false;
                        me.playing_path.clone_from(&path);
                        me.resumed = resume.unwrap_or(0.0);
                        me.preview = QString::default();
                    }
                    self.as_mut().preview_changed();
                    if let Some(s) = resume {
                        h.command(&["seek", &format!("{s:.3}"), "absolute"]);
                        log::info!("{path}: resumed at {s:.0} s");
                    }
                    log::info!("playing {path} ({}, decoder {})", h.get("video-codec"), h.get("hwdec-current"));
                    changed = true;
                }
                mpv::EVENT_END_FILE => {
                    // SAFETY: for this event id `data` is a mpv_event_end_file (client.h)
                    let e = unsafe { &*(ev.data as *const mpv::EventEndFile) };
                    // Watched to the end: next time it starts from the beginning
                    let keep = if e.reason == mpv::END_EOF { None } else { state::worth_keeping(self.position, self.duration) };
                    if !self.playing_path.is_empty() {
                        state::remember(&self.playing_path, keep);
                    }
                    if e.reason == mpv::END_ERROR {
                        let msg = format!("{}: {}", self.playing_path, mpv::error_text(e.error));
                        log::warn!("cannot play {msg}");
                        self.as_mut().failed(&QString::from(&mpv::error_text(e.error)));
                    }
                    let mut me = self.as_mut().rust_mut();
                    me.playing_path.clear();
                    me.loaded = false;
                    changed = true;
                }
                // Named: the events known to need nothing
                #[allow(clippy::match_same_arms)]
                mpv::EVENT_VIDEO_RECONFIG | mpv::EVENT_START_FILE | mpv::EVENT_PLAYBACK_RESTART => {}
                _ => {}
            }
        }
        if changed {
            self.as_mut().changed();
        }
    }

    fn on_position(mut self: Pin<&mut Self>, v: &Value) {
        let &Value::Double(pos) = v else { return };
        // A tenth of a second is enough for the bar and the clock: fewer bindings to evaluate during playback
        if (pos - self.position).abs() >= 0.1 || pos < 0.1 {
            self.as_mut().rust_mut().position = pos;
            self.as_mut().position_changed();
        }
    }

    fn on_property(mut self: Pin<&mut Self>, id: u64, v: Value) {
        let h = self.handle();
        let get = |name: &str| h.map(|h| h.get(name)).unwrap_or_default();
        let mut me = self.as_mut().rust_mut();
        match (id, v) {
            (2, Value::Double(d)) => me.duration = d,
            (2, _) => me.duration = 0.0,
            (3, Value::Flag(b)) => me.paused = b,
            (4, Value::Double(d)) => me.volume = d,
            (5, Value::Flag(b)) => me.muted = b,
            (6, Value::Double(d)) => me.speed = d,
            (7, Value::Text(t)) => me.title = QString::from(&t),
            (7, _) => me.title = QString::default(),
            (8, _) => me.tracks = QString::from(&Some(get("track-list")).filter(|t| !t.is_empty()).unwrap_or("[]".into())),
            (9, _) => me.chapters = QString::from(&Some(get("chapter-list")).filter(|t| !t.is_empty()).unwrap_or("[]".into())),
            (10, Value::Int(i)) => me.chapter = saturate(i),
            (10, _) => me.chapter = -1,
            (11, Value::Text(t)) => me.hwdec = QString::from(&t),
            (11, _) => me.hwdec = QString::default(),
            (12, Value::Flag(b)) => me.ended = b,
            (13, Value::Int(i)) => me.entry = saturate(i),
            (14, Value::Int(i)) => me.entries = saturate(i),
            (15, Value::Int(i)) => me.width = saturate(i),
            (15, _) => me.width = 0,
            (16, Value::Int(i)) => me.height = saturate(i),
            (16, _) => me.height = 0,
            (17, Value::Text(t)) => me.codec = QString::from(&t),
            (17, _) => me.codec = QString::default(),
            (18, Value::Flag(b)) => me.seekable = b,
            (19, Value::Text(t)) => me.path = QString::from(&t),
            (19, _) => me.path = QString::default(),
            _ => {}
        }
    }

    pub fn open(mut self: Pin<&mut Self>, paths: &QString, append: bool) {
        let list = json_list(&paths.to_string());
        for (i, p) in list.iter().enumerate() {
            let flag = if append || i > 0 { "append" } else { "replace" };
            self.as_mut().run(&["loadfile", p, flag]);
        }
        if !append && !list.is_empty() {
            self.set_prop("pause", "no");
        }
    }

    pub fn add_subtitles(mut self: Pin<&mut Self>, path: &QString) {
        self.as_mut().run(&["sub-add", &path.to_string(), "select"]);
    }

    pub fn toggle_pause(self: Pin<&mut Self>) {
        // At the end, play starts the file again
        if self.ended && self.paused {
            self.set_prop("time-pos", "0");
        }
        self.set_prop("pause", if self.paused { "no" } else { "yes" });
    }

    pub fn set_paused(self: Pin<&mut Self>, on: bool) {
        self.set_prop("pause", if on { "yes" } else { "no" });
        if on && !self.playing_path.is_empty() {
            state::remember(&self.playing_path, state::worth_keeping(self.position, self.duration));
        }
    }

    pub fn seek(mut self: Pin<&mut Self>, seconds: f64, how: &QString) {
        let s = format!("{seconds:.3}");
        match how.to_string().as_str() {
            "relative" => self.as_mut().run(&["seek", &s, "relative+exact"]),
            "keyframes" => self.as_mut().run(&["seek", &s, "absolute+keyframes"]),
            _ => self.as_mut().run(&["seek", &s, "absolute+exact"]),
        }
    }

    pub fn request_preview(mut self: Pin<&mut Self>, seconds: f64) {
        let path = self.playing_path.clone();
        if path.is_empty() || path.contains("://") || self.width == 0 || self.duration <= 0.0 {
            return;
        }
        if self.previews.is_none() {
            let thread = self.qt_thread();
            let sender = thumbs::start(thumbs::folder(), move |path, file| {
                let (path, url) = (path.to_string(), format!("file://{}", file.display()));
                let _ = thread.queue(move |mut player| {
                    // Another video since the request: its picture is not wanted
                    if player.playing_path == path {
                        player.as_mut().rust_mut().preview = QString::from(&url);
                        player.preview_changed();
                    }
                });
            });
            self.as_mut().rust_mut().previews = Some(sender);
        }
        let at = thumbs::bucket(seconds, self.duration);
        if let Some(sender) = &self.previews {
            let _ = sender.send((path, at));
        }
    }

    pub fn frame_step(mut self: Pin<&mut Self>, forward: bool) {
        self.as_mut().run(&[if forward { "frame-step" } else { "frame-back-step" }]);
    }

    pub fn set_volume(self: Pin<&mut Self>, volume: f64) {
        let v = volume.clamp(0.0, 130.0).round();
        self.set_prop("volume", &format!("{v}"));
        state::set_ui("volume", &format!("{v}"));
        if v > 0.0 && self.muted {
            self.set_prop("mute", "no");
            state::set_ui("mute", "");
        }
    }

    pub fn set_muted(self: Pin<&mut Self>, on: bool) {
        self.set_prop("mute", if on { "yes" } else { "no" });
        state::set_ui("mute", if on { "1" } else { "" });
    }

    pub fn set_speed(self: Pin<&mut Self>, speed: f64) {
        self.set_prop("speed", &format!("{:.2}", speed.clamp(0.25, 4.0)));
    }

    pub fn set_track(self: Pin<&mut Self>, kind: &QString, id: i32) {
        let prop = match kind.to_string().as_str() {
            "audio" => "aid",
            "sub" => "sid",
            "video" => "vid",
            _ => return,
        };
        self.set_prop(prop, &if id > 0 { id.to_string() } else { "no".into() });
    }

    pub fn cycle_track(mut self: Pin<&mut Self>, kind: &QString) {
        let prop = match kind.to_string().as_str() {
            "audio" => "aid",
            "sub" => "sid",
            _ => return,
        };
        self.as_mut().run(&["cycle", prop]);
    }

    pub fn set_chapter(self: Pin<&mut Self>, index: i32) {
        self.set_prop("chapter", &index.to_string());
    }

    pub fn step_entry(mut self: Pin<&mut Self>, delta: i32) {
        self.as_mut().run(&[if delta < 0 { "playlist-prev" } else { "playlist-next" }]);
    }

    pub fn restart(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().resumed = 0.0;
        self.as_mut().run(&["seek", "0", "absolute"]);
        self.as_mut().changed();
    }

    pub fn set_margins(self: Pin<&mut Self>, top: f64, bottom: f64, left: f64, right: f64) {
        for (k, v) in [("top", top), ("bottom", bottom), ("left", left), ("right", right)] {
            self.set_prop(&format!("video-margin-ratio-{k}"), &format!("{:.4}", v.clamp(0.0, 0.9)));
        }
    }

    pub fn shutdown(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().previews = None;
        let _ = std::fs::remove_dir_all(thumbs::folder());
        if !self.playing_path.is_empty() {
            let keep = if self.ended { None } else { state::worth_keeping(self.position, self.duration) };
            state::remember(&self.playing_path, keep);
        }
        self.as_mut().set_paused(true);
    }
}

/// Paths of the arguments as absolute paths (the files and folders given to `fili-video`), as JSON for `Player.open`
pub fn absolute(paths: &[String]) -> Vec<String> {
    let cwd = std::env::current_dir().unwrap_or_default();
    paths
        .iter()
        .map(|p| {
            if let Some(rest) = p.strip_prefix("file://") {
                percent_decode(rest)
            } else if p.contains("://") || p.starts_with('/') {
                p.clone()
            } else {
                cwd.join(p).display().to_string()
            }
        })
        .collect()
}

pub fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let Ok(b) = u8::from_str_radix(std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("zz"), 16)
        {
            out.push(b);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arguments_become_absolute_paths() {
        let cwd = std::env::current_dir().unwrap().display().to_string();
        assert_eq!(absolute(&["a.mkv".into()]), vec![format!("{cwd}/a.mkv")]);
        assert_eq!(absolute(&["/x/b.mp4".into()]), vec!["/x/b.mp4".to_string()]);
        assert_eq!(absolute(&["file:///x/a%20b.mkv".into()]), vec!["/x/a b.mkv".to_string()]);
        assert_eq!(absolute(&["https://e.org/v.mp4".into()]), vec!["https://e.org/v.mp4".to_string()]);
    }

    #[test]
    fn percent_decoding_keeps_what_is_not_an_escape() {
        assert_eq!(percent_decode("a%20b%"), "a b%");
        assert_eq!(percent_decode("%C3%A9t%C3%A9"), "été");
        assert_eq!(percent_decode("100%zz"), "100%zz");
    }
}
