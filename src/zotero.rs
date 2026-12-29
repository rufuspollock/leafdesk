//! Bulk import of a Zotero library into a Leafdesk library folder.
//!
//! Two readers (`sqlite` for a Zotero data directory, `export` for a BibTeX or CSL JSON export)
//! produce the same `Source`; one writer turns it into Markdown source records, files, collection
//! pages and margin notes. Nothing here writes to the Zotero directory.
use crate::store::{Note, State};
use anyhow::{Context, Result, bail, ensure};
use fs2::FileExt;
use leafdesk_core::RealPath as _;
use serde_yaml_ng::{Mapping, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::ffi::OsString;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

mod export;
mod html;
mod sqlite;
mod web;
pub use web::Web;
#[cfg(test)]
mod tests;

#[derive(Debug, Default)]
pub(crate) struct Source {
    pub items: Vec<Item>,
    pub collections: Vec<Collection>,
    /// Things this kind of source cannot carry, said once in the report.
    pub caveats: Vec<String>,
    /// The Zotero or export folder. Its files are copied, never linked to.
    pub home: Option<PathBuf>,
}
#[derive(Debug, Default, Clone)]
pub(crate) struct Item {
    /// Stable across runs: library and Zotero key, or the citation key of an export.
    pub uid: String,
    pub library: String,
    pub kind: String,
    pub title: String,
    pub fields: BTreeMap<String, String>,
    pub creators: Vec<Creator>,
    pub tags: Vec<String>,
    pub collections: Vec<String>,
    /// Zotero notes, already Markdown.
    pub notes: Vec<String>,
    pub attachments: Vec<Attachment>,
    pub related: Vec<String>,
}
#[derive(Debug, Default, Clone)]
pub(crate) struct Creator {
    pub name: String,
    pub role: String,
}
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) enum AttachmentKind {
    #[default]
    File,
    /// A saved web page. Skipped; the link is kept.
    Snapshot,
    /// A link with no file.
    Link,
}
#[derive(Debug, Default, Clone)]
pub(crate) struct Attachment {
    pub uid: String,
    pub title: String,
    pub kind: AttachmentKind,
    /// Where the file should be. It may be absent when Zotero never downloaded it.
    pub file: Option<PathBuf>,
    /// A file Zotero only pointed at. It is linked in place, never copied.
    pub linked: bool,
    pub url: Option<String>,
    pub annotations: Vec<Annotation>,
    /// Where Zotero's servers keep the file, such as `users/1/items/ABCD2345`, and its MD5.
    pub remote: Option<String>,
    pub md5: Option<String>,
}
#[derive(Debug, Default, Clone)]
pub(crate) struct Annotation {
    pub uid: String,
    pub text: String,
    pub comment: String,
    pub page_label: String,
    pub page_index: Option<usize>,
    /// When it was made, as `2026-11-22T22:57:40Z`.
    pub created: Option<String>,
}
#[derive(Debug, Default, Clone)]
pub(crate) struct Collection {
    pub uid: String,
    pub name: String,
    pub parent: Option<String>,
    pub library: String,
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Counts {
    pub items: usize,
    pub files: usize,
    pub collections: usize,
    pub annotations: usize,
    pub notes: usize,
    pub tags: usize,
    pub missing_files: usize,
    pub snapshots: usize,
}
impl Attachment {
    fn present(&self) -> bool {
        self.kind == AttachmentKind::File && self.file.as_ref().is_some_and(|p| p.is_file())
    }
}
impl Source {
    /// The size on disk of the attached files that are on this machine.
    pub fn file_bytes(&self) -> u64 {
        self.items
            .iter()
            .flat_map(|i| &i.attachments)
            .filter(|a| a.present())
            .filter_map(|a| std::fs::metadata(a.file.as_ref()?).ok())
            .map(|m| m.len())
            .sum()
    }
    pub fn counts(&self) -> Counts {
        let attachments = || self.items.iter().flat_map(|i| &i.attachments);
        Counts {
            items: self.items.len(),
            files: attachments().filter(|a| a.present()).count(),
            collections: self.collections.len(),
            annotations: attachments().map(|a| a.annotations.len()).sum(),
            notes: self.items.iter().map(|i| i.notes.len()).sum(),
            tags: self
                .items
                .iter()
                .flat_map(|i| &i.tags)
                .collect::<BTreeSet<_>>()
                .len(),
            missing_files: attachments()
                .filter(|a| a.kind == AttachmentKind::File && !a.present())
                .count(),
            snapshots: attachments()
                .filter(|a| a.kind == AttachmentKind::Snapshot)
                .count(),
        }
    }
}

#[derive(Debug, Default, Clone)]
pub struct Options {
    /// Folders searched for files that are already on disk; a match is linked instead of copied.
    pub also_in: Vec<PathBuf>,
    /// Import only these Zotero libraries (by name). Empty means all of them.
    pub libraries: Vec<String>,
    /// Keep the tags Zotero added automatically as well as the ones typed by hand.
    pub auto_tags: bool,
    /// Zotero's "linked attachment base directory", for `attachments:` paths.
    pub attachment_base: Option<PathBuf>,
    /// Fetch files Zotero has not downloaded to this machine from its servers.
    pub fetch: Option<Web>,
    /// Send each imported file to the library's own storage and free the local copy.
    pub offload: bool,
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Report {
    pub source: Counts,
    /// What is in the library after the run. Matches `source` when the import is complete.
    pub imported: Counts,
    pub new_records: usize,
    pub copied: usize,
    pub linked: usize,
    pub new_collections: usize,
    pub new_annotations: usize,
    /// Annotations saved as editable margin notes; the rest are quoted in the record.
    pub margin_notes: usize,
    /// Files fetched from Zotero's servers by this run.
    pub fetched: usize,
    /// Files sent to the library's storage and removed from this machine by this run.
    pub offloaded: usize,
    pub warnings: Vec<String>,
}
impl Report {
    pub fn complete(&self) -> bool {
        let (s, i) = (&self.source, &self.imported);
        (s.items, s.files, s.collections, s.annotations)
            == (i.items, i.files, i.collections, i.annotations)
    }
}

/// Read a Zotero data directory, or a BibTeX or CSL JSON export (a file or the folder holding it).
pub(crate) fn read(path: &Path, options: &Options) -> Result<Source> {
    if path.join("zotero.sqlite").is_file() {
        return sqlite::read(path, options);
    }
    let file = if path.is_dir() {
        let mut found = fs::read_dir(path)?
            .filter_map(|e| Some(e.ok()?.path()))
            .filter(|p| matches!(ext(p).as_str(), "bib" | "json"))
            .collect::<Vec<_>>();
        found.sort();
        ensure!(
            found.len() == 1,
            "{} holds no zotero.sqlite and not exactly one .bib or .json export",
            path.display()
        );
        found.remove(0)
    } else {
        path.to_owned()
    };
    ensure!(file.is_file(), "Nothing to import at {}", path.display());
    export::read(&file)
}

fn ext(path: &Path) -> String {
    path.extension()
        .and_then(|s| s.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase()
}
/// An extension that is safe to put in a file name of ours.
fn plain_ext(path: &Path) -> String {
    let e = ext(path).replace("markdown", "md");
    if !e.is_empty() && e.len() <= 8 && e.chars().all(|c| c.is_ascii_alphanumeric()) {
        e
    } else {
        "bin".into()
    }
}
/// Where a path will be once created: the nearest existing folder resolved, the rest appended.
fn resolved(path: &Path) -> PathBuf {
    let mut rest = Vec::new();
    let mut at = path.to_owned();
    loop {
        if let Ok(real) = at.real_path() {
            return rest.iter().rev().fold(real, |p, part| p.join(part));
        }
        match (
            at.file_name().map(|n| n.to_owned()),
            at.parent().map(|p| p.to_owned()),
        ) {
            (Some(name), Some(parent)) => {
                rest.push(name);
                at = if parent.as_os_str().is_empty() {
                    PathBuf::from(".")
                } else {
                    parent
                };
            }
            _ => return path.to_owned(),
        }
    }
}
fn readable(path: &Path) -> bool {
    matches!(ext(path).as_str(), "pdf" | "epub" | "md" | "markdown")
}
fn slug(name: &str) -> String {
    let slug = name
        .split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    // Short in bytes as well as characters, so a file name never grows past what a disk allows.
    let mut slug = slug.chars().take(40).collect::<String>().to_lowercase();
    while slug.len() > 60 {
        slug.pop();
    }
    if slug.is_empty() {
        "source".into()
    } else {
        slug
    }
}
fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn file_sha(path: &Path) -> Result<String> {
    let mut digest = Sha256::new();
    std::io::copy(&mut File::open(path)?, &mut digest)?;
    Ok(format!("{:x}", digest.finalize()))
}
fn write_new(path: &Path, text: &str) -> Result<()> {
    let mut tmp = tempfile::NamedTempFile::new_in(path.parent().context("No parent folder")?)?;
    tmp.write_all(text.as_bytes())?;
    tmp.as_file().sync_all()?;
    tmp.persist(path)?;
    Ok(())
}
fn one_line(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Files already on disk, found by size first and content hash only when sizes collide.
#[derive(Default)]
struct Elsewhere {
    by_size: HashMap<u64, Vec<PathBuf>>,
    hashes: HashMap<PathBuf, String>,
}
impl Elsewhere {
    fn scan(&mut self, dir: &Path) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if entry.file_name().to_string_lossy().starts_with('.') {
                continue;
            }
            match entry.file_type() {
                Ok(t) if t.is_dir() => self.scan(&path),
                Ok(t) if t.is_file() => {
                    if let Ok(meta) = entry.metadata() {
                        self.by_size.entry(meta.len()).or_default().push(path);
                    }
                }
                _ => {}
            }
        }
    }
    fn find(&mut self, file: &Path) -> Option<PathBuf> {
        let size = fs::metadata(file).ok()?.len();
        let candidates = self.by_size.get(&size)?.clone();
        let wanted = file_sha(file).ok()?;
        candidates.into_iter().find(|c| {
            let hash = match self.hashes.get(c) {
                Some(h) => h.clone(),
                None => {
                    let h = file_sha(c).unwrap_or_default();
                    self.hashes.insert(c.clone(), h.clone());
                    h
                }
            };
            hash == wanted
        })
    }
}

/// The text a reader selects from, as the page shows it: text nodes joined with nothing between.
pub(crate) fn shown_text(markup: &str) -> String {
    scraper::Html::parse_fragment(markup)
        .root_element()
        .text()
        .collect()
}

/// Find a highlighted passage in a page. Zotero and the page differ in line breaks, hyphens at
/// line ends, ligatures and quote marks, so only letters and digits are compared. A highlight
/// that runs on to the next page is anchored to the part on this one. Offsets count characters,
/// as the reader's do.
pub(crate) fn locate(page: &str, wanted: &str) -> Option<(usize, usize)> {
    let fold = |c: char| c.to_lowercase().next().unwrap_or(c);
    let letters = |text: &str| -> Vec<(usize, char)> {
        text.chars()
            .enumerate()
            .filter(|(_, c)| c.is_alphanumeric())
            .map(|(i, c)| (i, fold(c)))
            .collect()
    };
    let (hay, needle) = (letters(page), letters(wanted));
    if needle.is_empty() || hay.is_empty() {
        return None;
    }
    let matches = |i: usize, len: usize| (0..len).all(|j| hay[i + j].1 == needle[j].1);
    let whole = (needle.len() <= hay.len())
        .then(|| (0..=hay.len() - needle.len()).find(|&i| matches(i, needle.len())))
        .flatten()
        .map(|i| (i, needle.len()));
    // Otherwise the longest start of the passage that runs to the end of the page.
    let (at, len) = whole.or_else(|| {
        (hay.len().saturating_sub(needle.len() - 1)..hay.len().saturating_sub(19))
            .find(|&i| matches(i, hay.len() - i))
            .map(|i| (i, hay.len() - i))
    })?;
    let chars: Vec<char> = page.chars().collect();
    let mark = |c: &char| !c.is_alphanumeric() && !c.is_whitespace();
    // Take in the quote mark or full stop around the passage when the highlight had one.
    let mut start = hay[at].0;
    let mut end = hay[at + len - 1].0 + 1;
    let lead = wanted.trim().chars().take_while(mark).count();
    let trail = wanted.trim().chars().rev().take_while(mark).count();
    for _ in 0..lead {
        if start > 0 && mark(&chars[start - 1]) {
            start -= 1;
        }
    }
    for _ in 0..if len == needle.len() { trail } else { 0 } {
        if end < chars.len() && mark(&chars[end]) {
            end += 1;
        }
    }
    Some((start, end))
}

/// Place each annotation in the book. Returns the margin notes and the ones that have no place.
fn place_annotations<'a>(
    book: &crate::book::Book,
    annotations: &'a [Annotation],
) -> (Vec<Note>, Vec<&'a Annotation>) {
    let mut pages: HashMap<usize, Vec<char>> = HashMap::new();
    let mut page = |index: usize| -> Vec<char> {
        pages
            .entry(index)
            .or_insert_with(|| {
                let markup = if book.format == "PDF" {
                    crate::book::pdf_page_html(book, index).unwrap_or_default()
                } else {
                    book.chapters[index].html.clone()
                };
                shown_text(&markup).chars().collect()
            })
            .clone()
    };
    let (mut notes, mut loose) = (Vec::new(), Vec::new());
    for a in annotations {
        let mut find = |i: usize| {
            let text = page(i);
            let shown: String = text.iter().collect();
            locate(&shown, &a.text).map(|(start, end)| (i, text, start, end))
        };
        let on_page = a.page_index.filter(|i| *i < book.chapters.len());
        let hit = if a.text.trim().is_empty() {
            None
        } else if book.format == "PDF" {
            on_page.and_then(&mut find)
        } else {
            // Zotero names the chapter. Without that, accept the passage only where it occurs in
            // one chapter, so a repeated phrase is never pinned to the wrong place.
            on_page.and_then(&mut find).or_else(|| {
                let mut hits = (0..book.chapters.len()).filter_map(&mut find);
                let first = hits.next();
                if hits.next().is_some() { None } else { first }
            })
        };
        match hit {
            Some((i, text, start, end)) => notes.push(Note {
                id: format!("urn:zotero:{}", a.uid),
                chapter: book.chapters[i].id.clone(),
                exact: text[start..end].iter().collect(),
                prefix: text[start.saturating_sub(40)..start].iter().collect(),
                suffix: text[end..(end + 40).min(text.len())].iter().collect(),
                start,
                end,
                body: a.comment.clone(),
                created: a.created.clone(),
                pictures: Vec::new(),
                area: None,
            }),
            None => loose.push(a),
        }
    }
    (notes, loose)
}

struct Writer<'a> {
    root: PathBuf,
    source: &'a Source,
    /// Record files already in the library, by the identifier part of their name.
    existing: HashMap<String, String>,
    stems: HashMap<String, String>,
    elsewhere: Elsewhere,
    zotero_dirs: Vec<PathBuf>,
    /// What earlier runs brought in (notes, quoted highlights, margin notes), so that a run adds
    /// only what is new in Zotero and never restores something the reader deleted.
    ledger: BTreeSet<String>,
    had_ledger: bool,
    fetch: Option<Web>,
    /// Set when files are to be sent to the library's storage as they arrive.
    store: Option<crate::storage::Store>,
    /// Files fetched from Zotero ahead of their item, several at a time: uid to result.
    prefetched: HashMap<String, std::result::Result<PathBuf, String>>,
    /// Records whose files are to go to storage once the current batch is written.
    to_offload: Vec<PathBuf>,
    report: Report,
}
const LEDGER: &str = "zotero-import.json";
/// Items written per batch; see `import`.
const BATCH: usize = 30;
/// Files fetched from Zotero at once.
const AT_ONCE: usize = 6;
/// Where a file fetched from Zotero waits, inside `Files/`, until it is given its name.
const INCOMING: &str = ".incoming";

