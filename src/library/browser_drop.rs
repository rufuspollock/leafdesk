#[cfg(target_os = "macos")]
pub fn browser_drops(window: &gpui::Window) -> Option<async_channel::Receiver<String>> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use std::ffi::{CStr, c_char, c_void};
    unsafe extern "C" {
        fn ld_install_source_drop(
            view: *mut c_void,
            context: *mut c_void,
            receive: extern "C" fn(*mut c_void, *const c_char),
            release: extern "C" fn(*mut c_void),
        );
    }
    extern "C" fn receive(context: *mut c_void, link: *const c_char) {
        // The native view owns the sender until deallocation. NSString keeps
        // its UTF-8 buffer alive throughout this synchronous callback.
        unsafe {
            let sender = &*context.cast::<async_channel::Sender<String>>();
            if let Ok(text) = CStr::from_ptr(link).to_str()
                && let Some(url) = super::capture::web_url(text)
            {
                let _ = sender.try_send(url.into());
            }
        }
    }
    extern "C" fn release(context: *mut c_void) {
        unsafe {
            drop(Box::from_raw(
                context.cast::<async_channel::Sender<String>>(),
            ))
        };
    }
    let RawWindowHandle::AppKit(handle) = HasWindowHandle::window_handle(window).ok()?.as_raw()
    else {
        return None;
    };
    let (tx, rx) = async_channel::unbounded::<String>();
    unsafe {
        ld_install_source_drop(
            handle.ns_view.as_ptr(),
            Box::into_raw(Box::new(tx)).cast(),
            receive,
            release,
        )
    };
    Some(rx)
}

pub fn clipboard_files() -> Vec<std::path::PathBuf> {
    use std::{
        ffi::{CStr, OsStr, c_char, c_void},
        os::unix::ffi::OsStrExt,
        path::PathBuf,
    };
    unsafe extern "C" {
        fn ld_clipboard_files(
            context: *mut c_void,
            receive: extern "C" fn(*mut c_void, *const c_char),
        );
    }
    extern "C" fn receive(context: *mut c_void, value: *const c_char) {
        unsafe {
            let paths = &mut *context.cast::<Vec<PathBuf>>();
            paths.push(PathBuf::from(OsStr::from_bytes(
                CStr::from_ptr(value).to_bytes(),
            )));
        }
    }
    let mut paths = Vec::new();
    unsafe { ld_clipboard_files((&mut paths as *mut Vec<PathBuf>).cast(), receive) };
    paths
}
