//! A test aid, on only when `LEAFDESK_REMOTE` names a folder. A script writes lines to
//! `cmd` in that folder; they are run in order and `done` is written after. It exists so the
//! screens can be photographed and checked against the mockups unattended.
//!
//!   shot FILE · resize W H · wait MS · key KEYSTROKE · action NAME · text WORDS
//!   click X Y · double X Y
//!   press KEYS (real key events; \r and \e for Return and Escape)
//!   open PATH · drop PATH (as if dropped on the window) · js CODE
use gpui::{AsyncApp, Context, Keystroke, WeakEntity, Window};
use std::ffi::{CString, c_char};
use std::path::PathBuf;
use std::time::Duration;

unsafe extern "C" {
    fn ld_remote_shot(path: *const c_char) -> bool;
    fn ld_remote_resize(width: f64, height: f64);
    fn ld_remote_nudge(by: f64);
    fn ld_remote_page(path: *const std::ffi::c_char);
    fn ld_remote_press(text: *const c_char);
    fn ld_remote_click(x: f64, y: f64, count: i32);
}

pub fn start(window: &Window, cx: &mut Context<crate::Desk>) {
    let Some(folder) = std::env::var_os("LEAFDESK_REMOTE").map(PathBuf::from) else {
        return;
    };
    let handle = window.window_handle();
    cx.spawn(
        async move |desk: WeakEntity<crate::Desk>, cx: &mut AsyncApp| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(120))
                    .await;
                let Ok(script) = std::fs::read_to_string(folder.join("cmd")) else {
                    continue;
                };
                let _ = std::fs::remove_file(folder.join("cmd"));
                let mut log = String::new();
                for line in script.lines().filter(|l| !l.trim().is_empty()) {
                    let (verb, rest) = line.split_once(' ').unwrap_or((line, ""));
                    let rest = rest.to_owned();
                    match verb {
                        "wait" => {
                            cx.background_executor()
                                .timer(Duration::from_millis(rest.parse().unwrap_or(300)))
                                .await
                        }
                        "shot" => {
                            for by in [1., -1.] {
                                unsafe { ld_remote_nudge(by) }
                                cx.background_executor()
                                    .timer(Duration::from_millis(160))
                                    .await;
                            }
                            let path = CString::new(rest.clone()).unwrap_or_default();
                            if !unsafe { ld_remote_shot(path.as_ptr()) } {
                                log.push_str(&format!("shot failed: {rest}\n"));
                            }
                        }
                        "page" => {
                            let path = CString::new(rest.clone()).unwrap_or_default();
                            unsafe { ld_remote_page(path.as_ptr()) }
                        }
                        "press" => {
                            let keys = rest.replace("\\r", "\r").replace("\\e", "\x1b");
                            let keys = CString::new(keys).unwrap_or_default();
                            unsafe { ld_remote_press(keys.as_ptr()) }
                        }
                        "click" | "double" => {
                            let mut n = rest.split(' ').filter_map(|v| v.parse::<f64>().ok());
                            if let (Some(x), Some(y)) = (n.next(), n.next()) {
                                unsafe {
                                    ld_remote_click(x, y, if verb == "double" { 2 } else { 1 })
                                }
                            }
                        }
                        "resize" => {
                            let mut n = rest.split(' ').filter_map(|v| v.parse::<f64>().ok());
                            if let (Some(w), Some(h)) = (n.next(), n.next()) {
                                unsafe { ld_remote_resize(w, h) }
                            }
                        }
                        _ => {
                            let verb = verb.to_owned();
                            let desk = desk.clone();
                            let ran = handle.update(cx, |_, window, cx| match verb.as_str() {
                                "key" => match Keystroke::parse(&rest) {
                                    Ok(key) => {
                                        window.dispatch_keystroke(key, cx);
                                        String::new()
                                    }
                                    Err(e) => format!("bad key {rest}: {e}\n"),
                                },
                                "action" => match cx.build_action(&rest, None) {
                                    Ok(action) => {
                                        window.dispatch_action(action, cx);
                                        String::new()
                                    }
                                    Err(e) => format!("bad action {rest}: {e}\n"),
                                },
                                _ => desk
                                    .update(cx, |desk, cx| desk.remote(&verb, &rest, window, cx))
                                    .unwrap_or_default(),
                            });
                            if let Ok(said) = ran {
                                log.push_str(&said);
                            }
                        }
                    }
                }
                let _ = std::fs::write(folder.join("done"), log);
            }
        },
    )
    .detach();
}
