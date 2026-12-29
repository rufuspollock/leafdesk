use crate::book::Book;
use crate::store::{Area, Note, Picture, State};
use crate::ui::Skin;
use gpui::{prelude::*, *};
use leafdesk_core::RealPath as _;
use serde::Deserialize;
use serde_json::{Value, json};
use std::{cell::RefCell, path::PathBuf, rc::Rc};

mod find;
#[cfg(target_os = "macos")]
mod native;
#[cfg(not(target_os = "macos"))]
#[path = "reader/platform.rs"]
mod native;
mod shell;
use native::Surface;
pub(crate) use shell::FACES;

pub enum ReaderEvent {
    Open(PathBuf),
    AdjustSize(i8),
    Library,
    Find,
    /// A shortcut of the window pressed while the page had the keyboard, as `ctrl-shift-t`.
    Shortcut(String),
    Look {
        theme: String,
    },
    /// A note was added, changed or removed, so the library has something to send.
    NotesChanged,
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
        aa: bool,
        notes: bool,
    },
    Open {
        path: PathBuf,
    },
    Position {
        chapter: usize,
        offset: f32,
        /// Only a look at a match that was found, so the saved place stays where it was.
        #[serde(default)]
        passing: bool,
        /// Which page sent to the web view this is about; an older one is ignored.
        #[serde(default)]
        turn: u32,
    },
    FindOpen,
    /// Words to look for, from the first line on screen.
    FindText {
        query: String,
        chapter: usize,
        from: u32,
    },
    FindStep {
        back: bool,
    },
    /// The matches in a chapter that has been added to the page.
    FindIn {
        chapter: usize,
    },
    FindClose,
    Chapter {
        index: usize,
        /// Where in the chapter to go, for the way back from finding.
        offset: Option<f32>,
        note: Option<String>,
        fragment: Option<String>,
    },
    /// The page wants another chapter's text without turning to it, to show a footnote.
    Peek {
        index: usize,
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
        /// The pictures in the passage, by their paths in the book.
        #[serde(default)]
        pictures: Vec<Shown>,
        /// Where a figure marked on a PDF page is.
        #[serde(default)]
        area: Option<Area>,
    },
    /// The page wants to show a picture kept with the notes.
    Picture {
        file: String,
    },
    Remove {
        id: String,
    },
    Look {
        theme: String,
    },
    Copy {
        text: String,
    },
    /// Copy a note (by id), a selection (its words and chapter), or with neither every note
    /// on the book, with its source, as a formatted quote.
    /// Publish a note (by id), or with none the book's notes, as a page on the shares site.
    ShareLink {
        #[serde(default)]
        note: Option<String>,
    },
    /// Take that page down again.
    Unshare {
        #[serde(default)]
        note: Option<String>,
    },
    /// Copy the link of a page already shared.
    CopyLink {
        #[serde(default)]
        note: Option<String>,
    },
    /// A quote card the page drew, as base64 PNG: copy it, or with `save` ask where to save it.
    Card {
        png: String,
        #[serde(default)]
        save: bool,
        #[serde(default)]
        name: String,
    },
    CopySource {
        #[serde(default)]
        note: Option<String>,
        #[serde(default)]
        exact: Option<String>,
        #[serde(default)]
        chapter: Option<usize>,
    },
    Find,
    Shortcut {
        keys: String,
    },
    Activity,
    Themes,
    SurfaceError {
        message: String,
    },
    Terminated,
}

/// A picture as the page tells of it. One marked on a PDF page comes with the part of the
/// page inside its box, as base64 JPEG, since there is no such picture in the file.
#[derive(Deserialize)]
struct Shown {
    src: String,
    #[serde(default)]
    alt: String,
    #[serde(default)]
    data: Option<String>,
}

