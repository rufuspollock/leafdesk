//! The library: folders down the left, every book in them, the selected book's margin on the
//! right, and the find bar over all of it. Drawn to docs/design/mockups/library.html and
//! adding.html. The index, capture and import engines live in the modules below and are
//! untouched by how this is drawn.
#[cfg(target_os = "macos")]
mod browser_drop;
#[cfg(any(target_os = "linux", target_os = "windows"))]
mod clipboard_files;
mod field;
pub use leafdesk_core::library::{
    capture, collections as filing, covers, details, identifiers, index, titles,
};
mod offers;
mod parts;
mod sheet;
use crate::book;
use crate::ui::{Skin, count, here, hsl, tilde};
use field::{QueryEvent, QueryField};
use gpui::{
    App, ClickEvent, Context, Div, Entity, EventEmitter, ExternalPaths, FocusHandle, Focusable,
    FontWeight, KeyBinding, PathPromptOptions, ScrollHandle, ScrollStrategy, SharedString,
    Stateful, Task, UniformListScrollHandle, Window, actions, div, point, prelude::*, px, relative,
    rgb, uniform_list,
};
use index::SearchHit;
pub use index::{Passage, Shelf, Tally, forget_path, index_path, search};
use leafdesk_core::RealPath as _;
use leafdesk_core::THIS_COMPUTER;
use std::collections::VecDeque;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const REVEAL_HINT: &str = if cfg!(target_os = "macos") {
    "⌘↵ Show in Finder"
} else if cfg!(windows) {
    "Ctrl ↵ Show in File Explorer"
} else {
    "Ctrl ↵ Show in Files"
};

#[derive(Debug, Clone, PartialEq)]
enum SourceInput {
    Url(String),
    File(PathBuf),
    Markdown(String),
}

fn source_input(text: &str) -> Option<SourceInput> {
    let text = text.trim();
    if let Some(url) = identifiers::source_url(text) {
        return Some(SourceInput::Url(url));
    }
    let path = if let Some(relative) = text.strip_prefix("~/") {
        dirs::home_dir()?.join(relative)
    } else if let Ok(url) = url::Url::parse(text)
        && url.scheme() == "file"
    {
        url.to_file_path().ok()?
    } else {
        PathBuf::from(text)
    };
    (path.is_absolute() && path.exists()).then_some(SourceInput::File(path))
}
/// Book files copied in Finder or a browser, if that is what the clipboard holds.
fn clipboard_files() -> Option<Vec<SourceInput>> {
    #[cfg(target_os = "macos")]
    let files = browser_drop::clipboard_files();
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    let files = clipboard_files::read();
    (!files.is_empty()).then(|| files.into_iter().map(SourceInput::File).collect())
}
fn pasted_text(text: &str) -> Option<Vec<SourceInput>> {
    let mut lines = text.trim().lines();
    if lines
        .next()
        .and_then(|line| line.strip_prefix("# "))
        .is_some_and(|s| !s.trim().is_empty())
        && lines.any(|line| !line.trim().is_empty())
    {
        return Some(vec![SourceInput::Markdown(text.to_owned())]);
    }
    let inputs = text
        .lines()
        .filter(|s| !s.trim().is_empty())
        .map(source_input)
        .collect::<Option<Vec<_>>>()?;
    (!inputs.is_empty()).then_some(inputs)
}
/// What a pasted line is, in the reader's words.
fn kind_of(text: &str, input: &SourceInput) -> (&'static str, &'static str) {
    match input {
        SourceInput::File(path) if path.is_dir() => ("a folder", "Add this folder"),
        SourceInput::File(_) => ("a file", "Add this file"),
        SourceInput::Markdown(_) => ("Markdown", "Add this text"),
        SourceInput::Url(_) => {
            let text = text.trim();
            if identifiers::isbn(text).is_some() {
                ("an ISBN", "Add the book with this ISBN")
            } else if text.starts_with("10.") || text.to_ascii_lowercase().contains("doi") {
                ("a DOI", "Add the paper with this DOI")
            } else {
                ("a link", "Add what is at this link")
            }
        }
    }
}

/// A book to open: what to read, where in it, and its title for the opening page.
pub struct OpenBook(pub PathBuf, pub Option<Passage>, pub String);
/// The find bar closed without opening anything.
pub struct FindClosed;
actions!(
    leafdesk_library,
    [
        CapturePaste,
        Up,
        Down,
        OpenChosen,
        Reveal,
        Dismiss,
        ListView,
        CoversView,
        FileChosen
    ]
);

pub fn bind_keys(cx: &mut App) {
    field::bind(cx);
    let library = Some("LeafdeskLibrary");
    cx.bind_keys([
        KeyBinding::new("up", Up, library),
        KeyBinding::new("down", Down, library),
        KeyBinding::new(
            "enter",
            OpenChosen,
            Some("LeafdeskLibrary && !LeafdeskQuery"),
        ),
        KeyBinding::new("secondary-enter", Reveal, library),
        KeyBinding::new("escape", Dismiss, Some("LeafdeskLibrary && !LeafdeskQuery")),
        KeyBinding::new("secondary-1", ListView, library),
        KeyBinding::new("secondary-2", CoversView, library),
        KeyBinding::new("alt-enter", FileChosen, library),
    ]);
}

const PAGE: usize = 5000;
/// How many books the home screen offers to carry on with.
const RECENT: usize = 5;
/// The width of the home screen's column.
const COLUMN: f32 = 620.;
const PINS: &str = "pins.json";
/// How the window was left: whether the sidebar is out.
const LAYOUT: &str = "layout.json";
/// The home column grows with the window, between these.
const COLUMN_MAX: f32 = 980.;

fn read_side_open() -> bool {
    std::fs::read(crate::data_dir().join(LAYOUT))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok())
        .and_then(|v| v.get("sidebar").and_then(|b| b.as_bool()))
        .unwrap_or(false)
}

/// The collection being filed into, by key: remembered so a batch can go on after a restart.
const FILING: &str = "filing.json";
fn read_filing() -> Option<String> {
    std::fs::read(crate::data_dir().join(FILING))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
}
/// Whether two paths name the same record: collection pages and the index may spell the
/// library folder differently, but a record's file name is its own.
fn same_record(a: &Path, b: &Path) -> bool {
    a.file_name() == b.file_name()
}

fn read_pins() -> Vec<String> {
    std::fs::read(crate::data_dir().join(PINS))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}
const SIDEBAR: f32 = 216.;
const MARGIN: f32 = 300.;
const ROW: f32 = 70.;

#[derive(Clone, Copy, PartialEq)]
enum View {
    List,
    Covers,
}

/// An imported Zotero collection: a page in the library's `Collections` folder.
#[derive(Clone)]
struct Collection {
    name: String,
    /// The name of the file in the library's `collections` folder: what a pin remembers.
    key: String,
    /// The collection's page, where filing adds a work.
    page: PathBuf,
    works: Vec<PathBuf>,
}

/// Choosing the collection to file a book in: a name to type, matching collections below,
/// and a new one made from the name when none matches.
struct Picker {
    field: Entity<QueryField>,
    query: String,
    record: PathBuf,
    title: String,
}

/// How many matches the find bar lists; more than this, and the words need to say more.
const FOUND_AT_MOST: usize = 100;

/// What the find bar is showing.
#[derive(Default)]
struct Find {
    query: String,
    /// The words were looked for: Return was pressed on them as they stand.
    asked: bool,
    /// Collections whose names match, by their place in `Library::collections`. Listed first.
    sets: Vec<usize>,
    hits: Vec<SearchHit>,
    /// How many works match, when that is more than are listed.
    total: usize,
    picked: usize,
    scroll: ScrollHandle,
    took: Option<Duration>,
    /// The query is something to add, not something to look for.
    offer: Option<(SourceInput, &'static str, &'static str)>,
}

/// One line at the foot, only while something is happening and for five seconds after.
struct Status {
    parts: Vec<(String, bool)>,
    busy: bool,
}

pub struct Library {
    field: Entity<QueryField>,
    focus: FocusHandle,
    /// Take the keyboard back at the next draw: the find bar closed, or the book did.
    refocus: bool,
    #[cfg(target_os = "macos")]
    drop_installed: bool,
    /// The home screen is showing: search, the books being read, the collections. The full
    /// list is one step behind it.
    home: bool,
    /// The books opened most recently, for the home screen.
    recent: Vec<SearchHit>,
    /// The collections kept at hand on the home screen, by key.
    pins: Vec<String>,
    /// The sidebar is out: the way between home, the shelves and the collections. Hidden
    /// until asked for, then remembered.
    side_open: bool,
    /// How wide the home column is in this window.
    column: f32,
    shelf: Shelf,
    view: View,
    hits: Vec<SearchHit>,
    tally: Tally,
    collections: Vec<Collection>,
    more_collections: bool,
    chosen: Option<PathBuf>,
    latest: Vec<(String, String)>,
    /// The chosen book's other files, elsewhere on disk: the same bytes, or likely the same book.
    others: Vec<index::OtherFile>,
    find: Option<Find>,
    find_task: Option<Task<()>>,
    status: Option<Status>,
    status_turn: u64,
    indexing: Option<PathBuf>,
    progress: Option<(usize, usize)>,
    pending: VecDeque<(PathBuf, bool)>,
    read_task: Option<Task<()>>,
    initial_load: bool,
    scroll: UniformListScrollHandle,
    sheet: Option<sheet::Sheet>,
    receipt: Option<sheet::Receipt>,
    /// The records waiting in Unfiled, so the margin can offer to take one out.
    unfiled: std::collections::HashSet<PathBuf>,
    /// The newest few waiting in Unfiled, for the home screen.
    arrivals: Vec<SearchHit>,
    /// The collection being filed into, by key; ⌥↵ and the margin's button add to it.
    filing: Option<String>,
    picker: Option<Picker>,
    /// Books in Downloads that could be added, newest first. Offered, never added by themselves.
    downloads: Vec<leafdesk_core::library::downloads::Offer>,
    offers: Option<offers::Offers>,
}
impl EventEmitter<OpenBook> for Library {}
impl EventEmitter<FindClosed> for Library {}
impl Focusable for Library {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

fn leaf_name(path: &Path) -> String {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
        .into_owned()
}
/// The folder dropped and pasted things are saved to. An ordinary folder.
fn inbox() -> Option<PathBuf> {
    capture::vault_root().ok()
}
/// A folder by its own name. The managed folder's records are shown as the LeafDesk library:
/// everything LeafDesk keeps. New arrivals wait in Unfiled, a shelf of their own.
fn folder_name(path: &Path) -> String {
    if inbox().is_some_and(|root| {
        crate::library::capture::folder(&root, crate::library::capture::SOURCES) == path
    }) {
        "LeafDesk library".into()
    } else {
        leaf_name(path)
    }
}
fn folder_path(path: &Path) -> String {
    match inbox() {
        Some(root)
            if crate::library::capture::folder(&root, crate::library::capture::SOURCES) == path =>
        {
            tilde(&root)
        }
        _ => tilde(path),
    }
}
fn format_name(format: &str) -> &str {
    match format {
        "Markdown" => "Markdown",
        "EPUB" => "EPUB",
        "PDF" => "PDF",
        other => other,
    }
}
fn read_collections(root: &Path) -> Vec<Collection> {
    let mut found = Vec::new();
    let Ok(entries) = std::fs::read_dir(crate::library::capture::folder(
        &root,
        crate::library::capture::COLLECTIONS,
    )) else {
        return found;
    };
    let link = regex::Regex::new(r"\[\[([^\]|]+)\|").unwrap();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().is_none_or(|e| e != "md") {
            continue;
        }
        let Ok(page) = std::fs::read_to_string(&path) else {
            continue;
        };
        // The path says where it sat in Zotero, as in `investing / Buffet`.
        let field = |key: &str| page.lines().find_map(|l| l.strip_prefix(key));
        let name = field("path: ")
            .or(field("title: "))
            .map(|t| t.trim().trim_matches(['"', '\'']).to_owned())
            .unwrap_or_else(|| leaf_name(&path.with_extension("")));
        let works = page
            .split_once("\n## Works\n")
            .map(|(_, list)| {
                link.captures_iter(list)
                    .map(|c| {
                        crate::library::capture::folder(&root, crate::library::capture::SOURCES)
                            .join(format!("{}.md", &c[1]))
                    })
                    .collect()
            })
            .unwrap_or_default();
        found.push(Collection {
            name,
            key: leaf_name(&path),
            page: path.clone(),
            works,
        });
    }
    found.sort_by_key(|c| c.name.to_lowercase());
    found
}

