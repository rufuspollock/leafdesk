//! Notes as Markdown: one `*.notes.md` file per work, readable in Obsidian or any editor.
//! Each note is a hidden marker line carrying the passage locator (W3C Web Annotation
//! quote and position selector fields), then the quotation as a blockquote, then the note.
//! The format is described in docs/notes-format.md. This module also converts the older
//! JSON-LD sidecars and backs the `leafdesk notes-convert` command.
use crate::book::Book;
use crate::store::{self, Note, Position};
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Map, Value};
use std::collections::HashMap;
use std::ffi::OsString;
use std::io::Write;
use std::path::{Path, PathBuf};

#[cfg(test)]
mod tests;

const SCHEMA: &str = "notes/1";
const MARK: &str = "<!-- leafdesk:note ";
const MARK_END: &str = "-->";
pub const SUFFIX: &str = ".notes.md";
pub const FOLDER_FILE: &str = "leafdesk-notes.md";

/// The contents of one notes file. Text Leafdesk does not own is carried through a rewrite.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Doc {
    pub notes: Vec<Note>,
    pub position: Position,
    /// Front matter lines with keys Leafdesk does not write.
    front: Vec<String>,
    /// Text between the front matter and the first note. `None` in a new file.
    preamble: Option<String>,
    /// Marker keys Leafdesk does not know, by note id.
    extra: HashMap<String, Map<String, Value>>,
}

impl Doc {
    pub fn new(notes: Vec<Note>, position: Position) -> Self {
        Self {
            notes,
            position,
            ..Self::default()
        }
    }
}

/// What the front matter says about the annotated work.
pub struct Meta {
    pub source: String,
    pub edition: String,
    pub title: String,
}

impl Meta {
    pub fn of(book: &Book) -> Self {
        let name = book
            .path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let source = if book.path.is_dir() {
            ".".into()
        } else if crate::library::capture::managed_record(&book.path).is_some() {
            format!("../Files/{name}")
        } else {
            name
        };
        Self {
            source,
            edition: book.id.clone(),
            title: book.title.split_whitespace().collect::<Vec<_>>().join(" "),
        }
    }
}

/// True for files Leafdesk writes notes into, which are never books or chapters. The name
/// alone is not enough: someone's own `lecture.notes.md` is still a document.
pub fn is_notes_file(path: &Path) -> bool {
    use std::io::Read;
    if !path
        .file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n == FOLDER_FILE || n.ends_with(SUFFIX))
    {
        return false;
    }
    let mut head = Vec::new();
    std::fs::File::open(path)
        .and_then(|f| f.take(4096).read_to_end(&mut head))
        .is_ok_and(|_| {
            let head = String::from_utf8_lossy(&head);
            head.contains("\nleafdesk: notes/") || head.contains(MARK)
        })
}

fn is_marker(line: &str) -> bool {
    let line = line.trim();
    line.starts_with(MARK) && line.ends_with(MARK_END)
}

fn blank(line: &&&str) -> bool {
    line.trim().is_empty()
}

/// Reads the visible quotation and note under a marker.
fn parse_block(lines: &[&str]) -> (String, String) {
    let mut i = lines.iter().take_while(blank).count();
    let mut quote = Vec::new();
    while i < lines.len() && lines[i].starts_with('>') {
        let line = &lines[i][1..];
        quote.push(line.strip_prefix(' ').unwrap_or(line));
        i += 1;
    }
    let mut rest = &lines[i..];
    rest = &rest[rest.iter().take_while(blank).count()..];
    rest = &rest[..rest.len() - rest.iter().rev().take_while(blank).count()];
    (quote.join("\n"), rest.join("\n"))
}

fn text(map: &mut Map<String, Value>, key: &str) -> Result<Option<String>> {
    match map.remove(key) {
        None => Ok(None),
        Some(Value::String(s)) => Ok(Some(s)),
        Some(_) => bail!("\"{key}\" must be text"),
    }
}

fn offset(map: &mut Map<String, Value>, key: &str) -> Result<usize> {
    map.remove(key)
        .and_then(|v| v.as_u64())
        .map(|n| n as usize)
        .with_context(|| format!("\"{key}\" must be a whole number"))
}