/// Import into the library folder at `root`. Safe to run again: existing records, files,
/// collection pages and notes are left as they are.
pub(crate) fn import(source: &Source, root: &Path, options: &Options) -> Result<Report> {
    // Never write into, or link into, a Zotero folder: the import must work with Zotero gone.
    let zotero_dirs: Vec<PathBuf> = source
        .home
        .iter()
        .filter_map(|p| p.real_path().ok())
        .collect();
    let target = resolved(root);
    ensure!(
        !zotero_dirs.iter().any(|z| target.starts_with(z)),
        "The library folder cannot be inside the Zotero folder"
    );
    for dir in [
        crate::library::capture::SOURCES,
        crate::library::capture::FILES,
        crate::library::capture::COLLECTIONS,
    ] {
        fs::create_dir_all(crate::library::capture::folder(root, dir))?;
    }
    let root = root.real_path()?;
    let ignore = root.join(".gitignore");
    if !ignore.exists() {
        fs::write(
            &ignore,
            "/files/\n/Files/\n.leafdesk-capture.lock\n.*.leafdesk.json.lock\n",
        )?;
    }
    let lock = File::options()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(root.join(".leafdesk-capture.lock"))?;
    lock.lock_exclusive()?;

    let mut elsewhere = Elsewhere::default();
    for dir in &options.also_in {
        let dir = dir
            .real_path()
            .with_context(|| format!("Cannot read {}", dir.display()))?;
        ensure!(
            !zotero_dirs
                .iter()
                .any(|z| dir.starts_with(z) || z.starts_with(&dir)),
            "--also-in cannot be, or contain, the Zotero folder"
        );
        ensure!(
            !dir.starts_with(&root) && !root.starts_with(&dir),
            "--also-in cannot be, or contain, the library folder"
        );
        elsewhere.scan(&dir);
    }
    let mut existing = HashMap::new();
    for entry in fs::read_dir(crate::library::capture::folder(
        &root,
        crate::library::capture::SOURCES,
    ))? {
        let name = entry?.file_name().to_string_lossy().into_owned();
        if let Some(stem) = name.strip_suffix(".md")
            && let Some((_, key)) = stem.rsplit_once('-')
            && key.len() == 20
        {
            existing.insert(key.to_owned(), stem.to_owned());
        }
    }
    let store = match options.offload {
        true => Some(
            crate::storage::Store::open(&root)?
                .context("--offload needs storage set up first. See leafdesk storage set.")?,
        ),
        false => None,
    };
    let ledger_path = root.join(LEDGER);
    let old_ledger = fs::read(&ledger_path).ok();
    let ledger: BTreeSet<String> = match &old_ledger {
        Some(bytes) => serde_json::from_slice::<serde_json::Value>(bytes)
            .ok()
            .and_then(|v| serde_json::from_value(v["imported"].clone()).ok())
            .context("zotero-import.json in the library is not readable")?,
        None => BTreeSet::new(),
    };
    let mut writer = Writer {
        root,
        source,
        existing,
        stems: HashMap::new(),
        elsewhere,
        zotero_dirs,
        had_ledger: old_ledger.is_some(),
        fetch: options.fetch.clone(),
        store,
        prefetched: HashMap::new(),
        to_offload: Vec::new(),
        ledger,
        report: Report {
            source: source.counts(),
            ..Default::default()
        },
    };
    for item in &source.items {
        let stem = writer.stem(&item.uid, &item.title);
        writer.stems.insert(item.uid.clone(), stem);
    }
    // In batches: fetch a batch's files from Zotero several at a time, write its records, then
    // send its files to storage several at a time, so the disk only ever holds one batch.
    for batch in source.items.chunks(BATCH) {
        writer.prefetch(batch);
        for item in batch {
            // One bad item is reported and the rest carry on; the counts then show the gap.
            if let Err(e) = writer.item(item) {
                writer
                    .report
                    .warnings
                    .push(format!("“{}” was not imported: {e:#}", item.title));
            }
        }
        writer.offload();
        writer.prefetched.clear();
        let _ = fs::remove_dir_all(
            crate::library::capture::folder(&writer.root, crate::library::capture::FILES)
                .join(INCOMING),
        );
    }
    writer.collections()?;
    let text = serde_json::to_string_pretty(&serde_json::json!({
        "about": "What leafdesk zotero-import has already brought in. Keep it so a later run adds only what is new.",
        "imported": writer.ledger,
    }))? + "\n";
    if old_ledger.as_deref() != Some(text.as_bytes()) {
        write_new(&ledger_path, &text)?;
    }
    // Count what is on disk, not what was attempted.
    let sources = crate::library::capture::folder(&writer.root, crate::library::capture::SOURCES);
    writer.report.imported.items = source
        .items
        .iter()
        .filter(|i| {
            sources
                .join(format!("{}.md", writer.stems[&i.uid]))
                .is_file()
        })
        .count();
    let mut tags = BTreeSet::new();
    for item in &source.items {
        tags.extend(&item.tags);
    }
    writer.report.imported.tags = tags.len();
    writer.report.imported.missing_files = writer.report.source.missing_files;
    writer.report.imported.snapshots = writer.report.source.snapshots;
    Ok(writer.report)
}