impl Library {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let field = cx.new(|cx| QueryField::new("Find by title or author", cx));
        cx.subscribe(&field, |this, _, event, cx| match event {
            QueryEvent::Change(query) => this.typed(query.clone(), cx),
            QueryEvent::Capture(inputs) => {
                this.rest_find(cx);
                cx.emit(FindClosed);
                this.capture_inputs(inputs.clone(), cx)
            }
            QueryEvent::Submit => this.accept(false, cx),
            QueryEvent::Cancel => this.close_find(cx),
        })
        .detach();
        let mut library = Self {
            field,
            focus: cx.focus_handle(),
            refocus: true,
            #[cfg(target_os = "macos")]
            drop_installed: false,
            home: true,
            recent: Vec::new(),
            pins: read_pins(),
            side_open: read_side_open(),
            column: COLUMN,
            shelf: Shelf::All,
            view: View::List,
            hits: Vec::new(),
            tally: Tally::default(),
            collections: Vec::new(),
            more_collections: false,
            chosen: None,
            latest: Vec::new(),
            others: Vec::new(),
            find: Some(Find::default()),
            find_task: None,
            status: None,
            status_turn: 0,
            indexing: None,
            progress: None,
            pending: VecDeque::new(),
            read_task: None,
            initial_load: true,
            scroll: UniformListScrollHandle::new(),
            sheet: None,
            receipt: None,
            unfiled: Default::default(),
            arrivals: Vec::new(),
            filing: read_filing(),
            picker: None,
            downloads: Vec::new(),
            offers: None,
        };
        if let Ok(vault) = capture::vault_root() {
            let sources = crate::library::capture::folder(&vault, crate::library::capture::SOURCES);
            if sources.is_dir() {
                library.queue(sources, true);
            }
        }
        library.read(cx);
        library.offer_zotero_once(cx);
        library.watch_downloads(cx);
        library.fill_waiting_details(cx);
        library
    }

    // ---- what the list shows ----
    /// The home screen: the search box has the keyboard, with nothing typed.
    pub fn show_home(&mut self, cx: &mut Context<Self>) {
        self.home = true;
        self.find = Some(Find::default());
        self.find_task = None;
        self.field.update(cx, |field, cx| field.clear(cx));
        self.refocus = true;
        cx.notify();
    }
    /// The full list, on the shelf it was last showing.
    pub fn show_list(&mut self, cx: &mut Context<Self>) {
        self.home = false;
        self.find = None;
        self.find_task = None;
        self.refocus = true;
        cx.notify();
    }
    /// The find bar with nothing in it: open on the home screen, closed over the list.
    fn rest_find(&mut self, cx: &mut Context<Self>) {
        self.find = self.home.then(Find::default);
        self.find_task = None;
        self.field.update(cx, |field, cx| field.clear(cx));
        self.refocus = true;
    }
    pub fn toggle_sidebar(&mut self, cx: &mut Context<Self>) {
        self.side_open = !self.side_open;
        let _ = std::fs::create_dir_all(crate::data_dir());
        let _ = std::fs::write(
            crate::data_dir().join(LAYOUT),
            serde_json::json!({ "sidebar": self.side_open }).to_string(),
        );
        cx.notify();
    }
    /// The small button that slides the sidebar in and out.
    fn side_toggle(&self, skin: &Skin, cx: &mut Context<Self>) -> Stateful<Div> {
        let soft = skin.c.wash_soft;
        div()
            .id("side-toggle")
            .w(px(28.))
            .h(px(28.))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .rounded(skin.r_control)
            .cursor_pointer()
            .hover(move |s| s.bg(rgb(soft)))
            .on_click(cx.listener(|this, _, _, cx| this.toggle_sidebar(cx)))
            .child(
                div()
                    .w(px(16.))
                    .h(px(12.))
                    .rounded(px(2.5))
                    .border(px(1.5))
                    .border_color(rgb(skin.c.quiet))
                    .child(
                        div()
                            .w(px(4.5))
                            .h_full()
                            .border_r(px(1.5))
                            .border_color(rgb(skin.c.quiet)),
                    ),
            )
    }
    fn open_collection(&mut self, at: usize, cx: &mut Context<Self>) {
        let Some(c) = self.collections.get(at) else {
            return;
        };
        let shelf = Shelf::Set(c.name.clone(), c.works.clone());
        self.show_list(cx);
        self.choose_shelf(shelf, cx);
    }
    fn pin(&mut self, key: String, cx: &mut Context<Self>) {
        match self.pins.iter().position(|k| *k == key) {
            Some(at) => {
                self.pins.remove(at);
            }
            None => self.pins.push(key),
        }
        if let Ok(bytes) = serde_json::to_vec(&self.pins) {
            let _ = std::fs::create_dir_all(crate::data_dir());
            let _ = std::fs::write(crate::data_dir().join(PINS), bytes);
        }
        cx.notify();
    }
    /// The collections in the order the reader meets them: pinned first, as pinned.
    fn pinned(&self) -> Vec<usize> {
        self.pins
            .iter()
            .filter_map(|key| self.collections.iter().position(|c| c.key == *key))
            .collect()
    }
    fn choose_shelf(&mut self, shelf: Shelf, cx: &mut Context<Self>) {
        self.shelf = shelf;
        self.chosen = None;
        self.latest.clear();
        self.scroll.scroll_to_item(0, ScrollStrategy::Top);
        self.read(cx);
        cx.notify();
    }
    /// Records may have arrived from another device: index the library's folders again, as
    /// at launch, and read the shelf.
    pub fn arrived(&mut self, cx: &mut Context<Self>) {
        self.initial_load = true;
        self.read(cx);
    }
    /// Reads the shelf, the counts and the reader's marks again. Called when anything on
    /// disk may have changed: a folder soaked up, a note written, a book opened.
    pub fn take_keys(&mut self, cx: &mut Context<Self>) {
        self.refocus = true;
        cx.notify();
    }
    pub fn read(&mut self, cx: &mut Context<Self>) {
        let shelf = self.shelf.clone();
        let work = cx.background_executor().spawn(async move {
            let conn = index::connect()?;
            index::refresh_marks(&conn)?;
            let collections = inbox()
                .map(|root| read_collections(&root))
                .unwrap_or_default();
            // A collection being shown is read again, so a book filed or taken out shows.
            let shelf = match shelf {
                Shelf::Set(name, works) => {
                    let works = collections
                        .iter()
                        .find(|c| c.name == name)
                        .map_or(works, |c| c.works.clone());
                    Shelf::Set(name, works)
                }
                other => other,
            };
            anyhow::Ok((
                index::shelf(&conn, &shelf, PAGE)?,
                index::tally(&conn)?,
                index::roots(&conn)?,
                collections,
                index::recent(&conn, RECENT)?,
                index::shelf(&conn, &Shelf::Unfiled, usize::MAX)?,
            ))
        });
        self.read_task = Some(cx.spawn(async move |this, cx| {
            let loaded = work.await;
            let _ = this.update(cx, |this, cx| {
                this.read_task = None;
                match loaded {
                    Ok((hits, tally, roots, collections, recent, unfiled)) => {
                        this.recent = recent;
                        this.unfiled = unfiled.iter().map(|h| h.path.clone()).collect();
                        this.arrivals = unfiled.into_iter().take(RECENT).collect();
                        this.hits = hits;
                        this.tally = tally;
                        this.collections = collections;
                        if this.initial_load {
                            this.initial_load = false;
                            for (path, collection) in roots {
                                this.queue(path, collection);
                            }
                            this.advance(cx);
                        }
                        if let Some(chosen) = this.chosen.clone() {
                            this.load_latest(chosen, cx);
                        }
                    }
                    Err(e) => {
                        this.initial_load = false;
                        this.say(format!("Couldn’t read the library index. {e:#}"), cx);
                    }
                }
                cx.notify();
            });
        }));
    }
    /// Take a record out of Unfiled: its front matter loses the flag and the index follows.
    fn mark_filed(&mut self, record: PathBuf, cx: &mut Context<Self>) {
        let job = cx.background_executor().spawn({
            let record = record.clone();
            async move { capture::mark_filed(&record) }
        });
        cx.spawn(async move |this, cx| {
            let outcome = job.await;
            let _ = this.update(cx, |this, cx| {
                match outcome {
                    Ok(()) => {
                        this.unfiled.remove(&record);
                        // The index reads the changed record the way it reads a new one.
                        if let Some(root) = inbox() {
                            let next = (
                                crate::library::capture::folder(
                                    &root,
                                    crate::library::capture::SOURCES,
                                ),
                                true,
                            );
                            if !this.pending.contains(&next) {
                                this.pending.push_back(next);
                            }
                            this.advance(cx);
                        }
                        this.read(cx);
                    }
                    Err(e) => this.say(format!("Couldn’t take that out of Unfiled. {e:#}"), cx),
                }
                cx.notify();
            });
        })
        .detach();
    }
    fn chosen_hit(&self) -> Option<&SearchHit> {
        let chosen = self.chosen.as_ref()?;
        self.hits.iter().find(|h| &h.path == chosen)
    }
    fn choose(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        self.receipt = None;
        self.latest.clear();
        self.others.clear();
        self.chosen = Some(path.clone());
        self.load_latest(path, cx);
        cx.notify();
    }
    fn load_latest(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        let wanted = path.clone();
        let work = cx.background_executor().spawn(async move {
            let others = index::connect()
                .and_then(|conn| index::other_files(&conn, &path))
                .unwrap_or_default();
            (index::latest_notes(&path, 3), others)
        });
        cx.spawn(async move |this, cx| {
            let (latest, others) = work.await;
            let _ = this.update(cx, |this, cx| {
                if this.chosen.as_ref() == Some(&wanted) {
                    this.latest = latest;
                    this.others = others;
                    cx.notify();
                }
            });
        })
        .detach();
    }
    fn step(&mut self, by: isize, cx: &mut Context<Self>) {
        if let Some(find) = self.find.as_mut() {
            let last = (find.sets.len() + find.hits.len()).saturating_sub(1);
            find.picked = find.picked.saturating_add_signed(by).min(last);
            find.scroll.scroll_to_item(find.picked);
            return cx.notify();
        }
        if self.hits.is_empty() {
            return;
        }
        let at = self
            .chosen
            .as_ref()
            .and_then(|c| self.hits.iter().position(|h| &h.path == c));
        let next = match at {
            Some(i) => i.saturating_add_signed(by).min(self.hits.len() - 1),
            None => 0,
        };
        if self.view == View::List {
            self.scroll.scroll_to_item(next, ScrollStrategy::Top);
        }
        self.choose(self.hits[next].path.clone(), cx);
    }
    /// The collection being filed into, while it still exists.
    fn filing_collection(&self) -> Option<&Collection> {
        let key = self.filing.as_ref()?;
        self.collections.iter().find(|c| &c.key == key)
    }
    /// ⌥↵: file the picked search result, or the chosen book, in the working collection.
    fn file_chosen(&mut self, cx: &mut Context<Self>) {
        let hit = match &self.find {
            Some(find) if find.asked || !find.query.trim().is_empty() => find
                .picked
                .checked_sub(find.sets.len())
                .and_then(|i| find.hits.get(i))
                .cloned(),
            _ => self.chosen_hit().cloned(),
        };
        let Some(hit) = hit else { return };
        let Some(c) = self.filing_collection() else {
            return self.say(
                "Choose a collection first: select a book and press Collection… in its margin.",
                cx,
            );
        };
        let key = c.key.clone();
        self.file_into(key, hit.path.clone(), hit.title.clone(), cx);
    }
    /// Open the collection picker for a book, with the cursor in its name field.
    fn open_picker(
        &mut self,
        record: PathBuf,
        title: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let field = cx.new(|cx| QueryField::new("Collection name", cx));
        cx.subscribe(&field, |this, _, event, cx| match event {
            QueryEvent::Change(query) => {
                if let Some(p) = this.picker.as_mut() {
                    p.query = query.clone();
                }
                cx.notify()
            }
            QueryEvent::Submit => this.pick_collection(None, cx),
            QueryEvent::Cancel => {
                this.picker = None;
                this.refocus = true;
                cx.notify()
            }
            QueryEvent::Capture(_) => {}
        })
        .detach();
        window.focus(&field.focus_handle(cx));
        self.picker = Some(Picker {
            field,
            query: String::new(),
            record,
            title,
        });
        cx.notify();
    }
    /// The collections whose names hold the words typed in the picker, the working one first.
    fn picker_matches(&self, query: &str) -> Vec<usize> {
        let wanted = book::find::fold(query.trim());
        let mut order = self.collection_order();
        if let Some(at) = self
            .filing
            .as_ref()
            .and_then(|k| self.collections.iter().position(|c| &c.key == k))
        {
            order.retain(|i| *i != at);
            order.insert(0, at);
        }
        order
            .into_iter()
            .filter(|i| book::find::fold(&self.collections[*i].name).contains(&wanted))
            .take(6)
            .collect()
    }
    /// Return in the picker, or a click on one of its lines: file the book in that collection,
    /// or in a new one named as typed when nothing matches.
    fn pick_collection(&mut self, at: Option<usize>, cx: &mut Context<Self>) {
        let Some(picker) = self.picker.take() else {
            return;
        };
        self.refocus = true;
        let query = picker.query.trim().to_owned();
        let exact = self
            .collections
            .iter()
            .position(|c| c.name.eq_ignore_ascii_case(&query));
        let chosen = at.or(exact).or_else(|| {
            (query.is_empty())
                .then(|| self.picker_matches("").first().copied())
                .flatten()
        });
        match chosen {
            Some(at) => {
                let key = self.collections[at].key.clone();
                self.file_into(key, picker.record, picker.title, cx);
            }
            None if !query.is_empty() => {
                let (record, title) = (picker.record, picker.title);
                let job = cx.background_executor().spawn(async move {
                    let root = capture::vault_root()?;
                    let page = filing::create(&root, &query)?;
                    filing::add(&page, &record, &title)?;
                    anyhow::Ok((leaf_name(&page), record, query))
                });
                cx.spawn(async move |this, cx| {
                    let done = job.await;
                    let _ = this.update(cx, |this, cx| match done {
                        Ok((key, record, name)) => this.filed(key, record, name, cx),
                        Err(e) => this.say(format!("Couldn’t make that collection. {e:#}"), cx),
                    });
                })
                .detach();
            }
            None => {}
        }
        cx.notify();
    }
    /// File a book in a collection and make that the one being filed into.
    fn file_into(&mut self, key: String, record: PathBuf, title: String, cx: &mut Context<Self>) {
        let Some(c) = self.collections.iter().find(|c| c.key == key) else {
            return;
        };
        let (page, name) = (c.page.clone(), c.name.clone());
        let job = cx.background_executor().spawn(async move {
            filing::add(&page, &record, &title)?;
            anyhow::Ok(record)
        });
        cx.spawn(async move |this, cx| {
            let done = job.await;
            let _ = this.update(cx, |this, cx| match done {
                Ok(record) => this.filed(key, record, name, cx),
                Err(e) => this.say(format!("Couldn’t file that. {e:#}"), cx),
            });
        })
        .detach();
    }
    /// A book was filed: remember the collection, move on to the next waiting book when
    /// working through Unfiled, and read the library again.
    fn filed(&mut self, key: String, record: PathBuf, name: String, cx: &mut Context<Self>) {
        if self.filing.as_ref() != Some(&key) {
            let _ = std::fs::create_dir_all(crate::data_dir());
            let _ = std::fs::write(
                crate::data_dir().join(FILING),
                serde_json::to_vec(&key).unwrap_or_default(),
            );
            self.filing = Some(key);
        }
        let title = self
            .hits
            .iter()
            .chain(self.find.iter().flat_map(|f| f.hits.iter()))
            .find(|h| same_record(&h.path, &record))
            .map(|h| h.title.clone())
            .unwrap_or_default();
        self.settle(
            vec![
                ("Filed ".into(), false),
                (title, true),
                (" in ".into(), false),
                (name, true),
                (".".into(), false),
            ],
            cx,
        );
        self.unfiled.retain(|p| !same_record(p, &record));
        if self.shelf == Shelf::Unfiled && self.find.as_ref().is_none_or(|f| !f.asked) {
            if let Some(at) = self.hits.iter().position(|h| same_record(&h.path, &record)) {
                self.hits.remove(at);
                self.chosen = self
                    .hits
                    .get(at.min(self.hits.len().saturating_sub(1)))
                    .map(|h| h.path.clone());
            }
        }
        if let Some(root) = inbox() {
            let next = (
                crate::library::capture::folder(&root, crate::library::capture::SOURCES),
                true,
            );
            if !self.pending.contains(&next) {
                self.pending.push_back(next);
            }
            self.advance(cx);
        }
        self.read(cx);
        cx.notify();
    }
    /// In the margin of a book kept in the LeafDesk library: the collections it is in, a
    /// button to add it to the one being filed into, and the picker for any other.
    fn filing_block(&self, hit: &SearchHit, skin: &Skin, cx: &mut Context<Self>) -> Div {
        let kept = hit
            .path
            .parent()
            .and_then(Path::file_name)
            .is_some_and(|d| d.eq_ignore_ascii_case(crate::library::capture::SOURCES));
        let block = div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .text_size(skin.label(13.))
            .text_color(rgb(skin.c.quiet));
        if !kept {
            return block;
        }
        let print = skin.c.print;
        let faint = skin.c.faint;
        let inside: Vec<&Collection> = self
            .collections
            .iter()
            .filter(|c| c.works.iter().any(|w| same_record(w, &hit.path)))
            .collect();
        let mut block = block;
        if let Some(picker) = &self.picker
            && same_record(&picker.record, &hit.path)
        {
            let soft = skin.c.wash_soft;
            let mut list = div().flex().flex_col();
            let matches = self.picker_matches(&picker.query);
            let typed = picker.query.trim().to_owned();
            for (n, at) in matches.iter().copied().enumerate() {
                let c = &self.collections[at];
                list = list.child(
                    div()
                        .id(("pick", n))
                        .px(px(8.))
                        .py(px(5.))
                        .rounded(skin.r_control)
                        .cursor_pointer()
                        .truncate()
                        .text_color(rgb(print))
                        .when(n == 0, |d| d.bg(rgb(soft)))
                        .hover(move |s| s.bg(rgb(soft)))
                        .child(c.name.clone())
                        .on_click(
                            cx.listener(move |this, _, _, cx| this.pick_collection(Some(at), cx)),
                        ),
                );
            }
            if !typed.is_empty()
                && !self
                    .collections
                    .iter()
                    .any(|c| c.name.eq_ignore_ascii_case(&typed))
            {
                list = list.child(
                    div()
                        .id("pick-new")
                        .px(px(8.))
                        .py(px(5.))
                        .rounded(skin.r_control)
                        .cursor_pointer()
                        .truncate()
                        .text_color(rgb(skin.c.ink))
                        .when(matches.is_empty(), |d| d.bg(rgb(soft)))
                        .hover(move |s| s.bg(rgb(soft)))
                        .child(format!("New collection “{typed}”"))
                        .on_click(
                            cx.listener(move |this, _, _, cx| this.pick_collection(None, cx)),
                        ),
                );
            }
            return block.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .p(px(6.))
                    .rounded(skin.r_control)
                    .border_1()
                    .border_color(rgb(skin.c.rule))
                    .child(div().px(px(4.)).child(picker.field.clone()))
                    .child(list)
                    .child(
                        div()
                            .px(px(8.))
                            .text_size(skin.label(11.5))
                            .text_color(rgb(faint))
                            .child("↵ File here · esc Close"),
                    ),
            );
        }
        if !inside.is_empty() {
            let mut line = div()
                .flex()
                .flex_wrap()
                .gap(px(6.))
                .child(div().text_color(rgb(faint)).child("In"));
            for (n, c) in inside.iter().enumerate() {
                let (key, record) = (c.key.clone(), hit.path.clone());
                line = line.child(
                    div()
                        .id(("in-set", n))
                        .flex()
                        .gap(px(4.))
                        .child(c.name.clone())
                        .child(
                            div()
                                .id(("unfile", n))
                                .cursor_pointer()
                                .text_color(rgb(faint))
                                .hover(move |s| s.text_color(rgb(print)))
                                .child("×")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.unfile(key.clone(), record.clone(), cx)
                                })),
                        ),
                );
            }
            block = block.child(line);
        }
        let mut row = div().flex().items_center().gap(px(10.));
        if let Some(c) = self.filing_collection()
            && !inside.iter().any(|i| i.key == c.key)
        {
            let (key, record, title) = (c.key.clone(), hit.path.clone(), hit.title.clone());
            let mut name: String = c.name.chars().take(24).collect();
            if name.len() < c.name.len() {
                name.push('…');
            }
            row = row.child(
                parts::button(
                    "file-here",
                    format!("Add to {name}"),
                    parts::Kind::Ink,
                    skin,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.file_into(key.clone(), record.clone(), title.clone(), cx)
                })),
            );
        }
        let (record, title) = (hit.path.clone(), hit.title.clone());
        row = row.child(
            div()
                .id("pick-collection")
                .cursor_pointer()
                .hover(move |s| s.text_color(rgb(print)))
                .child(if self.filing.is_some() {
                    "Other collection…"
                } else {
                    "Add to a collection…"
                })
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.open_picker(record.clone(), title.clone(), window, cx)
                })),
        );
        block.child(row)
    }
    /// Take a book out of a collection again, for a slip of the hand.
    fn unfile(&mut self, key: String, record: PathBuf, cx: &mut Context<Self>) {
        let Some(page) = self
            .collections
            .iter()
            .find(|c| c.key == key)
            .map(|c| c.page.clone())
        else {
            return;
        };
        let job = cx
            .background_executor()
            .spawn(async move { filing::remove(&page, &record) });
        cx.spawn(async move |this, cx| {
            let done = job.await;
            let _ = this.update(cx, |this, cx| match done {
                Ok(()) => this.read(cx),
                Err(e) => this.say(format!("Couldn’t take it out. {e:#}"), cx),
            });
        })
        .detach();
    }
    fn open_hit(&self, hit: &SearchHit, cx: &mut Context<Self>) {
        cx.emit(OpenBook(
            hit.reading_path.clone(),
            hit.passage.clone(),
            hit.title.clone(),
        ));
    }

    // ---- the find bar ----
    pub fn open_find(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.sheet.is_some() || self.offers.is_some() {
            return;
        }
        if self.find.is_none() {
            self.find = Some(Find::default());
            self.field.update(cx, |field, cx| field.clear(cx));
        }
        window.focus(&self.field.read(cx).focus_handle(cx));
        cx.notify();
    }
    /// Types into the find bar, opening it first. Used by the test aid.
    #[cfg(target_os = "macos")]
    pub fn type_query(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.open_find(window, cx);
        self.field.update(cx, |field, cx| field.set(text, cx));
    }
    fn close_find(&mut self, cx: &mut Context<Self>) {
        let Some(find) = self.find.as_ref() else {
            return;
        };
        // On the home screen escape first empties the box; the box itself stays.
        let typed = !find.query.is_empty();
        self.rest_find(cx);
        if !(self.home && typed) {
            cx.emit(FindClosed);
        }
        cx.notify();
    }
    /// The words in the box changed. Nothing is looked for until Return, but something to add
    /// (a link, a file, an ISBN) is recognised at once.
    fn typed(&mut self, query: String, cx: &mut Context<Self>) {
        let Some(find) = self.find.as_mut() else {
            return;
        };
        find.asked = false;
        find.picked = 0;
        find.sets.clear();
        find.hits.clear();
        find.took = None;
        find.offer = source_input(&query).map(|input| {
            let (what, action) = kind_of(&query, &input);
            (input, what, action)
        });
        find.query = query;
        self.find_task = None;
        cx.notify();
    }
    /// Looks for the words in the box among the titles, authors and collections.
    fn look(&mut self, cx: &mut Context<Self>) {
        let Some(find) = self.find.as_mut() else {
            return;
        };
        find.asked = true;
        find.scroll.set_offset(point(px(0.), px(0.)));
        let query = find.query.clone();
        let wanted = book::find::fold(query.trim());
        find.sets = self
            .collections
            .iter()
            .enumerate()
            .filter(|(_, c)| book::find::fold(&c.name).contains(&wanted))
            .map(|(i, _)| i)
            .take(3)
            .collect();
        let asked = query.clone();
        let work = cx.background_executor().spawn(async move {
            let started = Instant::now();
            let conn = index::connect()?;
            let (hits, total) = titles::find(&conn, &query, FOUND_AT_MOST)?;
            anyhow::Ok((hits, total, started.elapsed()))
        });
        self.find_task = Some(cx.spawn(async move |this, cx| {
            let found = work.await;
            let _ = this.update(cx, |this, cx| {
                let Some(find) = this.find.as_mut() else {
                    return;
                };
                if find.query != asked {
                    return;
                }
                match found {
                    Ok((hits, total, took)) => {
                        find.hits = hits;
                        find.total = total;
                        find.took = Some(took);
                    }
                    Err(_) => find.hits.clear(),
                }
                cx.notify();
            });
        }));
    }
    /// Return in the find bar: look for the words, then open the picked result; or add what
    /// was pasted.
    fn accept(&mut self, reveal: bool, cx: &mut Context<Self>) {
        let Some(find) = self.find.as_ref() else {
            return;
        };
        if let Some((input, ..)) = find.offer.clone() {
            self.rest_find(cx);
            cx.emit(FindClosed);
            self.capture_inputs(vec![input], cx);
            return cx.notify();
        }
        if let Some(at) = find.sets.get(find.picked).copied() {
            return self.open_collection(at, cx);
        }
        if !find.query.trim().is_empty() && !find.asked {
            return self.look(cx);
        }
        // Return with nothing typed carries on with the book last read.
        let hit = if find.query.trim().is_empty() && self.home {
            self.recent.first().cloned()
        } else {
            find.hits
                .get(find.picked - find.sets.len().min(find.picked))
                .cloned()
        };
        let Some(hit) = hit else {
            return;
        };
        if reveal {
            return cx.reveal_path(&hit.reading_path);
        }
        self.rest_find(cx);
        self.open_hit(&hit, cx);
        cx.notify();
    }

    // ---- adding ----
    /// ⌘V anywhere in the library: copied files are added; copied text opens the find bar,
    /// which says what it is and offers the one action.
    pub fn paste_source(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(files) = clipboard_files() {
            return self.capture_inputs(files, cx);
        }
        let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) else {
            return self.say("Copy a link, a DOI, an ISBN or a book file to add it.", cx);
        };
        if let Some(inputs) = pasted_text(&text)
            && (inputs.len() > 1 || matches!(inputs[0], SourceInput::Markdown(_)))
        {
            return self.capture_inputs(inputs, cx);
        }
        self.open_find(window, cx);
        self.field
            .update(cx, |field, cx| field.set(text.trim(), cx));
    }
    fn capture_inputs(&mut self, inputs: Vec<SourceInput>, cx: &mut Context<Self>) {
        for input in inputs {
            if let SourceInput::File(p) = &input
                && p.is_dir()
            {
                self.add_folder(p.clone(), cx);
            } else {
                self.capture(input, cx);
            }
        }
    }
    pub fn capture_drops(&mut self, paths: &[PathBuf], cx: &mut Context<Self>) {
        for path in paths {
            if path.is_dir() {
                self.add_folder(path.clone(), cx);
            } else {
                self.capture(SourceInput::File(path.clone()), cx);
            }
        }
    }
    /// A file dropped while a book is open: kept like any other arrival, so it waits in
    /// Unfiled, and then opened from the library's copy so its notes travel with the record.
    pub fn capture_and_open(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        self.capture_then(SourceInput::File(path), true, cx);
    }
    fn capture(&mut self, input: SourceInput, cx: &mut Context<Self>) {
        self.capture_then(input, false, cx);
    }
    fn capture_then(&mut self, input: SourceInput, open: bool, cx: &mut Context<Self>) {
        let what = match &input {
            SourceInput::File(path) => leaf_name(path),
            SourceInput::Url(url) => url.clone(),
            SourceInput::Markdown(_) => "the pasted text".into(),
        };
        self.busy(
            vec![("Adding ".into(), false), (what, true), ("…".into(), false)],
            cx,
        );
        let job = cx.background_executor().spawn(async move {
            let vault = capture::vault_root()?;
            let saved = match input {
                SourceInput::Url(url) => capture::capture_url(&vault, &url)?,
                SourceInput::File(path) => capture::capture_file(&vault, &path)?,
                SourceInput::Markdown(text) => capture::capture_markdown(&vault, &text)?,
            };
            // Something new that looks like a book already here: same title, an author in
            // common. Said, not acted on: it stays in Unfiled as added.
            let likely = (!saved.existing)
                .then(|| {
                    let file = saved
                        .attachment
                        .clone()
                        .unwrap_or_else(|| saved.record.clone());
                    let author = book::load_for_search(&file)
                        .map(|b| b.author)
                        .unwrap_or_default();
                    let conn = index::connect().ok()?;
                    let record = saved.record.real_path().unwrap_or(saved.record.clone());
                    index::likely_copy(&conn, &record, &saved.title, &author)
                        .ok()
                        .flatten()
                })
                .flatten();
            anyhow::Ok((vault, saved, likely))
        });
        cx.spawn(async move |this, cx| {
            let result = job.await;
            let _ = this.update(cx, |this, cx| {
                match result {
                    Ok((vault, saved, likely)) => {
                        let cache = cx.background_executor().spawn({
                            let saved = saved.clone();
                            async move {
                                let changed = details::fill(&saved.record).unwrap_or(false);
                                // The ISBN just found can bring a cover too.
                                let cover = covers::cache_capture(&saved).is_ok();
                                (changed, cover)
                            }
                        });
                        cx.spawn(async move |this, cx| {
                            let (changed, cover) = cache.await;
                            let _ = this.update(cx, |this, cx| {
                                if changed {
                                    this.read_sources_again(cx);
                                }
                                if changed || cover {
                                    this.read(cx);
                                }
                            });
                        })
                        .detach();
                        match saved.warning {
                            Some(warning) => this.say(warning, cx),
                            // The same bytes are already in the library: nothing was added.
                            None if saved.existing => this.settle(
                                vec![
                                    ("You already have ".into(), false),
                                    (saved.title.clone(), true),
                                    (". Nothing new was added.".into(), false),
                                ],
                                cx,
                            ),
                            None => match &likely {
                                Some((_, title)) => this.settle(
                                    vec![
                                        ("Added ".into(), false),
                                        (saved.title.clone(), true),
                                        (" to Unfiled. It looks like ".into(), false),
                                        (title.clone(), true),
                                        (", which you already have.".into(), false),
                                    ],
                                    cx,
                                ),
                                None => this.settle(
                                    vec![
                                        ("Added ".into(), false),
                                        (saved.title.clone(), true),
                                        (" to Unfiled.".into(), false),
                                    ],
                                    cx,
                                ),
                            },
                        }
                        this.chosen = Some(saved.record.clone());
                        if open {
                            let reading = capture::reading_path(&saved.record)
                                .unwrap_or_else(|| saved.record.clone());
                            cx.emit(OpenBook(reading, None, saved.title.clone()));
                        }
                        if !saved.existing
                            && let Ok(record) = saved.record.real_path()
                        {
                            this.unfiled.insert(record);
                        }
                        let next = (
                            crate::library::capture::folder(
                                &vault,
                                crate::library::capture::SOURCES,
                            ),
                            true,
                        );
                        if !this.pending.contains(&next) {
                            this.pending.push_back(next);
                        }
                        this.advance(cx);
                    }
                    Err(e) => this.say(format!("Couldn’t add that. {e:#}"), cx),
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
    /// The library's records changed on disk: index them again.
    fn read_sources_again(&mut self, cx: &mut Context<Self>) {
        if let Some(root) = inbox() {
            let next = (capture::folder(&root, capture::SOURCES), true);
            // Queued even while that folder is being read: this record may have been passed.
            if !self.pending.contains(&next) {
                self.pending.push_back(next);
            }
            self.advance(cx);
        }
    }
    /// Books added before, or while offline, whose details were never looked up.
    fn fill_waiting_details(&mut self, cx: &mut Context<Self>) {
        let work = cx.background_executor().spawn(async move {
            capture::vault_root().map_or(0, |root| details::fill_waiting(&root))
        });
        cx.spawn(async move |this, cx| {
            if work.await > 0 {
                let _ = this.update(cx, |this, cx| this.read_sources_again(cx));
            }
        })
        .detach();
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
        let folder = path.clone();
        let job = cx.background_executor().spawn(async move {
            index::index_as(&mut index::connect()?, &path, collection, |i, total| {
                let _ = progress_tx.try_send((i, total));
            })
        });
        cx.spawn(async move |this, cx| {
            while let Ok(progress) = progress_rx.recv().await {
                let _ = this.update(cx, |this, cx| {
                    this.progress = Some(progress);
                    if collection
                        && inbox().is_none_or(|root| {
                            crate::library::capture::folder(&root, crate::library::capture::SOURCES)
                                != folder
                        })
                    {
                        this.busy(
                            vec![
                                (
                                    format!("Found {} books so far in ", count(progress.0)),
                                    false,
                                ),
                                (folder_name(&folder), true),
                                (". Nothing is moved or renamed.".into(), false),
                            ],
                            cx,
                        );
                    }
                    this.read(cx);
                    cx.notify();
                });
            }
            let outcome = job.await;
            let _ = this.update(cx, |this, cx| {
                this.indexing = None;
                let watched = this.progress.take().is_some();
                match outcome {
                    Ok(errors) if !errors.is_empty() => this.say(
                        format!(
                            "{} could not be read. The first: {}",
                            if errors.len() == 1 {
                                "One file".to_owned()
                            } else {
                                format!("{} files", errors.len())
                            },
                            errors[0]
                        ),
                        cx,
                    ),
                    Err(error) => this.say(format!("{error:#}"), cx),
                    // The LeafDesk library is filled by adding, not by soaking up a folder: no receipt.
                    Ok(_)
                        if collection
                            && watched
                            && inbox().is_none_or(|root| {
                                crate::library::capture::folder(
                                    &root,
                                    crate::library::capture::SOURCES,
                                ) != folder
                            }) =>
                    {
                        this.receipt_for(folder.clone(), cx)
                    }
                    _ => {
                        if this.status.as_ref().is_some_and(|s| s.busy) && this.pending.is_empty() {
                            this.status = None;
                        }
                    }
                }
                this.read(cx);
                this.advance(cx);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
    /// The line a finished folder leaves for five seconds: "214 books in library. Nothing was moved."
    fn receipt_for(&mut self, folder: PathBuf, cx: &mut Context<Self>) {
        let work = cx.background_executor().spawn({
            let folder = folder.clone();
            async move {
                let conn = index::connect().ok()?;
                let canonical = folder.real_path().unwrap_or(folder);
                index::tally(&conn)
                    .ok()?
                    .folders
                    .into_iter()
                    .find(|(path, _)| *path == canonical)
                    .map(|(_, n)| n)
            }
        });
        cx.spawn(async move |this, cx| {
            let found = work.await;
            let _ = this.update(cx, |this, cx| {
                let Some(n) = found else { return };
                this.settle(
                    vec![
                        (
                            format!("{} {} in ", count(n), if n == 1 { "book" } else { "books" }),
                            false,
                        ),
                        (folder_name(&folder), true),
                        (". Nothing was moved.".into(), false),
                    ],
                    cx,
                );
            });
        })
        .detach();
    }
    pub fn add_folder(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        let canonical = path.real_path().unwrap_or_else(|_| path.clone());
        self.busy(
            vec![
                ("Looking in ".into(), false),
                (folder_name(&canonical), true),
                (". Nothing is moved or renamed.".into(), false),
            ],
            cx,
        );
        self.shelf = Shelf::Folder(canonical.clone());
        self.chosen = None;
        // The folder is in the sidebar at once; its books arrive as they are read.
        if !self.tally.folders.iter().any(|(p, _)| *p == canonical) {
            self.tally.folders.push((canonical, 0));
        }
        self.hits.clear();
        self.queue(path, true);
        self.advance(cx);
    }
    pub fn add_file(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        let record = capture::managed_record(&path).unwrap_or(path.clone());
        let opened = cx.background_executor().spawn(async move {
            if let Ok(conn) = index::connect() {
                let _ = index::opened(&conn, &path);
            }
        });
        cx.spawn(async move |this, cx| {
            opened.await;
            let _ = this.update(cx, |this, cx| {
                this.queue(record, false);
                this.advance(cx);
                this.read(cx);
            });
        })
        .detach();
    }
    fn forget(&mut self, folder: PathBuf, cx: &mut Context<Self>) {
        let name = folder_name(&folder);
        let work = cx
            .background_executor()
            .spawn(async move { index::forget_folder(&mut index::connect()?, &folder) });
        cx.spawn(async move |this, cx| {
            let done = work.await;
            let _ = this.update(cx, |this, cx| {
                match done {
                    Ok(()) => this.settle(
                        vec![
                            (name, true),
                            (
                                " is no longer shown. Its files are untouched.".into(),
                                false,
                            ),
                        ],
                        cx,
                    ),
                    Err(e) => this.say(format!("{e:#}"), cx),
                }
                this.choose_shelf(Shelf::All, cx);
            });
        })
        .detach();
    }
    pub fn pick_folder(&mut self, cx: &mut Context<Self>) {
        let selection = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Add folder".into()),
        });
        cx.spawn(async move |this, cx| {
            let result = selection.await;
            let _ = this.update(cx, |this, cx| match result {
                Ok(Ok(Some(mut p))) => {
                    if let Some(path) = p.pop() {
                        this.add_folder(path, cx);
                    }
                }
                Ok(Err(e)) => this.say(e.to_string(), cx),
                _ => {}
            });
        })
        .detach();
    }

    // ---- the status line ----
    fn busy(&mut self, parts: Vec<(String, bool)>, cx: &mut Context<Self>) {
        self.status_turn += 1;
        self.status = Some(Status { parts, busy: true });
        cx.notify();
    }
    /// A finished line: stays five seconds as a receipt, then goes.
    fn settle(&mut self, parts: Vec<(String, bool)>, cx: &mut Context<Self>) {
        self.status_turn += 1;
        let turn = self.status_turn;
        self.status = Some(Status { parts, busy: false });
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(5)).await;
            let _ = this.update(cx, |this, cx| {
                if this.status_turn == turn {
                    this.status = None;
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }
    pub fn say(&mut self, text: impl Into<String>, cx: &mut Context<Self>) {
        self.settle(vec![(text.into(), false)], cx);
    }
    pub fn working(&mut self, text: impl Into<String>, cx: &mut Context<Self>) {
        self.busy(vec![(text.into(), false)], cx);
    }
    pub fn quiet(&mut self, cx: &mut Context<Self>) {
        if self.indexing.is_none() {
            self.status = None;
            cx.notify();
        }
    }

    // ---- drawing ----
    fn shelf_title(&self) -> String {
        match &self.shelf {
            Shelf::All => "All books".into(),
            Shelf::Reading => "Reading".into(),
            Shelf::WithNotes => "With notes".into(),
            Shelf::AddedLately => "Added lately".into(),
            Shelf::Unfiled => "Unfiled".into(),
            Shelf::Unsorted => "Unsorted files".into(),
            Shelf::Folder(path) => folder_name(path),
            Shelf::Set(name, _) => name.clone(),
        }
    }
    fn item(
        &self,
        id: impl Into<gpui::ElementId>,
        name: String,
        path: Option<String>,
        n: Option<usize>,
        shelf: Shelf,
        skin: &Skin,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let on = self.shelf == shelf && self.receipt.is_none() && !self.home;
        let soft = skin.c.wash_soft;
        div()
            .id(id)
            .flex()
            .justify_between()
            .gap(px(8.))
            .px(px(10.))
            .py(px(6.))
            .min_h(px(32.))
            .rounded(skin.r_control)
            .cursor_pointer()
            .text_size(skin.label(14.))
            .line_height(px(20.))
            .when(on, |d| d.bg(rgb(soft)))
            .when(!on, |d| d.hover(move |s| s.bg(hsl(soft).opacity(0.55))))
            .on_click(cx.listener(move |this, _, _, cx| {
                if this.home {
                    this.show_list(cx);
                }
                this.choose_shelf(shelf.clone(), cx)
            }))
            .child(
                div()
                    .w(px(128.))
                    .flex_none()
                    .flex()
                    .flex_col()
                    .child(div().w(px(128.)).truncate().child(name))
                    .when_some(path, |d, path| {
                        d.child(
                            div()
                                .w(px(128.))
                                .truncate()
                                .text_size(skin.label(11.5))
                                .line_height(px(15.))
                                .text_color(rgb(skin.c.faint))
                                .child(path),
                        )
                    }),
            )
            .when_some(n, |d, n| {
                d.child(
                    div()
                        .flex_none()
                        .text_color(rgb(skin.c.faint))
                        .child(count(n)),
                )
            })
    }
    fn heading(&self, text: &'static str, first: bool, skin: &Skin) -> Div {
        div()
            .mt(px(if first { 0. } else { 18. }))
            .mx(px(10.))
            .mb(px(4.))
            .text_size(skin.label(12.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(skin.c.faint))
            .child(text)
    }
    fn sidebar(&self, skin: &Skin, cx: &mut Context<Self>) -> Div {
        let t = &self.tally;
        let soft = skin.c.wash_soft;
        let mut side = div()
            .w(px(SIDEBAR))
            .h_full()
            .flex_none()
            .flex()
            .flex_col()
            .gap(px(1.))
            .bg(rgb(skin.c.side))
            .border_r_1()
            .border_color(rgb(skin.c.rule))
            .px(px(10.))
            .pb(px(12.))
            .child(
                div()
                    .h(px(52.))
                    .flex_none()
                    .flex()
                    .items_center()
                    .child(
                        crate::ui::title_bar_space("title-bar-space-1")
                            .flex_1()
                            .h_full(),
                    )
                    .child(self.side_toggle(skin, cx)),
            )
            .child(
                div()
                    .id("home")
                    .px(px(10.))
                    .py(px(6.))
                    .min_h(px(32.))
                    .mb(px(10.))
                    .rounded(skin.r_control)
                    .cursor_pointer()
                    .text_size(skin.label(14.))
                    .line_height(px(20.))
                    .when(self.home, |d| d.bg(rgb(soft)))
                    .when(!self.home, |d| {
                        d.hover(move |s| s.bg(hsl(soft).opacity(0.55)))
                    })
                    .child("Home")
                    .on_click(cx.listener(|this, _, _, cx| this.show_home(cx))),
            )
            .child(self.heading("Library", true, skin))
            .child(self.item(
                "unfiled",
                "Unfiled".into(),
                None,
                Some(t.unfiled),
                Shelf::Unfiled,
                skin,
                cx,
            ))
            .child(self.item(
                "all",
                "All books".into(),
                None,
                Some(t.all),
                Shelf::All,
                skin,
                cx,
            ))
            .child(self.item(
                "reading",
                "Reading".into(),
                None,
                Some(t.reading),
                Shelf::Reading,
                skin,
                cx,
            ))
            .child(self.item(
                "noted",
                "With notes".into(),
                None,
                Some(t.with_notes),
                Shelf::WithNotes,
                skin,
                cx,
            ))
            .child(self.item(
                "lately",
                "Added lately".into(),
                None,
                Some(t.added),
                Shelf::AddedLately,
                skin,
                cx,
            ))
            .when(t.unsorted > 0, |d| {
                d.child(self.item(
                    "unsorted",
                    "Unsorted files".into(),
                    None,
                    Some(t.unsorted),
                    Shelf::Unsorted,
                    skin,
                    cx,
                ))
            });
        let mut scroll = div()
            .id("folders")
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .gap(px(1.))
            .overflow_y_scroll();
        if !t.folders.is_empty() {
            scroll = scroll.child(self.heading("Folders", false, skin));
        }
        for (i, (path, n)) in t.folders.iter().enumerate() {
            scroll = scroll.child(self.item(
                ("folder", i),
                folder_name(path),
                Some(folder_path(path)),
                Some(*n),
                Shelf::Folder(path.clone()),
                skin,
                cx,
            ));
        }
        if !self.collections.is_empty() {
            scroll = scroll.child(self.heading("Collections", false, skin));
            let order = self.collection_order();
            let shown = if self.more_collections {
                order.len()
            } else {
                order.len().min(self.pins.len().max(6))
            };
            for (i, c) in order
                .iter()
                .take(shown)
                .map(|at| (*at, &self.collections[*at]))
            {
                scroll = scroll.child(self.item(
                    ("collection", i),
                    c.name.clone(),
                    None,
                    Some(c.works.len()),
                    Shelf::Set(c.name.clone(), c.works.clone()),
                    skin,
                    cx,
                ));
            }
            if shown < self.collections.len() {
                scroll = scroll.child(
                    div()
                        .id("more-collections")
                        .px(px(10.))
                        .py(px(6.))
                        .cursor_pointer()
                        .text_size(skin.label(14.))
                        .text_color(rgb(skin.c.faint))
                        .child(format!("{} more…", self.collections.len() - shown))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.more_collections = true;
                            cx.notify()
                        })),
                );
            }
        }
        side = side.child(scroll);
        let print = skin.c.print;
        side.child(
            div()
                .id("add-folder")
                .flex_none()
                .px(px(10.))
                .py(px(8.))
                .border_t_1()
                .border_color(rgb(skin.c.rule))
                .text_size(skin.label(13.))
                .text_color(rgb(skin.c.quiet))
                .cursor_pointer()
                .hover(move |s| s.text_color(rgb(print)))
                .child("Add a folder…")
                .on_click(cx.listener(|this, _, _, cx| this.pick_folder(cx))),
        )
    }
    fn bar(&self, side: bool, skin: &Skin, cx: &mut Context<Self>) -> Div {
        let seg = |id: &'static str, label: &'static str, view: View, cx: &mut Context<Self>| {
            let on = self.view == view;
            let print = skin.c.print;
            div()
                .id(id)
                .h(px(32.))
                .flex()
                .items_center()
                .cursor_pointer()
                .hover(move |s| s.text_color(rgb(print)))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.view = view;
                    cx.notify()
                }))
                .child(
                    div()
                        .pb(px(2.))
                        .when(on, |d| {
                            d.text_color(rgb(print))
                                .font_weight(FontWeight::MEDIUM)
                                .border_b(px(1.5))
                                .border_color(rgb(print))
                        })
                        .child(label),
                )
        };
        div()
            .h(px(52.))
            .flex_none()
            .flex()
            .items_center()
            .gap(px(16.))
            .pr(px(20.))
            .pl(px(if side { 20. } else { crate::ui::BAR_LEFT }))
            .when(!side, |d| {
                let print = skin.c.print;
                d.child(self.side_toggle(skin, cx)).child(
                    div()
                        .id("bar-home")
                        .flex_none()
                        .cursor_pointer()
                        .text_size(skin.label(14.))
                        .text_color(rgb(skin.c.quiet))
                        .hover(move |s| s.text_color(rgb(print)))
                        .child("‹ Home")
                        .on_click(cx.listener(|this, _, _, cx| this.show_home(cx))),
                )
            })
            .child(
                div()
                    .id("find")
                    .flex_1()
                    .max_w(px(460.))
                    .h(px(32.))
                    .flex()
                    .items_center()
                    .justify_between()
                    .px(px(10.))
                    .rounded(skin.r_control)
                    .border_1()
                    .border_color(rgb(skin.c.rule))
                    .text_size(skin.label(14.))
                    .text_color(rgb(skin.c.faint))
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, window, cx| this.open_find(window, cx)))
                    .child(div().truncate().child("Find by title or author"))
                    .child(parts::key(here("⌘K", "Ctrl K"), skin)),
            )
            .child(
                crate::ui::title_bar_space("title-bar-space-2")
                    .flex_1()
                    .h_full(),
            )
            .child(
                div()
                    .flex()
                    .gap(px(14.))
                    .text_size(skin.label(14.))
                    .text_color(rgb(skin.c.faint))
                    .child(seg("view-list", "List", View::List, cx))
                    .child(seg("view-covers", "Covers", View::Covers, cx)),
            )
    }
    fn sub_line(&self, skin: &Skin, cx: &mut Context<Self>) -> Div {
        let n = self.hits.len();
        let soaking = match (&self.shelf, &self.indexing) {
            (Shelf::Folder(shown), Some(busy)) => {
                busy.real_path().ok().as_ref() == Some(shown) || busy == shown
            }
            _ => false,
        };
        let line = div()
            .flex()
            .gap(px(5.))
            .mb(px(14.))
            .text_size(skin.label(13.))
            .text_color(rgb(skin.c.faint));
        match &self.shelf {
            Shelf::Folder(path) => {
                let folder = path.clone();
                let print = skin.c.print;
                line.child(if soaking {
                    format!("{} so far ·", count(n))
                } else {
                    format!("{} {} ·", count(n), if n == 1 { "book" } else { "books" })
                })
                .child(
                    div()
                        .id("folder-path")
                        .text_color(rgb(skin.c.quiet))
                        .cursor_pointer()
                        .hover(move |s| s.text_color(rgb(print)))
                        .child(folder_path(path))
                        .on_click(cx.listener({
                            let folder = folder.clone();
                            move |_, _, _, cx| cx.open_with_system(&folder)
                        })),
                )
                .when(
                    !soaking
                        && inbox().is_none_or(|r| {
                            crate::library::capture::folder(&r, crate::library::capture::SOURCES)
                                != *path
                        }),
                    |d| {
                        d.child("·").child(
                            div()
                                .id("forget")
                                .cursor_pointer()
                                .hover(move |s| s.text_color(rgb(print)))
                                .child("Stop showing this folder")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.forget(folder.clone(), cx)
                                })),
                        )
                    },
                )
            }
            Shelf::All => {
                let folders = self.tally.folders.len();
                line.child(match folders {
                    0 => "No books yet".to_owned(),
                    1 => format!("{} in 1 folder ·", count(n)),
                    f => format!("{} in {f} folders ·", count(n)),
                })
                .when(folders > 0, |d| {
                    d.child(
                        div()
                            .text_color(rgb(skin.c.quiet))
                            .child("sorted by last opened"),
                    )
                })
            }
            Shelf::AddedLately => line
                .child(format!("{} in the last two weeks ·", count(n)))
                .child(div().text_color(rgb(skin.c.quiet)).child("newest first")),
            Shelf::Unfiled => line
                .child(format!("{} waiting ·", count(n)))
                .child(div().text_color(rgb(skin.c.quiet)).child("newest first")),
            _ => line.child(format!(
                "{} {}",
                count(n),
                if n == 1 { "book" } else { "books" }
            )),
        }
    }
    fn where_line(&self, hit: &SearchHit) -> String {
        let place = match &hit.root {
            Some(root) => folder_name(root),
            None => hit.reading_path.parent().map(leaf_name).unwrap_or_default(),
        };
        format!("{place} · {}", format_name(&hit.format))
    }
    /// `title_w` is the room for the title. GPUI shortens text with an ellipsis only where
    /// the element has a width of its own, so the widths here are worked out, not flexed.
    fn row(&self, i: usize, title_w: f32, skin: &Skin, cx: &mut Context<Self>) -> Stateful<Div> {
        let hit = &self.hits[i];
        let selected = self.chosen.as_ref() == Some(&hit.path);
        let after_selected = i > 0 && self.chosen.as_ref() == Some(&self.hits[i - 1].path);
        let path = hit.path.clone();
        let (reading, passage, name) = (
            hit.reading_path.clone(),
            hit.passage.clone(),
            hit.title.clone(),
        );
        let soft = skin.c.wash_soft;
        let line = if selected || after_selected || i == 0 {
            hsl(skin.c.rule).opacity(if i == 0 && !selected { 1. } else { 0. })
        } else {
            hsl(skin.c.rule)
        };
        div()
            .id(("work", i))
            .h(px(ROW))
            .w_full()
            .px(px(18.))
            .child(
                div()
                    .h_full()
                    .flex()
                    .items_center()
                    .gap(px(14.))
                    .px(px(10.))
                    .border_t_1()
                    .border_color(line)
                    .cursor_pointer()
                    .when(selected, |d| d.bg(rgb(soft)).rounded(skin.r_control))
                    .child(parts::small_cover(hit, skin))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .w(px(title_w))
                                    .truncate()
                                    .font_family(skin.read.clone())
                                    .font_weight(skin.title_weight)
                                    .text_size(px(16.5))
                                    .line_height(px(21.))
                                    .child(hit.title.clone()),
                            )
                            .when(!hit.author.is_empty(), |d| {
                                d.child(
                                    div()
                                        .w(px(title_w))
                                        .truncate()
                                        .mt(px(2.))
                                        .text_size(skin.label(13.))
                                        .line_height(px(18.))
                                        .text_color(rgb(skin.c.quiet))
                                        .child(hit.author.clone()),
                                )
                            })
                            .when_some(
                                hit.progress.filter(|p| (0.004..0.995).contains(p)),
                                |d, through| {
                                    d.child(
                                        div()
                                            .mt(px(6.))
                                            .w(px(120.))
                                            .h(px(2.))
                                            .bg(rgb(skin.c.rule))
                                            .child(
                                                div()
                                                    .h_full()
                                                    .w(relative(through))
                                                    .bg(rgb(skin.c.print)),
                                            ),
                                    )
                                },
                            ),
                    )
                    .child(
                        div()
                            .w(px(150.))
                            .flex_none()
                            .truncate()
                            .text_size(skin.label(12.5))
                            .text_color(rgb(skin.c.faint))
                            .child(self.where_line(hit)),
                    )
                    .child(
                        div()
                            .w(px(84.))
                            .flex_none()
                            .flex()
                            .justify_end()
                            .child(parts::note_count(hit.notes, skin)),
                    ),
            )
            .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                window.focus(&this.focus);
                if event.click_count() >= 2 || !this.margin_fits(window) {
                    cx.emit(OpenBook(reading.clone(), passage.clone(), name.clone()));
                } else {
                    this.choose(path.clone(), cx);
                }
            }))
    }
    fn margin_fits(&self, window: &Window) -> bool {
        f32::from(window.viewport_size().width) >= 1000.
    }
    fn wall_row(
        &self,
        row: usize,
        columns: usize,
        cell: f32,
        skin: &Skin,
        cx: &mut Context<Self>,
    ) -> Div {
        let mut line = div().w_full().px(px(28.)).flex().gap(px(22.)).pb(px(26.));
        for i in row * columns..((row + 1) * columns).min(self.hits.len()) {
            let hit = &self.hits[i];
            let path = hit.path.clone();
            let (reading, passage, name) = (
                hit.reading_path.clone(),
                hit.passage.clone(),
                hit.title.clone(),
            );
            let selected = self.chosen.as_ref() == Some(&hit.path);
            line = line.child(
                div()
                    .id(("book", i))
                    .w(px(cell))
                    .flex_none()
                    .flex()
                    .flex_col()
                    .gap(px(7.))
                    .cursor_pointer()
                    .child(parts::wall_cover(hit, cell, selected, skin))
                    .child(
                        div()
                            .h(px(52.))
                            .overflow_hidden()
                            .child(
                                div()
                                    .line_clamp(2)
                                    .font_family(skin.read.clone())
                                    .font_weight(skin.title_weight)
                                    .text_size(px(14.))
                                    .line_height(px(17.))
                                    .child(hit.title.clone()),
                            )
                            .child(
                                div()
                                    .w(px(cell))
                                    .truncate()
                                    .text_size(skin.label(12.))
                                    .line_height(px(17.))
                                    .text_color(rgb(skin.c.quiet))
                                    .child(hit.author.clone()),
                            ),
                    )
                    .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                        window.focus(&this.focus);
                        if event.click_count() >= 2 || !this.margin_fits(window) {
                            cx.emit(OpenBook(reading.clone(), passage.clone(), name.clone()));
                        } else {
                            this.choose(path.clone(), cx);
                        }
                    })),
            );
        }
        line
    }
    fn book_margin(&self, hit: &SearchHit, skin: &Skin, cx: &mut Context<Self>) -> Div {
        let started = hit.progress.is_some_and(|p| p > 0.004);
        let (reading, passage, name) = (
            hit.reading_path.clone(),
            hit.passage.clone(),
            hit.title.clone(),
        );
        let file = hit.reading_path.clone();
        let notes_file = index::notes_file(&hit.path);
        let away = hit.reading_path.extension().is_some_and(|e| e == "md")
            && matches!(hit.format.as_str(), "PDF" | "EPUB");
        let kind = {
            let n = hit.chapters;
            match hit.format.as_str() {
                f @ ("PDF" | "EPUB") if away => {
                    format!("{f}, in your storage. Fetched when you open it.")
                }
                "PDF" if n == 1 => "PDF, 1 page".to_owned(),
                "PDF" => format!("PDF, {n} pages"),
                "Markdown" if hit.reading_path.is_dir() => {
                    format!("Markdown book, {n} chapters")
                }
                "Markdown" => "Markdown".to_owned(),
                other if n > 1 => format!("{other}, {n} chapters"),
                other => other.to_owned(),
            }
        };
        let notes_line = if notes_file.is_file() {
            format!(
                "{}, {}",
                leaf_name(&notes_file),
                if hit.reading_path.is_dir() {
                    "in the book’s folder"
                } else {
                    "beside the book"
                }
            )
        } else {
            "None yet. They are saved as Markdown beside the book.".to_owned()
        };
        let print = skin.c.print;
        let kv = |key: &'static str, value: gpui::AnyElement| {
            div()
                .flex()
                .gap(px(10.))
                .child(
                    div()
                        .w(px(54.))
                        .flex_none()
                        .text_color(rgb(skin.c.faint))
                        .child(key),
                )
                .child(div().flex_1().min_w_0().child(value))
        };
        let mut margin = div()
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(parts::big_cover(hit, skin))
            .child(
                div()
                    .child(
                        div()
                            .font_family(skin.read.clone())
                            .font_weight(skin.title_weight)
                            .text_size(px(19.))
                            .line_height(px(24.))
                            .child(hit.title.clone()),
                    )
                    .when(!hit.author.is_empty(), |d| {
                        d.child(
                            div()
                                .mt(px(2.))
                                .text_size(skin.label(13.))
                                .text_color(rgb(skin.c.quiet))
                                .child(hit.author.clone()),
                        )
                    }),
            )
            .child(
                div().flex().child(
                    parts::button(
                        "read",
                        if started { "Continue reading" } else { "Read" },
                        parts::Kind::Solid,
                        skin,
                    )
                    .on_click(cx.listener(move |_, _, _, cx| {
                        cx.emit(OpenBook(reading.clone(), passage.clone(), name.clone()))
                    })),
                ),
            )
            .child(self.filing_block(hit, skin, cx))
            // A new arrival waits in Unfiled until the reader says it has been dealt with.
            .when(self.unfiled.contains(&hit.path), |d| {
                let record = hit.path.clone();
                d.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .text_size(skin.label(13.))
                        .text_color(rgb(skin.c.quiet))
                        .child("Waiting in Unfiled")
                        .child(
                            parts::button("filed", "Done", parts::Kind::Ghost, skin).on_click(
                                cx.listener(move |this, _, _, cx| {
                                    this.mark_filed(record.clone(), cx)
                                }),
                            ),
                        ),
                )
            })
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(5.))
                    .text_size(skin.label(13.))
                    .line_height(px(18.))
                    .text_color(rgb(skin.c.quiet))
                    .child(kv("Kind", div().child(kind).into_any_element()))
                    // Where the book is, when it is a file here: one click shows it in Finder.
                    .when(!away, |d| {
                        d.child(kv(
                            "File",
                            div()
                                .id("file-path")
                                .cursor_pointer()
                                .text_size(skin.label(12.))
                                .text_color(rgb(skin.c.faint))
                                .hover(move |s| s.text_color(rgb(print)))
                                .child(tilde(&file))
                                .on_click(cx.listener(move |_, _, _, cx| cx.reveal_path(&file)))
                                .into_any_element(),
                        ))
                    })
                    .child(kv("Notes", div().child(notes_line).into_any_element())),
            );
        // The same book elsewhere on disk. Read and annotate the library's file; these are
        // shown so nothing is hidden, each a click from Finder or from reading it as it is.
        if !self.others.is_empty() {
            let mut files = div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .text_size(skin.label(13.))
                .line_height(px(18.))
                .text_color(rgb(skin.c.quiet))
                .child(
                    div()
                        .text_color(rgb(skin.c.faint))
                        .child(if self.others.len() == 1 {
                            format!("Also on {THIS_COMPUTER}")
                        } else {
                            format!("Also on {THIS_COMPUTER}, {} files", self.others.len())
                        }),
                );
            for (i, other) in self.others.iter().enumerate() {
                let mut what = format!(
                    "{}, {}",
                    other.format,
                    if other.path.extension().is_some_and(|e| e == "md") {
                        "the same file, saved again in your library"
                    } else if other.same {
                        "the same file"
                    } else {
                        "another copy"
                    }
                );
                match other.notes {
                    // Another copy with no notes of its own shares this book's.
                    0 if !other.same => what.push_str(", shares this book's notes"),
                    0 => {}
                    1 => what.push_str(", 1 note on it"),
                    n => what.push_str(&format!(", {} notes on it", count(n))),
                }
                let (show, open, title) =
                    (other.path.clone(), other.path.clone(), hit.title.clone());
                files = files.child(
                    div()
                        .id(("other-row", i))
                        .child(what)
                        .child(
                            div()
                                .id(("other-file", i))
                                .cursor_pointer()
                                .text_size(skin.label(12.))
                                .text_color(rgb(skin.c.faint))
                                .hover(move |s| s.text_color(rgb(print)))
                                .child(tilde(&show))
                                .on_click(cx.listener(move |_, _, _, cx| cx.reveal_path(&show))),
                        )
                        .when(!other.same, |d| {
                            d.child(
                                div().mt(px(4.)).flex().child(
                                    parts::button(
                                        "read-other",
                                        "Read this copy",
                                        parts::Kind::Ghost,
                                        skin,
                                    )
                                    .on_click(cx.listener(
                                        move |_, _, _, cx| {
                                            cx.emit(OpenBook(open.clone(), None, title.clone()))
                                        },
                                    )),
                                ),
                            )
                        }),
                );
            }
            margin = margin.child(files);
        }
        if !self.latest.is_empty() {
            let mut hand = div().flex().flex_col().gap(px(10.));
            for (quote, body) in &self.latest {
                let mut short: String = quote.chars().take(46).collect();
                if short.len() < quote.len() {
                    short.push('…');
                }
                hand = hand.child(
                    div().child(skin.hand(14.5).child(body.clone())).child(
                        div()
                            .mt(px(2.))
                            .w(px(MARGIN - 48.))
                            .truncate()
                            .text_size(skin.label(12.))
                            .text_color(rgb(skin.c.faint))
                            .child(format!("on “{short}”")),
                    ),
                );
            }
            margin = margin.child(hand);
        }
        margin
    }
    /// The collections, pinned ones first and the rest by name.
    fn collection_order(&self) -> Vec<usize> {
        let mut order = self.pinned();
        order.extend(
            (0..self.collections.len()).filter(|i| !self.pins.contains(&self.collections[*i].key)),
        );
        order
    }
    /// `inline` is the home screen's own box: always there, and nothing to close.
    fn find_bar(
        &self,
        find: &Find,
        inline: bool,
        height: f32,
        skin: &Skin,
        cx: &mut Context<Self>,
    ) -> Div {
        let right = if let Some((_, what, _)) = &find.offer {
            (*what).to_owned()
        } else if let Some(took) = find.took {
            format!(
                "{} of {} · {} ms",
                count(find.total),
                count(self.tally.all + self.tally.unsorted),
                took.as_millis().max(1)
            )
        } else {
            String::new()
        };
        let mut bar = div()
            .w(px(if inline { self.column } else { COLUMN }))
            .when(!inline, |d| d.max_w(relative(0.92)))
            .flex()
            .flex_none()
            .flex_col()
            .bg(rgb(skin.c.paper))
            .rounded(skin.r_pop)
            .border_1()
            .border_color(skin.float_edge())
            .when(!inline, |d| d.shadow(skin.lift()))
            .overflow_hidden()
            .occlude()
            .child(
                div()
                    .h(px(52.))
                    .flex_none()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .px(px(18.))
                    .text_size(px(18.))
                    .child(self.field.clone())
                    .child(
                        div()
                            .flex_none()
                            .text_size(skin.label(12.5))
                            .text_color(rgb(skin.c.faint))
                            .child(right),
                    ),
            );
        let result = |on: bool| {
            div()
                .px(px(18.))
                .py(px(10.))
                .flex()
                .flex_none()
                .flex_col()
                .gap(px(1.))
                .border_t_1()
                .border_color(rgb(skin.c.rule))
                .when(on, |d| d.bg(rgb(skin.c.wash_soft)))
        };
        let title = |text: String, room: f32| {
            div()
                .w(px(room))
                .flex_none()
                .truncate()
                .font_family(skin.read.clone())
                .font_weight(skin.title_weight)
                .text_size(px(16.))
                .line_height(px(21.))
                .child(text)
        };
        let small = |text: String| {
            div()
                .w(px(584.))
                .truncate()
                .text_size(skin.label(12.))
                .text_color(rgb(skin.c.faint))
                .child(text)
        };
        let mut hint = if inline { vec![] } else { vec!["esc Close"] };
        if let Some((input, _, action)) = &find.offer {
            let detail = match input {
                SourceInput::File(path) if path.is_dir() => {
                    "Its books appear in the list as they are read. Nothing is moved or renamed."
                        .to_owned()
                }
                SourceInput::File(_) => {
                    "A copy is saved to Unfiled. The original stays where it is.".to_owned()
                }
                _ => "The details are looked up for you, and it waits in Unfiled, with the file when one is free to read. Nothing to fill in.".to_owned(),
            };
            bar = bar.child(
                result(true)
                    .child(title((*action).to_owned(), 584.))
                    .child(
                        div()
                            .font_family(skin.read.clone())
                            .text_size(px(14.))
                            .line_height(px(20.))
                            .text_color(rgb(skin.c.quiet))
                            .child(detail),
                    )
                    .child(small(match input {
                        SourceInput::File(path) if path.is_dir() => tilde(path),
                        _ => inbox().map(|p| tilde(&p)).unwrap_or_default(),
                    })),
            );
            hint.insert(0, "↵ Add");
        } else {
            // As many as match, scrolled within the window.
            let mut results = div()
                .id("found-list")
                .flex()
                .flex_col()
                .max_h(px((height - if inline { 250. } else { 220. }).max(180.)))
                .overflow_y_scroll()
                .track_scroll(&find.scroll);
            for (n, at) in find.sets.iter().copied().enumerate() {
                let Some(c) = self.collections.get(at) else {
                    continue;
                };
                results = results.child(
                    result(n == find.picked)
                        .id(("found-set", n))
                        .cursor_pointer()
                        .child(
                            div()
                                .flex()
                                .justify_between()
                                .items_baseline()
                                .gap(px(12.))
                                .child(title(c.name.clone(), 400.))
                                .child(
                                    div()
                                        .flex_none()
                                        .text_size(skin.label(13.))
                                        .text_color(rgb(skin.c.quiet))
                                        .child(format!(
                                            "Collection · {} {}",
                                            count(c.works.len()),
                                            if c.works.len() == 1 { "book" } else { "books" }
                                        )),
                                ),
                        )
                        .on_click(cx.listener(move |this, _, _, cx| this.open_collection(at, cx))),
                );
            }
            let sets = find.sets.len();
            for (i, hit) in find.hits.iter().enumerate() {
                let mut row = result(i + sets == find.picked)
                    .id(("found", i))
                    .cursor_pointer()
                    .child(
                        div()
                            .flex()
                            .items_baseline()
                            .gap(px(12.))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .font_family(skin.read.clone())
                                    .font_weight(skin.title_weight)
                                    .text_size(px(16.))
                                    .line_height(px(21.))
                                    .child(hit.title.clone()),
                            )
                            .child(
                                div()
                                    .flex_none()
                                    .max_w(px(200.))
                                    .truncate()
                                    .text_size(skin.label(13.))
                                    .text_color(rgb(skin.c.quiet))
                                    .child(hit.author.clone()),
                            ),
                    );
                // Which folder and what kind. The file itself is one ⌘↵ away.
                row = row.child(small(self.where_line(hit)));
                results = results.child(row.on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(find) = this.find.as_mut() {
                        find.picked = i + sets;
                    }
                    this.accept(false, cx)
                })));
            }
            if !find.hits.is_empty() || !find.sets.is_empty() {
                bar = bar.child(results);
            }
            if find.hits.is_empty() && find.sets.is_empty() && find.took.is_some() {
                bar = bar.child(result(false).child(
                    div()
                        .text_size(skin.label(14.))
                        .text_color(rgb(skin.c.quiet))
                        .child(format!("No title or author matches. To find words inside a book, open it and press {}.", here("⌘F", "Ctrl+F"))),
                ));
            }
            if !find.hits.is_empty() || !find.sets.is_empty() {
                hint = vec!["↵ Open", REVEAL_HINT, "esc Close"];
            } else if !find.query.trim().is_empty() {
                if !find.asked {
                    hint.insert(0, "↵ Search");
                }
            } else if find.query.is_empty() && inline {
                if !self.recent.is_empty() {
                    hint.push("↵ Carry on reading");
                }
                hint.push("Paste a link, a DOI or an ISBN to add it");
            } else if find.query.is_empty() {
                hint = vec!["Paste a link, a DOI or an ISBN to add it", "esc Close"];
            }
        }
        let mut hints = div()
            .flex()
            .gap(px(18.))
            .px(px(18.))
            .py(px(8.))
            .border_t_1()
            .border_color(rgb(skin.c.rule))
            .text_size(skin.label(12.5))
            .text_color(rgb(skin.c.faint));
        let empty = hint.is_empty();
        let file_hint = self
            .filing_collection()
            .filter(|_| find.picked >= find.sets.len() && !find.hits.is_empty())
            .map(|c| format!("⌥↵ Add to {}", c.name));
        for text in hint {
            hints = hints.child(text);
        }
        if let Some(text) = file_hint {
            hints = hints.child(div().max_w(px(260.)).truncate().child(text));
        }
        if empty { bar } else { bar.child(hints) }
    }
    /// The home screen: a search box, the books being read, the collections kept at hand.
    /// The whole library is one link away and never in the way.
    fn home_page(&self, side: bool, height: f32, skin: &Skin, cx: &mut Context<Self>) -> Div {
        let print = skin.c.print;
        let soft = skin.c.wash_soft;
        let heading = |text: &'static str| {
            div()
                .text_size(skin.label(12.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(skin.c.faint))
                .child(text)
        };
        let link = |id: &'static str, text: String| {
            div()
                .id(id)
                .flex_none()
                .cursor_pointer()
                .text_size(skin.label(13.))
                .text_color(rgb(skin.c.quiet))
                .hover(move |s| s.text_color(rgb(print)))
                .child(text)
        };
        let top = div()
            .h(px(52.))
            .flex_none()
            .flex()
            .items_center()
            .pr(px(20.))
            .pl(px(if side { 20. } else { crate::ui::BAR_LEFT }))
            .when(!side, |d| d.child(self.side_toggle(skin, cx)))
            .child(
                crate::ui::title_bar_space("title-bar-space-3")
                    .flex_1()
                    .h_full(),
            )
            .children(self.downloads_link(skin, cx))
            .child(
                link("to-library", format!("Library · {}", count(self.tally.all))).on_click(
                    cx.listener(|this, _, _, cx| {
                        this.show_list(cx);
                        this.choose_shelf(Shelf::All, cx)
                    }),
                ),
            );
        let mut column = div()
            .w(px(self.column))
            .max_w(relative(0.92))
            .flex_none()
            .flex()
            .flex_col()
            .gap(px(34.))
            .pt(px(36.))
            .pb(px(48.));
        if let Some(find) = &self.find {
            column = column.child(self.find_bar(find, true, height, skin, cx));
        }
        let searching = self.find.as_ref().is_some_and(|f| f.asked);
        let nothing = self.tally.all + self.tally.unsorted == 0
            && self.collections.is_empty()
            && !self.initial_load
            && self.indexing.is_none();
        if nothing {
            column = column.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(14.))
                    .child(
                        div()
                            .font_family(skin.read.clone())
                            .text_size(px(17.))
                            .line_height(px(25.))
                            .text_color(rgb(skin.c.quiet))
                            .child("Nothing here yet. Drop a book on this window, add a folder of books you already have, or bring your Zotero library across."),
                    )
                    .child(
                        div()
                            .flex()
                            .gap(px(10.))
                            .child(
                                parts::button("home-add", "Add a folder…", parts::Kind::Solid, skin)
                                    .on_click(cx.listener(|this, _, _, cx| this.pick_folder(cx))),
                            )
                            .child(
                                parts::button(
                                    "home-zotero",
                                    "Bring Zotero across…",
                                    parts::Kind::Ghost,
                                    skin,
                                )
                                .on_click(cx.listener(|this, _, _, cx| this.bring_zotero(cx))),
                            ),
                    ),
            );
        }
        if !searching && !self.recent.is_empty() {
            let gap = 20.;
            let cell = ((self.column - gap * (RECENT as f32 - 1.)) / RECENT as f32).floor();
            let mut shelf = div().flex().gap(px(gap));
            for (i, hit) in self.recent.iter().enumerate() {
                let hit_to_open = hit.clone();
                shelf = shelf.child(
                    div()
                        .id(("recent", i))
                        .w(px(cell))
                        .flex_none()
                        .flex()
                        .flex_col()
                        .gap(px(7.))
                        .cursor_pointer()
                        .child(parts::wall_cover(hit, cell, false, skin))
                        .child(
                            div().h(px(2.)).w_full().bg(rgb(skin.c.rule)).child(
                                div()
                                    .h_full()
                                    .w(relative(hit.progress.unwrap_or(0.).clamp(0., 1.)))
                                    .bg(rgb(print)),
                            ),
                        )
                        .child(
                            div()
                                .w(px(cell))
                                .line_clamp(2)
                                .font_family(skin.read.clone())
                                .font_weight(skin.title_weight)
                                .text_size(px(14.))
                                .line_height(px(17.))
                                .child(hit.title.clone()),
                        )
                        .child(
                            div()
                                .text_size(skin.label(11.5))
                                .text_color(rgb(skin.c.faint))
                                .child(format_name(&hit.format).to_owned()),
                        )
                        .on_click(
                            cx.listener(move |this, _, _, cx| this.open_hit(&hit_to_open, cx)),
                        ),
                );
            }
            column = column.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .child(heading("Keep reading"))
                    .child(shelf),
            );
        }
        if !searching && !self.arrivals.is_empty() {
            let gap = 20.;
            let cell = ((self.column - gap * (RECENT as f32 - 1.)) / RECENT as f32).floor();
            let mut shelf = div().flex().gap(px(gap));
            for (i, hit) in self.arrivals.iter().enumerate() {
                let hit_to_open = hit.clone();
                shelf = shelf.child(
                    div()
                        .id(("arrival", i))
                        .w(px(cell))
                        .flex_none()
                        .flex()
                        .flex_col()
                        .gap(px(7.))
                        .cursor_pointer()
                        .child(parts::wall_cover(hit, cell, false, skin))
                        .child(
                            div()
                                .w(px(cell))
                                .line_clamp(2)
                                .font_family(skin.read.clone())
                                .font_weight(skin.title_weight)
                                .text_size(px(14.))
                                .line_height(px(17.))
                                .child(hit.title.clone()),
                        )
                        .child(
                            div()
                                .text_size(skin.label(11.5))
                                .text_color(rgb(skin.c.faint))
                                .child(format_name(&hit.format).to_owned()),
                        )
                        .on_click(
                            cx.listener(move |this, _, _, cx| this.open_hit(&hit_to_open, cx)),
                        ),
                );
            }
            let waiting = self.tally.unfiled;
            column = column.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .child(
                        div()
                            .flex()
                            .justify_between()
                            .items_baseline()
                            .child(heading("Unfiled · just added"))
                            .child(
                                link(
                                    "to-unfiled",
                                    if waiting == 1 {
                                        "1 waiting".to_owned()
                                    } else {
                                        format!("All {} waiting", count(waiting))
                                    },
                                )
                                .on_click(cx.listener(
                                    |this, _, _, cx| {
                                        this.show_list(cx);
                                        this.choose_shelf(Shelf::Unfiled, cx)
                                    },
                                )),
                            ),
                    )
                    .child(shelf),
            );
        }
        if !searching && !self.collections.is_empty() {
            let pinned = self.pinned();
            let all = self.more_collections;
            let order = if all {
                self.collection_order()
            } else if !pinned.is_empty() {
                pinned.clone()
            } else {
                // Nothing pinned yet: the fullest few, so the section is not bare.
                let mut by_size: Vec<usize> = (0..self.collections.len()).collect();
                by_size.sort_by_key(|i| std::cmp::Reverse(self.collections[*i].works.len()));
                by_size.truncate(6);
                by_size
            };
            let mut list = div().flex().flex_col();
            for at in order {
                let c = &self.collections[at];
                let on = self.pins.contains(&c.key);
                let key = c.key.clone();
                list = list.child(
                    div()
                        .id(("home-set", at))
                        .h(px(36.))
                        .px(px(10.))
                        .flex()
                        .items_center()
                        .gap(px(12.))
                        .rounded(skin.r_control)
                        .cursor_pointer()
                        .hover(move |s| s.bg(rgb(soft)))
                        .on_click(cx.listener(move |this, _, _, cx| this.open_collection(at, cx)))
                        .child(
                            div()
                                .w(px(self.column - 190.))
                                .flex_none()
                                .truncate()
                                .text_size(skin.label(14.5))
                                .child(c.name.clone()),
                        )
                        .child(div().flex_1())
                        .child(
                            div()
                                .flex_none()
                                .text_size(skin.label(13.))
                                .text_color(rgb(skin.c.faint))
                                .child(count(c.works.len())),
                        )
                        .child(
                            div()
                                .id(("pin", at))
                                .w(px(56.))
                                .flex_none()
                                .flex()
                                .justify_end()
                                .text_size(skin.label(12.))
                                .text_color(rgb(if on { skin.c.ink } else { skin.c.faint }))
                                .hover(move |s| s.text_color(rgb(print)))
                                .child(if on { "Pinned" } else { "Pin" })
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    cx.stop_propagation();
                                    this.pin(key.clone(), cx)
                                })),
                        ),
                );
            }
            let total = self.collections.len();
            column = column.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(
                        div()
                            .flex()
                            .justify_between()
                            .items_baseline()
                            .child(heading(if all || !pinned.is_empty() {
                                "Collections"
                            } else {
                                "Collections · pin the ones you are working on"
                            }))
                            .child(
                                link(
                                    "all-collections",
                                    if all {
                                        "Show fewer".to_owned()
                                    } else {
                                        format!("All {}", count(total))
                                    },
                                )
                                .on_click(cx.listener(
                                    |this, _, _, cx| {
                                        this.more_collections = !this.more_collections;
                                        cx.notify()
                                    },
                                )),
                            ),
                    )
                    .child(list),
            );
        }
        div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .child(top)
            .child(
                div()
                    .id("home-page")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .items_center()
                    .child(column),
            )
    }
    fn status_line(&self, status: &Status, skin: &Skin) -> Div {
        let mut text = div().flex().min_w_0().truncate();
        for (part, strong) in &status.parts {
            text = text.child(
                div()
                    .flex_none()
                    .when(*strong, |d| {
                        d.text_color(rgb(skin.c.print))
                            .font_weight(FontWeight::MEDIUM)
                    })
                    .child(SharedString::from(part.clone())),
            );
        }
        div()
            .h(px(34.))
            .flex_none()
            .flex()
            .items_center()
            .gap(px(10.))
            .px(px(28.))
            .border_t_1()
            .border_color(rgb(skin.c.rule))
            .text_size(skin.label(13.))
            .text_color(rgb(skin.c.quiet))
            .when(status.busy, |d| {
                d.child(
                    div()
                        .size(px(7.))
                        .flex_none()
                        .rounded_full()
                        .bg(rgb(skin.c.ink)),
                )
            })
            .child(text)
    }
}

