//! Native file-manager copies need not contain a plain-text representation.
use std::path::PathBuf;

#[cfg(target_os = "linux")]
pub(super) fn read() -> Vec<PathBuf> {
    // GPUI and the embedded reader share the X11 backend, including on XWayland.
    if !gtk::is_initialized() {
        gtk::gdk::set_allowed_backends("x11");
    }
    if gtk::init().is_err() {
        return Vec::new();
    }
    gtk::Clipboard::get(&gtk::gdk::SELECTION_CLIPBOARD)
        .wait_for_uris()
        .into_iter()
        .filter_map(|text| url::Url::parse(&text).ok()?.to_file_path().ok())
        .collect()
}

#[cfg(target_os = "windows")]
pub(super) fn read() -> Vec<PathBuf> {
    use std::{
        ffi::{OsString, c_void},
        os::windows::ffi::OsStringExt,
        ptr,
    };
    const CF_HDROP: u32 = 15;
    #[link(name = "user32")]
    unsafe extern "system" {
        fn OpenClipboard(window: *mut c_void) -> i32;
        fn GetClipboardData(format: u32) -> *mut c_void;
        fn CloseClipboard() -> i32;
    }
    #[link(name = "shell32")]
    unsafe extern "system" {
        fn DragQueryFileW(drop: *mut c_void, index: u32, path: *mut u16, len: u32) -> u32;
    }

    struct ClipboardGuard;
    impl Drop for ClipboardGuard {
        fn drop(&mut self) {
            unsafe {
                CloseClipboard();
            }
        }
    }
    // The clipboard owns the HDROP handle and its paths while the guard is held.
    unsafe {
        if OpenClipboard(ptr::null_mut()) == 0 {
            return Vec::new();
        }
        let _guard = ClipboardGuard;
        let files = GetClipboardData(CF_HDROP);
        if files.is_null() {
            return Vec::new();
        }
        let count = DragQueryFileW(files, u32::MAX, ptr::null_mut(), 0);
        (0..count)
            .filter_map(|index| {
                let len = DragQueryFileW(files, index, ptr::null_mut(), 0);
                let mut path = vec![0u16; len.checked_add(1)? as usize];
                let written = DragQueryFileW(files, index, path.as_mut_ptr(), path.len() as u32);
                (written == len && written > 0)
                    .then(|| PathBuf::from(OsString::from_wide(&path[..written as usize])))
            })
            .collect()
    }
}
