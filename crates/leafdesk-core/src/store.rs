//! Notes and reading position for a work, kept in a Markdown page and a small locator file
//! beside it (see `notes`).
//! Older JSON-LD annotation pages are still read, and can be produced on request. Their
//! application-specific position and chapter properties use a separate namespace from W3C
//! Web Annotation.
use crate::book::Book;
use anyhow::{Context, Result, bail, ensure};
use fs2::FileExt;
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fs::{File, OpenOptions};
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Note {
    pub id: String,
    pub chapter: String,
    pub exact: String,
    pub prefix: String,
    pub suffix: String,
    pub start: usize,
    pub end: usize,
    pub body: String,
    /// When the highlight was made, as `2026-11-22T22:57:40Z`. Missing for notes written
    /// before 21 December 2026.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created: Option<String>,
    /// The pictures in the passage. A highlight of a picture alone has no words in `exact`,
    /// and its `start` and `end` are both the place in the text the picture stands at.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pictures: Vec<Picture>,
    /// For a figure marked on a PDF page, where its box is: left, top, width and height, in
    /// ten-thousandths of the page. Whole numbers, so that it reads back exactly as written.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub area: Option<Area>,
}

pub type Area = [u16; 4];

/// A picture in a highlighted passage, and the copy of it kept with the notes.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Picture {
    /// The picture's path in the book, or the page of a PDF it was marked on (`page-3`).
    pub src: String,
    /// Its caption, or the book's description of it.
    #[serde(default)]
    pub alt: String,
    /// The saved copy, as a path from the notes page: `garden.epub.notes/fig-1-6f1c2a9e.png`.
    #[serde(default)]
    pub file: String,
}

/// A moment, given in seconds since 1970, as `2026-11-22T22:57:40Z`.
pub fn utc(seconds: i64) -> String {
    let (days, time) = (seconds.div_euclid(86_400), seconds.rem_euclid(86_400));
    // Days to a calendar date, counting years from 1 March so a leap day comes last.
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_from_march = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_from_march + 2) / 5 + 1;
    let month = (month_from_march + 2) % 12 + 1;
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        time / 3_600,
        time / 60 % 60,
        time % 60
    )
}

fn now() -> String {
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    utc(since.map_or(0, |d| d.as_secs() as i64))
}

impl Note {
    pub fn new(
        chapter: String,
        exact: String,
        prefix: String,
        suffix: String,
        start: usize,
        end: usize,
        body: String,
    ) -> Self {
        Self {
            id: format!("urn:uuid:{}", uuid::Uuid::new_v4()),
            chapter,
            exact,
            prefix,
            suffix,
            start,
            end,
            body,
            created: Some(now()),
            pictures: Vec::new(),
            area: None,
        }
    }

    /// The passage in words, for places that show no pictures.
    pub fn words(&self) -> String {
        match self.pictures.first() {
            Some(picture) if self.exact.trim().is_empty() => match picture.alt.as_str() {
                "" => "Picture".to_owned(),
                alt => format!("Picture: {alt}"),
            },
            _ => self.exact.clone(),
        }
    }
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, Default, PartialEq)]
pub struct Position {
    pub chapter: usize,
    pub offset: f32,
}

#[derive(Clone, Debug, Default)]
pub struct State {
    pub notes: Vec<Note>,
    pub position: Position,
    baseline: RefCell<Snapshot>,
}
#[derive(Clone, Debug, Default)]
struct Snapshot {
    notes: Vec<Note>,
    position: Position,
}

#[derive(Serialize, Deserialize)]
struct Page {
    #[serde(rename = "@context")]
    context: serde_json::Value,
    #[serde(rename = "type")]
    kind: String,
    id: String,
    #[serde(rename = "leafdesk:edition")]
    edition: String,
    #[serde(rename = "leafdesk:position")]
    position: Position,
    items: Vec<Annotation>,
}
#[derive(Serialize, Deserialize)]
struct Annotation {
    id: String,
    #[serde(rename = "type")]
    kind: String,
    motivation: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    created: Option<String>,
    body: Body,
    target: Target,
}
#[derive(Serialize, Deserialize)]
struct Body {
    #[serde(rename = "type")]
    kind: String,
    value: String,
    format: String,
}
#[derive(Serialize, Deserialize)]
struct Target {
    #[serde(rename = "type")]
    kind: String,
    source: String,
    #[serde(rename = "leafdesk:chapter")]
    chapter: String,
    #[serde(
        rename = "leafdesk:pictures",
        default,
        skip_serializing_if = "Vec::is_empty"
    )]
    pictures: Vec<Picture>,
    #[serde(
        rename = "leafdesk:area",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    area: Option<Area>,
    selector: Vec<Selector>,
}
#[derive(Serialize, Deserialize)]
#[serde(tag = "type")]
enum Selector {
    TextQuoteSelector {
        exact: String,
        prefix: String,
        suffix: String,
    },
    TextPositionSelector {
        start: usize,
        end: usize,
    },
}