impl Render for Library {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let skin = Skin::of(cx);
        if std::mem::take(&mut self.refocus) {
            if self.find.is_some() {
                window.focus(&self.field.read(cx).focus_handle(cx));
            } else {
                window.focus(&self.focus);
            }
        }
        #[cfg(target_os = "macos")]
        if !self.drop_installed
            && let Some(urls) = browser_drop::browser_drops(window)
        {
            self.drop_installed = true;
            cx.spawn(async move |this, cx| {
                while let Ok(url) = urls.recv().await {
                    if this
                        .update(cx, |this, cx| this.capture(SourceInput::Url(url), cx))
                        .is_err()
                    {
                        break;
                    }
                }
            })
            .detach();
        }
        let width = f32::from(window.viewport_size().width);
        let height = f32::from(window.viewport_size().height);
        let side = width >= 720. && self.side_open;
        self.column = ((width - if side { SIDEBAR } else { 0. }) * 0.66).clamp(COLUMN, COLUMN_MAX);
        let chosen = self.chosen_hit().cloned();
        let margin = self.margin_fits(window) && (chosen.is_some() || self.receipt.is_some());
        let list_width =
            width - if side { SIDEBAR } else { 0. } - if margin { MARGIN } else { 0. } - 56.;
        let count_hits = self.hits.len();
        let empty = count_hits == 0 && !self.initial_load && self.indexing.is_none();

