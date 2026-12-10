//! WebView2 creates its controller by pumping the Win32 message queue. Keep that
//! reentrant work outside GPUI's draw callback and its mutable application borrow.
use super::{App, Rect, Window, configure};
use anyhow::Result;
use async_channel::Sender;
use raw_window_handle::{HasWindowHandle, WindowHandle};
use wry::{WebContext, WebViewBuilder};

enum Command {
    Resize(Rect),
    Visible(bool),
    Evaluate(String),
}

pub(super) struct View(Sender<Command>);

impl View {
    pub(super) fn new(window: &Window, tx: Sender<String>, cx: &App) -> Result<Self> {
        let handle = HasWindowHandle::window_handle(window)
            .map_err(|error| anyhow::anyhow!("Cannot obtain the reader window: {error:?}"))?
            .as_raw();
        let (send, receive) = async_channel::unbounded();
        cx.foreground_executor().spawn(async move {
            if receive.is_closed() { return; }
            // The GPUI window owns the Surface's sender. Run on its owning UI thread,
            // and skip initialization if the window or reader has already been closed.
            let parent = unsafe { WindowHandle::borrow_raw(handle) };
            let mut context = WebContext::new(Some(crate::data_dir().join("WebView2")));
            let builder = configure(WebViewBuilder::new_with_web_context(&mut context), tx.clone());
            let web = match builder.build_as_child(&parent) {
                Ok(web) => web,
                Err(error) => {
                    let _ = tx.try_send(serde_json::json!({"action":"surfaceerror","message":format!("Cannot start Microsoft Edge WebView2 Runtime: {error}")}).to_string());
                    return;
                }
            };
            while let Ok(command) = receive.recv().await {
                let _ = match command {
                    Command::Resize(rect) => web.set_bounds(rect),
                    Command::Visible(visible) => web.set_visible(visible),
                    Command::Evaluate(script) => web.evaluate_script(&script),
                };
            }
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

    pub(super) fn evaluate_script(&self, script: &str) -> Result<()> {
        self.0
            .try_send(Command::Evaluate(script.into()))
            .map_err(|_| anyhow::anyhow!("Reader closed"))
    }
}