pub const LEGACY_SUFFIX: &str = ".leafdesk.json";

/// Where a work's notes sit beside it, as a file name ending.
fn beside(book: &Book, folder_file: &str, suffix: &str) -> PathBuf {
    if book.path.is_dir() {
        return book.path.join(folder_file);
    }
    if let Some(record) = crate::library::capture::managed_record(&book.path) {
        return record.with_extension(&suffix[1..]);
    }
    let mut name = book.path.file_name().unwrap_or_default().to_owned();
    name.push(suffix);
    book.path.with_file_name(name)
}

/// The JSON-LD sidecar used before notes were Markdown. Read when no Markdown file exists.
pub fn legacy_sidecar_path(book: &Book) -> PathBuf {
    beside(book, LEGACY_SUFFIX, LEGACY_SUFFIX)
}

/// Where notes go for a book inside a Calibre library: LeafDesk's own library, never Calibre's
/// folder. Calibre moves and renames a book when its title or author is corrected, which can
/// delete a notes file left beside it, so the name is made of what does not change: the Calibre
/// library's id, the number Calibre ends the book's folder with, and the format.
pub(crate) fn calibre_notes(file: &Path, library: &Path) -> Option<PathBuf> {
    let folder = file.parent()?;
    let number = folder.file_name()?.to_str()?;
    let number = number.strip_suffix(')')?.rsplit_once(" (")?.1;
    if number.is_empty() || !number.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let calibre = calibre_library_id(&folder.parent()?.parent()?.join("metadata.db"))?;
    let format = file.extension()?.to_str()?.to_lowercase();
    Some(library.join("Notes").join(format!(
        "calibre-{calibre}-{number}.{format}{}",
        crate::notes::SUFFIX
    )))
}

/// The id Calibre gives a library when it makes it. Remembered, since every book asks.
fn calibre_library_id(db: &Path) -> Option<String> {
    static KNOWN: Mutex<BTreeMap<PathBuf, String>> = Mutex::new(BTreeMap::new());
    if !db.is_file() {
        return None;
    }
    let mut known = KNOWN.lock().ok()?;
    if let Some(id) = known.get(db) {
        return Some(id.clone());
    }
    // `immutable` reads without locks, so Calibre is never held up and never holds this up.
    let mut uri = String::from("file:");
    for c in db.to_str()?.chars() {
        match c {
            '%' => uri.push_str("%25"),
            '?' => uri.push_str("%3f"),
            '#' => uri.push_str("%23"),
            c => uri.push(c),
        }
    }
    uri.push_str("?immutable=1");
    let id: String = rusqlite::Connection::open_with_flags(
        uri,
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY | rusqlite::OpenFlags::SQLITE_OPEN_URI,
    )
    .ok()?
    .query_row("SELECT uuid FROM library_id", [], |r| r.get(0))
    .ok()?;
    if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return None;
    }
    known.insert(db.to_owned(), id.clone());
    Some(id)
}

/// Chooses the notes file: beside the work, or in the library's `Notes` folder when one is
/// already there, when the work is in a Calibre library or, for a write, when the work's own
/// folder cannot be written to.
fn resolve(book: &Book, library: Option<&Path>, for_write: bool) -> PathBuf {
    resolve_with(book, library, for_write, || stands_for(book))
}

/// The library record that stands for a work: for a likely copy elsewhere on disk, or for a
/// second library record of the same file.
fn stands_for(book: &Book) -> Option<PathBuf> {
    let record = crate::library::capture::managed_record(&book.path);
    crate::library::index::twin_of(record.as_deref().unwrap_or(&book.path))
}