        let mut list = div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .pt(px(4.))
            .child(
                div()
                    .px(px(28.))
                    .child(
                        div()
                            .mt(px(10.))
                            .mb(px(2.))
                            .font_family(skin.read.clone())
                            .font_weight(skin.heading_weight)
                            .text_size(px(22.))
                            .line_height(px(28.))
                            .child(self.shelf_title()),
                    )
                    .child(self.sub_line(&skin, cx)),
            );
        if empty {
            let first = self.tally.all == 0;
            list = list.child(
                div()
                    .pt(px(18.))
                    .border_t_1()
                    .border_color(rgb(skin.c.rule))
                    .mx(px(28.))
                    .text_size(skin.label(14.))
                    .line_height(px(20.))
                    .text_color(rgb(skin.c.quiet))
                    .child(if first {
                        "Add a folder, or drop a book here."
                    } else {
                        match self.shelf {
                            Shelf::Reading => "Nothing started yet. A book you open appears here.",
                            Shelf::WithNotes => {
                                "No notes yet. Select a passage while reading and press H or N."
                            }
                            Shelf::AddedLately => "Nothing added in the last two weeks.",
                            Shelf::Unfiled => "Nothing waiting. Drop or paste a book, paper or link and it waits here until you deal with it.",
                            _ => "No books here yet.",
                        }
                    }),
            );
        } else if self.view == View::List {
            let skin_rows = skin.clone();
            let title_w = (list_width - 312.).max(80.);
            list = list.child(
                uniform_list(
                    "work-list",
                    count_hits,
                    cx.processor(move |s, range: Range<usize>, _, cx| {
                        range.map(|i| s.row(i, title_w, &skin_rows, cx)).collect()
                    }),
                )
                .track_scroll(self.scroll.clone())
                .flex_1()
                .min_h_0(),
            );
        } else {
            let columns = (((list_width + 22.) / (118. + 22.)).floor() as usize).clamp(2, 12);
            let cell = ((list_width - 22. * (columns as f32 - 1.)) / columns as f32).floor();
            let rows = count_hits.div_ceil(columns);
            let skin_rows = skin.clone();
            list = list.child(
                uniform_list(
                    "work-wall",
                    rows,
                    cx.processor(move |s, range: Range<usize>, _, cx| {
                        range
                            .map(|row| s.wall_row(row, columns, cell, &skin_rows, cx))
                            .collect()
                    }),
                )
                .flex_1()
                .min_h_0()
                .pt(px(6.)),
            );
        }

