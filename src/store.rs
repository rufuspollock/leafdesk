//! Portable JSON-LD annotation pages beside the source document. The application-specific
//! position and chapter properties use a separate namespace from W3C Web Annotation.
use crate::book::Book;
use anyhow::{Context, Result, bail, ensure};
use fs2::FileExt;
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::fs::{File, OpenOptions};
use std::io::{BufReader, Write};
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

pub fn sidecar_path(book: &Book) -> PathBuf {
    if book.path.is_dir() {
        return book.path.join(".leafdesk.json");
    }
    if let Some(record) = crate::library::capture::managed_record(&book.path) {
        return record.with_extension("leafdesk.json");
    }
    let mut name = book.path.file_name().unwrap_or_default().to_owned();
    name.push(".leafdesk.json");
    book.path.with_file_name(name)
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
        format!("../Files/{basename}")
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
        let persisted = snapshot(&sidecar_path(book))?;
        Ok(Self {
            notes: persisted.notes.clone(),
            position: persisted.position,
            baseline: RefCell::new(persisted),
        })
    }

    pub fn save(&self, book: &Book) -> Result<()> {
        let path = sidecar_path(book);
        let mut baseline = self.baseline.borrow_mut();
        if self.notes == baseline.notes && self.position == baseline.position {
            return Ok(());
        }
        let lock_name = format!(
            ".{}.lock",
            path.file_name().unwrap_or_default().to_string_lossy()
        );
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path.with_file_name(lock_name))?;
        lock.lock_exclusive()?;
        let mut disk = snapshot(&path)?;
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
        let mut temp =
            tempfile::NamedTempFile::new_in(path.parent().context("No annotation directory")?)?;
        serde_json::to_writer_pretty(&mut temp, &page(book, &disk))?;
        temp.write_all(b"\n")?;
        temp.as_file().sync_all()?;
        temp.persist(&path)
            .with_context(|| format!("Could not save annotations to {}", path.display()))?;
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
        let json: serde_json::Value =
            serde_json::from_slice(&std::fs::read(sidecar_path(&book)).unwrap()).unwrap();
        assert_eq!(
            json["items"][0]["target"]["selector"][0]["type"],
            "TextQuoteSelector"
        );
        assert!(
            !serde_json::to_string(&json)
                .unwrap()
                .contains(tmp.path().to_str().unwrap())
        );
        let copy = tempfile::tempdir().unwrap();
        std::fs::copy(&path, copy.path().join("Café.md")).unwrap();
        let moved = crate::book::load(&copy.path().join("Café.md")).unwrap();
        std::fs::copy(sidecar_path(&book), sidecar_path(&moved)).unwrap();
        assert_eq!(State::load(&moved).unwrap().notes, restored.notes);
    }
}