/// As `resolve`, given how to find the library book the work is likely a copy of.
fn resolve_with(
    book: &Book,
    library: Option<&Path>,
    for_write: bool,
    twin: impl FnOnce() -> Option<PathBuf>,
) -> PathBuf {
    let near = beside(book, crate::notes::FOLDER_FILE, crate::notes::SUFFIX);
    let exists = |page: &Path| page.exists() || crate::notes::locator_path(page).exists();
    if exists(&near) {
        return near;
    }
    let Some(library) = library else { return near };
    let name = book.path.file_name().unwrap_or_default().to_string_lossy();
    let code = &book.id[..book.id.len().min(8)];
    let away = library
        .join("Notes")
        .join(format!("{name}.{code}{}", crate::notes::SUFFIX));
    let calibre = calibre_notes(&book.path, library);
    if let Some(page) = calibre.as_deref().filter(|page| exists(page)) {
        return page.to_owned();
    }
    let writable = || {
        near.parent()
            .is_some_and(|d| tempfile::tempfile_in(d).is_ok())
    };
    if exists(&away) {
        return away;
    }
    // A likely copy of a library book with no notes of its own shares the book's notes.
    if let Some(record) = twin() {
        return record.with_extension(&crate::notes::SUFFIX[1..]);
    }
    if let Some(page) = calibre {
        return page;
    }
    if for_write && !writable() { away } else { near }
}

/// The library book whose notes a work shares: a likely copy of it, elsewhere on disk, that
/// has no notes file of its own.
pub fn shared_record(book: &Book) -> Option<PathBuf> {
    let record = stands_for(book)?;
    (sidecar_path(book) == record.with_extension(&crate::notes::SUFFIX[1..])).then_some(record)
}

/// The Markdown notes file for a work.
pub fn sidecar_path(book: &Book) -> PathBuf {
    resolve(
        book,
        crate::library::capture::vault_root().ok().as_deref(),
        false,
    )
}

/// The Markdown notes file to write for a work, which may fall back to the library folder.
pub fn write_path(book: &Book) -> PathBuf {
    resolve(
        book,
        crate::library::capture::vault_root().ok().as_deref(),
        true,
    )
}

pub fn load_legacy(path: &Path) -> Result<(Vec<Note>, Position)> {
    let old = snapshot(path)?;
    Ok((old.notes, old.position))
}

pub fn json_ld(book: &Book, notes: &[Note], position: Position) -> Result<String> {
    let snapshot = Snapshot {
        notes: notes.to_vec(),
        position,
    };
    Ok(serde_json::to_string_pretty(&page(book, &snapshot))?)
}

/// Reads the notes page and its locators, or the older JSON-LD sidecar when there are none.
fn read(book: &Book, path: &Path) -> Result<crate::notes::Doc> {
    let found = crate::notes::load(path)
        .with_context(|| format!("Invalid notes file {}", path.display()))?;
    Ok(match found {
        // A page of the reader's own with no notes in it does not hide an older sidecar.
        Some(mut doc) if crate::notes::is_bare(&doc, path) => {
            let old = snapshot(&legacy_sidecar_path(book))?;
            if doc.notes.is_empty() && !old.notes.is_empty() {
                doc.notes = old.notes;
                doc.position = old.position;
            }
            doc
        }
        Some(doc) => doc,
        None => {
            let old = snapshot(&legacy_sidecar_path(book))?;
            crate::notes::Doc::new(old.notes, old.position)
        }
    })
}

fn snapshot(path: &Path) -> Result<Snapshot> {
    let file = match File::open(path) {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Snapshot::default()),
        Err(e) => return Err(e.into()),
    };
    let page: Page = serde_json::from_reader(BufReader::new(file))
        .with_context(|| format!("Invalid annotation file {}", path.display()))?;
    ensure!(
        page.kind == "AnnotationPage",
        "Unsupported annotation file type"
    );
    let mut notes = Vec::new();
    for a in page.items {
        let mut quote = None;
        let mut pos = None;
        for selector in a.target.selector {
            match selector {
                Selector::TextQuoteSelector {
                    exact,
                    prefix,
                    suffix,
                } => quote = Some((exact, prefix, suffix)),
                Selector::TextPositionSelector { start, end } => pos = Some((start, end)),
            }
        }
        let (exact, prefix, suffix) = quote.context("Missing quote selector")?;
        let (start, end) = pos.context("Missing position selector")?;
        notes.push(Note {
            id: a.id,
            chapter: a.target.chapter,
            exact,
            prefix,
            suffix,
            start,
            end,
            body: a.body.value,
            created: a.created,
            pictures: a.target.pictures,
            area: a.target.area,
        });
    }
    Ok(Snapshot {
        notes,
        position: page.position,
    })
}