pub fn parse(source: &str) -> Result<Doc> {
    let source = source.trim_start_matches('\u{feff}').replace("\r\n", "\n");
    let lines: Vec<&str> = source.split('\n').collect();
    let mut doc = Doc::default();
    let mut body = &lines[..];
    if lines.first().is_some_and(|l| l.trim_end() == "---")
        && let Some(end) = lines[1..].iter().position(|l| l.trim_end() == "---")
    {
        // Line by line, so a key repeated by a union merge is tolerated: the last one wins.
        let mut in_position = false;
        for line in &lines[1..=end] {
            let (key, value) = line.split_once(':').unwrap_or((line, ""));
            // An editor may rewrite the position as an indented block. Read that too.
            if in_position && line.starts_with([' ', '\t']) {
                match key.trim() {
                    "chapter" => doc.position.chapter = value.trim().parse().unwrap_or_default(),
                    "offset" => doc.position.offset = value.trim().parse().unwrap_or_default(),
                    _ => {}
                }
                continue;
            }
            in_position = key == "position";
            match key {
                "leafdesk" => ensure!(
                    value.trim() == SCHEMA,
                    "This notes file uses format {}, which this Leafdesk cannot read",
                    value.trim()
                ),
                "source" | "edition" => {}
                "position" => {
                    let number = |name: &str| {
                        let rest = value.split_once(name)?.1.trim_start();
                        let rest = rest.strip_prefix(':')?.trim_start();
                        let end = rest.find([',', '}', ' ']).unwrap_or(rest.len());
                        Some(&rest[..end])
                    };
                    // A reading position that cannot be read is not worth refusing the notes for.
                    doc.position = Position {
                        chapter: number("chapter")
                            .and_then(|s| s.parse().ok())
                            .unwrap_or_default(),
                        offset: number("offset")
                            .and_then(|s| s.parse().ok())
                            .unwrap_or_default(),
                    };
                }
                _ => doc.front.push((*line).to_owned()),
            }
        }
        body = &lines[end + 2..];
    }
    let marks: Vec<usize> = (0..body.len()).filter(|&i| is_marker(body[i])).collect();
    let preamble = body[..marks.first().copied().unwrap_or(body.len())].join("\n");
    doc.preamble = Some(preamble.trim_matches('\n').to_owned());
    for (n, &at) in marks.iter().enumerate() {
        let line = body[at].trim();
        let json = &line[MARK.len()..line.len() - MARK_END.len()];
        let mut map: Map<String, Value> = serde_json::from_str(json)
            .with_context(|| format!("Unreadable note locator: {line}"))?;
        let end = marks.get(n + 1).copied().unwrap_or(body.len());
        let (quote, written) = parse_block(&body[at + 1..end]);
        let mut note = (|| -> Result<Note> {
            Ok(Note {
                id: text(&mut map, "id")?.context("\"id\" is missing")?,
                chapter: text(&mut map, "chapter")?.unwrap_or_default(),
                start: offset(&mut map, "start")?,
                end: offset(&mut map, "end")?,
                prefix: text(&mut map, "prefix")?.unwrap_or_default(),
                suffix: text(&mut map, "suffix")?.unwrap_or_default(),
                // A stored string wins over the visible text, which could not carry it exactly.
                exact: text(&mut map, "exact")?.unwrap_or(quote),
                body: text(&mut map, "body")?.unwrap_or(written),
            })
        })()
        .with_context(|| format!("Unreadable note locator: {line}"))?;
        if let Some(same) = doc.notes.iter().find(|other| other.id == note.id) {
            if *same == note {
                continue;
            }
            // Two versions of one note survived a merge. Keep both, under an identifier that
            // is the same on every reading so the second can be edited before it is rewritten.
            let original = note.id.clone();
            let mut n = 2;
            while doc.notes.iter().any(|other| other.id == note.id) {
                note.id = format!("{original}-{n}");
                n += 1;
            }
        }
        if !map.is_empty() {
            doc.extra.insert(note.id.clone(), map);
        }
        doc.notes.push(note);
    }
    Ok(doc)
}

