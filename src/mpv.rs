// The few calls of libmpv that Cinema needs (client.h and render_gl.h of mpv), written by hand: the program links libmpv.so.2
// of the `mpv` package, no `mpv-devel` (it pulls the whole development stack of mpv). Layouts and numbers are the ones of the
// stable client API 2.x.
use std::ffi::{CStr, CString, c_char, c_int, c_void};

#[repr(C)]
pub struct Param {
    pub kind: c_int,
    pub data: *mut c_void,
}

#[repr(C)]
pub struct GlInit {
    pub get_proc_address: extern "C" fn(*mut c_void, *const c_char) -> *mut c_void,
    pub ctx: *mut c_void,
}

#[repr(C)]
pub struct GlFbo {
    pub fbo: c_int,
    pub w: c_int,
    pub h: c_int,
    pub internal_format: c_int,
}

// Field names of the C struct (mpv_event)
#[allow(clippy::struct_field_names)]
#[repr(C)]
pub struct Event {
    pub event_id: c_int,
    pub error: c_int,
    pub reply_userdata: u64,
    pub data: *mut c_void,
}

#[repr(C)]
pub struct EventProperty {
    pub name: *const c_char,
    pub format: c_int,
    pub data: *mut c_void,
}

#[repr(C)]
pub struct EventLogMessage {
    pub prefix: *const c_char,
    pub level: *const c_char,
    pub text: *const c_char,
    pub log_level: c_int,
}

#[repr(C)]
pub struct EventEndFile {
    pub reason: c_int,
    pub error: c_int,
}

// mpv_render_param_type
pub const RENDER_API_TYPE: c_int = 1;
pub const RENDER_OPENGL_INIT: c_int = 2;
pub const RENDER_OPENGL_FBO: c_int = 3;
pub const RENDER_FLIP_Y: c_int = 4;
pub const RENDER_WL_DISPLAY: c_int = 9;

// mpv_format
pub const FORMAT_NONE: c_int = 0;
pub const FORMAT_STRING: c_int = 1;
pub const FORMAT_FLAG: c_int = 3;
pub const FORMAT_INT64: c_int = 4;
pub const FORMAT_DOUBLE: c_int = 5;

// mpv_event_id
pub const EVENT_NONE: c_int = 0;
pub const EVENT_SHUTDOWN: c_int = 1;
pub const EVENT_LOG_MESSAGE: c_int = 2;
pub const EVENT_START_FILE: c_int = 6;
pub const EVENT_END_FILE: c_int = 7;
pub const EVENT_FILE_LOADED: c_int = 8;
pub const EVENT_VIDEO_RECONFIG: c_int = 17;
pub const EVENT_PLAYBACK_RESTART: c_int = 21;
pub const EVENT_PROPERTY_CHANGE: c_int = 22;

// mpv_end_file_reason
pub const END_EOF: c_int = 0;
pub const END_ERROR: c_int = 4;

unsafe extern "C" {
    pub fn mpv_create() -> *mut c_void;
    pub fn mpv_initialize(h: *mut c_void) -> c_int;
    pub fn mpv_terminate_destroy(h: *mut c_void);
    pub fn mpv_set_option_string(h: *mut c_void, name: *const c_char, value: *const c_char) -> c_int;
    pub fn mpv_set_property_string(h: *mut c_void, name: *const c_char, value: *const c_char) -> c_int;
    pub fn mpv_get_property_string(h: *mut c_void, name: *const c_char) -> *mut c_char;
    pub fn mpv_command(h: *mut c_void, args: *const *const c_char) -> c_int;
    pub fn mpv_observe_property(h: *mut c_void, userdata: u64, name: *const c_char, format: c_int) -> c_int;
    pub fn mpv_request_log_messages(h: *mut c_void, min_level: *const c_char) -> c_int;
    pub fn mpv_set_wakeup_callback(h: *mut c_void, cb: extern "C" fn(*mut c_void), data: *mut c_void);
    pub fn mpv_wait_event(h: *mut c_void, timeout: f64) -> *mut Event;
    pub fn mpv_error_string(error: c_int) -> *const c_char;
    pub fn mpv_free(p: *mut c_void);
    pub fn mpv_render_context_create(res: *mut *mut c_void, h: *mut c_void, params: *mut Param) -> c_int;
    pub fn mpv_render_context_set_update_callback(c: *mut c_void, cb: extern "C" fn(*mut c_void), data: *mut c_void);
    pub fn mpv_render_context_render(c: *mut c_void, params: *mut Param) -> c_int;
    pub fn mpv_render_context_update(c: *mut c_void) -> u64;
    pub fn mpv_render_context_report_swap(c: *mut c_void);

    pub fn eglGetProcAddress(name: *const c_char) -> *mut c_void;
    pub fn wl_display_connect(name: *const c_char) -> *mut c_void;
}