        let mut body = div().flex_1().min_h_0().flex().child(list);
        if margin {
            let content = if let Some(receipt) = &self.receipt {
                sheet::receipt(receipt, &skin, cx)
            } else if let Some(hit) = &chosen {
                self.book_margin(hit, &skin, cx)
            } else {
                div()
            };
            body = body.child(
                div()
                    .id("book-margin")
                    .w(px(MARGIN))
                    .flex_none()
                    .h_full()
                    .overflow_y_scroll()
                    .border_l_1()
                    .border_color(rgb(skin.c.rule))
                    .px(px(24.))
                    .py(px(14.))
                    .child(content),
            );
        }
        let mut main = if self.home {
            self.home_page(side, height, &skin, cx)
        } else {
            div()
                .flex_1()
                .min_w_0()
                .h_full()
                .flex()
                .flex_col()
                .child(self.bar(side, &skin, cx))
                .child(body)
        };
        if let Some(status) = &self.status {
            main = main.child(self.status_line(status, &skin));
        }

        let mut surface = div()
            .id("library")
            .key_context("LeafdeskLibrary")
            .track_focus(&self.focus)
            .on_action(cx.listener(|s, _: &Up, _, cx| s.step(-1, cx)))
            .on_action(cx.listener(|s, _: &Down, _, cx| s.step(1, cx)))
            .on_action(cx.listener(|s, _: &OpenChosen, _, cx| {
                if let Some(hit) = s.chosen_hit().cloned() {
                    s.open_hit(&hit, cx)
                }
            }))
            .on_action(cx.listener(|s, _: &FileChosen, _, cx| s.file_chosen(cx)))
            .on_action(cx.listener(|s, _: &Reveal, _, cx| {
                if s.find.is_some() {
                    s.accept(true, cx)
                } else if let Some(hit) = s.chosen_hit() {
                    cx.reveal_path(&hit.reading_path)
                }
            }))
            .on_action(cx.listener(|s, _: &Dismiss, _, cx| {
                if s.offers.is_some() {
                    s.close_offers(cx);
                } else if s.sheet.is_some() {
                    s.sheet = None;
                } else {
                    s.chosen = None;
                    s.receipt = None;
                }
                cx.notify()
            }))
            .on_action(cx.listener(|s, _: &ListView, _, cx| {
                s.view = View::List;
                cx.notify()
            }))
            .on_action(cx.listener(|s, _: &CoversView, _, cx| {
                s.view = View::Covers;
                cx.notify()
            }))
            .on_drag_move::<ExternalPaths>(cx.listener(|_, _, _, cx| cx.notify()))
            .relative()
            .flex()
            .size_full()
            .min_h_0()
            .min_w_0()
            .bg(rgb(skin.c.paper))
            .text_color(rgb(skin.c.print))
            .font_family(skin.ui.clone())
            .text_size(skin.label(14.));
        if side {
            surface = surface.child(self.sidebar(&skin, cx));
        }
        surface = surface.child(main);

