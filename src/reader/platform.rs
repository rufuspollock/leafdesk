//! WebView2 and WebKitGTK share the HTML reader, its selection code and its sidecar bridge.
use super::shell::page_html;
use anyhow::{Context, Result};
use gpui::{App, Bounds, Pixels, Window};
use std::cell::Cell;
use wry::{
    DragDropEvent, NewWindowResponse, Rect, WebView, WebViewBuilder,
    dpi::{LogicalPosition, LogicalSize},
};

pub(super) struct Surface {
    web: WebView,
    bounds: Cell<Option<Bounds<Pixels>>>,
    #[cfg(target_os = "linux")]
    _gtk_events: gpui::Task<()>,
}

impl Surface {
    pub fn new(window: &Window, tx: async_channel::Sender<String>, _cx: &App) -> Result<Self> {
        // Wry injects trusted scripts before parsing the document. Our reader initializes
        // after its HTML controls exist, just as on macOS's document-end WKUserScript.
        let bridge = format!(
            "document.addEventListener('DOMContentLoaded',()=>{{ {} }},{{once:true}})",
            include_str!("page.js")
        );
        let drop_tx = tx.clone();
        #[cfg(target_os = "windows")]
        let mut context = wry::WebContext::new(Some(crate::data_dir().join("WebView2")));
        #[cfg(target_os = "windows")]
        let builder = WebViewBuilder::new_with_web_context(&mut context);
        #[cfg(target_os = "linux")]
        let builder = WebViewBuilder::new();
        let builder = builder
            .with_html(page_html())
            .with_initialization_script(bridge)
            .with_navigation_handler(|url| url == "about:blank")
            .with_new_window_req_handler(|_, _| NewWindowResponse::Deny)
            .with_ipc_handler(move |request| {
                let body = request.body();
                let Ok(message) = serde_json::from_str::<serde_json::Value>(body) else {
                    return;
                };
                if message["action"] == "external" {
                    if let Some(link) = message["url"]
                        .as_str()
                        .and_then(|s| url::Url::parse(s).ok())
                        && matches!(link.scheme(), "https" | "http")
                        && link.has_host()
                    {
                        let _ = open::that_detached(link.as_str());
                    }
                } else {
                    let _ = tx.try_send(body.clone());
                }
            })
            .with_drag_drop_handler(move |event| {
                if let DragDropEvent::Drop { paths, .. } = event
                    && let Some(path) = paths.first()
                {
                    let _ = drop_tx
                        .try_send(serde_json::json!({"action":"open","path":path}).to_string());
                }
                true
            });
        #[cfg(target_os = "windows")]
        let web = builder
            .build_as_child(window)
            .context("Install or repair Microsoft Edge WebView2 Runtime")?;
        #[cfg(target_os = "linux")]
        let web = {
            gtk::gdk::set_allowed_backends("x11");
            gtk::init().context("Start Leafdesk in an X11 or XWayland desktop session")?;
            let parent = x11_parent(window)?;
            builder
                .build_as_child(&parent)
                .context("Cannot start the WebKitGTK reader")?
        };
        #[cfg(target_os = "linux")]
        let gtk_events = _cx.spawn(async move |cx| {
            loop {
                // A bounded batch lets both GTK/WebKit and GPUI process input smoothly.
                for _ in 0..32 {
                    if !gtk::events_pending() {
                        break;
                    }
                    gtk::main_iteration_do(false);
                }
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(12))
                    .await;
            }
        });
        Ok(Self {
            web,
            bounds: Cell::new(None),
            #[cfg(target_os = "linux")]
            _gtk_events: gtk_events,
        })
    }

    pub fn resize(&self, bounds: Bounds<Pixels>) {
        if self.bounds.get() == Some(bounds) {
            return;
        }
        let rect = Rect {
            position: LogicalPosition::new(
                f64::from(f32::from(bounds.origin.x)),
                f64::from(f32::from(bounds.origin.y)),
            )
            .into(),
            size: LogicalSize::new(
                f64::from(f32::from(bounds.size.width)),
                f64::from(f32::from(bounds.size.height)),
            )
            .into(),
        };
        if self.web.set_bounds(rect).is_ok() {
            self.bounds.set(Some(bounds));
        }
    }

    pub fn set_visible(&self, visible: bool) {
        let _ = self.web.set_visible(visible);
    }

    pub fn eval(&self, method: &str, arg: &serde_json::Value) {
        let _ = self
            .web
            .evaluate_script(&format!("window.leafdesk?.{method}({arg})"));
    }
}

#[cfg(target_os = "linux")]
fn x11_parent(_window: &Window) -> Result<raw_window_handle::WindowHandle<'_>> {
    use raw_window_handle::{WindowHandle, XlibWindowHandle};
    use x11rb::{
        connection::Connection,
        protocol::xproto::{AtomEnum, ConnectionExt},
    };

    // GPUI 0.2.2 has an unimplemented HasWindowHandle on X11Window. Its one
    // top-level reader window sets _NET_WM_PID and WM_NAME at creation. Use
    // EWMH's client list, falling back to the root children for bare X servers.
    let (conn, screen) = x11rb::connect(None)?;
    let root = conn.setup().roots[screen].root;
    let pid_atom = conn.intern_atom(false, b"_NET_WM_PID")?.reply()?.atom;
    let clients_atom = conn.intern_atom(false, b"_NET_CLIENT_LIST")?.reply()?.atom;
    let property = conn
        .get_property(false, root, clients_atom, AtomEnum::WINDOW, 0, u32::MAX)?
        .reply()?;
    let mut clients: Vec<_> = property.value32().into_iter().flatten().collect();
    clients.extend(conn.query_tree(root)?.reply()?.children);
    for id in clients {
        let Ok(pid) = conn
            .get_property(false, id, pid_atom, AtomEnum::CARDINAL, 0, 1)?
            .reply()
        else {
            continue;
        };
        if pid.value32().and_then(|mut items| items.next()) != Some(std::process::id()) {
            continue;
        }
        let Ok(name) = conn
            .get_property(false, id, AtomEnum::WM_NAME, AtomEnum::ANY, 0, 128)?
            .reply()
        else {
            continue;
        };
        if name.value == b"Leafdesk" {
            // The caller's GPUI Window owns this XID and outlives the borrowed handle.
            return Ok(unsafe {
                WindowHandle::borrow_raw(XlibWindowHandle::new(id.into()).into())
            });
        }
    }
    anyhow::bail!("Cannot locate the Leafdesk window on this X11 display")
}
