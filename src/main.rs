mod book;
mod cli;
mod library;
mod notes;
mod reader;
mod storage;
mod store;
mod theme;
mod zotero;

use theme::{ReadingSize, Theme};

use gpui::{prelude::*, *};
use std::{borrow::Cow, path::PathBuf, sync::OnceLock};

static DATA_DIR: OnceLock<PathBuf> = OnceLock::new();
fn data_dir() -> PathBuf {
    DATA_DIR
        .get_or_init(|| {
            dirs::data_dir()
                .unwrap_or_else(std::env::temp_dir)
                .join("Leafdesk")
        })
        .clone()
}

actions!(
    leafdesk,
    [
        OpenFile,
        AddFolder,
        ShowLibrary,
        OpenFolderBook,
        Sample,
        IncreaseReadingSize,
        DecreaseReadingSize,
        ResetReadingSize,
        Quit,
        CloseWindow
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

struct Desk {
    library: Entity<library::Library>,
    reader: Option<Entity<reader::Reader>>,
    reader_events: Option<Subscription>,
    focus: FocusHandle,
    message: Option<String>,
    generation: u64,
    location: Option<PathBuf>,
    show_library: bool,
}

impl Desk {
    fn new(initial: cli::Launch, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let library = cx.new(library::Library::new);
        cx.subscribe(&library, |this, _, event: &library::OpenBook, cx| {
            this.open_at(event.0.clone(), event.1.clone(), cx);
        })
        .detach();
        let focus = cx.focus_handle();
        focus.focus(window);
        let mut desk = Self {
            library,
            reader: None,
            reader_events: None,
            focus,
            message: None,
            generation: 0,
            location: std::fs::read(data_dir().join("last.json"))
                .ok()
                .and_then(|bytes| serde_json::from_slice::<PathBuf>(&bytes).ok())
                .filter(|p| p.exists()),
            show_library: false,
        };
        match initial {
            cli::Launch::Path(path) => desk.open(path, cx),
            cli::Launch::Book(path) => desk.open_book(path, cx),
            cli::Launch::Folder(path) => desk.collection(path, cx),
            cli::Launch::Library => desk.home(window, cx),
        }
        desk
    }

    fn set_theme(&mut self, theme: Theme, cx: &mut Context<Self>) {
        if *cx.global::<Theme>() == theme {
            return;
        }
        if let Err(error) = theme.save(&data_dir()) {
            self.message = Some(format!("Couldn’t save appearance. {error:#}"));
        }
        cx.set_global(theme);
        if let Some(reader) = &self.reader {
            reader.update(cx, |reader, cx| reader.set_theme(theme, cx));
        }
        self.library.update(cx, |_, cx| cx.notify());
        cx.notify();
    }

    fn home(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.library_view(cx);
        self.library.update(cx, |library, cx| {
            library.browse_all(cx);
            library.focus_search(window, cx)
        });
    }

    fn set_reading_size(&mut self, size: ReadingSize, cx: &mut Context<Self>) {
        if self.show_library || *cx.global::<ReadingSize>() == size {
            return;
        }
        if let Err(error) = size.save(&data_dir()) {
            self.message = Some(format!("Couldn’t save text size. {error:#}"));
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
        self.message = None;
        self.show_library = true;
        cx.notify();
    }
    fn collection(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        self.library_view(cx);
        self.library
            .update(cx, |library, cx| library.add_folder(path, cx));
    }
    fn open(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        if path.is_dir()
            && !path.join("SUMMARY.md").is_file()
            && !path.join("src/SUMMARY.md").is_file()
        {
            self.collection(path, cx);
        } else {
            self.open_book(path, cx);
        }
    }
    fn open_book(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        self.open_at(path, None, cx)
    }
    fn open_at(
        &mut self,
        path: PathBuf,
        passage: Option<library::Passage>,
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
            self.message = None;
            cx.notify();
            return;
        }
        self.generation += 1;
        let generation = self.generation;
        self.message = Some(format!(
            "Opening {}…",
            path.file_name().unwrap_or_default().to_string_lossy()
        ));
        let loading = cx.background_executor().spawn(async move {
            // A work whose file is in storage and not on this machine is fetched first.
            book::load_for_reader(&storage::ensure_local(&path)?)
        });
        cx.spawn(async move |this, cx| {
            let result = loading.await;
            let _ = this.update(cx, |this, cx| {
                if generation != this.generation {
                    return;
                }
                match result {
                    Ok(book) => {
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
                            },
                        ));
                        this.reader = Some(reader);
                        this.show_library = false;
                        this.message = None;
                        this.library
                            .update(cx, |library, cx| library.add_file(path, cx));
                    }
                    Err(e) => {
                        this.message = Some(format!("Couldn’t open this book. {e:#}"));
                    }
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
                    "Add collection"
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
                Ok(Err(err)) => {
                    this.message = Some(err.to_string());
                    cx.notify()
                }
                _ => {}
            });
        })
        .detach();
    }
}