enum Placed {
    Copied,
    Linked,
    Present,
}

impl Writer<'_> {
    fn stem(&self, uid: &str, title: &str) -> String {
        let key = &sha(uid.as_bytes())[..20];
        self.existing
            .get(key)
            .cloned()
            .unwrap_or_else(|| format!("{}-{key}", slug(title)))
    }

    /// Put a file in `Files/` under `name`: a link when it already lives elsewhere, else a copy.
    fn place(&mut self, attachment: &Attachment, name: &str) -> Result<Placed> {
        let from = attachment.file.as_ref().context("No file")?;
        let target =
            crate::library::capture::folder(&self.root, crate::library::capture::FILES).join(name);
        if target.is_file() {
            return Ok(Placed::Present);
        }
        if target.symlink_metadata().is_ok() {
            // A link whose original has moved. It is ours, in the library; make it again.
            fs::remove_file(&target)?;
        }
        let inside_zotero = |p: &Path| {
            p.real_path()
                .is_ok_and(|p| self.zotero_dirs.iter().any(|z| p.starts_with(z)))
        };
        let original = if attachment.linked && !inside_zotero(from) {
            Some(from.real_path()?)
        } else {
            self.elsewhere.find(from)
        };
        #[cfg(unix)]
        if let Some(original) = original {
            std::os::unix::fs::symlink(&original, &target)?;
            return Ok(Placed::Linked);
        }
        // Windows lets a program make links only as an administrator or in Developer Mode.
        // Without that the file is copied: a second copy, and nothing lost.
        #[cfg(windows)]
        if let Some(original) = original
            && std::os::windows::fs::symlink_file(&original, &target).is_ok()
        {
            return Ok(Placed::Linked);
        }
        let mut tmp = tempfile::Builder::new().prefix(".import-").tempfile_in(
            crate::library::capture::folder(&self.root, crate::library::capture::FILES),
        )?;
        std::io::copy(&mut File::open(from)?, tmp.as_file_mut())?;
        tmp.as_file().sync_all()?;
        tmp.persist(&target)?;
        Ok(Placed::Copied)
    }

    /// Copy or link a file into `Files/` once. A file an earlier run brought in is left as it
    /// is, including when it has since been moved to storage.
    fn keep(&mut self, attachment: &Attachment, name: &str) -> Result<()> {
        let key = format!("f:{}", attachment.uid);
        if !self.ledger.contains(&key) {
            match self.place(attachment, name)? {
                Placed::Copied => self.report.copied += 1,
                Placed::Linked => self.report.linked += 1,
                Placed::Present => {}
            }
            self.ledger.insert(key);
        }
        self.report.imported.files += 1;
        Ok(())
    }

    /// Fetch from Zotero's servers the files of this item that are not on this machine.
    fn fetch_missing(&mut self, item: &mut Item) {
        for a in &mut item.attachments {
            let had = self.ledger.contains(&format!("f:{}", a.uid));
            if a.kind != AttachmentKind::File || a.present() {
                continue;
            }
            let mut have = had;
            if let (false, Some(fetched), Some(name)) = (
                had,
                self.prefetched.remove(&a.uid),
                a.file
                    .as_ref()
                    .and_then(|p| p.file_name())
                    .map(|n| n.to_owned()),
            ) {
                match fetched {
                    Ok(target) => {
                        a.file = Some(target);
                        a.linked = false;
                        self.report.fetched += 1;
                        have = true;
                    }
                    Err(e) => self.report.warnings.push(format!(
                        "{}: {} could not be fetched from Zotero: {e}",
                        item.title,
                        name.to_string_lossy()
                    )),
                }
            }
            if have {
                // Zotero did not have it on this machine, and the library does all the same.
                self.report.source.files += 1;
                self.report.source.missing_files =
                    self.report.source.missing_files.saturating_sub(1);
            }
        }
    }

    /// Fetch from Zotero, several at a time, the files of these items that are not on this
    /// machine and that no earlier run brought in.
    fn prefetch(&mut self, items: &[Item]) {
        let Some(web) = self.fetch.clone() else {
            return;
        };
        let incoming = crate::library::capture::folder(&self.root, crate::library::capture::FILES)
            .join(INCOMING);
        let jobs: Vec<(String, String, Option<String>, PathBuf)> = items
            .iter()
            .flat_map(|item| &item.attachments)
            .filter(|a| {
                a.kind == AttachmentKind::File
                    && !a.present()
                    && !self.ledger.contains(&format!("f:{}", a.uid))
            })
            .filter_map(|a| {
                let name = a.file.as_ref()?.file_name()?;
                Some((
                    a.uid.clone(),
                    a.remote.clone()?,
                    a.md5.clone(),
                    incoming.join(&sha(a.uid.as_bytes())[..12]).join(name),
                ))
            })
            .collect();
        let queue = std::sync::Mutex::new(jobs.into_iter());
        let results = std::sync::Mutex::new(HashMap::new());
        std::thread::scope(|scope| {
            for _ in 0..AT_ONCE {
                scope.spawn(|| {
                    loop {
                        let Some((uid, remote, md5, target)) = queue.lock().unwrap().next() else {
                            break;
                        };
                        let result = web
                            .file(&remote, &target, md5.as_deref())
                            .map(|()| target)
                            .map_err(|e| format!("{e:#}"));
                        results.lock().unwrap().insert(uid, result);
                    }
                });
            }
        });
        self.prefetched = results.into_inner().unwrap();
    }

    /// Send the batch's new files, extra files of a work included, to storage and free the
    /// local copies, several at a time.
    fn offload(&mut self) {
        let records = std::mem::take(&mut self.to_offload);
        let Some(store) = &self.store else {
            return;
        };
        let entries: Vec<crate::storage::Entry> = records
            .iter()
            .flat_map(|r| crate::storage::Entry::read_all(r))
            .filter(|e| e.place() == crate::storage::Place::Here)
            .collect();
        let outcome = crate::storage::offload(store, entries, |_| {});
        self.report.offloaded += outcome.done;
        for problem in outcome.problems {
            self.report
                .warnings
                .push(format!("not sent to storage: {problem}"));
        }
    }

    fn item(&mut self, original: &Item) -> Result<()> {
        let mut fetched = original.clone();
        self.fetch_missing(&mut fetched);
        let item = &fetched;
        let stem = self.stems[&item.uid].clone();
        // A file counts when it is here to copy, or an earlier run already brought it in.
        let ledger = self.ledger.clone();
        let have = |a: &Attachment| {
            a.kind == AttachmentKind::File
                && a.file.is_some()
                && (a.present() || ledger.contains(&format!("f:{}", a.uid)))
        };
        let files: Vec<&Attachment> = item.attachments.iter().filter(|a| have(a)).collect();
        // The first book-like file is the one the record opens, whether or not Zotero has
        // downloaded it yet, so the choice is the same on every run. Further ones get a record
        // each, so that each has its own margin notes.
        let mut books = item
            .attachments
            .iter()
            .filter(|a| a.kind == AttachmentKind::File && a.file.as_deref().is_some_and(readable));
        let primary = books.next().filter(|a| have(a));
        let editions: Vec<&Attachment> = books.filter(|a| have(a)).collect();
        let mut loose: Vec<&Annotation> = item
            .attachments
            .iter()
            .filter(|a| {
                !primary.is_some_and(|p| p.uid == a.uid) && !editions.iter().any(|e| e.uid == a.uid)
            })
            .flat_map(|a| &a.annotations)
            .collect();

        let mut other_files = Vec::new();
        for a in &files {
            let from = a.file.as_ref().unwrap();
            if readable(from) {
                continue;
            }
            let label = from.file_name().unwrap_or_default().to_string_lossy();
            let name = format!(
                "{stem}--{}-{}.{}",
                slug(&label),
                &sha(a.uid.as_bytes())[..6],
                plain_ext(from)
            );
            self.keep(a, &name)?;
            other_files.push((label.into_owned(), name));
        }

        let mut pending = Vec::new();
        let mut attachment = None;
        if let Some(a) = primary {
            let name = format!("{stem}.{}", plain_ext(a.file.as_ref().unwrap()));
            self.keep(a, &name)?;
            let notes = self.annotations(a, &name, &mut loose);
            pending.push((name.clone(), notes));
            attachment = Some(name);
        }
        let mut edition_stems = Vec::new();
        for a in &editions {
            let from = a.file.as_ref().unwrap();
            let label = from.file_name().unwrap_or_default().to_string_lossy();
            let title = format!("{} ({label})", item.title);
            let edition = self.stem(&a.uid, &title);
            let name = format!("{edition}.{}", plain_ext(from));
            self.keep(a, &name)?;
            let mut unplaced = Vec::new();
            let notes = self.annotations(a, &name, &mut unplaced);
            let mut meta = Mapping::new();
            let mut put = |k: &str, v: Value| meta.insert(k.into(), v);
            put("type", "leafdesk-source".into());
            put("id", sha(a.uid.as_bytes()).into());
            put("title", title.clone().into());
            put("source", "zotero".into());
            put("attachment", format!("../files/{name}").into());
            put("authors", short_authors(item).into());
            put("edition_of", format!("[[{stem}]]").into());
            let body = format!(
                "\n# {}\n\nAnother file of [[{stem}|{}]].\n\n[Open attachment](<../files/{name}>)\n",
                one_line(&title),
                one_line(&item.title)
            );
            self.record(&edition, meta, &body, &[], &unplaced)?;
            pending.push((name, notes));
            edition_stems.push((edition, label.into_owned()));
        }

        let (meta, body) = self.render(item, attachment.as_deref(), &other_files, &edition_stems);
        self.record(&stem, meta, &body, &item.notes, &loose)?;
        self.report.imported.notes += item
            .notes
            .iter()
            .filter(|n| self.ledger.contains(&note_key(&item.uid, n)))
            .count();

        // Margin notes are saved last: the note store files them beside the record it finds.
        for (name, notes) in pending {
            let new: Vec<Note> = notes
                .into_iter()
                .filter(|n| !self.ledger.contains(&format!("m:{}", n.id)))
                .collect();
            if new.is_empty() {
                continue;
            }
            let ids: Vec<String> = new.iter().map(|n| format!("m:{}", n.id)).collect();
            match self.save_notes(&name, new) {
                Ok(added) => {
                    self.report.new_annotations += added;
                    self.ledger.extend(ids);
                }
                Err(e) => self
                    .report
                    .warnings
                    .push(format!("{}: margin notes not saved: {e:#}", item.title)),
            }
        }
        for a in item.attachments.iter().flat_map(|a| &a.annotations) {
            if self.ledger.contains(&format!("m:urn:zotero:{}", a.uid)) {
                self.report.margin_notes += 1;
                self.report.imported.annotations += 1;
            } else if self.ledger.contains(&format!("q:{}", a.uid)) {
                self.report.imported.annotations += 1;
            }
        }
        if self.store.is_some() {
            let sources =
                crate::library::capture::folder(&self.root, crate::library::capture::SOURCES);
            let records = std::iter::once(&stem).chain(edition_stems.iter().map(|(stem, _)| stem));
            self.to_offload
                .extend(records.map(|record| sources.join(format!("{record}.md"))));
        }
        Ok(())
    }

    /// Margin notes for one book file. Annotations with no place in the text join `loose`.
    fn annotations<'a>(
        &mut self,
        attachment: &'a Attachment,
        name: &str,
        loose: &mut Vec<&'a Annotation>,
    ) -> Vec<Note> {
        if attachment.annotations.is_empty() {
            return Vec::new();
        }
        if !crate::library::capture::folder(&self.root, crate::library::capture::FILES)
            .join(name)
            .is_file()
        {
            // The file has gone to storage. What is already a margin note stays one; anything
            // new in Zotero is quoted in the record.
            loose.extend(
                attachment
                    .annotations
                    .iter()
                    .filter(|a| !self.ledger.contains(&format!("m:urn:zotero:{}", a.uid))),
            );
            return Vec::new();
        }
        match crate::book::load_for_search(
            &crate::library::capture::folder(&self.root, crate::library::capture::FILES).join(name),
        ) {
            Ok(book) => {
                let (notes, unplaced) = place_annotations(&book, &attachment.annotations);
                loose.extend(unplaced);
                notes
            }
            Err(e) => {
                self.report.warnings.push(format!(
                    "{name}: could not be read, so its {} annotations are quoted in the record: {e:#}",
                    attachment.annotations.len()
                ));
                loose.extend(&attachment.annotations);
                Vec::new()
            }
        }
    }

    fn save_notes(&self, name: &str, notes: Vec<Note>) -> Result<usize> {
        let book = crate::book::load_for_search(
            &crate::library::capture::folder(&self.root, crate::library::capture::FILES).join(name),
        )?;
        let mut state = State::load(&book)?;
        let mut new = 0;
        for note in notes {
            if !state.notes.iter().any(|n| n.id == note.id) {
                state.notes.push(note);
                new += 1;
            }
        }
        state.save(&book)?;
        Ok(new)
    }

    /// Write a record, or bring an existing one up to date without touching what is there: a
    /// file that has arrived since is added, and notes and highlights new in Zotero are appended.
    fn record(
        &mut self,
        stem: &str,
        mut meta: Mapping,
        body: &str,
        notes: &[String],
        loose: &[&Annotation],
    ) -> Result<()> {
        let uid = match meta.get("zotero").and_then(|z| z.get("key")) {
            Some(Value::String(key)) => key.clone(),
            _ => stem.to_owned(),
        };
        let keyed: Vec<(String, &String)> = notes.iter().map(|n| (note_key(&uid, n), n)).collect();
        let path = crate::library::capture::folder(&self.root, crate::library::capture::SOURCES)
            .join(format!("{stem}.md"));
        if !path.exists() {
            let mut yaml = serde_yaml_ng::to_string(&meta)?;
            if yaml.len() > 60_000 {
                // The app reads at most 64 KiB of front matter. Keep the record openable.
                let mut small = Mapping::new();
                small.insert("key".into(), uid.clone().into());
                meta.insert("zotero".into(), small.into());
                meta.remove("tags");
                yaml = serde_yaml_ng::to_string(&meta)?;
                self.report.warnings.push(format!(
                    "{stem}: too many details for the record's header; the extra Zotero fields and tags were left out"
                ));
            }
            let all: Vec<&String> = keyed.iter().map(|(_, n)| *n).collect();
            write_new(
                &path,
                &format!("---\n{yaml}---\n{body}{}", sections(&all, loose)),
            )?;
            self.report.new_records += 1;
        } else {
            let text = fs::read_to_string(&path)?;
            let mut updated = text.clone();
            if let Some(Value::String(attachment)) = meta.get("attachment")
                && let Some(rest) = text.strip_prefix("---\n")
                && let Some((yaml, old_body)) = rest.split_once("\n---\n")
                && !yaml.lines().any(|l| l.starts_with("attachment:"))
            {
                updated = format!(
                    "---\n{yaml}\nattachment: {attachment}\n---\n{old_body}\n[Open attachment](<{attachment}>)\n"
                );
            }
            // Other files of the work that have arrived since, say fetched on a later run.
            let arrived: Vec<&str> = body
                .lines()
                .filter(|l| l.starts_with("- [") && l.contains("](<../files/"))
                .filter(|l| {
                    let target = l.rsplit("](<").next().unwrap_or("");
                    !updated.contains(target)
                })
                .collect();
            if !arrived.is_empty() {
                if !updated.contains("\n## Other files\n") {
                    updated.push_str("\n## Other files\n\n");
                } else if !updated.ends_with('\n') {
                    updated.push('\n');
                }
                for line in arrived {
                    updated.push_str(line);
                    updated.push('\n');
                }
            }
            // With no ledger there is no telling what an earlier run wrote, so add nothing.
            if self.had_ledger {
                let new_notes: Vec<&String> = keyed
                    .iter()
                    .filter(|(key, _)| !self.ledger.contains(key))
                    .map(|(_, n)| *n)
                    .collect();
                let new_loose: Vec<&Annotation> = loose
                    .iter()
                    .copied()
                    .filter(|a| !self.ledger.contains(&format!("q:{}", a.uid)))
                    .collect();
                updated.push_str(&sections(&new_notes, &new_loose));
            }
            if updated != text {
                write_new(&path, &updated)?;
            }
        }
        self.ledger.extend(keyed.into_iter().map(|(key, _)| key));
        self.ledger
            .extend(loose.iter().map(|a| format!("q:{}", a.uid)));
        Ok(())
    }

    fn render(
        &self,
        item: &Item,
        attachment: Option<&str>,
        other_files: &[(String, String)],
        editions: &[(String, String)],
    ) -> (Mapping, String) {
        let field = |name: &str| item.fields.get(name).filter(|s| !s.trim().is_empty());
        let mut meta = Mapping::new();
        let mut put = |k: &str, v: Value| meta.insert(k.into(), v);
        put("type", "leafdesk-source".into());
        put("id", sha(item.uid.as_bytes()).into());
        put("title", one_line(&item.title).into());
        put("source", "zotero".into());
        let url = field("url")
            .cloned()
            .or_else(|| item.attachments.iter().find_map(|a| a.url.clone()));
        if let Some(url) = &url {
            put("url", url.clone().into());
        }
        if let Some(name) = attachment {
            put("attachment", format!("../files/{name}").into());
        }
        let all_names = authors(item);
        let names = short_authors(item);
        if !names.is_empty() {
            put("authors", names.clone().into());
        }
        let date = field("date").map(|d| clean_date(d));
        let year = date.as_ref().and_then(|d| year(d));
        if let Some(y) = year {
            put("year", y.into());
        }
        if let Some(d) = &date {
            put("date", d.clone().into());
        }
        put("item_type", item.kind.clone().into());
        let publication = [
            "publicationTitle",
            "bookTitle",
            "proceedingsTitle",
            "websiteTitle",
            "blogTitle",
        ]
        .iter()
        .find_map(|f| field(f));
        if let Some(p) = publication {
            put("publication", p.clone().into());
        }
        for (key, name) in [("publisher", "publisher"), ("doi", "DOI")] {
            if let Some(v) = field(name) {
                put(key, v.clone().into());
            }
        }
        if let Some(isbn) = field("ISBN").and_then(|v| v.split([' ', ',', ';']).next()) {
            put("isbn", isbn.into());
        }
        if !item.tags.is_empty() {
            put("tags", item.tags.clone().into());
        }
        let paths: Vec<String> = item
            .collections
            .iter()
            .filter_map(|c| self.collection_path(c))
            .collect();
        if !paths.is_empty() {
            put("collections", paths.into());
        }
        put("library", item.library.clone().into());
        // Everything else Zotero held, so that nothing needs Zotero afterwards.
        let mut zotero = Mapping::new();
        zotero.insert("key".into(), item.uid.clone().into());
        let roles: Vec<Value> = item
            .creators
            .iter()
            .filter(|c| !matches!(c.role.as_str(), "author" | ""))
            .map(|c| format!("{} ({})", c.name, c.role).into())
            .collect();
        if !roles.is_empty() {
            zotero.insert("contributors".into(), roles.into());
        }
        for (k, v) in &item.fields {
            if !matches!(k.as_str(), "title" | "abstractNote" | "url" | "date") && v.len() < 2000 {
                zotero.insert(k.clone().into(), v.clone().into());
            }
        }
        put("zotero", zotero.into());

        let mut body = format!("\n# {}\n", one_line(&item.title));
        let byline = [
            Some(names.join(", ")),
            year.map(|y| y.to_string()),
            publication.cloned(),
        ]
        .into_iter()
        .flatten()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" · ");
        if !byline.is_empty() {
            body.push_str(&format!("\n{byline}\n"));
        }
        if all_names.len() > names.len() {
            body.push_str(&format!("\nAll authors: {}\n", all_names.join(", ")));
        }
        if let Some(name) = attachment {
            body.push_str(&format!("\n[Open attachment](<../files/{name}>)\n"));
        }
        if let Some(url) = &url {
            body.push_str(&format!("\n[Open source](<{url}>)\n"));
        }
        if let Some(text) = field("abstractNote") {
            body.push_str(&format!("\n## Abstract\n\n{}\n", text.trim()));
        }
        if !other_files.is_empty() || !editions.is_empty() {
            body.push_str("\n## Other files\n\n");
            for (stem, label) in editions {
                body.push_str(&format!("- [[{stem}|{label}]]\n"));
            }
            for (label, name) in other_files {
                body.push_str(&format!("- [{label}](<../files/{name}>)\n"));
            }
        }
        let missing: Vec<String> = item
            .attachments
            .iter()
            .filter(|a| a.kind == AttachmentKind::File && !a.present())
            .map(|a| {
                a.file
                    .as_ref()
                    .and_then(|p| p.file_name())
                    .map_or(a.title.clone(), |n| n.to_string_lossy().into_owned())
            })
            .collect();
        if !missing.is_empty() {
            body.push_str("\n## Files Zotero listed but did not have on this machine\n\n");
            for name in missing {
                body.push_str(&format!("- {name}\n"));
            }
        }
        let related: Vec<&String> = item
            .related
            .iter()
            .filter(|r| self.stems.contains_key(*r))
            .collect();
        if !related.is_empty() {
            body.push_str("\n## Related\n\n");
            for uid in related {
                let title = self
                    .source
                    .items
                    .iter()
                    .find(|i| &i.uid == uid)
                    .map_or("", |i| &i.title);
                body.push_str(&format!("- [[{}|{}]]\n", self.stems[uid], one_line(title)));
            }
        }
        (meta, body)
    }

    fn collection_path(&self, uid: &str) -> Option<String> {
        let mut names = Vec::new();
        let mut next = Some(uid.to_owned());
        while let Some(uid) = next {
            ensure_progress(&names)?;
            let c = self.source.collections.iter().find(|c| c.uid == uid)?;
            names.push(c.name.clone());
            next = c.parent.clone();
        }
        names.reverse();
        Some(names.join(" / "))
    }

    /// One Markdown page per collection, listing its works, so empty ones and the tree survive.
    fn collections(&mut self) -> Result<()> {
        for c in &self.source.collections {
            let path_name = self
                .collection_path(&c.uid)
                .unwrap_or_else(|| c.name.clone());
            let stem = format!("{}-{}", slug(&c.name), &sha(c.uid.as_bytes())[..8]);
            let path =
                crate::library::capture::folder(&self.root, crate::library::capture::COLLECTIONS)
                    .join(format!("{stem}.md"));
            if path.exists() {
                self.report.imported.collections += 1;
                continue;
            }
            let mut meta = Mapping::new();
            meta.insert("type".into(), "leafdesk-collection".into());
            meta.insert("title".into(), c.name.clone().into());
            meta.insert("path".into(), path_name.into());
            meta.insert("library".into(), c.library.clone().into());
            let page = |c: &Collection| {
                format!(
                    "[[{}-{}|{}]]",
                    slug(&c.name),
                    &sha(c.uid.as_bytes())[..8],
                    c.name
                )
            };
            let mut body = format!("\n# {}\n", c.name);
            if let Some(parent) = c
                .parent
                .as_ref()
                .and_then(|p| self.source.collections.iter().find(|x| &x.uid == p))
            {
                body.push_str(&format!("\nIn {}\n", page(parent)));
            }
            let children: Vec<String> = self
                .source
                .collections
                .iter()
                .filter(|x| x.parent.as_ref() == Some(&c.uid))
                .map(page)
                .collect();
            if !children.is_empty() {
                body.push_str(&format!(
                    "\n## Collections\n\n- {}\n",
                    children.join("\n- ")
                ));
            }
            let works: Vec<String> = self
                .source
                .items
                .iter()
                .filter(|i| i.collections.contains(&c.uid))
                .map(|i| format!("[[{}|{}]]", self.stems[&i.uid], one_line(&i.title)))
                .collect();
            if !works.is_empty() {
                body.push_str(&format!("\n## Works\n\n- {}\n", works.join("\n- ")));
            }
            write_new(
                &path,
                &format!("---\n{}---\n{body}", serde_yaml_ng::to_string(&meta)?),
            )?;
            self.report.new_collections += 1;
            self.report.imported.collections += 1;
        }
        Ok(())
    }
}

