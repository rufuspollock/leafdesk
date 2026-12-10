use crate::book::Book;
use crate::store::{Note, State};
use gpui::{prelude::*, *};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{cell::RefCell, path::PathBuf, rc::Rc};

#[cfg(target_os = "macos")]
mod native;
#[cfg(not(target_os = "macos"))]
#[path = "reader/platform.rs"]
mod native;
mod shell;
use native::Surface;

pub enum ReaderEvent {
    Open(PathBuf),
    AdjustSize(i8),
}
impl EventEmitter<ReaderEvent> for Reader {}

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "lowercase")]
enum Message {
    Ready,
    Painted {
        title: String,
        text: String,
    },
    AdjustSize {
        steps: i8,
    },
    Rails {
        toc: bool,
        margin: bool,
    },
    Open {
        path: PathBuf,
    },
    Position {
        chapter: usize,
        offset: f32,
    },
    Chapter {
        index: usize,
        note: Option<String>,
        fragment: Option<String>,
    },
    Save {
        id: String,
        chapter: String,
        exact: String,
        prefix: String,
        suffix: String,
        start: usize,
        end: usize,
        body: String,
    },
    Remove {
        id: String,
    },
    SurfaceError {
        message: String,
    },
    Terminated,
}

pub struct Reader {
    book: Book,
    state: Option<State>,
    warning: Option<String>,
    surface_error: Option<String>,
    tx: async_channel::Sender<String>,
    surface: Rc<RefCell<Option<Surface>>>,
    chapter: usize,
    search_quote: Option<String>,
    toc: bool,
    margin: bool,
    ready: bool,
}
impl Reader {
    pub fn new(book: Book, cx: &mut Context<Self>) -> Self {
        let (tx, rx) = async_channel::unbounded::<String>();
        cx.spawn(async move |this, cx| {
            while let Ok(raw) = rx.recv().await {
                if let Ok(message) = serde_json::from_str::<Message>(&raw)
                    && this
                        .update(cx, |reader, cx| reader.receive(message, cx))
                        .is_err()
                {
                    break;
                }
            }
        })
        .detach();
        let (state, warning) = match State::load(&book) {
            Ok(state) => (Some(state), None),
            Err(err) => (None, Some(format!("Couldn’t load annotations: {err:#}"))),
        };
        let chapter = state
            .as_ref()
            .map_or(0, |s| s.position.chapter)
            .min(book.chapters.len().saturating_sub(1));
        Self {
            book,
            state,
            warning,
            surface_error: None,
            tx,
            surface: Default::default(),
            chapter,
            search_quote: None,
            toc: false,
            margin: false,
            ready: false,
        }
    }
    pub fn set_theme(&self, theme: crate::Theme, cx: &mut Context<Self>) {
        if self.ready {
            self.eval("setTheme", json!(theme));
        }
        cx.notify();
    }

    pub fn set_visible(&self, visible: bool) {
        if let Some(view) = self.surface.borrow().as_ref() {
            view.set_visible(visible);
        }
    }

    pub fn set_reading_size(&self, size: crate::ReadingSize) {
        if self.ready {
            self.eval("setFontSize", json!(size.0));
        }
    }

