//! WebView2 creates its controller by pumping the Win32 message queue. Keep that
//! reentrant work outside GPUI's draw callback and its mutable application borrow.
use super::{App, Rect, Window, configure, page_html};
use anyhow::Result;
use async_channel::Sender;
use raw_window_handle::{HasWindowHandle, WindowHandle};
use std::borrow::Cow;
use wry::{WebContext, WebViewBuilder};

// A local WebView2 origin gives both navigation and native IPC a stable document URL.
const SHELL: &str = "http://leafdesk.localhost/reader";
fn reader_document(
    builder: WebViewBuilder<'_>,
    channel: async_channel::WeakSender<Command>,
) -> WebViewBuilder<'_> {
    let debug = std::env::var_os("LEAFDESK_SMOKE_PROBE").is_some();
    builder
        .with_custom_protocol("leafdesk".into(), move |_, request| {
            let response = wry::http::Response::builder();
            if request.uri().path() == "/reader" {
                response
                    .header("Content-Type", "text/html; charset=utf-8")
                    .body(Cow::Borrowed(page_html().as_bytes()))
                    .unwrap()
            } else {
                response.status(404).body(Cow::Borrowed(&[][..])).unwrap()
            }
        })
        .with_navigation_handler(move |url| {
            if debug {
                eprintln!(
                    "WebView2 navigation: {}",
                    url.chars().take(100).collect::<String>()
                );
            }
            url == SHELL
        })
        .with_on_page_load_handler(move |state, url| {
            if matches!(state, wry::PageLoadEvent::Finished)
                && url == SHELL
                && let Some(channel) = channel.upgrade()
            {
                let _ = channel.try_send(Command::Initialize);
            }
        })
        .with_url("leafdesk://localhost/reader")
}

enum Command {
    Initialize,
    Resize(Rect),
    Visible(bool),
    Focus,
    Evaluate(String),
}

pub(super) struct View(Sender<Command>);

impl View {
    pub(super) fn new(window: &Window, tx: Sender<String>, cx: &App) -> Result<Self> {
        let handle = HasWindowHandle::window_handle(window)
            .map_err(|error| anyhow::anyhow!("Cannot obtain the reader window: {error:?}"))?
            .as_raw();
        let (send, receive) = async_channel::unbounded();
        let weak = send.downgrade();
        cx.foreground_executor().spawn(async move {
            if receive.is_closed() { return; }
            // The GPUI window owns the Surface's sender. Run on its owning UI thread,
            // and skip initialization if the window or reader has already been closed.
            let parent = unsafe { WindowHandle::borrow_raw(handle) };
            let mut context = WebContext::new(Some(crate::data_dir().join("WebView2")));
            let builder = reader_document(configure(WebViewBuilder::new_with_web_context(&mut context), tx.clone()), weak);
            let debug = std::env::var_os("LEAFDESK_SMOKE_PROBE").is_some();
            if debug { eprintln!("Creating WebView2 child"); }
            let web = match builder.build_as_child(&parent) {
                Ok(web) => web,
                Err(error) => {
                    let _ = tx.try_send(serde_json::json!({"action":"surfaceerror","message":format!("Cannot start Microsoft Edge WebView2 Runtime: {error}")}).to_string());
                    return;
                }
            };
            if debug { eprintln!("WebView2 child created"); }
            while let Ok(command) = receive.recv().await {
                let _ = match command {
                    Command::Initialize => {
                        let script = concat!("(()=>{try{if (!window.leafdesk) {", concat!(include_str!("card.js"), "\n", include_str!("page.js")),
                            "}return !!window.leafdesk;}catch(e){window.chrome.webview.postMessage(JSON.stringify({action:'surfaceerror',message:String(e)}));return String(e)}})()");
                        web.evaluate_script_with_callback(script, move |result| {
                            if debug { eprintln!("WebView2 reader initialized: {result}"); }
                        })
                    }
                    Command::Resize(rect) => web.set_bounds(rect),
                    Command::Visible(true) => web.set_visible(true),
                    // A hidden page keeps the keyboard unless the window takes it back,
                    // and then nothing typed in the library arrives.
                    Command::Visible(false) => {
                        let _ = web.focus_parent();
                        web.set_visible(false)
                    }
                    Command::Focus => web.focus(),
                    Command::Evaluate(script) => web.evaluate_script(&script),
                };
            }
            let _ = web.focus_parent();
        }).detach();
        Ok(Self(send))
    }

    pub(super) fn set_bounds(&self, bounds: Rect) -> Result<()> {
        self.0
            .try_send(Command::Resize(bounds))
            .map_err(|_| anyhow::anyhow!("Reader closed"))
    }

    pub(super) fn set_visible(&self, visible: bool) -> Result<()> {
        self.0
            .try_send(Command::Visible(visible))
            .map_err(|_| anyhow::anyhow!("Reader closed"))
    }

    pub(super) fn focus(&self) -> Result<()> {
        self.0
            .try_send(Command::Focus)
            .map_err(|_| anyhow::anyhow!("Reader closed"))
    }

    pub(super) fn evaluate_script(&self, script: &str) -> Result<()> {
        self.0
            .try_send(Command::Evaluate(script.into()))
            .map_err(|_| anyhow::anyhow!("Reader closed"))
    }
}