fn json(s: &str) -> String {
    serde_json::to_string(s).expect("strings serialize")
}

/// A YAML value: bare when that is unambiguous, otherwise a double-quoted string.
fn scalar(s: &str) -> String {
    let plain = |c: char| c.is_alphanumeric() || "._/-".contains(c);
    if !s.is_empty()
        && s.chars().all(|c| plain(c) || c == ' ')
        && s.starts_with(plain)
        && s.ends_with(plain)
    {
        s.to_owned()
    } else {
        json(s)
    }
}

fn render_note(note: &Note, extra: Option<&Map<String, Value>>, out: &mut String) {
    let mut shown = String::new();
    if !note.exact.is_empty() {
        for line in note.exact.split('\n') {
            shown.push_str(if line.is_empty() { ">" } else { "> " });
            shown.push_str(line);
            shown.push('\n');
        }
        shown.push('\n');
    }
    for line in note.body.split('\n') {
        // A note that quotes a marker must not be read as the start of another note.
        if is_marker(line) {
            shown.push('\\');
        }
        shown.push_str(line);
        shown.push('\n');
    }
    let (exact, body) = parse_block(&shown.split('\n').collect::<Vec<_>>());
    let mut marker = format!(
        "{{\"id\":{},\"chapter\":{},\"start\":{},\"end\":{},\"prefix\":{},\"suffix\":{}",
        json(&note.id),
        json(&note.chapter),
        note.start,
        note.end,
        json(&note.prefix),
        json(&note.suffix)
    );
    // Reading normalises line endings, so a carriage return has to travel in the marker too.
    if exact != note.exact || note.exact.contains('\r') {
        marker.push_str(&format!(",\"exact\":{}", json(&note.exact)));
    }
    if body != note.body || note.body.contains('\r') {
        marker.push_str(&format!(",\"body\":{}", json(&note.body)));
    }
    for (key, value) in extra.into_iter().flatten() {
        marker.push_str(&format!(",{}:{value}", json(key)));
    }
    marker.push('}');
    // "--" would end the comment early. It can only occur inside a JSON string.
    let marker = marker.replace("--", "-\\u002d");
    out.push_str(&format!(
        "{MARK}{marker} {MARK_END}\n{}\n",
        shown.trim_end_matches('\n')
    ));
    out.push('\n');
}

pub fn render(doc: &Doc, meta: &Meta) -> String {
    let mut out = format!(
        "---\nleafdesk: {SCHEMA}\nsource: {}\nedition: {}\nposition: {{chapter: {}, offset: {}}}\n",
        scalar(&meta.source),
        meta.edition,
        doc.position.chapter,
        doc.position.offset
    );
    for line in &doc.front {
        out.push_str(line);
        out.push('\n');
    }
    out.push_str("---\n\n");
    let heading = format!("# Notes on {}", meta.title);
    let preamble = doc.preamble.as_deref().unwrap_or(&heading);
    if !preamble.is_empty() {
        out.push_str(preamble);
        out.push_str("\n\n");
    }
    for note in &doc.notes {
        render_note(note, doc.extra.get(&note.id), &mut out);
    }
    out.truncate(out.trim_end_matches('\n').len());
    out.push('\n');
    out
}

/// Finds the book an old JSON-LD sidecar belongs to.
fn book_for(sidecar: &Path) -> Option<PathBuf> {
    let name = sidecar.file_name()?.to_str()?;
    let stem = name.strip_suffix(store::LEGACY_SUFFIX)?;
    let dir = sidecar.parent()?;
    if stem.is_empty() {
        return Some(dir.to_owned());
    }
    let beside = dir.join(stem);
    if beside.exists() {
        return Some(beside);
    }
    crate::library::capture::reading_path(&dir.join(format!("{stem}.md")))
}