    pub fn open_passage(&mut self, chapter: &str, quote: &str) {
        if let Some(index) = self.book.chapters.iter().position(|c| c.id == chapter) {
            self.chapter = index;
            self.search_quote = Some(quote.to_owned());
            if self.ready {
                self.eval("page", self.page(0., None, None));
                self.search_quote = None;
            }
        }
    }
    fn eval(&self, name: &str, arg: Value) {
        if let Some(view) = self.surface.borrow().as_ref() {
            view.eval(name, &arg)
        }
    }
    fn page(&self, offset: f32, note: Option<String>, fragment: Option<String>) -> Value {
        let chapter = &self.book.chapters[self.chapter];
        let source = if self.book.title.eq_ignore_ascii_case(&chapter.title) {
            if self.book.author.is_empty() {
                self.book.format.clone()
            } else {
                self.book.author.clone()
            }
        } else {
            self.book.title.clone()
        };
        let page = if self.book.format == "PDF" {
            crate::book::pdf_page_html(&self.book, self.chapter).map(std::borrow::Cow::Owned)
        } else {
            Ok(std::borrow::Cow::Borrowed(chapter.html.as_str()))
        };
        let (html, error) = match page {
            Ok(html) => (html, None),
            Err(error) => (
                "".into(),
                Some(format!("Couldn’t render this page. {error:#}")),
            ),
        };
        json!({"index":self.chapter,"source":source,"html":html,"error":error,"offset":offset,"note":note,"fragment":fragment,"search":self.search_quote})
    }
    fn receive(&mut self, message: Message, cx: &mut Context<Self>) {
        match message {
            Message::AdjustSize { steps } => cx.emit(ReaderEvent::AdjustSize(steps.signum())),
            Message::Painted { title, text } => {
                if std::env::var_os("LEAFDESK_SMOKE_PROBE").is_some() {
                    eprintln!(
                        "LEAFDESK_PAINTED {}",
                        json!({ "title": title, "text": text })
                    );
                }
            }
            Message::Open { path } => cx.emit(ReaderEvent::Open(path)),
            Message::Ready => {
                self.ready = true;
                let ids = self.book.chapters.iter().map(|c| &c.id).collect::<Vec<_>>();
                let titles = self
                    .book
                    .chapters
                    .iter()
                    .map(|c| &c.title)
                    .collect::<Vec<_>>();
                let notes = self.state.as_ref().map_or(&[][..], |s| s.notes.as_slice());
                let offset = self.state.as_ref().map_or(0., |s| s.position.offset);
                self.eval("init",json!({"size":cx.global::<crate::ReadingSize>().0,"theme":cx.global::<crate::Theme>(),"page":self.page(offset,None,None),"ids":ids,"titles":titles,"notes":notes,"error":self.warning}));
                if std::env::var_os("LEAFDESK_SMOKE_PROBE").is_some() {
                    self.eval("probe", Value::Null);
                }
                self.search_quote = None;
                cx.notify();
            }
            Message::Rails { toc, margin } => {
                self.toc = toc;
                self.margin = margin;
                cx.notify();
            }
            Message::Position { chapter, offset } => {
                if chapter != self.chapter || !offset.is_finite() {
                    return;
                }
                if let Some(state) = self.state.as_mut() {
                    state.position.chapter = chapter;
                    state.position.offset = offset.clamp(0., 1.);
                    if let Err(e) = state.save(&self.book) {
                        self.eval(
                            "error",
                            json!(format!("Couldn’t save your reading position: {e:#}")),
                        );
                    }
                }
            }
            Message::Chapter {
                index,
                note,
                fragment,
            } => {
                if index >= self.book.chapters.len() {
                    return;
                }
                self.chapter = index;
                if let Some(state) = self.state.as_mut() {
                    state.position.chapter = index;
                    state.position.offset = 0.;
                    if let Err(e) = state.save(&self.book) {
                        self.eval(
                            "error",
                            json!(format!("Couldn’t save your reading position: {e:#}")),
                        );
                    }
                }
                self.eval("page", self.page(0., note, fragment));
                cx.notify();
            }
            Message::Save {
                id,
                chapter,
                exact,
                prefix,
                suffix,
                start,
                end,
                body,
            } => {
                if exact.trim().is_empty()
                    || start >= end
                    || !self.book.chapters.iter().any(|c| c.id == chapter)
                {
                    self.eval("error", json!("Select a passage first."));
                    return;
                }
                let Some(state) = self.state.as_mut() else {
                    self.eval("error", json!(self.warning));
                    return;
                };
                // Preserve pending editor text and the last valid in-memory note list on write errors.
                let old = state.notes.clone();
                let saved_id = if id.is_empty() {
                    let note = Note::new(chapter, exact, prefix, suffix, start, end, body);
                    let id = note.id.clone();
                    state.notes.push(note);
                    id
                } else if let Some(note) = state.notes.iter_mut().find(|note| note.id == id) {
                    note.body = body;
                    id
                } else {
                    self.eval("error", json!("That note is no longer available."));
                    return;
                };
                let result = state.save(&self.book);
                if let Err(error) = result {
                    state.notes = old;
                    self.eval("error", json!(format!("Couldn’t save the note: {error:#}")));
                } else {
                    let data = json!({"id":saved_id,"notes":state.notes});
                    self.eval("saved", data);
                    cx.notify();
                }
            }
            Message::Remove { id } => {
                let Some(state) = self.state.as_mut() else {
                    return;
                };
                let Some(index) = state.notes.iter().position(|note| note.id == id) else {
                    return;
                };
                let old = state.notes.remove(index);
                if let Err(error) = state.save(&self.book) {
                    state.notes.insert(index, old);
                    self.eval(
                        "error",
                        json!(format!("Couldn’t remove the note: {error:#}")),
                    );
                } else {
                    let data = json!({"id":null,"notes":state.notes});
                    self.eval("saved", data);
                    cx.notify();
                }
            }
            Message::SurfaceError { message } => {
                if std::env::var_os("LEAFDESK_SMOKE_PROBE").is_some() {
                    eprintln!("Reader initialization failed: {message}");
                }
                self.surface_error = Some(message);
                cx.notify();
            }
            Message::Terminated => {
                self.ready = false;
                self.surface.borrow_mut().take();
                cx.notify();
            }
        }
    }
    fn button(
        &self,
        id: &'static str,
        label: impl Into<SharedString>,
        active: bool,
        enabled: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let colors = cx.global::<crate::Theme>().palette();
        div()
            .id(id)
            .px_2()
            .py_1()
            .rounded_sm()
            .text_size(px(12.))
            .when(active, |d| {
                d.bg(rgb(colors.hover)).text_color(rgb(colors.accent))
            })
            .when(!enabled, |d| d.text_color(rgb(0xa6a59c)))
            .when(enabled, |d| {
                d.cursor_pointer()
                    .hover(move |s| s.bg(rgb(colors.hover)))
                    .on_click(cx.listener(move |this, _, _, _| this.eval("command", json!(id))))
            })
            .child(label.into())
    }
}
impl Render for Reader {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.global::<crate::Theme>().palette();
        if let Some(message) = &self.surface_error {
            return div()
                .p_6()
                .child(format!("Couldn’t open the reading surface. {message}"))
                .into_any_element();
        }
        let slot = self.surface.clone();
        let tx = self.tx.clone();
        let total = self.book.chapters.len();
        let notes = self.state.as_ref().map_or(0, |s| s.notes.len());
        let meta = format!("{}  /  {}", self.chapter + 1, total);
        let footer = div()
            .flex()
            .flex_none()
            .items_center()
            .h(px(38.))
            .px_3()
            .bg(rgb(colors.rail))
            .border_t_1()
            .border_color(rgb(colors.rule))
            .text_color(rgb(colors.muted))
            .child(self.button("toc", "Contents", self.toc, self.ready, cx))
            .child(self.button("previous", "←", false, self.ready && self.chapter > 0, cx))
            .child(
                div()
                    .font_family("IBM Plex Mono")
                    .text_size(px(11.))
                    .px_1()
                    .child(meta),
            )
            .child(self.button(
                "next",
                "→",
                false,
                self.ready && self.chapter + 1 < total,
                cx,
            ))
            .child(div().flex_1())
            .child(div().h(px(14.)).w(px(1.)).mx_2().bg(rgb(colors.rule)))
            .child(self.button(
                "margin",
                format!("Marginalia · {notes}"),
                self.margin,
                self.ready,
                cx,
            ));
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(colors.paper))
            .child(
                canvas(
                    move |bounds, window, cx| {
                        let mut slot = slot.borrow_mut();
                        if slot.is_none() {
                            match Surface::new(window, tx.clone(),cx) {
                                Ok(surface) => *slot=Some(surface),
                                Err(err) => {let _ = tx.try_send(json!({"action":"surfaceerror","message":format!("{err:#}")}).to_string());}
                            }
                        }
                        if let Some(surface) = slot.as_ref() {
                            surface.resize(bounds)
                        }
                    },
                    |_, _, _, _| {},
                )
                .w_full()
                .flex_1()
                .min_h_0(),
            )
            .child(footer).into_any_element()
    }
}