/// Stop on a collection that is its own ancestor.
fn ensure_progress(names: &[String]) -> Option<()> {
    (names.len() < 64).then_some(())
}

fn authors(item: &Item) -> Vec<String> {
    let pick = |role: &str| -> Vec<String> {
        item.creators
            .iter()
            .filter(|c| c.role == role)
            .map(|c| c.name.clone())
            .collect()
    };
    let authors = pick("author");
    if authors.is_empty() {
        item.creators
            .first()
            .map(|c| pick(&c.role))
            .unwrap_or_default()
    } else {
        authors
    }
}
/// Zotero stores "2019-03-00 March 2019". Keep the sortable part without empty month or day.
fn clean_date(date: &str) -> String {
    let first = date.split_whitespace().next().unwrap_or_default();
    let b = first.as_bytes();
    if b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && first.chars().filter(|c| c.is_ascii_digit()).count() == 8
    {
        first
            .trim_end_matches("-00")
            .trim_end_matches("-00")
            .to_owned()
    } else {
        date.trim().to_owned()
    }
}
fn year(date: &str) -> Option<u64> {
    let digits: Vec<&str> = date
        .split(|c: char| !c.is_ascii_digit())
        .filter(|s| s.len() == 4)
        .collect();
    digits.first()?.parse().ok().filter(|y| *y > 0)
}
/// The record's header holds at most this many names; the body lists them all.
fn short_authors(item: &Item) -> Vec<String> {
    let mut names = authors(item);
    names.truncate(30);
    names
}
/// A Zotero note has no key in an export, and an edited note is worth having again, so a note
/// is known by its work and its text.
fn note_key(uid: &str, note: &str) -> String {
    format!("n:{uid}:{}", &sha(note.as_bytes())[..12])
}
/// Zotero's notes, and the highlights with no place in the file, as the end of a record.
fn sections(notes: &[&String], loose: &[&Annotation]) -> String {
    let mut body = String::new();
    if !notes.is_empty() {
        body.push_str("\n## Notes from Zotero\n");
        for note in notes {
            body.push_str(&format!("\n{}\n", note.trim()));
        }
    }
    highlights(&mut body, loose);
    body
}
fn highlights(body: &mut String, loose: &[&Annotation]) {
    if loose.is_empty() {
        return;
    }
    body.push_str("\n## Highlights from Zotero\n");
    for a in loose {
        body.push('\n');
        for line in a.text.trim().lines() {
            body.push_str(&format!("> {line}\n"));
        }
        let place = if a.page_label.is_empty() {
            String::new()
        } else {
            format!("p. {}", a.page_label)
        };
        let comment = a.comment.trim();
        let line = match (place.is_empty(), comment.is_empty()) {
            (false, false) => format!("{place}: {comment}"),
            (false, true) => place,
            (true, _) => comment.to_owned(),
        };
        if !line.is_empty() {
            if !a.text.trim().is_empty() {
                body.push('\n');
            }
            body.push_str(&format!("{line}\n"));
        }
    }
}