fn find_sidecars(dir: &Path, found: &mut Vec<PathBuf>) -> Result<()> {
    let mut entries = std::fs::read_dir(dir)
        .with_context(|| format!("Reading {}", dir.display()))?
        .collect::<std::io::Result<Vec<_>>>()?;
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        let kind = entry.file_type()?;
        if kind.is_dir() {
            if !name.starts_with('.') && name != "node_modules" && name != "target" {
                find_sidecars(&entry.path(), found)?;
            }
        } else if kind.is_file() && name.ends_with(store::LEGACY_SUFFIX) {
            found.push(entry.path());
        }
    }
    Ok(())
}

/// Writes the Markdown notes file for one old sidecar. The JSON file is only read, and an
/// existing notes file is never replaced. Returns a line describing what happened.
pub fn convert(sidecar: &Path) -> Result<String> {
    let book_path =
        book_for(sidecar).with_context(|| format!("No book found for {}", sidecar.display()))?;
    let book = crate::book::load(&book_path)?;
    let (notes, position) = store::load_legacy(sidecar)?;
    let target = store::write_path(&book);
    let count = notes.len();
    let check = |written: &str| -> Result<bool> {
        let doc = parse(written)?;
        Ok(doc.notes == notes && doc.position == position)
    };
    if let Ok(existing) = std::fs::read_to_string(&target) {
        return Ok(if check(&existing).unwrap_or(false) {
            format!("already converted  {}", target.display())
        } else {
            format!(
                "skipped  {} (a different notes file already exists at {})",
                sidecar.display(),
                target.display()
            )
        });
    }
    let markdown = render(&Doc::new(notes.clone(), position), &Meta::of(&book));
    ensure!(
        check(&markdown)?,
        "Conversion of {} would lose information; nothing was written",
        sidecar.display()
    );
    let dir = target.parent().context("No notes directory")?;
    std::fs::create_dir_all(dir)?;
    let mut temp = tempfile::NamedTempFile::new_in(dir)?;
    temp.write_all(markdown.as_bytes())?;
    temp.as_file().sync_all()?;
    temp.persist_noclobber(&target)
        .with_context(|| format!("Could not write {}", target.display()))?;
    Ok(format!(
        "converted  {} -> {} ({count} notes)",
        sidecar.display(),
        target.display()
    ))
}

const USAGE: &str = "Usage: leafdesk notes-convert PATH        Write Markdown notes from JSON-LD sidecars (a book, a sidecar or a folder)
       leafdesk notes-convert --json BOOK Print a book's notes as JSON-LD";

pub fn cli(args: &[OsString], out: &mut impl Write) -> Result<()> {
    match args {
        [flag, path] if flag == "--json" => {
            let book = crate::book::load(Path::new(path))?;
            let state = store::State::load(&book)?;
            writeln!(
                out,
                "{}",
                store::json_ld(&book, &state.notes, state.position)?
            )?;
        }
        [path] if !path.to_string_lossy().starts_with('-') => {
            let path = Path::new(path);
            let mut sidecars = Vec::new();
            if path.is_dir() {
                find_sidecars(path, &mut sidecars)?;
            } else if path.to_string_lossy().ends_with(store::LEGACY_SUFFIX) {
                sidecars.push(path.to_owned());
            } else {
                let sidecar = store::legacy_sidecar_path(&crate::book::load(path)?);
                ensure!(
                    sidecar.is_file(),
                    "No JSON-LD notes beside {}",
                    path.display()
                );
                sidecars.push(sidecar);
            }
            let mut failed = 0;
            for sidecar in &sidecars {
                match convert(sidecar) {
                    Ok(line) => writeln!(out, "{line}")?,
                    Err(e) => {
                        failed += 1;
                        writeln!(out, "failed  {}: {e:#}", sidecar.display())?
                    }
                }
            }
            if sidecars.is_empty() {
                writeln!(out, "No JSON-LD notes found under {}", path.display())?;
            } else {
                writeln!(
                    out,
                    "The JSON files were left untouched. Leafdesk reads the Markdown file once it exists."
                )?;
            }
            ensure!(failed == 0, "{failed} sidecar(s) could not be converted");
        }
        _ => bail!("{USAGE}"),
    }
    Ok(())
}