/// A handle of mpv shared between the interface thread and the render thread. mpv's client API is thread safe.
#[derive(Clone, Copy)]
pub struct Handle(pub *mut c_void);
// SAFETY: mpv's client API is thread safe (client.h: every function but mpv_wait_event may be called from any thread)
unsafe impl Send for Handle {}
// SAFETY: as above
unsafe impl Sync for Handle {}

fn c(s: &str) -> CString {
    CString::new(s.replace('\0', "")).unwrap_or_default()
}

impl Handle {
    /// A new mpv instance, not initialised yet; None when mpv cannot create one. The owner calls `destroy` once.
    pub fn create() -> Option<Handle> {
        // SAFETY: no precondition; a null pointer means failure
        let h = Handle(unsafe { mpv_create() });
        (!h.0.is_null()).then_some(h)
    }

    /// `mpv_initialize`: a negative error code when it fails
    pub fn initialize(&self) -> i32 {
        // SAFETY: a live handle (`create` gave it, `destroy` not called yet)
        unsafe { mpv_initialize(self.0) }
    }

    /// The id of the next event, waiting at most `timeout` seconds (`EVENT_NONE` when none came). Only one thread may wait
    /// for the events of a handle.
    pub fn wait_event_id(&self, timeout: f64) -> c_int {
        // SAFETY: a live handle; mpv returns a valid event that lives until the next wait on this thread
        unsafe { (*mpv_wait_event(self.0, timeout)).event_id }
    }

    /// Ends the instance: the handle must not be used afterwards
    pub fn destroy(self) {
        // SAFETY: a live handle, given up here by its owner
        unsafe { mpv_terminate_destroy(self.0) };
    }

    pub fn option(&self, name: &str, value: &str) -> i32 {
        // SAFETY: a live handle and NUL-terminated strings that outlive the call (all the methods below alike)
        unsafe { mpv_set_option_string(self.0, c(name).as_ptr(), c(value).as_ptr()) }
    }

    pub fn set(&self, name: &str, value: &str) -> i32 {
        unsafe { mpv_set_property_string(self.0, c(name).as_ptr(), c(value).as_ptr()) }
    }

    /// The value of a property as text (nodes like `track-list` come as JSON); empty when it is not available
    pub fn get(&self, name: &str) -> String {
        // SAFETY: mpv returns a NUL-terminated string or null, freed here with mpv_free once copied
        unsafe {
            let p = mpv_get_property_string(self.0, c(name).as_ptr());
            if p.is_null() {
                return String::new();
            }
            let s = CStr::from_ptr(p).to_string_lossy().into_owned();
            mpv_free(p.cast());
            s
        }
    }

    /// A command with its arguments, each one a word of its own (no quoting): `["seek", "5", "relative"]`
    pub fn command(&self, args: &[&str]) -> i32 {
        let owned: Vec<CString> = args.iter().map(|a| c(a)).collect();
        let mut ptrs: Vec<*const c_char> = owned.iter().map(|a| a.as_ptr()).collect();
        ptrs.push(std::ptr::null());
        // SAFETY: a null-terminated array of strings, all alive until the call returns
        unsafe { mpv_command(self.0, ptrs.as_ptr()) }
    }

    pub fn observe(&self, id: u64, name: &str, format: c_int) {
        // SAFETY: a live handle and a NUL-terminated name alive for the call
        unsafe { mpv_observe_property(self.0, id, c(name).as_ptr(), format) };
    }
}

pub fn error_text(code: c_int) -> String {
    // SAFETY: mpv_error_string returns a static NUL-terminated string (or null) for any code
    unsafe {
        let p = mpv_error_string(code);
        if p.is_null() { String::new() } else { CStr::from_ptr(p).to_string_lossy().into_owned() }
    }
}

pub fn text(p: *const c_char) -> String {
    // SAFETY: callers pass strings mpv gave them (NUL-terminated, alive for the call)
    if p.is_null() { String::new() } else { unsafe { CStr::from_ptr(p).to_string_lossy().into_owned() } }
}