fn table(out: &mut dyn Write, report: &Report) -> std::io::Result<()> {
    let (s, i) = (&report.source, &report.imported);
    writeln!(out, "{:<14}{:>8}{:>10}", "", "Zotero", "Leafdesk")?;
    for (name, a, b, detail) in [
        (
            "Items",
            s.items,
            i.items,
            format!("{} new", report.new_records),
        ),
        (
            "Files",
            s.files,
            i.files,
            format!(
                "{} copied, {} linked in place",
                report.copied, report.linked
            ),
        ),
        (
            "Collections",
            s.collections,
            i.collections,
            format!("{} new", report.new_collections),
        ),
        (
            "Annotations",
            s.annotations,
            i.annotations,
            format!(
                "{} new margin notes, {} as margin notes in all, {} quoted in the record",
                report.new_annotations,
                report.margin_notes,
                i.annotations.saturating_sub(report.margin_notes)
            ),
        ),
        ("Notes", s.notes, i.notes, String::new()),
        ("Tags", s.tags, i.tags, String::new()),
    ] {
        writeln!(out, "{name:<14}{a:>8}{b:>10}  {detail}")?;
    }
    if report.fetched > 0 {
        writeln!(
            out,
            "{} files were fetched from Zotero's servers.",
            report.fetched
        )?;
    }
    if report.offloaded > 0 {
        writeln!(
            out,
            "{} files were sent to your storage and removed from this machine.",
            report.offloaded
        )?;
    }
    if s.missing_files > 0 {
        writeln!(
            out,
            "{} files are listed in Zotero but not on this machine; each record names them. --fetch-missing gets them from Zotero's servers.",
            s.missing_files
        )?;
    }
    if s.snapshots > 0 {
        writeln!(
            out,
            "{} saved web pages were skipped; their links are kept.",
            s.snapshots
        )?;
    }
    Ok(())
}

