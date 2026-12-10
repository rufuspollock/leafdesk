mod field;
mod index;
use field::{QueryEvent, QueryField};
use gpui::{
    App, Context, Div, Entity, EventEmitter, Focusable, FontWeight, KeyBinding, PathPromptOptions,
    Stateful, Task, Window, actions, div, prelude::*, px, rgb, uniform_list,
};
use index::SearchHit;
pub use index::{Passage, index_path, search};
use std::collections::VecDeque;
use std::ops::Range;
use std::path::{Path, PathBuf};

pub struct OpenBook(pub PathBuf, pub Option<Passage>);
actions!(leafdesk_library, [FocusSearch]);

pub fn bind_keys(cx: &mut App) {
    field::bind(cx);
    cx.bind_keys([KeyBinding::new(
        "secondary-f",
        FocusSearch,
        Some("LeafdeskLibrary"),
    )]);
}

const PAGE: usize = 250;

pub struct Library {
    field: Entity<QueryField>,
    roots: Vec<PathBuf>,
    selected: Option<PathBuf>,
    hits: Vec<SearchHit>,
    limit: usize,
    more: bool,
    query: String,
    status: Option<String>,
    indexing: Option<PathBuf>,
    progress: Option<(usize, usize)>,
    pending: VecDeque<(PathBuf, bool)>,
    read_task: Option<Task<()>>,
    initial_load: bool,
    pending_submit: bool,
}
impl EventEmitter<OpenBook> for Library {}