        if cx.has_active_drag() && self.sheet.is_none() {
            surface = surface.child(parts::drop_zone(
                inbox().map(|p| tilde(&p)).unwrap_or_default(),
                &skin,
            ));
        }
        if let Some(find) = self.find.as_ref().filter(|_| !self.home) {
            surface = surface.child(
                div()
                    .id("scrim")
                    .absolute()
                    .inset_0()
                    .bg(skin.scrim())
                    .occlude()
                    .flex()
                    .justify_center()
                    .items_start()
                    .pt(px(70.))
                    .on_click(cx.listener(|this, _, _, cx| this.close_find(cx)))
                    .child(self.find_bar(find, false, height, &skin, cx)),
            );
        }
        if let Some(sheet) = &self.sheet {
            surface = surface.child(
                div()
                    .absolute()
                    .inset_0()
                    .bg(skin.scrim())
                    .occlude()
                    .flex()
                    .justify_center()
                    .items_center()
                    .child(sheet::draw(sheet, &skin, cx)),
            );
        }
        if let Some(offers) = &self.offers {
            surface = surface.child(
                div()
                    .id("offers-scrim")
                    .absolute()
                    .inset_0()
                    .bg(skin.scrim())
                    .occlude()
                    .flex()
                    .justify_center()
                    .items_center()
                    .on_click(cx.listener(|this, _, _, cx| this.close_offers(cx)))
                    .child(self.offers_sheet(offers, &skin, cx)),
            );
        }
        surface
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pasted_markdown_is_recognised_and_a_plain_phrase_is_not() {
        let text = "# A quick note\n\nSome words of my own.\n";
        assert!(matches!(
            pasted_text(text).unwrap().as_slice(),
            [SourceInput::Markdown(_)]
        ));
        assert!(pasted_text("a collection of books").is_none());
    }
    #[test]
    fn a_pasted_line_is_recognised_for_what_it_is() {
        let doi = "10.1126/science.162.3859.1243";
        let input = source_input(doi).unwrap();
        assert_eq!(kind_of(doi, &input).0, "a DOI");
        let link = "https://example.org/paper.pdf";
        assert_eq!(kind_of(link, &source_input(link).unwrap()).0, "a link");
        let isbn = "9780140449136";
        assert_eq!(kind_of(isbn, &source_input(isbn).unwrap()).0, "an ISBN");
        assert!(source_input("read deliberately").is_none());
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().to_string_lossy().into_owned();
        assert_eq!(kind_of(&dir, &source_input(&dir).unwrap()).0, "a folder");
    }