fn page(book: &Book, snapshot: &Snapshot) -> Page {
    let encode = |s: &str| {
        percent_encoding::utf8_percent_encode(s, percent_encoding::NON_ALPHANUMERIC).to_string()
    };
    let basename = encode(&book.path.file_name().unwrap_or_default().to_string_lossy());
    let source = if crate::library::capture::managed_record(&book.path).is_some() {
        format!("../files/{basename}")
    } else {
        basename
    };
    let items = snapshot
        .notes
        .iter()
        .map(|n| {
            let target_source = if book.path.is_dir() {
                n.chapter
                    .split('/')
                    .map(encode)
                    .collect::<Vec<_>>()
                    .join("/")
            } else if book.format == "PDF" {
                format!("{source}#page={}", n.chapter.trim_start_matches("page-"))
            } else if book.format == "Markdown" && book.chapters.len() == 1 {
                source.clone()
            } else {
                format!("{source}#chapter={}", encode(&n.chapter))
            };
            Annotation {
                id: n.id.clone(),
                kind: "Annotation".into(),
                motivation: if n.body.is_empty() {
                    "highlighting"
                } else {
                    "commenting"
                }
                .into(),
                created: n.created.clone(),
                body: Body {
                    kind: "TextualBody".into(),
                    value: n.body.clone(),
                    format: "text/plain".into(),
                },
                target: Target {
                    kind: "SpecificResource".into(),
                    source: target_source,
                    chapter: n.chapter.clone(),
                    pictures: n.pictures.clone(),
                    area: n.area,
                    selector: vec![
                        Selector::TextQuoteSelector {
                            exact: n.exact.clone(),
                            prefix: n.prefix.clone(),
                            suffix: n.suffix.clone(),
                        },
                        Selector::TextPositionSelector {
                            start: n.start,
                            end: n.end,
                        },
                    ],
                },
            }
        })
        .collect();
    Page {
        context: serde_json::json!(["http://www.w3.org/ns/anno.jsonld",{"leafdesk":"urn:leafdesk:"}]),
        kind: "AnnotationPage".into(),
        id: format!("urn:leafdesk:annotations:{}", book.id),
        edition: book.id.clone(),
        position: snapshot.position,
        items,
    }
}

/// Holds a notes page and its locators against other writers until the file is dropped.
fn lock(page: &Path) -> Result<File> {
    // The lock keeps the name it had for JSON sidecars, which libraries already ignore.
    let name = page.file_name().unwrap_or_default().to_string_lossy();
    let stem =
        name.strip_suffix(crate::notes::SUFFIX)
            .unwrap_or(if name == crate::notes::FOLDER_FILE {
                ""
            } else {
                &name
            });
    let lock = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(page.with_file_name(format!(".{stem}{LEGACY_SUFFIX}.lock")))?;
    lock.lock_exclusive()?;
    Ok(lock)
}

/// Gives the notes in a folder that have no date the one named here by note id, for highlights
/// imported before Leafdesk kept dates. Nothing else in the files changes. Returns how many.
pub fn date_notes(
    folder: &Path,
    dates: &std::collections::HashMap<String, String>,
) -> Result<usize> {
    let mut dated = 0;
    for entry in std::fs::read_dir(folder)? {
        let locators = entry?.path();
        let name = locators.file_name().unwrap_or_default().to_string_lossy();
        let Some(stem) = name.strip_suffix(".notes.jsonl") else {
            continue;
        };
        let page = locators.with_file_name(format!("{stem}{}", crate::notes::SUFFIX));
        // Most files need nothing, so look before taking the lock.
        if crate::notes::with_dates(&std::fs::read_to_string(&locators)?, dates).1 == 0 {
            continue;
        }
        let _lock = lock(&page)?;
        let (text, count) = crate::notes::with_dates(&std::fs::read_to_string(&locators)?, dates);
        crate::notes::replace(&locators, &text)?;
        dated += count;
    }
    Ok(dated)
}