fn action_chip(id: &'static str, text: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .px_3()
        .py_1()
        .cursor_pointer()
        .rounded_sm()
        .text_size(px(13.))
        .hover(|style| style.bg(rgb(0xf1eee8)))
        .child(text)
}

impl Render for Desk {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.global::<Theme>();
        let colors = theme.palette();
        let mut appearance = div()
            .flex()
            .mr_3()
            .border_1()
            .border_color(rgb(colors.rule));
        for (value, label) in [(Theme::DataDeck, "DataDeck"), (Theme::Serif, "Serif")] {
            let selected = theme == value;
            appearance = appearance.child(
                div()
                    .id(label)
                    .px_2()
                    .py_1()
                    .text_size(px(12.))
                    .font_family(if value == Theme::Serif {
                        "Georgia"
                    } else {
                        "IBM Plex Mono"
                    })
                    .bg(rgb(if selected { colors.ink } else { colors.paper }))
                    .text_color(rgb(if selected { 0xffffff } else { colors.muted }))
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| this.set_theme(value, cx)))
                    .child(label),
            );
        }
        let size = *cx.global::<ReadingSize>();
        let size_button =
            |id: &'static str, label: &'static str, steps: i8, cx: &mut Context<Self>| {
                let enabled = size.adjusted(steps) != size;
                div()
                    .id(id)
                    .px_2()
                    .py_1()
                    .text_size(px(15.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(if enabled { colors.ink } else { colors.muted }))
                    .when(enabled, |d| {
                        d.cursor_pointer()
                            .hover(move |s| s.bg(rgb(colors.hover)))
                            .on_click(cx.listener(move |desk, _, _, cx| {
                                desk.adjust_reading_size(steps, cx)
                            }))
                    })
                    .child(label)
            };
        let size_control = div()
            .flex()
            .items_center()
            .mr_3()
            .border_1()
            .border_color(rgb(colors.rule))
            .child(size_button("decrease-size", "A−", -1, cx))
            .child(
                div()
                    .text_size(px(12.))
                    .font_family("IBM Plex Mono")
                    .text_color(rgb(colors.muted))
                    .child(size.0.to_string()),
            )
            .child(size_button("increase-size", "A+", 1, cx));
        let bar = div()
            .h(px(45.))
            .flex_none()
            .pl(px(84.))
            .pr_4()
            .flex()
            .items_center()
            .border_b_1()
            .border_color(rgb(colors.rule))
            .bg(rgb(colors.paper))
            .child(
                div()
                    .id("home")
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .px_1()
                    .py_1()
                    .rounded_sm()
                    .hover(move |d| d.bg(rgb(colors.hover)))
                    .on_click(cx.listener(|this, _, w, cx| this.home(w, cx)))
                    .child(div().h(px(16.)).w(px(4.)).mr_2().bg(rgb(colors.accent)))
                    .font_family("IBM Plex Mono")
                    .text_size(px(15.))
                    .child("Leafdesk"),
            )
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .window_control_area(WindowControlArea::Drag),
            )
            .when(!self.show_library && self.reader.is_some(), |bar| {
                bar.child(size_control)
            })
            .child(appearance)
            .when(self.show_library && self.location.is_none(), |bar| {
                bar.child(action_chip("sample", "Read sample").on_click(cx.listener(
                    |this, _, _, cx| {
                        if let Ok(path) = example() {
                            this.open_book(path, cx)
                        }
                    },
                )))
            })
            .when(self.show_library && self.location.is_some(), |bar| {
                bar.child(
                    action_chip("return", "Resume reading").on_click(cx.listener(
                        |this, _, _, cx| {
                            if let Some(path) = this.location.clone() {
                                this.open_book(path, cx)
                            }
                        },
                    )),
                )
            })
            .child(
                action_chip("open", "Open file…")
                    .on_click(cx.listener(|this, _, _, cx| this.pick(false, false, cx))),
            );
        let mut root =
            div()
                .id("desk")
                .track_focus(&self.focus)
                .flex()
                .flex_col()
                .size_full()
                .font_family("IBM Plex Sans")
                .bg(rgb(colors.paper))
                .text_color(rgb(colors.ink))
                .on_drop(cx.listener(|this, paths: &ExternalPaths, _, cx| {
                    if this.show_library {
                        this.library
                            .update(cx, |v, cx| v.capture_drops(paths.paths(), cx));
                    } else if let Some(path) = paths.paths().first() {
                        this.open(path.clone(), cx);
                    }
                }))
                .on_action(cx.listener(|this, _: &library::CapturePaste, _, cx| {
                    if this.show_library {
                        this.library.update(cx, |v, cx| v.paste_source(cx));
                    } else {
                        cx.propagate();
                    }
                }))
                .on_action(cx.listener(|this, _: &OpenFile, _, cx| this.pick(false, false, cx)))
                .on_action(cx.listener(|this, _: &AddFolder, _, cx| this.pick(true, false, cx)))
                .on_action(cx.listener(|this, _: &OpenFolderBook, _, cx| this.pick(true, true, cx)))
                .on_action(cx.listener(|this, _: &ShowLibrary, w, cx| this.home(w, cx)))
                .on_action(cx.listener(|this, _: &IncreaseReadingSize, _, cx| {
                    this.adjust_reading_size(1, cx)
                }))
                .on_action(cx.listener(|this, _: &DecreaseReadingSize, _, cx| {
                    this.adjust_reading_size(-1, cx)
                }))
                .on_action(cx.listener(|this, _: &ResetReadingSize, _, cx| {
                    this.set_reading_size(ReadingSize(ReadingSize::DEFAULT), cx)
                }))
                .on_action(cx.listener(|this, _: &Sample, _, cx| {
                    if let Ok(path) = example() {
                        this.open_book(path, cx)
                    }
                }))
                .child(bar);
        if let Some(message) = &self.message {
            root = root.child(
                div()
                    .px_5()
                    .py_2()
                    .text_size(px(13.))
                    .child(message.clone()),
            );
        }
        if self.show_library {
            root = root.child(div().flex_1().min_h_0().child(self.library.clone()));
        } else if let Some(reader) = &self.reader {
            root = root.child(div().flex_1().min_h_0().child(reader.clone()));
        }
        root
    }
}

