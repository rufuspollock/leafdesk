// Not under test: the test runner's report should reach the terminal as usual.
#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]
mod apple_books;
mod cli;
mod library;
mod reader;
#[cfg(target_os = "macos")]
mod remote;
mod theme;
// The engine lives in its own crate, shared with the phone app; its modules keep their old
// paths here.
pub use leafdesk_core::{DATA_DIR, book, data_dir, notes, share, storage, store, sync};
mod zotero;

mod ui;

use theme::{Look, ReadingSize};

use gpui::{prelude::*, *};
use std::{borrow::Cow, path::PathBuf};

actions!(
    leafdesk,
    [
        OpenFile,
        AddFolder,
        ShowLibrary,
        ShowHome,
        ToggleSidebar,
        Find,
        FindInBook,
        FindNext,
        FindPrevious,
        OpenFolderBook,
        BringZotero,
        BringAppleBooks,
        Sample,
        IncreaseReadingSize,
        DecreaseReadingSize,
        ResetReadingSize,
        SwitchTheme,
        SwitchMode,
        ShowThemes,
        Quit,
        CloseWindow,
        MinimizeWindow,
        ZoomWindow
    ]
);

fn example() -> anyhow::Result<PathBuf> {
    let dir = data_dir().join("Examples");
    std::fs::create_dir_all(&dir)?;
    let path = dir.join("A Commonplace Book.md");
    if !path.exists() {
        std::fs::write(&path, include_bytes!("../examples/the-commonplace-book.md"))?;
    }
    Ok(path)
}

fn is_theme(path: &std::path::Path) -> bool {
    // A browser may save a download as `name.theme.txt`.
    let name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_lowercase();
    path.is_file() && (name.ends_with(".theme") || name.ends_with(".theme.txt"))
}

fn is_dark(appearance: WindowAppearance) -> bool {
    matches!(
        appearance,
        WindowAppearance::Dark | WindowAppearance::VibrantDark
    )
}

/// The window: the library, or the book being read. It draws nothing of its own.
struct Desk {
    library: Entity<library::Library>,
    reader: Option<Entity<reader::Reader>>,
    reader_events: Option<Subscription>,
    _appearance: Subscription,
    /// Holds the keyboard while a book is shown, so the menus keep working.
    focus: FocusHandle,
    generation: u64,
    location: Option<PathBuf>,
    show_library: bool,
    /// The title of a book on its way: its page is shown at once, before the file is here.
    opening: Option<String>,
    /// The find bar was opened over a book; closing it goes back to the page.
    find_over_book: bool,
    _activation: Subscription,
    sync: SyncState,
}

/// Where syncing the library repository has got to; see sync.rs.
#[derive(Default)]
struct SyncState {
    running: bool,
    /// Something asked for a round while one was running.
    again: bool,
    last: Option<std::time::Instant>,
    /// Counts note saves, so only the last of a quick run of them starts a round.
    saves: u64,
    last_error: Option<String>,
}

impl Desk {
    fn new(initial: cli::Launch, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.update_global::<Look, _>(|look, _| look.system_dark = is_dark(window.appearance()));
        let library = cx.new(library::Library::new);
        cx.subscribe(&library, |this, _, event: &library::OpenBook, cx| {
            this.find_over_book = false;
            this.open_at(event.0.clone(), event.1.clone(), Some(event.2.clone()), cx);
        })
        .detach();
        cx.subscribe(&library, |this, _, _: &library::FindClosed, cx| {
            if std::mem::take(&mut this.find_over_book) {
                this.back_to_book(cx);
            }
        })
        .detach();
        let appearance = cx.observe_window_appearance(window, |this, window, cx| {
            let dark = is_dark(window.appearance());
            this.change_look(cx, |look| look.system_dark = dark);
        });
        // Coming back to the window brings in what other devices sent; leaving it sends
        // what was written here.
        let activation = cx.observe_window_activation(window, |this, window, cx| {
            this.sync_library(!window.is_window_active(), cx);
        });
        let mut desk = Self {
            library,
            reader: None,
            reader_events: None,
            _appearance: appearance,
            focus: cx.focus_handle(),
            generation: 0,
            location: std::fs::read(data_dir().join("last.json"))
                .ok()
                .and_then(|bytes| serde_json::from_slice::<PathBuf>(&bytes).ok())
                .filter(|p| p.exists()),
            show_library: true,
            opening: None,
            find_over_book: false,
            _activation: activation,
            sync: SyncState::default(),
        };
        desk.sync_library(true, cx);
        #[cfg(target_os = "macos")]
        remote::start(window, cx);
        match initial {
            cli::Launch::Path(path) => desk.open(path, cx),
            cli::Launch::Book(path) => desk.open_book(path, cx),
            cli::Launch::Folder(path) => desk.collection(path, cx),
            cli::Launch::Library => {}
        }
        desk
    }