impl Shown {
    /// Its kind and bytes: what was cut from the page, or the book's own picture.
    fn bytes(&self, chapter: &crate::book::Chapter) -> Option<(String, Vec<u8>)> {
        use base64::Engine as _;
        match &self.data {
            Some(data) => {
                let bytes = base64::engine::general_purpose::STANDARD
                    .decode(data)
                    .ok()?;
                (!bytes.is_empty()).then(|| ("jpg".to_owned(), bytes))
            }
            None => crate::book::picture(chapter, &self.src),
        }
    }
}

/// Which of the page's panels is open, so its word in the top line can be set in print.
#[derive(Clone, Copy, PartialEq, Default)]
struct Rails {
    toc: bool,
    aa: bool,
    notes: bool,
}

pub struct Reader {
    book: Book,
    state: Option<State>,
    warning: Option<String>,
    surface_error: Option<String>,
    tx: async_channel::Sender<String>,
    surface: Rc<RefCell<Option<Surface>>>,
    chapter: usize,
    offset: f32,
    /// Counts the pages sent to the web view.
    turn: u32,
    search_quote: Option<String>,
    find: find::Find,
    rails: Rails,
    ready: bool,
    /// The top and bottom lines fade after two seconds without pointer movement.
    resting: bool,
    stirred: u64,
    last_stir: std::time::Instant,
    /// A share or unshare under way, so a second click waits for it.
    sharing: bool,
}
/// The notes as the page gets them: each with `here`, the chapter of this book that holds its
/// words, when it was made in another copy whose chapters have other names.
fn shown(book: &Book, notes: &[Note]) -> Value {
    let places = crate::book::placed_elsewhere(book, notes);
    Value::Array(
        notes
            .iter()
            .zip(places)
            .map(|(note, here)| {
                let mut value = json!(note);
                if let (Some(here), Some(map)) = (here, value.as_object_mut()) {
                    map.insert("here".into(), json!(here));
                }
                value
            })
            .collect(),
    )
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
        let offset = state.as_ref().map_or(0., |s| s.position.offset);
        let mut reader = Self {
            book,
            state,
            warning,
            surface_error: None,
            tx,
            surface: Default::default(),
            chapter,
            offset,
            turn: 0,
            search_quote: None,
            find: Default::default(),
            rails: Rails::default(),
            ready: false,
            resting: false,
            stirred: 0,
            last_stir: std::time::Instant::now() - std::time::Duration::from_secs(1),
            sharing: false,
        };
        reader.stir(cx);
        reader
    }
    /// Shows notes another device sent, when a sync changed this book's notes files. The
    /// reading position stays where it is: this is the book being read here and now.
    pub fn notes_arrived(&mut self, changed: &[PathBuf], cx: &mut Context<Self>) {
        let page = crate::store::write_path(&self.book);
        let mine = [crate::notes::locator_path(&page), page];
        let same = |a: &PathBuf, b: &PathBuf| {
            a == b
                || a.real_path()
                    .ok()
                    .is_some_and(|a| b.real_path().ok() == Some(a))
        };
        if !changed.iter().any(|c| mine.iter().any(|m| same(c, m))) {
            return;
        }
        let Ok(mut fresh) = State::load(&self.book) else {
            return;
        };
        let Some(state) = self.state.as_mut() else {
            return;
        };
        if fresh.notes == state.notes {
            return;
        }
        // Keep this Mac's place: a save from here should not move it to the other device's.
        fresh.keep_position(state.position);
        *state = fresh;
        let notes = json!({"id":null,"notes":shown(&self.book, &state.notes)});
        if self.ready {
            self.eval("saved", notes);
        }
        cx.notify();
    }
    pub fn is_paper(&self) -> bool {
        self.book.format == "PDF"
    }
    pub fn set_look(&self, cx: &mut Context<Self>) {
        if self.ready {
            self.eval("setLook", cx.global::<crate::theme::Look>().page());
        }
        cx.notify();
    }

    /// Runs a line in the page. Only the test aid calls this; see remote.rs.
    #[cfg(target_os = "macos")]
    pub fn run(&self, code: &str) {
        if let Some(view) = self.surface.borrow().as_ref() {
            view.run(code)
        }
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
            self.offset = 0.;
            self.search_quote = Some(quote.to_owned());
            if self.ready {
                let page = self.page(0., None, None);
                self.eval("page", page);
                self.search_quote = None;
            }
        }
    }
    /// Pointer movement brings the top and bottom lines back; two quiet seconds fade them.
    pub fn stir(&mut self, cx: &mut Context<Self>) {
        // One timer for a run of pointer movement, not one for each event.
        if !self.resting && self.last_stir.elapsed() < std::time::Duration::from_millis(250) {
            return;
        }
        self.last_stir = std::time::Instant::now();
        self.stirred += 1;
        let stirred = self.stirred;
        if self.resting {
            self.resting = false;
            cx.notify();
        }
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_secs(2))
                .await;
            let _ = this.update(cx, |reader, cx| {
                let open = reader.rails.toc || reader.rails.aa || reader.rails.notes;
                if reader.stirred == stirred && !open && reader.ready {
                    reader.resting = true;
                    cx.notify();
                }
            });
        })
        .detach();
    }
    fn eval(&self, name: &str, arg: Value) {
        if let Some(view) = self.surface.borrow().as_ref() {
            view.eval(name, &arg)
        }
    }
    fn page(&mut self, offset: f32, note: Option<String>, fragment: Option<String>) -> Value {
        let chapter = &self.book.chapters[self.chapter];
        let page = if self.is_paper() {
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
        let find = self
            .find
            .shown(self.chapter, self.is_paper().then_some(&html));
        self.turn += 1;
        json!({"turn":self.turn,"index":self.chapter,"html":html,"error":error,"offset":offset,"note":note,"fragment":fragment,"search":self.search_quote,"find":find})
    }
    /// How far through the book, by length of text, and the minutes left in this chapter.
    fn progress(&self) -> (f32, usize) {
        let lengths: Vec<usize> = self.book.chapters.iter().map(|c| c.text.len()).collect();
        let total: usize = lengths.iter().sum();
        let here = lengths.get(self.chapter).copied().unwrap_or(0) as f32;
        let offset = self.offset.clamp(0., 1.);
        let fraction = if total == 0 {
            (self.chapter as f32 + offset) / self.book.chapters.len().max(1) as f32
        } else {
            (lengths[..self.chapter].iter().sum::<usize>() as f32 + here * offset) / total as f32
        };
        // A chapter cut into several files goes on to the end of the last.
        let rest: usize = (self.chapter + 1..lengths.len())
            .take_while(|&i| self.book.chapters[i].continued)
            .map(|i| lengths[i])
            .sum();
        // About six characters to a word and 240 words a minute.
        let minutes = ((here * (1. - offset) + rest as f32) / 6. / 240.).ceil() as usize;
        (fraction.clamp(0., 1.), minutes)
    }
    /// Where notes on this book are saved, as the page says it and as a path.
    fn saved_to(&self) -> (String, String) {
        let path = crate::store::write_path(&self.book);
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let place = if self.book.path.is_dir() && path.starts_with(&self.book.path) {
            "in the book’s folder"
        } else if path.parent() == self.book.path.parent() {
            "beside the book"
        } else {
            "in your library’s Notes folder"
        };
        (format!("Saved to {name}, {place}"), crate::ui::tilde(&path))
    }
    /// Puts a note, a selection or the book's notes on the clipboard with their source, as
    /// rich text and as Markdown, and says what was copied.
    /// Give the page the book's own cover for quote cards, when it is big enough to look good.
    /// Read and shrunk off the UI thread, so opening the book does not wait for it.
    fn send_cover(&mut self, cx: &mut Context<Self>) {
        let path = self.book.path.clone();
        let job = cx
            .background_executor()
            .spawn(async move { card_cover(&path) });
        cx.spawn(async move |this, cx| {
            if let Some(url) = job.await {
                let _ = this.update(cx, |reader, _| reader.eval("cover", json!(url)));
            }
        })
        .detach();
    }

    /// Copy a quote card to the clipboard, or save it where the reader chooses.
    fn card(&mut self, png: String, save: bool, name: String, cx: &mut Context<Self>) {
        use base64::Engine as _;
        let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(png) else {
            return;
        };
        if !save {
            // GPUI puts only text on the clipboard under X11.
            #[cfg(target_os = "linux")]
            return self.eval(
                "status",
                json!(if native::copy_picture(&bytes) {
                    "Card copied"
                } else {
                    "Could not copy the card. Save it instead."
                }),
            );
            #[cfg(not(target_os = "linux"))]
            cx.write_to_clipboard(ClipboardItem::new_image(&gpui::Image::from_bytes(
                gpui::ImageFormat::Png,
                bytes,
            )));
            #[cfg(not(target_os = "linux"))]
            return self.eval("status", json!("Card copied"));
        }
        let folder = dirs::desktop_dir()
            .or_else(dirs::home_dir)
            .unwrap_or_else(std::env::temp_dir);
        let name = if name.trim().is_empty() {
            "Quote.png".to_owned()
        } else {
            name
        };
        let chosen = cx.prompt_for_new_path(&folder, Some(&name));
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(path))) = chosen.await else {
                return;
            };
            let said = match std::fs::write(&path, &bytes) {
                Ok(()) => "Card saved".to_owned(),
                Err(e) => format!("Could not save the card: {e}"),
            };
            let _ = this.update(cx, |reader, _| reader.eval("status", json!(said)));
        })
        .detach();
    }

    fn copy_source(
        &mut self,
        note: Option<String>,
        exact: Option<String>,
        chapter: Option<usize>,
        cx: &mut Context<Self>,
    ) {
        use crate::share;
        let notes = self.state.as_ref().map_or(&[][..], |s| s.notes.as_slice());
        let source = share::Source::of(&self.book);
        let (shared, said) = if let Some(exact) = exact.filter(|e| !e.trim().is_empty()) {
            let quote = share::passage(&self.book, &exact, chapter.unwrap_or(self.chapter));
            (
                share::note(&source, &quote),
                "Copied with its source".to_owned(),
            )
        } else if let Some(id) = note {
            let quotes = share::in_book_order(&self.book, notes);
            let Some(quote) = quotes.iter().find(|q| q.id == id) else {
                return;
            };
            (
                share::note(&source, quote),
                "Copied with its source".to_owned(),
            )
        } else {
            let quotes = share::in_book_order(&self.book, notes);
            if quotes.is_empty() {
                return;
            }
            let shared = share::notes(&source, &quotes);
            let said = match shared.count {
                1 => "Copied 1 note with its source".to_owned(),
                n => format!("Copied {n} notes with their source"),
            };
            (shared, said)
        };
        #[cfg(target_os = "macos")]
        native::copy_rich(&shared.html, &shared.markdown);
        #[cfg(not(target_os = "macos"))]
        cx.write_to_clipboard(ClipboardItem::new_string(shared.markdown));
        let _ = cx;
        self.eval("status", json!(said));
    }
    /// This book's shared pages: link by note id, with the book's own page under "".
    fn shares(&self) -> std::collections::HashMap<String, String> {
        use crate::share::site;
        let Ok(library) = crate::library::capture::vault_root() else {
            return Default::default();
        };
        site::current(&site::events(&library).unwrap_or_default())
            .into_values()
            .filter(|s| s.book == self.book.id)
            .map(|s| (s.note.unwrap_or_default(), s.url))
            .collect()
    }
    /// Tells the page which notes, and whether the book, have links.
    fn send_shares(&self) {
        self.eval("shares", json!(self.shares()));
    }
    /// Publishes a note, or the book's notes, in the background; copies the link once the page
    /// is up and offers to open it or take it down.
    fn share_link(&mut self, note: Option<String>, cx: &mut Context<Self>) {
        use crate::share;
        if self.sharing {
            return self.eval("status", json!("Still publishing the last one…"));
        }
        let notes = self.state.as_ref().map_or(&[][..], |s| s.notes.as_slice());
        let quotes = share::in_book_order(&self.book, notes);
        let source = share::Source::of(&self.book);
        let rendered = match &note {
            Some(id) => match quotes.iter().find(|q| &q.id == id) {
                Some(quote) => share::note(&source, quote),
                None => return,
            },
            None if quotes.is_empty() => return,
            None => share::notes(&source, &quotes),
        };
        let book = share::site::Book::of(&self.book);
        self.sharing = true;
        self.eval("publishing", json!("Publishing…"));
        let job = cx.background_executor().spawn(async move {
            let library = crate::library::capture::vault_root()?;
            share::site::share(
                &library,
                &share::site::site_name(),
                &book,
                &rendered,
                note.as_deref(),
            )
            .map(|done| (done, note))
        });
        cx.spawn(async move |this, cx| {
            let result = job.await;
            let _ = this.update(cx, |this, cx| {
                this.sharing = false;
                match result {
                    Ok((done, note)) => {
                        cx.write_to_clipboard(ClipboardItem::new_string(done.url.clone()));
                        let said = match (&note, done.count) {
                            (Some(_), _) => "Link copied".to_owned(),
                            (None, 1) => "Link to 1 note copied".to_owned(),
                            (None, n) => format!("Link to {n} notes copied"),
                        };
                        let said = if done.up {
                            said
                        } else {
                            format!("{said}. The page may take a minute to appear")
                        };
                        this.eval(
                            "linked",
                            json!({"url": done.url, "note": note, "said": said}),
                        );
                    }
                    Err(e) => this.eval("error", json!(format!("Couldn’t share: {e:#}"))),
                }
                this.send_shares();
            });
        })
        .detach();
    }
    fn unshare(&mut self, note: Option<String>, cx: &mut Context<Self>) {
        use crate::share::site;
        if self.sharing {
            return self.eval("status", json!("Still publishing the last one…"));
        }
        let Ok(library) = crate::library::capture::vault_root() else {
            return;
        };
        let current = site::current(&site::events(&library).unwrap_or_default());
        let Some(page) = site::page_for(&current, &self.book.id, note.as_deref()) else {
            return;
        };
        let page = page.page.clone();
        self.sharing = true;
        self.eval("publishing", json!("Taking the page down…"));
        let job = cx
            .background_executor()
            .spawn(async move { site::unshare(&library, &site::site_name(), &page) });
        cx.spawn(async move |this, cx| {
            let result = job.await;
            let _ = this.update(cx, |this, _| {
                this.sharing = false;
                match result {
                    Ok(_) => this.eval(
                        "status",
                        json!("Unshared. The page is gone, though copies people saw are not"),
                    ),
                    Err(e) => this.eval("error", json!(format!("Couldn’t unshare: {e:#}"))),
                }
                this.send_shares();
            });
        })
        .detach();
    }
    fn save_position(&mut self) {
        if let Some(state) = self.state.as_mut() {
            state.position.chapter = self.chapter;
            state.position.offset = self.offset.clamp(0., 1.);
            if let Err(e) = state.save(&self.book) {
                self.eval(
                    "error",
                    json!(format!("Couldn’t save your reading position: {e:#}")),
                );
            }
        }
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
            Message::Find => cx.emit(ReaderEvent::Find),
            Message::Shortcut { keys } => cx.emit(ReaderEvent::Shortcut(keys)),
            Message::Look { theme } => cx.emit(ReaderEvent::Look { theme }),
            Message::Copy { text } => cx.write_to_clipboard(ClipboardItem::new_string(text)),
            Message::CopySource {
                note,
                exact,
                chapter,
            } => self.copy_source(note, exact, chapter, cx),
            Message::Card { png, save, name } => self.card(png, save, name, cx),
            Message::ShareLink { note } => self.share_link(note, cx),
            Message::Unshare { note } => self.unshare(note, cx),
            Message::CopyLink { note } => {
                if let Some(url) = self.shares().remove(&note.unwrap_or_default()) {
                    cx.write_to_clipboard(ClipboardItem::new_string(url));
                    self.eval("status", json!("Link copied"));
                }
            }
            Message::Activity => self.stir(cx),
            Message::Themes => cx.open_with_system(&crate::data_dir().join("themes")),
            Message::Ready => {
                self.ready = true;
                self.find.close();
                let page = self.page(self.offset, None, None);
                let ids = self.book.chapters.iter().map(|c| &c.id).collect::<Vec<_>>();
                let titles = self
                    .book
                    .chapters
                    .iter()
                    .map(|c| &c.title)
                    .collect::<Vec<_>>();
                let continued: Vec<bool> = self.book.chapters.iter().map(|c| c.continued).collect();
                let notes = shown(
                    &self.book,
                    self.state.as_ref().map_or(&[][..], |s| s.notes.as_slice()),
                );
                let copy = crate::store::shared_record(&self.book).is_some();
                let (saved_line, saved_where) = self.saved_to();
                let source = crate::share::Source::of(&self.book);
                self.eval("init",json!({"size":cx.global::<crate::ReadingSize>().0,"look":cx.global::<crate::theme::Look>().page(),"page":page,"ids":ids,"titles":titles,"continued":continued,"contents":self.book.contents,"notes":notes,"copy":copy,"error":self.warning,"savedLine":saved_line,"savedWhere":saved_where,"book":{"title":source.title,"authors":source.authors}}));
                self.send_shares();
                self.send_cover(cx);
                if std::env::var_os("LEAFDESK_SMOKE_PROBE").is_some() {
                    self.eval("probe", Value::Null);
                }
                self.search_quote = None;
                cx.notify();
            }
            Message::Peek { index } => {
                let html = (!self.is_paper())
                    .then(|| self.book.chapters.get(index))
                    .flatten()
                    .map(|c| c.html.as_str());
                self.eval("peeked", json!({"index": index, "html": html}));
            }
            Message::Rails { toc, aa, notes } => {
                self.rails = Rails { toc, aa, notes };
                self.stir(cx);
                cx.notify();
            }
            Message::FindOpen => self.find_open(cx),
            Message::FindText {
                query,
                chapter,
                from,
            } => self.find_text(query, (chapter, from), cx),
            Message::FindStep { back } => self.find_step(back, cx),
            Message::FindIn { chapter } => {
                if let Some(places) = self.find.places(chapter) {
                    self.eval("foundin", json!({"chapter":chapter,"places":places}));
                }
            }
            Message::FindClose => self.find.close(),
            Message::Position {
                chapter,
                offset,
                passing,
                turn,
            } => {
                // Scrolling runs on from one chapter into the next.
                if turn != self.turn || chapter >= self.book.chapters.len() || !offset.is_finite() {
                    return;
                }
                self.chapter = chapter;
                self.offset = offset.clamp(0., 1.);
                if !passing {
                    self.save_position();
                }
                cx.notify();
            }
            Message::Chapter {
                index,
                offset,
                note,
                fragment,
            } => {
                if index >= self.book.chapters.len() {
                    return;
                }
                self.chapter = index;
                self.offset = offset.filter(|o| o.is_finite()).unwrap_or(0.).clamp(0., 1.);
                self.save_position();
                let page = self.page(self.offset, note, fragment);
                self.eval("page", page);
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
                pictures,
                area,
            } => {
                // A note being written again may have been made in another copy of the book,
                // whose chapters have other names. A new one must be in this one.
                let here = self.book.chapters.iter().find(|c| c.id == chapter);
                let passage = !exact.trim().is_empty() && start < end;
                if id.is_empty() && (here.is_none() || !(passage || !pictures.is_empty())) {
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
                    let page = crate::store::write_path(&self.book);
                    let mut saved = Vec::new();
                    for picture in pictures {
                        let kept = here
                            .and_then(|c| picture.bytes(c))
                            .ok_or_else(|| anyhow::anyhow!("it is not in this chapter"))
                            .and_then(|(kind, bytes)| {
                                crate::notes::keep_picture(&page, &picture.src, &kind, &bytes)
                            });
                        match kept {
                            Ok(file) => saved.push(Picture {
                                src: picture.src,
                                alt: picture.alt,
                                file,
                            }),
                            Err(error) => {
                                let said = format!("Couldn’t save the picture: {error:#}");
                                self.eval("error", json!(said));
                                return;
                            }
                        }
                    }
                    let mut note = Note::new(chapter, exact, prefix, suffix, start, end, body);
                    note.pictures = saved;
                    note.area = area;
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
                    let data = json!({"id":saved_id,"notes":shown(&self.book, &state.notes)});
                    self.eval("saved", data);
                    cx.emit(ReaderEvent::NotesChanged);
                    cx.notify();
                }
            }
            Message::Picture { file } => {
                use base64::Engine as _;
                let page = crate::store::sidecar_path(&self.book);
                let kind = file.rsplit('.').next().unwrap_or_default();
                let kind = if kind == "jpg" { "jpeg" } else { kind };
                let data = crate::notes::kept_picture(&page, &file).map(|bytes| {
                    let bytes = base64::engine::general_purpose::STANDARD.encode(bytes);
                    format!("data:image/{kind};base64,{bytes}")
                });
                self.eval("picture", json!({"file": file, "data": data}));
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
                    crate::notes::drop_pictures(&crate::store::write_path(&self.book), &old);
                    let data = json!({"id":null,"notes":shown(&self.book, &state.notes)});
                    self.eval("saved", data);
                    cx.emit(ReaderEvent::NotesChanged);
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
    /// One of the words in the top line. Words, not buttons: print when its panel is open.
    fn word(
        &self,
        id: &'static str,
        label: impl Into<SharedString>,
        active: bool,
        skin: &Skin,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let print = skin.c.print;
        div()
            .id(id)
            .h(px(32.))
            .flex()
            .items_center()
            .cursor_pointer()
            .when(active, |d| d.text_color(rgb(print)))
            .hover(move |s| s.text_color(rgb(print)))
            .on_click(cx.listener(move |this, _, _, cx| {
                if id == "library" {
                    cx.emit(ReaderEvent::Library)
                } else {
                    this.eval("command", json!(id))
                }
            }))
            .child(label.into())
    }
}
impl Render for Reader {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let skin = Skin::of(cx);
        let paper = rgb(if self.is_paper() {
            skin.c.desk
        } else {
            skin.c.paper
        });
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
        let chapter_title = self
            .book
            .chapters
            .get(self.chapter)
            .map(|c| c.title.as_str())
            .unwrap_or_default();
        let middle = if self.is_paper() {
            if self.book.author.is_empty() {
                self.book.title.clone()
            } else {
                format!("{} · {}", self.book.title, self.book.author)
            }
        } else if chapter_title.is_empty() || chapter_title.eq_ignore_ascii_case(&self.book.title) {
            self.book.title.clone()
        } else {
            format!("{} · {}", self.book.title, chapter_title)
        };
        let (fraction, minutes) = self.progress();
        let (left, right) = if self.is_paper() {
            (
                format!("Page {} of {total}", self.chapter + 1),
                // A file the library keeps is known by its title; one of the reader's own
                // by where it is.
                if crate::library::capture::managed_folder(&self.book.path) {
                    "PDF".to_owned()
                } else {
                    crate::ui::tilde(&self.book.path)
                },
            )
        } else {
            (
                format!("{}% of the book", (fraction * 100.).round() as usize),
                match minutes {
                    0 => "End of this chapter".to_owned(),
                    1 => "1 minute left in this chapter".to_owned(),
                    n if n > 90 => {
                        format!("About {} hours left in this chapter", (n + 30) / 60)
                    }
                    n => format!("{n} minutes left in this chapter"),
                },
            )
        };
        let top = div()
            .h(px(52.))
            .w_full()
            .flex()
            .items_center()
            .gap(px(18.))
            .pl(px(crate::ui::BAR_LEFT + 8.))
            .pr(px(20.))
            .text_size(skin.label(13.5))
            .text_color(rgb(skin.c.faint))
            .child(self.word("library", "‹ Home", false, &skin, cx))
            .child(
                crate::ui::title_bar_space("reader-title-bar")
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .w(px((f32::from(window.viewport_size().width) - 520.).max(80.)))
                            .truncate()
                            .text_center()
                            .text_color(rgb(skin.c.quiet))
                            .child(middle),
                    ),
            )
            .child(self.word(
                "toc",
                if self.is_paper() { "Pages" } else { "Contents" },
                self.rails.toc,
                &skin,
                cx,
            ))
            .child(self.word("aa", "Aa", self.rails.aa, &skin, cx))
            .child(self.word(
                "notes",
                format!("Notes {notes}"),
                self.rails.notes,
                &skin,
                cx,
            ));
        let foot = div()
            .w_full()
            .flex()
            .flex_col()
            .child(
                div()
                    .h(px(40.))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(24.))
                    .px(px(20.))
                    .text_size(skin.label(12.5))
                    .text_color(rgb(skin.c.faint))
                    .child(div().flex_none().child(left))
                    .child(div().min_w_0().truncate().child(right)),
            )
            .when(!self.is_paper(), |foot| {
                foot.child(
                    div().h(px(2.)).w_full().bg(rgb(skin.c.rule)).child(
                        div()
                            .h_full()
                            .w(gpui::relative(fraction))
                            .bg(rgb(skin.c.print)),
                    ),
                )
            });
        // Fading is the one piece of motion here: 400 ms out, and straight back in.
        let fade = |content: Div, key: &'static str| {
            if self.resting {
                content
                    .with_animation(
                        (key, self.stirred as usize),
                        Animation::new(std::time::Duration::from_millis(400)),
                        |el, t| el.opacity(1. - t),
                    )
                    .into_any_element()
            } else {
                content.into_any_element()
            }
        };
        div()
            .id("reader")
            .size_full()
            .flex()
            .flex_col()
            .bg(paper)
            .font_family(skin.ui.clone())
            .on_mouse_move(cx.listener(|this, _, _, cx| this.stir(cx)))
            .child(div().h(px(52.)).flex_none().child(fade(top, "top")))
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
            .child(div().flex_none().child(fade(foot, "foot")))
            .into_any_element()
    }
}