impl Library {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let field = cx.new(QueryField::new);
        cx.subscribe(&field, |this, _, event, cx| match event {
            QueryEvent::Change(query) => {
                this.query = query.clone();
                this.limit = PAGE;
                this.pending_submit = false;
                this.read(cx);
            }
            QueryEvent::Submit => {
                if this.read_task.is_some() {
                    this.pending_submit = true;
                } else {
                    this.open_first(cx);
                }
            }
        })
        .detach();
        let mut library = Self {
            field,
            roots: Vec::new(),
            selected: None,
            hits: Vec::new(),
            limit: PAGE,
            more: false,
            query: String::new(),
            status: None,
            indexing: None,
            progress: None,
            pending: VecDeque::new(),
            read_task: None,
            initial_load: true,
            pending_submit: false,
        };
        library.read(cx);
        library
    }
    fn open_first(&self, cx: &mut Context<Self>) {
        if let Some(hit) = self.hits.first() {
            cx.emit(OpenBook(hit.path.clone(), hit.passage.clone()));
        }
    }
    pub fn focus_search(&self, window: &mut Window, cx: &App) {
        window.focus(&self.field.read(cx).focus_handle(cx));
    }
    fn read(&mut self, cx: &mut Context<Self>) {
        let query = self.query.clone();
        let limit = self.limit;
        let root = self.selected.clone();
        let work = cx.background_executor().spawn(async move {
            let conn = index::connect()?;
            anyhow::Ok((
                index::results(&conn, &query, root.as_deref(), Some(limit + 1))?,
                index::roots(&conn)?,
            ))
        });
        self.read_task = Some(cx.spawn(async move |this, cx| {
            let loaded = work.await;
            let _ = this.update(cx, |this, cx| {
                this.read_task = None;
                match loaded {
                    Ok((mut hits, roots)) => {
                        this.more = hits.len() > limit;
                        hits.truncate(limit);
                        this.roots = roots
                            .iter()
                            .filter(|(_, directory)| *directory)
                            .map(|(p, _)| p.clone())
                            .collect();
                        this.hits = hits;
                        if this.initial_load {
                            this.initial_load = false;
                            for (path, collection) in roots {
                                this.queue(path, collection);
                            }
                            this.advance(cx);
                        }
                        if this.pending_submit {
                            this.pending_submit = false;
                            this.open_first(cx);
                        }
                    }
                    Err(e) => {
                        this.initial_load = false;
                        this.status = Some(format!("Couldn't read the library index · {e}"));
                    }
                }
                cx.notify();
            });
        }));
    }
    fn queue(&mut self, path: PathBuf, collection: bool) {
        if self.indexing.as_ref() != Some(&path)
            && !self.pending.contains(&(path.clone(), collection))
        {
            self.pending.push_back((path, collection));
        }
    }
    fn advance(&mut self, cx: &mut Context<Self>) {
        if self.indexing.is_some() {
            return;
        }
        let Some((path, collection)) = self.pending.pop_front() else {
            return;
        };
        self.indexing = Some(path.clone());
        let (progress_tx, progress_rx) = async_channel::bounded(1);
        let job = cx.background_executor().spawn(async move {
            index::index_as(&mut index::connect()?, &path, collection, |i, total| {
                let _ = progress_tx.try_send((i, total));
            })
        });
        cx.spawn(async move |this, cx| {
            while let Ok(progress) = progress_rx.recv().await {
                let _ = this.update(cx, |this, cx| {
                    this.progress = Some(progress);
                    this.read(cx);
                    cx.notify();
                });
            }
            let outcome = job.await;
            let _ = this.update(cx, |this, cx| {
                this.indexing = None;
                this.progress = None;
                match outcome {
                    Ok(errors) if !errors.is_empty() => {
                        this.status = Some(format!(
                            "{} file(s) could not be indexed · {}",
                            errors.len(),
                            errors[0]
                        ))
                    }
                    Err(error) => this.status = Some(format!("{error:#}")),
                    _ => {}
                }
                this.read(cx);
                this.advance(cx);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
    pub fn add_folder(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        self.status = None;
        self.selected = Some(path.canonicalize().unwrap_or_else(|_| path.clone()));
        self.hits.clear();
        self.queue(path, true);
        self.advance(cx);
    }
    pub fn add_file(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        self.queue(path, false);
        self.advance(cx);
    }
    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        self.status = None;
        self.initial_load = true;
        self.read(cx);
    }
    fn choose(&mut self, path: Option<PathBuf>, cx: &mut Context<Self>) {
        self.selected = path;
        self.limit = PAGE;
        self.pending_submit = false;
        self.read(cx);
        cx.notify();
    }
    fn picker(&mut self, folder: bool, cx: &mut Context<Self>) {
        let selection = cx.prompt_for_paths(PathPromptOptions {
            files: !folder,
            directories: folder,
            multiple: false,
            prompt: Some(
                if folder {
                    "Add collection"
                } else {
                    "Open book"
                }
                .into(),
            ),
        });
        cx.spawn(async move |this, cx| {
            let result = selection.await;
            let _ = this.update(cx, |this, cx| match result {
                Ok(Ok(Some(mut p))) => {
                    if let Some(path) = p.pop() {
                        if folder {
                            this.add_folder(path, cx);
                        } else {
                            cx.emit(OpenBook(path, None));
                        }
                    }
                }
                Ok(Err(e)) => {
                    this.status = Some(e.to_string());
                    cx.notify();
                }
                _ => {}
            });
        })
        .detach();
    }

    fn filter(
        &self,
        id: usize,
        label: String,
        path: Option<PathBuf>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let colors = cx.global::<crate::Theme>().palette();
        let active = path == self.selected;
        div()
            .id(("collection", id))
            .tab_index(0)
            .cursor_pointer()
            .flex_shrink_0()
            .px_3()
            .py_2()
            .border_b_2()
            .border_color(rgb(if active { colors.accent } else { colors.paper }))
            .text_size(px(13.))
            .font_weight(if active {
                FontWeight::SEMIBOLD
            } else {
                FontWeight::NORMAL
            })
            .text_color(rgb(if active { colors.ink } else { colors.muted }))
            .hover(move |s| s.bg(rgb(colors.hover)))
            .child(label)
            .on_click(cx.listener(move |this, _, _, cx| this.choose(path.clone(), cx)))
    }
    fn row(&self, i: usize, cx: &mut Context<Self>) -> Stateful<Div> {
        let colors = cx.global::<crate::Theme>().palette();
        let hit = &self.hits[i];
        let path = hit.path.clone();
        let passage = hit.passage.clone();
        let details = if !self.query.is_empty() && !hit.snippet.is_empty() {
            hit.snippet.clone()
        } else {
            let parent = path
                .parent()
                .and_then(Path::file_name)
                .and_then(|s| s.to_str())
                .unwrap_or("");
            if hit.author.is_empty() {
                parent.to_owned()
            } else {
                format!("{}  ·  {}", hit.author, parent)
            }
        };
        div()
            .id(("work", i))
            .tab_index(0)
            .cursor_pointer()
            .h(px(73.))
            .w_full()
            .flex()
            .items_center()
            .gap_4()
            .px_3()
            .border_b_1()
            .border_color(rgb(colors.rule))
            .hover(move |row| row.bg(rgb(colors.hover)))
            .child(
                div()
                    .w(px(52.))
                    .flex_shrink_0()
                    .font_family("Menlo")
                    .text_size(px(10.))
                    .text_color(rgb(colors.accent))
                    .child(hit.format.to_uppercase()),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .truncate()
                            .font_family(colors.heading)
                            .text_size(px(20.))
                            .child(hit.title.clone()),
                    )
                    .child(
                        div()
                            .truncate()
                            .text_size(px(12.))
                            .text_color(rgb(colors.muted))
                            .child(details),
                    ),
            )
            .on_click(
                cx.listener(move |_, _, _, cx| cx.emit(OpenBook(path.clone(), passage.clone()))),
            )
    }
}
fn button(id: &'static str, label: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .tab_index(0)
        .px_3()
        .py_2()
        .border_1()
        .border_color(rgb(0xc7c0b5))
        .bg(rgb(0xffffff))
        .cursor_pointer()
        .text_size(px(13.))
        .hover(|s| s.bg(rgb(0xf2eee6)))
        .child(label)
}
fn leaf_name(path: &Path) -> String {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
        .into_owned()
}

impl Render for Library {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.global::<crate::Theme>().palette();
        let count = self.hits.len();
        let filtered = !self.query.trim().is_empty();
        let count_text = if self.more {
            format!(
                "First {count} {}",
                if filtered { "matches" } else { "works" }
            )
        } else {
            format!(
                "{} {}",
                count,
                match (filtered, count) {
                    (true, 1) => "match",
                    (true, _) => "matches",
                    (false, 1) => "work",
                    _ => "works",
                }
            )
        };
        let empty = count == 0 && !self.initial_load && self.indexing.is_none();
        let mut filters = div()
            .id("collections")
            .w_full()
            .flex()
            .overflow_x_scroll()
            .border_b_1()
            .border_color(rgb(colors.rule))
            .child(self.filter(0, "All works".into(), None, cx));
        for (i, p) in self.roots.iter().enumerate() {
            filters = filters.child(self.filter(i + 1, leaf_name(p), Some(p.clone()), cx));
        }
        let status = self
            .indexing
            .as_ref()
            .map(|p| match self.progress {
                Some((n, total)) => format!("Indexing {} · {n}/{total}", leaf_name(p)),
                None => format!("Indexing {}…", leaf_name(p)),
            })
            .or_else(|| self.status.clone());
        let actions = div()
            .flex()
            .gap_2()
            .child(
                button("refresh-collection", "Refresh")
                    .on_click(cx.listener(|s, _, _, cx| s.refresh(cx))),
            )
            .child(
                button("add-collection", "Add folder")
                    .on_click(cx.listener(|s, _, _, cx| s.picker(true, cx))),
            );
        let heading = div()
            .flex()
            .items_center()
            .justify_between()
            .gap_2()
            .pb_4()
            .child(
                div()
                    .text_size(px(38.))
                    .font_family(colors.heading)
                    .child("Library"),
            )
            .child(actions);
        let counts = div()
            .flex()
            .items_center()
            .gap_3()
            .py_2()
            .min_h(px(39.))
            .text_size(px(11.))
            .font_family("Menlo")
            .text_color(rgb(colors.muted))
            .child(count_text)
            .when(self.more, |row| {
                row.child(button("more-results", "Show more").on_click(cx.listener(
                    |s, _, _, cx| {
                        s.limit += PAGE;
                        s.read(cx);
                    },
                )))
            })
            .when_some(status, |row, text| {
                row.child(
                    div()
                        .flex_1()
                        .truncate()
                        .text_color(rgb(colors.accent))
                        .child(text),
                )
            });
        let mut surface = div()
            .key_context("LeafdeskLibrary")
            .on_action(cx.listener(|s, _: &FocusSearch, w, cx| s.focus_search(w, cx)))
            .flex()
            .flex_col()
            .size_full()
            .min_h_0()
            .min_w_0()
            .bg(rgb(colors.paper))
            .text_color(rgb(colors.ink))
            .px(px(40.))
            .py(px(26.))
            .child(heading)
            .child(self.field.clone())
            .child(div().pt_4().child(filters))
            .child(counts);
        if count > 0 {
            let list = uniform_list(
                "work-list",
                count,
                cx.processor(|s, range: Range<usize>, _, cx| range.map(|i| s.row(i, cx)).collect()),
            )
            .flex_1()
            .min_h_0();
            surface = surface.child(list);
        } else if empty {
            let heading = if filtered {
                "No matching works"
            } else if self.selected.is_some() {
                "No works in this collection"
            } else {
                "Open your first book"
            };
            let hint = if filtered {
                "Try a title, an author, or a few words from the text."
            } else {
                "Drop an EPUB, Markdown file, or PDF here, or add a folder as a collection."
            };
            let open = button("open-book-library", "Open book…")
                .on_click(cx.listener(|s, _, _, cx| s.picker(false, cx)));
            let message = div()
                .pt(px(38.))
                .border_t_1()
                .border_color(rgb(colors.rule))
                .child(
                    div()
                        .font_family(colors.heading)
                        .text_size(px(27.))
                        .child(heading),
                )
                .child(
                    div()
                        .pt_2()
                        .text_size(px(15.))
                        .text_color(rgb(colors.muted))
                        .child(hint),
                )
                .when(!filtered, |s| s.child(div().flex().pt_4().child(open)));
            surface = surface.child(message);
        }
        surface
    }
}