    /// Changes the theme or light and dark for every screen at once, and remembers it.
    fn change_look(&mut self, cx: &mut Context<Self>, change: impl FnOnce(&mut Look)) {
        let before = cx.global::<Look>().clone();
        cx.update_global::<Look, _>(|look, _| change(look));
        let look = cx.global::<Look>();
        if *look == before {
            return;
        }
        if let Err(error) = look.save(&data_dir()) {
            self.say(format!("Couldn’t save appearance. {error:#}"), cx);
        }
        if let Some(reader) = &self.reader {
            reader.update(cx, |reader, cx| reader.set_look(cx));
        }
        self.library.update(cx, |_, cx| cx.notify());
        cx.notify();
    }
    /// A theme file dropped on the window or opened: copy it into the themes folder and
    /// switch to it, so trying someone's theme is one step.
    fn install_theme(&mut self, path: &std::path::Path, cx: &mut Context<Self>) {
        let directory = data_dir();
        match Look::install(&directory, path) {
            Ok(id) => {
                self.change_look(cx, |look| *look = look.reload_choosing(&directory, &id));
                let name = cx.global::<Look>().theme().name.clone();
                self.say(
                    format!(
                        "Installed the theme {name}. Switch themes in Aa or with {}.",
                        ui::here("⇧⌘T", "Ctrl+Shift+T")
                    ),
                    cx,
                );
            }
            Err(error) => self.say(format!("Couldn’t install that theme. {error:#}"), cx),
        }
    }
    /// The test aid's own verbs; see remote.rs.
    #[cfg(target_os = "macos")]
    fn remote(
        &mut self,
        verb: &str,
        rest: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> String {
        match verb {
            "open" => self.open(PathBuf::from(rest), cx),
            "drop" => self.dropped(&[PathBuf::from(rest)], cx),
            "text" => self
                .library
                .update(cx, |library, cx| library.type_query(rest, window, cx)),
            "js" => match &self.reader {
                Some(reader) => reader.update(cx, |reader, _| reader.run(rest)),
                None => return "no book is open\n".into(),
            },
            other => return format!("unknown verb {other}\n"),
        }
        String::new()
    }
    /// Files dropped on the window. On the library they are added; while reading, a book is
    /// added the same way, so it waits in Unfiled, and then opens. A folder is listed.
    fn dropped(&mut self, paths: &[PathBuf], cx: &mut Context<Self>) {
        let (themes, paths): (Vec<_>, Vec<_>) = paths.iter().cloned().partition(|p| is_theme(p));
        for theme in themes {
            self.install_theme(&theme, cx);
        }
        if paths.is_empty() {
            return;
        }
        let paths = &paths[..];
        if self.show_library {
            self.library.update(cx, |v, cx| v.capture_drops(paths, cx));
        } else if let Some(path) = paths.first() {
            if path.is_dir() {
                self.open(path.clone(), cx);
            } else {
                let path = path.clone();
                self.library
                    .update(cx, |v, cx| v.capture_and_open(path, cx));
            }
        }
    }
    /// A note was saved: sync a few seconds later, once a run of edits has settled.
    fn notes_saved(&mut self, cx: &mut Context<Self>) {
        self.sync.saves += 1;
        let saves = self.sync.saves;
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_secs(10))
                .await;
            let _ = this.update(cx, |this, cx| {
                if this.sync.saves == saves {
                    this.sync_library(true, cx);
                }
            });
        })
        .detach();
    }

    /// One round of syncing the library repository in the background. `now` skips the wait
    /// that keeps coming back to the window from syncing more than once a minute.
    fn sync_library(&mut self, now: bool, cx: &mut Context<Self>) {
        if !sync::enabled() {
            return;
        }
        let Ok(root) = library::capture::vault_root() else {
            return;
        };
        if !root.join(".git").exists() {
            return;
        }
        if self.sync.running {
            self.sync.again = true;
            return;
        }
        if !now
            && self
                .sync
                .last
                .is_some_and(|t| t.elapsed() < std::time::Duration::from_secs(60))
        {
            return;
        }
        self.sync.running = true;
        self.sync.last = Some(std::time::Instant::now());
        let work = cx
            .background_executor()
            .spawn(async move { sync::sync(&root) });
        cx.spawn(async move |this, cx| {
            let result = work.await;
            let _ = this.update(cx, |this, cx| {
                this.sync.running = false;
                match result {
                    Ok(report) => {
                        if this.sync.last_error.take().is_some() {
                            this.say("The library is in sync again.".into(), cx);
                        }
                        if !report.changed.is_empty() {
                            if let Some(reader) = &this.reader {
                                reader.update(cx, |reader, cx| {
                                    reader.notes_arrived(&report.changed, cx)
                                });
                            }
                            this.library.update(cx, |library, cx| library.arrived(cx));
                        }
                    }
                    Err(error) => {
                        let text = format!("Couldn’t sync the library. {error:#}");
                        // Said once, not every time the window comes back.
                        if this.sync.last_error.as_ref() != Some(&text) {
                            this.say(text.clone(), cx);
                            this.sync.last_error = Some(text);
                        }
                    }
                }
                if std::mem::take(&mut this.sync.again) {
                    this.sync_library(true, cx);
                }
            });
        })
        .detach();
    }

    fn say(&mut self, text: String, cx: &mut Context<Self>) {
        self.library.update(cx, |library, cx| library.say(text, cx));
    }

    fn home(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let _ = window;
        self.find_over_book = false;
        self.library_view(cx);
    }
    fn find(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.show_library && self.reader.is_some() {
            self.library_view(cx);
            self.find_over_book = true;
        }
        self.library
            .update(cx, |library, cx| library.open_find(window, cx));
    }
    /// Finds words in the book being read; with no book on screen, looks through the library.
    fn find_in_book(&mut self, command: &str, window: &mut Window, cx: &mut Context<Self>) {
        match &self.reader {
            Some(reader) if !self.show_library && self.opening.is_none() => {
                reader.update(cx, |reader, _| reader.find_command(command))
            }
            _ if command == "find" => self.find(window, cx),
            _ => {}
        }
    }
    fn back_to_book(&mut self, cx: &mut Context<Self>) {
        if let Some(reader) = &self.reader {
            reader.update(cx, |reader, _| reader.set_visible(true));
            self.show_library = false;
            cx.notify();
        }
    }

    fn set_reading_size(&mut self, size: ReadingSize, cx: &mut Context<Self>) {
        if self.show_library || *cx.global::<ReadingSize>() == size {
            return;
        }
        if let Err(error) = size.save(&data_dir()) {
            self.say(format!("Couldn’t save text size. {error:#}"), cx);
        }
        cx.set_global(size);
        if let Some(reader) = &self.reader {
            reader.update(cx, |reader, _| reader.set_reading_size(size));
        }
        cx.notify();
    }

    fn adjust_reading_size(&mut self, steps: i8, cx: &mut Context<Self>) {
        self.set_reading_size(cx.global::<ReadingSize>().adjusted(steps), cx);
    }

    fn library_view(&mut self, cx: &mut Context<Self>) {
        self.generation += 1;
        if let Some(reader) = &self.reader {
            reader.update(cx, |reader, _| reader.set_visible(false));
        }
        self.show_library = true;
        // Notes and progress may have changed while reading.
        self.library.update(cx, |library, cx| {
            library.take_keys(cx);
            library.read(cx)
        });
        cx.notify();
    }
    fn collection(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        self.library_view(cx);
        self.library
            .update(cx, |library, cx| library.add_folder(path, cx));
    }
    fn open(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        if is_theme(&path) {
            self.install_theme(&path, cx);
        } else if path.is_dir()
            && !path.join("SUMMARY.md").is_file()
            && !path.join("src/SUMMARY.md").is_file()
        {
            self.collection(path, cx);
        } else {
            self.open_book(path, cx);
        }
    }
    fn open_book(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        self.open_at(path, None, None, cx)
    }
    fn open_at(
        &mut self,
        path: PathBuf,
        passage: Option<library::Passage>,
        title: Option<String>,
        cx: &mut Context<Self>,
    ) {
        if self.location.as_ref() == Some(&path)
            && let Some(reader) = &self.reader
        {
            self.generation += 1;
            reader.update(cx, |reader, _| {
                reader.set_visible(true);
                if let Some(passage) = passage {
                    reader.open_passage(&passage.chapter, &passage.quote);
                }
            });
            self.show_library = false;
            cx.notify();
            return;
        }
        self.generation += 1;
        let generation = self.generation;
        // The book's page is shown at once; the file may still have to be fetched.
        let known = title.clone();
        self.opening = Some(title.unwrap_or_else(|| {
            path.file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned()
        }));
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(150))
                    .await;
                let waiting = this.update(cx, |this, cx| {
                    cx.notify();
                    this.generation == generation && this.opening.is_some()
                });
                if !waiting.unwrap_or(false) {
                    break;
                }
            }
        })
        .detach();
        let loading = cx.background_executor().spawn(async move {
            // The same bytes as a book in the library open as that book, with its notes.
            let held = leafdesk_core::library::capture::library_copy(&path);
            let open = held.clone().unwrap_or(path);
            // A work whose file is in storage and not on this machine is fetched first.
            book::load_for_reader(&storage::ensure_local(&open)?).map(|book| (book, held))
        });
        cx.spawn(async move |this, cx| {
            let result = loading.await;
            let _ = this.update(cx, |this, cx| {
                if generation != this.generation {
                    return;
                }
                this.opening = None;
                match result {
                    Ok((mut book, held)) => {
                        if held.is_some() {
                            this.say(
                                "The same file is in your library, so it opened there, with your notes."
                                    .to_string(),
                                cx,
                            );
                        } else if leafdesk_core::library::capture::managed_record(&book.path)
                            .is_none()
                            && store::shared_record(&book).is_some()
                        {
                            this.say(
                                "This is another copy of a book in your library, so it shares that book's notes."
                                    .to_string(),
                                cx,
                            );
                        }
                        // The library's title for the work, where the file's own is often
                        // the name of the program that made it.
                        if let Some(title) = known.filter(|t| !t.is_empty()) {
                            book.title = title;
                        }
                        let path = book.path.clone();
                        let _ = std::fs::create_dir_all(data_dir());
                        if let Ok(bytes) = serde_json::to_vec(&path) {
                            let _ = std::fs::write(data_dir().join("last.json"), bytes);
                        }
                        this.location = Some(path.clone());
                        let reader = cx.new(|cx| {
                            let mut reader = reader::Reader::new(book, cx);
                            if let Some(passage) = passage {
                                reader.open_passage(&passage.chapter, &passage.quote);
                            }
                            reader
                        });
                        this.reader_events = Some(cx.subscribe(
                            &reader,
                            |this, _, event: &reader::ReaderEvent, cx| match event {
                                reader::ReaderEvent::Open(path) => this.open(path.clone(), cx),
                                reader::ReaderEvent::AdjustSize(steps) => {
                                    this.adjust_reading_size(*steps, cx)
                                }
                                reader::ReaderEvent::Library => {
                                    this.find_over_book = false;
                                    this.library.update(cx, |library, cx| library.show_home(cx));
                                    this.library_view(cx)
                                }
                                reader::ReaderEvent::Find => {
                                    let Some(window) = front_window(cx) else {
                                        return;
                                    };
                                    cx.defer(move |cx| {
                                        let _ = window.update(cx, |_, window, cx| {
                                            window.dispatch_action(Box::new(Find), cx)
                                        });
                                    });
                                }
                                reader::ReaderEvent::Shortcut(keys) => {
                                    if let (Some(window), Ok(keys)) =
                                        (front_window(cx), gpui::Keystroke::parse(keys))
                                    {
                                        cx.defer(move |cx| {
                                            let _ = window.update(cx, |_, window, cx| {
                                                window.dispatch_keystroke(keys, cx)
                                            });
                                        });
                                    }
                                }
                                reader::ReaderEvent::NotesChanged => this.notes_saved(cx),
                                reader::ReaderEvent::Look { theme } => {
                                    let theme = theme.clone();
                                    // Read the folder again, so an edited theme shows.
                                    let directory = data_dir();
                                    this.change_look(cx, |look| {
                                        *look = look.reload_choosing(&directory, &theme)
                                    })
                                }
                            },
                        ));
                        this.reader = Some(reader);
                        this.show_library = false;
                        this.library.update(cx, |library, cx| {
                            library.quiet(cx);
                            library.add_file(path, cx)
                        });
                    }
                    Err(e) => this.say(format!("Couldn’t open this book. {e:#}"), cx),
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
    fn pick(&mut self, folder: bool, as_book: bool, cx: &mut Context<Self>) {
        let result = cx.prompt_for_paths(PathPromptOptions {
            files: !folder,
            directories: folder,
            multiple: false,
            prompt: Some(
                if as_book {
                    "Read folder"
                } else if folder {
                    "Add folder"
                } else {
                    "Open book"
                }
                .into(),
            ),
        });
        cx.spawn(async move |this, cx| {
            let result = result.await;
            let _ = this.update(cx, |this, cx| match result {
                Ok(Ok(Some(paths))) => {
                    if let Some(path) = paths.into_iter().next() {
                        if as_book {
                            this.open_book(path, cx)
                        } else if folder {
                            this.collection(path, cx)
                        } else {
                            this.open(path, cx)
                        }
                    }
                }
                Ok(Err(err)) => this.say(err.to_string(), cx),
                _ => {}
            });
        })
        .detach();
    }
}

impl Render for Desk {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let skin = ui::Skin::of(cx);
        if !self.show_library && self.reader.is_some() && !self.focus.is_focused(window) {
            window.focus(&self.focus);
        }
        let root = div()
            .id("desk")
            .track_focus(&self.focus)
            .flex()
            .flex_col()
            .size_full()
            .font_family(skin.ui.clone())
            .bg(rgb(skin.c.paper))
            .text_color(rgb(skin.c.print))
            .on_drop(
                cx.listener(|this, paths: &ExternalPaths, _, cx| this.dropped(paths.paths(), cx)),
            )
            .on_action(cx.listener(|this, _: &library::CapturePaste, window, cx| {
                if this.show_library {
                    this.library.update(cx, |v, cx| v.paste_source(window, cx));
                } else {
                    cx.propagate();
                }
            }))
            .on_action(cx.listener(|this, _: &OpenFile, _, cx| this.pick(false, false, cx)))
            .on_action(cx.listener(|this, _: &AddFolder, _, cx| this.pick(true, false, cx)))
            .on_action(cx.listener(|this, _: &OpenFolderBook, _, cx| this.pick(true, true, cx)))
            .on_action(cx.listener(|this, _: &BringZotero, window, cx| {
                this.home(window, cx);
                this.library.update(cx, |v, cx| v.bring_zotero(cx));
            }))
            .on_action(cx.listener(|this, _: &BringAppleBooks, window, cx| {
                this.home(window, cx);
                this.library.update(cx, |v, cx| v.bring_apple_books(cx));
            }))
            .on_action(cx.listener(|this, _: &ShowLibrary, w, cx| {
                this.library.update(cx, |library, cx| library.show_list(cx));
                this.home(w, cx)
            }))
            .on_action(cx.listener(|this, _: &ToggleSidebar, _, cx| {
                this.library
                    .update(cx, |library, cx| library.toggle_sidebar(cx));
            }))
            .on_action(cx.listener(|this, _: &ShowHome, w, cx| {
                this.library.update(cx, |library, cx| library.show_home(cx));
                this.home(w, cx)
            }))
            .on_action(cx.listener(|this, _: &Find, w, cx| this.find(w, cx)))
            .on_action(cx.listener(|this, _: &FindInBook, w, cx| this.find_in_book("find", w, cx)))
            .on_action(
                cx.listener(|this, _: &FindNext, w, cx| this.find_in_book("findnext", w, cx)),
            )
            .on_action(
                cx.listener(|this, _: &FindPrevious, w, cx| {
                    this.find_in_book("findprevious", w, cx)
                }),
            )
            .on_action(|_: &MinimizeWindow, w, _| w.minimize_window())
            .on_action(|_: &ZoomWindow, w, _| w.zoom_window())
            .on_action(
                cx.listener(|this, _: &IncreaseReadingSize, _, cx| this.adjust_reading_size(1, cx)),
            )
            .on_action(
                cx.listener(|this, _: &DecreaseReadingSize, _, cx| {
                    this.adjust_reading_size(-1, cx)
                }),
            )
            .on_action(cx.listener(|this, _: &ResetReadingSize, _, cx| {
                this.set_reading_size(ReadingSize(ReadingSize::DEFAULT), cx)
            }))
            .on_action(cx.listener(|this, _: &SwitchTheme, _, cx| {
                let directory = data_dir();
                this.change_look(cx, |look| {
                    let mut fresh = look.reload_choosing(&directory, &look.theme().id);
                    fresh.current = (fresh.current + 1) % fresh.themes.len();
                    *look = fresh;
                })
            }))
            .on_action(cx.listener(|this, _: &SwitchMode, _, cx| {
                this.change_look(cx, |look| look.switch_mode())
            }))
            .on_action(cx.listener(|_, _: &ShowThemes, _, cx| {
                cx.open_with_system(&data_dir().join("themes"))
            }))
            .on_action(cx.listener(|this, _: &Sample, _, cx| {
                if let Ok(path) = example() {
                    this.open_book(path, cx)
                }
            }));
        if let Some(title) = &self.opening {
            let (got, of) = (
                storage::FETCHED.load(std::sync::atomic::Ordering::Relaxed),
                storage::EXPECTED.load(std::sync::atomic::Ordering::Relaxed),
            );
            let doing = match of {
                0 => "Opening…".to_owned(),
                // Size unknown, or storage has not answered yet.
                _ if of == 1 || got == 0 => "Fetching from your storage…".to_owned(),
                of => format!(
                    "Fetching from your storage · {}%",
                    (got.min(of) * 100 / of).min(99)
                ),
            };
            let print = skin.c.print;
            return root
                .child(
                    div()
                        .h(px(52.))
                        .flex_none()
                        .flex()
                        .items_center()
                        .pl(px(ui::BAR_LEFT))
                        .child(
                            div()
                                .id("stop-opening")
                                .cursor_pointer()
                                .text_size(skin.label(14.))
                                .text_color(rgb(skin.c.quiet))
                                .hover(move |s| s.text_color(rgb(print)))
                                .child("‹ Back")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.generation += 1;
                                    this.opening = None;
                                    cx.notify()
                                })),
                        )
                        .child(
                            crate::ui::title_bar_space("title-bar-space-4")
                                .flex_1()
                                .h_full(),
                        ),
                )
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .gap(px(10.))
                        .pb(px(80.))
                        .child(
                            div()
                                .max_w(px(560.))
                                .text_center()
                                .font_family(skin.read.clone())
                                .font_weight(skin.heading_weight)
                                .text_size(px(26.))
                                .line_height(px(33.))
                                .child(title.clone()),
                        )
                        .child(
                            div()
                                .text_size(skin.label(14.))
                                .text_color(rgb(skin.c.quiet))
                                .child(doing),
                        ),
                );
        }
        match &self.reader {
            Some(reader) if !self.show_library => {
                root.child(div().flex_1().min_h_0().child(reader.clone()))
            }
            _ => root.child(div().flex_1().min_h_0().child(self.library.clone())),
        }
    }
}