/// A book's embedded cover as a JPEG data URL for quote cards, or none when the book has no
/// cover of its own, or only a small or oddly shaped one that would look poor at card size.
fn card_cover(path: &std::path::Path) -> Option<String> {
    use base64::Engine as _;
    if !path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("epub"))
    {
        return None;
    }
    let data = crate::book::cover_metadata(path).ok()?.0?;
    let cover = image::load_from_memory(&data).ok()?;
    let (w, h) = (cover.width() as f32, cover.height() as f32);
    if h < 500. || !(0.5..=0.85).contains(&(w / h)) {
        return None;
    }
    let cover = if h > 840. {
        cover.resize(u32::MAX, 840, image::imageops::FilterType::Lanczos3)
    } else {
        cover
    };
    let mut jpeg = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 88)
        .encode_image(&cover.to_rgb8())
        .ok()?;
    Some(format!(
        "data:image/jpeg;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(jpeg)
    ))
}

#[cfg(test)]
mod tests {
    /// Writes the card cover for the EPUB named in LEAFDESK_COVER_EPUB as a data URL to
    /// LEAFDESK_COVER_OUT. Run by hand: cargo test card_cover_by_hand -- --ignored
    #[test]
    #[ignore]
    fn card_cover_by_hand() {
        let epub = std::env::var("LEAFDESK_COVER_EPUB").expect("LEAFDESK_COVER_EPUB");
        let out = std::env::var("LEAFDESK_COVER_OUT").expect("LEAFDESK_COVER_OUT");
        let url = super::card_cover(std::path::Path::new(&epub)).unwrap_or_default();
        std::fs::write(out, url).unwrap();
    }
}
