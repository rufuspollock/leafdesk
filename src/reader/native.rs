//! The native child view follows the GPUI canvas bounds and owns only the book surface.
use super::shell::page_html;
use anyhow::{Context, Result};
use gpui::{Bounds, Pixels, Window};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::ffi::{CStr, CString, c_char, c_void};
use std::ptr::NonNull;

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
    fn ld_reader_visible(view: *mut c_void, visible: bool);
    fn ld_reader_focus(view: *mut c_void);
    fn ld_reader_eval(view: *mut c_void, js: *const c_char);
    fn ld_reader_destroy(view: *mut c_void);
    fn ld_clipboard_rich(html: *const c_char, plain: *const c_char);
}

/// Puts a formatted copy on the clipboard: HTML and RTF for rich text fields, Markdown for
/// plain ones.
pub(super) fn copy_rich(html: &str, plain: &str) {
    let (Ok(html), Ok(plain)) = (CString::new(html), CString::new(plain)) else {
        return;
    };
    unsafe { ld_clipboard_rich(html.as_ptr(), plain.as_ptr()) }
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
pub(super) struct Surface(NonNull<c_void>);
impl Surface {
    pub fn new(
        window: &Window,
        tx: async_channel::Sender<String>,
        _cx: &gpui::App,
    ) -> Result<Self> {
        let RawWindowHandle::AppKit(raw) = HasWindowHandle::window_handle(window)
            .map_err(|e| anyhow::anyhow!("Cannot get the window handle: {e:?}"))?
            .as_raw()
        else {
            anyhow::bail!("Cannot attach the book to this AppKit window");
        };
        let page = CString::new(page_html()).expect("reader shell contains no NUL");
        let script = CString::new(concat!(
            include_str!("card.js"),
            "\n",
            include_str!("page.js")
        ))
        .expect("reader script contains no NUL");
        let ctx = Box::into_raw(Box::new(tx)).cast();
        NonNull::new(unsafe {
            ld_reader_create(
                raw.ns_view.as_ptr(),
                page.as_ptr(),
                script.as_ptr(),
                ctx,
                receive,
                release,
            )
        })
        .map(Self)
        .context("Cannot create the WebKit reader")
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
    pub fn set_visible(&self, visible: bool) {
        unsafe { ld_reader_visible(self.0.as_ptr(), visible) }
    }
    pub fn focus(&self) {
        unsafe { ld_reader_focus(self.0.as_ptr()) }
    }

    /// Runs a line as written. Only the test aid uses this; see remote.rs.
    pub fn run(&self, code: &str) {
        if let Ok(js) = CString::new(code) {
            unsafe { ld_reader_eval(self.0.as_ptr(), js.as_ptr()) }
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