/// The window being used. Outside the Mac GPUI counts its window as inactive while the page
/// inside it has the keyboard, so the one there is stands in.
fn front_window(cx: &App) -> Option<gpui::AnyWindowHandle> {
    cx.active_window().or_else(|| cx.windows().first().copied())
}

/// Leafdesk is a windowed program on Windows, so opening it shows no console. Started from a
/// terminal it still answers there, as the command line tool it also is.
#[cfg(windows)]
fn join_terminal() {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetStdHandle(which: u32) -> isize;
        fn AttachConsole(process: u32) -> i32;
    }
    const OUTPUT: u32 = -11i32 as u32;
    const PARENT: u32 = u32::MAX;
    // SAFETY: neither call touches memory of ours. Redirected output is left as it is.
    unsafe {
        if matches!(GetStdHandle(OUTPUT), 0 | -1) {
            AttachConsole(PARENT);
        }
    }
}

fn main() {
    #[cfg(windows)]
    join_terminal();
    // GPUI's topmost DirectComposition target covers native child HWNDs. Its
    // regular DirectX swap chain leaves the WebView2 reader visible above it.
    #[cfg(windows)]
    unsafe {
        std::env::set_var("GPUI_DISABLE_DIRECT_COMPOSITION", "1")
    };
    let launch = match cli::run(std::env::args_os().skip(1).collect()) {
        Ok(Some(launch)) => launch,
        Ok(None) => return,
        Err(err)
            if err
                .downcast_ref::<std::io::Error>()
                .is_some_and(|e| e.kind() == std::io::ErrorKind::BrokenPipe) =>
        {
            return;
        }
        Err(err) => {
            eprintln!("leafdesk: {err:#}");
            std::process::exit(1);
        }
    };
    let app = Application::new();
    let (tx, rx) = async_channel::unbounded();
    app.on_open_urls(move |urls| {
        for url in urls {
            if let Some(path) = url::Url::parse(&url)
                .ok()
                .and_then(|url| url.to_file_path().ok())
            {
                let _ = tx.try_send(path);
            }
        }
    });
    app.run(move |cx| {
        cx.text_system()
            .add_fonts(
                reader::FACES
                    .iter()
                    .map(|(.., bytes)| Cow::Borrowed(*bytes))
                    .collect(),
            )
            .expect("load bundled typefaces");
        cx.set_global(Look::load(&data_dir()));
        cx.set_global(ReadingSize::load(&data_dir()));
        library::bind_keys(cx);
        cx.bind_keys([
            KeyBinding::new("secondary-v", library::CapturePaste, Some("!LeafdeskQuery")),
            KeyBinding::new("secondary-o", OpenFile, None),
            KeyBinding::new("secondary-m", MinimizeWindow, None),
            KeyBinding::new("secondary-shift-o", AddFolder, None),
            KeyBinding::new("secondary-l", ShowLibrary, None),
            KeyBinding::new("secondary-shift-h", ShowHome, None),
            KeyBinding::new("secondary-\\", ToggleSidebar, None),
            KeyBinding::new("secondary-k", Find, None),
            KeyBinding::new("secondary-f", FindInBook, None),
            KeyBinding::new("secondary-g", FindNext, None),
            KeyBinding::new("secondary-shift-g", FindPrevious, None),
            KeyBinding::new("secondary-shift-t", SwitchTheme, None),
            KeyBinding::new("secondary-shift-d", SwitchMode, None),
            KeyBinding::new("secondary-=", IncreaseReadingSize, None),
            KeyBinding::new("secondary--", DecreaseReadingSize, None),
            KeyBinding::new("secondary-0", ResetReadingSize, None),
            KeyBinding::new("secondary-q", Quit, None),
            KeyBinding::new("secondary-w", CloseWindow, None),
        ]);
        cx.on_action(|_: &Quit, cx| cx.quit());
        cx.on_action(|_: &CloseWindow, cx| {
            if let Some(window) = cx.active_window() {
                let _ = window.update(cx, |_, w, _| w.remove_window());
            }
        });
        cx.set_menus(vec![
            Menu {
                name: "Leafdesk".into(),
                items: vec![MenuItem::action("Quit Leafdesk", Quit)],
            },
            Menu {
                name: "File".into(),
                items: vec![
                    MenuItem::action("Open File…", OpenFile),
                    MenuItem::action("Add a Folder…", AddFolder),
                    MenuItem::action("Read Markdown Folder as Book…", OpenFolderBook),
                    MenuItem::separator(),
                    MenuItem::action("Bring Zotero Across…", BringZotero),
                    MenuItem::action("Bring Apple Books Highlights Across", BringAppleBooks),
                    MenuItem::separator(),
                    MenuItem::action("Open Sample Book", Sample),
                    MenuItem::action("Close Window", CloseWindow),
                ],
            },
            Menu {
                name: "View".into(),
                items: vec![
                    MenuItem::action("Home", ShowHome),
                    MenuItem::action("Library", ShowLibrary),
                    MenuItem::action("Show or Hide Sidebar", ToggleSidebar),
                    MenuItem::action("Find a Book…", Find),
                    MenuItem::action("Find in This Book…", FindInBook),
                    MenuItem::action("Find Next", FindNext),
                    MenuItem::action("Find Previous", FindPrevious),
                    MenuItem::separator(),
                    MenuItem::action("Bigger Text", IncreaseReadingSize),
                    MenuItem::action("Smaller Text", DecreaseReadingSize),
                    MenuItem::action("Default Text Size", ResetReadingSize),
                    MenuItem::separator(),
                    MenuItem::action("Switch Theme", SwitchTheme),
                    MenuItem::action("Switch Light or Dark", SwitchMode),
                    MenuItem::action("Show the Themes Folder", ShowThemes),
                ],
            },
            Menu {
                name: "Window".into(),
                items: vec![
                    MenuItem::action("Minimize", MinimizeWindow),
                    MenuItem::action("Zoom", ZoomWindow),
                ],
            },
        ]);
        cx.on_window_closed(|cx| {
            if cx.windows().is_empty() {
                cx.quit()
            }
        })
        .detach();
        let mut wanted = size(px(1280.), px(800.));
        // The Mac keeps a new window on the screen by itself. Elsewhere one larger than the
        // screen opens with its title bar, and so its close button, out of reach.
        if !cfg!(target_os = "macos")
            && let Some(screen) = cx.primary_display()
        {
            let room = screen.bounds().size;
            wanted.width = wanted.width.min(room.width - px(40.)).max(px(640.));
            wanted.height = wanted.height.min(room.height - px(120.)).max(px(440.));
        }
        let bounds = Bounds::centered(None, wanted, cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(640.), px(440.))),
                // Linux desktops match the window to scripts/leafdesk.desktop, and so its icon, by this.
                app_id: Some("leafdesk".into()),
                titlebar: Some(TitlebarOptions {
                    title: Some("Leafdesk".into()),
                    // The Mac keeps its window buttons over the app's bar. Elsewhere the system's own
                    // title bar has them, and hiding it would leave no way to close the window.
                    appears_transparent: cfg!(target_os = "macos"),
                    traffic_light_position: Some(point(px(18.), px(18.))),
                }),
                ..Default::default()
            },
            |window, cx| {
                cx.new(|cx| {
                    let desk = Desk::new(launch, window, cx);
                    cx.spawn(async move |this, cx| {
                        while let Ok(path) = rx.recv().await {
                            if this.update(cx, |this, cx| this.open(path, cx)).is_err() {
                                break;
                            }
                        }
                    })
                    .detach();
                    desk
                })
            },
        )
        .expect("open Leafdesk window");
        cx.activate(true);
    });
}