    #[test]
    fn zotero_collections_are_read_from_their_pages() {
        let tmp = tempfile::tempdir().unwrap();
        let dir =
            crate::library::capture::folder(&tmp.path(), crate::library::capture::COLLECTIONS);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("commons-1a2b3c4d.md"),
            "---\ntype: leafdesk-collection\ntitle: Commons\npath: Commons\n---\n\n# Commons\n\n## Works\n\n- [[hardin-1968-abcd|The Tragedy of the Commons]]\n- [[ostrom-1990-ef01|Governing the Commons]]\n",
        )
        .unwrap();
        let found = read_collections(tmp.path());
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].name, "Commons");
        assert_eq!(found[0].key, "commons-1a2b3c4d.md");
        // A collection inside another is named by its whole path.
        std::fs::write(
            dir.join("buffet-9f8e7d6c.md"),
            "---\ntype: leafdesk-collection\ntitle: Buffet\npath: investing / Buffet\n---\n\n# Buffet\n",
        )
        .unwrap();
        assert_eq!(read_collections(tmp.path())[1].name, "investing / Buffet");
        assert_eq!(
            found[0].works,
            vec![
                tmp.path().join("sources/hardin-1968-abcd.md"),
                tmp.path().join("sources/ostrom-1990-ef01.md")
            ]
        );
    }
}
