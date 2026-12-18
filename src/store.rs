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
use std::fs::{File, OpenOptions};
use std::io::BufReader;
use std::path::{Path, PathBuf};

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

/// Chooses the notes file: beside the work, or in the library's `Notes` folder when one is
/// already there or, for a write, when the work's own folder cannot be written to.
fn resolve(book: &Book, library: Option<&Path>, for_write: bool) -> PathBuf {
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
    let writable = || {
        near.parent()
            .is_some_and(|d| tempfile::tempfile_in(d).is_ok())
    };
    if exists(&away) || (for_write && !writable()) {
        away
    } else {
        near
    }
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
                body: Body {
                    kind: "TextualBody".into(),
                    value: n.body.clone(),
                    format: "text/plain".into(),
                },
                target: Target {
                    kind: "SpecificResource".into(),
                    source: target_source,
                    chapter: n.chapter.clone(),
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
        // The lock keeps the name it had for JSON sidecars, which libraries already ignore.
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let stem = name.strip_suffix(crate::notes::SUFFIX).unwrap_or(
            if name == crate::notes::FOLDER_FILE {
                ""
            } else {
                &name
            },
        );
        let lock_name = format!(".{stem}{LEGACY_SUFFIX}.lock");
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path.with_file_name(lock_name))?;
        lock.lock_exclusive()?;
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
}