/// The receipt of an import as Markdown, kept as a file in the library.
pub fn receipt_text(from: &Path, root: &Path, report: &Report) -> String {
    let mut out = Vec::new();
    let _ = writeln!(
        out,
        "# Zotero import\n\nFrom `{}` into `{}`. Zotero was not changed.\n\n```",
        from.display(),
        root.display()
    );
    let _ = table(&mut out, report);
    let _ = writeln!(out, "```");
    if report.complete() {
        let _ = writeln!(out, "\nThe counts match.");
    } else {
        let _ = writeln!(
            out,
            "\nThe library does not match the source; see the counts above."
        );
    }
    if !report.warnings.is_empty() {
        let _ = writeln!(out, "\n## Notes\n");
        for warning in &report.warnings {
            let _ = writeln!(out, "- {warning}");
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// `leafdesk zotero-import …`
pub fn run(args: &[OsString], out: &mut dyn Write) -> Result<()> {
    let mut options = Options::default();
    let (mut from, mut to, mut dry) = (None, None, false);
    let (mut fetch, mut api) = (false, None);
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let mut value = |name: &str| {
            args.next()
                .cloned()
                .with_context(|| format!("{name} needs a value"))
        };
        match arg.to_str() {
            Some("--to") => to = Some(PathBuf::from(value("--to")?)),
            Some("--also-in") => options.also_in.push(value("--also-in")?.into()),
            Some("--attachment-base") => {
                options.attachment_base = Some(value("--attachment-base")?.into())
            }
            Some("--library") => options
                .libraries
                .push(value("--library")?.to_string_lossy().into_owned()),
            Some("--auto-tags") => options.auto_tags = true,
            Some("--dry-run") => dry = true,
            Some("--fetch-missing") => fetch = true,
            Some("--offload") => options.offload = true,
            Some("--zotero-api") => {
                api = Some(value("--zotero-api")?.to_string_lossy().into_owned())
            }
            Some(flag) if flag.starts_with("--") => {
                bail!("Unknown flag {flag}. See leafdesk --help.")
            }
            _ if from.is_none() => from = Some(PathBuf::from(arg)),
            _ => bail!("Expected one Zotero folder or export. See leafdesk --help."),
        }
    }
    let from = match from {
        Some(p) => p,
        None => dirs::home_dir()
            .context("Cannot locate the home folder")?
            .join("Zotero"),
    };
    if fetch && !dry {
        options.fetch = Some(Web::from_env(api)?);
    }
    let source = read(&from, &options)?;
    for caveat in &source.caveats {
        writeln!(out, "{caveat}")?;
    }
    if dry {
        let report = Report {
            source: source.counts(),
            imported: source.counts(),
            ..Default::default()
        };
        writeln!(out, "Dry run: nothing written. {} holds:", from.display())?;
        let s = &report.source;
        writeln!(
            out,
            "{} items, {} files, {} collections, {} annotations, {} notes, {} tags",
            s.items, s.files, s.collections, s.annotations, s.notes, s.tags
        )?;
        writeln!(
            out,
            "{} files not on this machine, {} saved web pages (skipped)",
            s.missing_files, s.snapshots
        )?;
        let fetchable = source
            .items
            .iter()
            .flat_map(|i| &i.attachments)
            .filter(|a| a.kind == AttachmentKind::File && !a.present() && a.remote.is_some())
            .count();
        writeln!(
            out,
            "{fetchable} of the files not on this machine can be fetched from Zotero's servers (--fetch-missing)"
        )?;
        return Ok(());
    }
    let root = match to {
        Some(p) => p,
        None => crate::library::capture::vault_root()?,
    };
    let report = import(&source, &root, &options)?;
    writeln!(out, "Imported {} into {}", from.display(), root.display())?;
    table(out, &report)?;
    for warning in &report.warnings {
        writeln!(out, "Note: {warning}")?;
    }
    ensure!(
        report.complete(),
        "The library does not match the source; see the counts above."
    );
    writeln!(
        out,
        "Counts match. Zotero was not changed. Run `leafdesk index {}` to make it searchable.",
        crate::library::capture::folder(&root, crate::library::capture::SOURCES).display()
    )?;
    Ok(())
}