impl State {
    pub fn load(book: &Book) -> Result<Self> {
        let persisted = read(book, &sidecar_path(book))?;
        Ok(Self {
            notes: persisted.notes.clone(),
            position: persisted.position,
            baseline: RefCell::new(Snapshot {
                notes: persisted.notes,
                position: persisted.position,
            }),
        })
    }

    /// Sets the position without counting it as moved, so the next save leaves the position
    /// on disk alone unless the reader moves again.
    pub fn keep_position(&mut self, position: Position) {
        self.position = position;
        self.baseline.get_mut().position = position;
    }

    pub fn save(&self, book: &Book) -> Result<()> {
        let mut baseline = self.baseline.borrow_mut();
        if self.notes == baseline.notes && self.position == baseline.position {
            return Ok(());
        }
        let path = write_path(book);
        std::fs::create_dir_all(path.parent().context("No annotation directory")?)?;
        let _lock = lock(&path)?;
        let mut disk = read(book, &path)?;
        // Apply only this view's edits. Independent notes from another running process survive.
        for old in &baseline.notes {
            let change = self.notes.iter().find(|n| n.id == old.id);
            if change == Some(old) {
                continue;
            }
            let current = disk.notes.iter().position(|n| n.id == old.id);
            if current.map(|i| &disk.notes[i]) == change {
                continue;
            }
            if current.map(|i| &disk.notes[i]) != Some(old) {
                bail!("This note changed in another window. Reopen the book before saving.")
            }
            if let Some(i) = current {
                if let Some(new) = change {
                    disk.notes[i] = new.clone()
                } else {
                    disk.notes.remove(i);
                }
            }
        }
        for note in self
            .notes
            .iter()
            .filter(|n| !baseline.notes.iter().any(|old| n.id == old.id))
        {
            if let Some(other) = disk.notes.iter().find(|n| n.id == note.id) {
                ensure!(
                    other == note,
                    "A note with the same identifier was saved elsewhere"
                );
            } else {
                disk.notes.push(note.clone())
            }
        }
        if self.position != baseline.position {
            disk.position = self.position
        }
        crate::notes::save(&disk, &crate::notes::Meta::of(book), &path)?;
        *baseline = Snapshot {
            notes: self.notes.clone(),
            position: self.position,
        };
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RealPath as _;

    #[test]
    fn moments_are_written_as_calendar_dates() {
        assert_eq!(utc(0), "1970-01-01T00:00:00Z");
        assert_eq!(utc(951_782_400), "2000-02-29T00:00:00Z");
        assert_eq!(utc(1_795_388_260), "2026-11-22T22:57:40Z");
        assert_eq!(utc(1_798_761_599), "2026-12-31T23:59:59Z");
        assert_eq!(utc(-1), "1969-12-31T23:59:59Z");
    }

    #[test]
    fn highlights_keep_their_date_and_older_ones_can_be_given_one() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("fern.md");
        std::fs::write(&path, "# Fern\n\nUncurling slowly.").unwrap();
        let book = crate::book::load(&path).unwrap();
        let mut state = State::load(&book).unwrap();
        let mut add = |id: &str, exact: &str, created: Option<&str>| {
            let mut note = Note::new(
                "fern.md".into(),
                exact.into(),
                "".into(),
                "".into(),
                5,
                9,
                "  kept exactly\n".into(),
            );
            assert!(note.created.is_some(), "a new highlight is dated");
            note.id = id.into();
            note.created = created.map(str::to_owned);
            state.notes.push(note);
        };
        add("a", "Uncurling", Some("2026-01-02T03:04:05Z"));
        add("b", "slowly", None);
        state.save(&book).unwrap();
        let page = std::fs::read_to_string(sidecar_path(&book)).unwrap();
        assert!(!page.contains("2026"), "the date stays off the page");

        let dates = [
            ("a".to_owned(), "1999-01-01T00:00:00Z".to_owned()),
            ("b".to_owned(), "2025-05-06T07:08:09Z".to_owned()),
        ]
        .into();
        assert_eq!(date_notes(tmp.path(), &dates).unwrap(), 1);
        assert_eq!(date_notes(tmp.path(), &dates).unwrap(), 0);
        let mut again = State::load(&book).unwrap();
        let created: Vec<_> = again.notes.iter().map(|n| n.created.as_deref()).collect();
        assert_eq!(
            created,
            [Some("2026-01-02T03:04:05Z"), Some("2025-05-06T07:08:09Z")]
        );
        assert_eq!(again.notes[1].body, state.notes[1].body);
        assert_eq!(std::fs::read_to_string(sidecar_path(&book)).unwrap(), page);
        // Dating a file writes what a save would have written.
        let locators = crate::notes::locator_path(&sidecar_path(&book));
        let before = std::fs::read_to_string(&locators).unwrap();
        again.position.offset = 0.25;
        again.save(&book).unwrap();
        let after = std::fs::read_to_string(&locators).unwrap();
        let notes = |text: &str| -> Vec<String> {
            text.lines()
                .filter(|l| l.contains("\"tag\""))
                .map(str::to_owned)
                .collect()
        };
        assert_eq!(notes(&before), notes(&after));
    }
    #[test]
    fn portable_selectors_and_concurrent_additions_survive_reopen() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("Café.md");
        std::fs::write(&path, "# Passage\n\n🍎 café, café.").unwrap();
        let book = crate::book::load(&path).unwrap();
        let mut a = State::load(&book).unwrap();
        let mut b = State::load(&book).unwrap();
        a.notes.push(Note::new(
            "Café.md".into(),
            "café".into(),
            "🍎 café, ".into(),
            ".".into(),
            15,
            19,
            "Second occurrence".into(),
        ));
        a.position = Position {
            chapter: 0,
            offset: 0.51,
        };
        a.save(&book).unwrap();
        b.notes.push(Note::new(
            "Café.md".into(),
            "🍎".into(),
            "".into(),
            " café".into(),
            7,
            8,
            "".into(),
        ));
        b.save(&book).unwrap();
        let restored = State::load(&book).unwrap();
        assert_eq!(restored.notes.len(), 2);
        assert_eq!(restored.notes[0], a.notes[0]);
        assert_eq!(restored.position, a.position);
        let markdown = std::fs::read_to_string(sidecar_path(&book)).unwrap();
        assert!(sidecar_path(&book).ends_with("Café.md.notes.md"));
        assert!(markdown.contains("\n> café ^"));
        assert!(markdown.contains("\n\nSecond occurrence\n"));
        assert!(
            !markdown.contains("urn:uuid"),
            "the page carries no machinery"
        );
        assert!(!markdown.contains(tmp.path().to_str().unwrap()));
        let json: serde_json::Value =
            serde_json::from_str(&json_ld(&book, &restored.notes, restored.position).unwrap())
                .unwrap();
        assert_eq!(
            json["items"][0]["target"]["selector"][0]["type"],
            "TextQuoteSelector"
        );
        let copy = tempfile::tempdir().unwrap();
        std::fs::copy(&path, copy.path().join("Café.md")).unwrap();
        let moved = crate::book::load(&copy.path().join("Café.md")).unwrap();
        std::fs::copy(sidecar_path(&book), sidecar_path(&moved)).unwrap();
        std::fs::copy(
            crate::notes::locator_path(&sidecar_path(&book)),
            crate::notes::locator_path(&sidecar_path(&moved)),
        )
        .unwrap();
        assert_eq!(State::load(&moved).unwrap().notes, restored.notes);
    }

    #[cfg(unix)]
    #[test]
    fn notes_fall_back_to_the_library_folder_when_the_books_folder_is_read_only() {
        use std::os::unix::fs::PermissionsExt;
        let tmp = tempfile::tempdir().unwrap();
        let (shelf, library) = (tmp.path().join("shelf"), tmp.path().join("library"));
        std::fs::create_dir_all(&shelf).unwrap();
        std::fs::write(shelf.join("fern.md"), "# Fern\n\nUncurling.").unwrap();
        let book = crate::book::load(&shelf.join("fern.md")).unwrap();
        let near = resolve(&book, Some(&library), true);
        assert_eq!(near, book.path.with_file_name("fern.md.notes.md"));
        std::fs::set_permissions(&shelf, std::fs::Permissions::from_mode(0o555)).unwrap();
        let away = resolve(&book, Some(&library), true);
        std::fs::set_permissions(&shelf, std::fs::Permissions::from_mode(0o755)).unwrap();
        if away == near {
            return; // Running as a user who can write anywhere.
        }
        let name = format!("fern.md.{}.notes.md", &book.id[..8]);
        assert_eq!(away, library.join("Notes").join(name));
        assert_eq!(resolve(&book, Some(&library), false), near);
        // Once notes exist in the library they are found there, and a file beside the book wins.
        std::fs::create_dir_all(away.parent().unwrap()).unwrap();
        std::fs::write(&away, "").unwrap();
        assert_eq!(resolve(&book, Some(&library), false), away);
        std::fs::write(&near, "").unwrap();
        assert_eq!(resolve(&book, Some(&library), true), near);
    }

    #[test]
    fn a_likely_copy_shares_the_library_books_notes_unless_it_has_its_own() {
        let tmp = tempfile::tempdir().unwrap();
        let (shelf, library) = (tmp.path().join("shelf"), tmp.path().join("library"));
        std::fs::create_dir_all(&shelf).unwrap();
        std::fs::create_dir_all(library.join("sources")).unwrap();
        std::fs::write(
            shelf.join("corridor.md"),
            "# The Narrow Corridor\n\nLiberty.",
        )
        .unwrap();
        let record = library.join("sources").join("the-narrow-corridor-a1.md");
        std::fs::write(&record, "---\ntype: leafdesk-source\n---\n").unwrap();
        let copy = crate::book::load(&shelf.join("corridor.md")).unwrap();
        let shared = library
            .join("sources")
            .join("the-narrow-corridor-a1.notes.md");
        let twin = || Some(record.clone());
        assert_eq!(resolve_with(&copy, Some(&library), false, twin), shared);
        assert_eq!(resolve_with(&copy, Some(&library), true, twin), shared);
        // Not a copy of anything: notes beside it, as before.
        let near = copy.path.with_file_name("corridor.md.notes.md");
        assert_eq!(resolve_with(&copy, Some(&library), true, || None), near);
        // Notes it already has stay its own.
        std::fs::write(&near, "").unwrap();
        assert_eq!(resolve_with(&copy, Some(&library), false, twin), near);
    }

    /// Calibre moves a book to a new folder when its title or author is corrected, and may
    /// delete what else was in the old one.
    #[test]
    fn notes_on_a_book_in_a_calibre_library_stay_out_of_it_and_survive_a_rename() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().real_path().unwrap();
        let (calibre, library) = (root.join("Calibre 100% #1"), root.join("library"));
        let old = calibre.join("Ann Gardener/The Gardn (3)");
        std::fs::create_dir_all(&old).unwrap();
        let db = rusqlite::Connection::open(calibre.join("metadata.db")).unwrap();
        db.execute_batch(
            "CREATE TABLE library_id(id INTEGER PRIMARY KEY, uuid TEXT NOT NULL);
             INSERT INTO library_id(uuid) VALUES('0f3a-made-up');",
        )
        .unwrap();
        let file = old.join("The Gardn - Ann Gardener.md");
        std::fs::write(&file, "# The Garden\n\nQuiet.").unwrap();
        let book = crate::book::load(&file).unwrap();
        let page = resolve_with(&book, Some(&library), true, || None);
        assert_eq!(
            page,
            library.join("Notes/calibre-0f3a-made-up-3.md.notes.md")
        );
        assert_eq!(resolve_with(&book, Some(&library), false, || None), page);
        assert_eq!(calibre_notes(&file, &library), Some(page.clone()));
        // A likely copy still shares the library book's notes.
        let record = library.join("sources/the-garden-a1.md");
        assert_eq!(
            resolve_with(&book, Some(&library), true, || Some(record)),
            library.join("sources/the-garden-a1.notes.md")
        );
        // Renamed by Calibre, with a write under way: the same notes.
        let _lock = db.unchecked_transaction().unwrap();
        let new = calibre.join("Ann Gardener/The Garden (3)");
        std::fs::create_dir_all(&new).unwrap();
        let moved = new.join("The Garden - Ann Gardener.md");
        std::fs::rename(&file, &moved).unwrap();
        std::fs::remove_dir_all(&old).unwrap();
        assert_eq!(calibre_notes(&moved, &library), Some(page));
        // Notes already beside a book stay where they are.
        let near = new.join("The Garden - Ann Gardener.md.notes.md");
        std::fs::write(&near, "").unwrap();
        let book = crate::book::load(&moved).unwrap();
        assert_eq!(resolve_with(&book, Some(&library), true, || None), near);
        // A folder that only looks like Calibre's is left alone.
        let plain = root.join("shelf/Ann/The Garden (3)/garden.md");
        assert_eq!(calibre_notes(&plain, &library), None);
    }
}
