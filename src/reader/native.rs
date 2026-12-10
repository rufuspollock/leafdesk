//! The native child view follows the GPUI canvas bounds and owns only the book surface.
use base64::{Engine as _, engine::general_purpose::STANDARD};
use gpui::{Bounds, Pixels, Window};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::ffi::{CStr, CString, c_char, c_void};
use std::ptr::NonNull;
use std::sync::OnceLock;

unsafe extern "C" {
    fn ld_reader_create(
        parent: *mut c_void,
        html: *const c_char,
        js: *const c_char,
        context: *mut c_void,
        receive: extern "C" fn(*mut c_void, *const c_char),
        release: extern "C" fn(*mut c_void),
    ) -> *mut c_void;
    fn ld_reader_frame(view: *mut c_void, x: f64, y: f64, w: f64, h: f64);
    fn ld_reader_eval(view: *mut c_void, js: *const c_char);
    fn ld_reader_destroy(view: *mut c_void);
}
extern "C" fn receive(ctx: *mut c_void, message: *const c_char) {
    // All notifications arrive on the UI thread, but are queued to avoid reentering GPUI.
    let tx = unsafe { &*ctx.cast::<async_channel::Sender<String>>() };
    if let Ok(msg) = unsafe { CStr::from_ptr(message) }.to_str() {
        let _ = tx.try_send(msg.to_owned());
    }
}
extern "C" fn release(ctx: *mut c_void) {
    unsafe { drop(Box::from_raw(ctx.cast::<async_channel::Sender<String>>())) }
}
fn page_html() -> &'static CString {
    static PAGE: OnceLock<CString> = OnceLock::new();
    PAGE.get_or_init(|| {
        let mut faces = String::new();
        for (family,style,weight,data) in [
            ("Reading","normal","200 900",include_bytes!("../../assets/fonts/source-serif-4-var.woff2").as_slice()),
            ("Reading","italic","200 900",include_bytes!("../../assets/fonts/source-serif-4-italic.woff2").as_slice()),
            ("PlexSans","normal","400",include_bytes!("../../assets/fonts/ibm-plex-sans-400.woff2").as_slice()),
            ("PlexMono","normal","400",include_bytes!("../../assets/fonts/ibm-plex-mono-400.woff2").as_slice())
        ] {
            let font = STANDARD.encode(data);
            faces.push_str(&format!("@font-face{{font-family:{family};font-style:{style};font-weight:{weight};src:url(data:font/woff2;base64,{font}) format('woff2')}}"));
        }
        CString::new(include_str!("page.html").replace("/* FONT_FACES */",&faces).replace("/* STYLES */",concat!(include_str!("page.css"),"\n",include_str!("../book/pdf.css")))).expect("reader shell contains no NUL")
    })
}

pub(super) struct Surface(NonNull<c_void>);
impl Surface {
    pub fn new(window: &Window, tx: async_channel::Sender<String>) -> Option<Self> {
        let RawWindowHandle::AppKit(raw) = HasWindowHandle::window_handle(window).ok()?.as_raw()
        else {
            return None;
        };
        let script = CString::new(include_str!("page.js")).expect("reader script contains no NUL");
        let ctx = Box::into_raw(Box::new(tx)).cast();
        NonNull::new(unsafe {
            ld_reader_create(
                raw.ns_view.as_ptr(),
                page_html().as_ptr(),
                script.as_ptr(),
                ctx,
                receive,
                release,
            )
        })
        .map(Self)
    }
    pub fn resize(&self, bounds: Bounds<Pixels>) {
        let point = |p: Pixels| f32::from(p) as f64;
        unsafe {
            ld_reader_frame(
                self.0.as_ptr(),
                point(bounds.origin.x),
                point(bounds.origin.y),
                point(bounds.size.width),
                point(bounds.size.height),
            )
        }
    }
    pub fn eval(&self, method: &str, arg: &serde_json::Value) {
        // Only fixed internal method names enter the expression. All content is JSON.
        let js =
            CString::new(format!("window.leafdesk?.{method}({arg})")).expect("JSON escapes NULs");
        unsafe {
            ld_reader_eval(self.0.as_ptr(), js.as_ptr());
        }
    }
}
impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            ld_reader_destroy(self.0.as_ptr());
        }
    }
}