fn main() {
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
            .add_fonts(vec![
                Cow::Borrowed(include_bytes!("../assets/fonts/IBMPlexSans-Regular.ttf")),
                Cow::Borrowed(include_bytes!("../assets/fonts/IBMPlexSans-SemiBold.ttf")),
                Cow::Borrowed(include_bytes!("../assets/fonts/IBMPlexMono-Regular.ttf")),
            ])
            .expect("load bundled typefaces");
        cx.set_global(Theme::load(&data_dir()));
        cx.set_global(ReadingSize::load(&data_dir()));
        library::bind_keys(cx);
        cx.bind_keys([
            KeyBinding::new("secondary-v", library::CapturePaste, Some("!LeafdeskQuery")),
            KeyBinding::new("secondary-o", OpenFile, None),
            KeyBinding::new("secondary-shift-o", AddFolder, None),
            KeyBinding::new("secondary-l", ShowLibrary, None),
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
                    MenuItem::action("Add Library Folder…", AddFolder),
                    MenuItem::action("Read Markdown Folder as Book…", OpenFolderBook),
                    MenuItem::action("Open Sample Book", Sample),
                    MenuItem::action("Close Window", CloseWindow),
                ],
            },
            Menu {
                name: "View".into(),
                items: vec![
                    MenuItem::action("Library", ShowLibrary),
                    MenuItem::action("Increase text size", IncreaseReadingSize),
                    MenuItem::action("Decrease text size", DecreaseReadingSize),
                    MenuItem::action("Default text size", ResetReadingSize),
                ],
            },
        ]);
        cx.on_window_closed(|cx| {
            if cx.windows().is_empty() {
                cx.quit()
            }
        })
        .detach();
        let bounds = Bounds::centered(None, size(px(1080.), px(760.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(620.), px(420.))),
                titlebar: Some(TitlebarOptions {
                    title: Some("Leafdesk".into()),
                    appears_transparent: true,
                    traffic_light_position: Some(point(px(15.), px(15.))),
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
