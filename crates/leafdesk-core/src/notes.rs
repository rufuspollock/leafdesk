//! Notes as a Markdown page with a small locator file beside it. The page (`*.notes.md`) is
//! ordinary prose: each highlight is a blockquote ending in an Obsidian block id (`^6f1c2a9e`)
//! with the reader's comment under it, and everything else on the page is the reader's own.
//! The locator file (`*.notes.jsonl`) has one JSON line per note with the W3C Web Annotation
//! quote and position selector fields, plus the reading position. The format is described in
//! docs/notes-format.md. This module also reads the two earlier formats (JSON-LD sidecars and
//! the single-file `notes/1` Markdown) and backs the `leafdesk notes-convert` command.
use crate::book::Book;
use crate::store::{self, Note, Picture, Position};
use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;
use serde_json::{Map, Value};
use std::collections::{HashMap, HashSet};
use std::ffi::OsString;
use std::io::Write;
use std::path::{Path, PathBuf};

#[cfg(test)]
mod tests;

const LOCATORS: &str = "locators/1";
const V1_SCHEMA: &str = "notes/1";
const MARK: &str = "<!-- leafdesk:note ";
const MARK_END: &str = "-->";
pub const SUFFIX: &str = ".notes.md";
pub const FOLDER_FILE: &str = "leafdesk-notes.md";

/// One work's notes as read from disk. The page text and anything in the locator file that
/// Leafdesk does not know are carried through a rewrite.
#[derive(Clone, Debug, Default)]
pub struct Doc {
    pub notes: Vec<Note>,
    pub position: Position,
    /// The page as it stands. `None` when there is no page yet.
    page: Option<String>,
    /// Block id on the page, by note id.
    tags: HashMap<String, String>,
    /// The quotation and comment each note's lines on the page stand for, by note id.
    seen: HashMap<String, (String, String)>,
    /// Locator keys Leafdesk does not know, by note id.
    extra: HashMap<String, Map<String, Value>>,
    /// Locator lines whose block id is not on the page, by block id. Kept as they are.
    orphans: Vec<(String, String)>,
    /// The page exactly as it was read, to leave its line endings and the file itself alone.
    original: Option<String>,
    /// The page is someone's own writing, with nothing of Leafdesk's in it.
    bare: bool,
    /// Lines in the locator file that are not Leafdesk's. Kept as they are.
    foreign: Vec<String>,
    /// The reading position as it was read, with when it was set and any fields of it this
    /// Leafdesk does not know. The time changes only when the position does.
    read_position: Option<Stamped>,
    /// Notes removed in the app, so a merge that brings one back cannot revive it.
    removed: Vec<Removed>,
}

/// A reading position as written in the locator file.
#[derive(Clone, Debug, Default)]
struct Stamped {
    position: Position,
    /// Milliseconds since 1970 when the position was set. Missing in files written before
    /// 18 December 2026, which count as oldest.
    at: Option<u64>,
    extra: Map<String, Value>,
}

/// A note removed in the app: `{"removed":{"id":…,"tag":…,"at":…}}`. Git's union merge
/// keeps both sides of nearby changes, so a removed note's line can come back when another
/// device changed the same file; this line says it stays removed. It has no `tag` key, so a
/// Leafdesk from before it existed keeps it as a line not its own instead of refusing it.
#[derive(Clone, Debug)]
struct Removed {
    id: String,
    tag: String,
    line: String,
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}

impl Doc {
    pub fn new(notes: Vec<Note>, position: Position) -> Self {
        Self {
            notes,
            position,
            ..Self::default()
        }
    }

    /// The block id a note has on the page (`6f1c2a9e`), if it has one yet.
    pub fn tag(&self, id: &str) -> Option<&str> {
        self.tags.get(id).map(String::as_str)
    }
}

/// What the locator file says about the annotated work.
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
        let mut edition = book.id.clone();
        let source = if book.path.is_dir() {
            ".".into()
        } else if let Some(record) = crate::store::shared_record(book) {
            // Notes shared with a library book keep saying they are on the book's own file.
            let page = record.with_extension(&SUFFIX[1..]);
            if let Some(theirs) = header_edition(&locator_path(&page)) {
                edition = theirs;
            }
            let file = crate::library::capture::reading_path(&record);
            let file = file
                .as_deref()
                .and_then(Path::file_name)
                .unwrap_or_default();
            format!("../files/{}", file.to_string_lossy())
        } else if crate::library::capture::managed_record(&book.path).is_some() {
            format!("../files/{name}")
        } else {
            name
        };
        Self {
            source,
            edition,
            title: book.title.split_whitespace().collect::<Vec<_>>().join(" "),
        }
    }
}

/// The edition a locator file names in its first line, if it has one.
fn header_edition(locators: &Path) -> Option<String> {
    let text = std::fs::read_to_string(locators).ok()?;
    let head: serde_json::Value = serde_json::from_str(text.lines().next()?).ok()?;
    Some(head.get("edition")?.as_str()?.to_owned())
}

/// The locator file that belongs to a notes page.
pub fn locator_path(page: &Path) -> PathBuf {
    page.with_extension("jsonl")
}

/// True for pages Leafdesk writes notes into, which are never books or chapters. The name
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
    if locator_path(path).is_file() {
        return true;
    }
    let mut head = Vec::new();
    std::fs::File::open(path)
        .and_then(|f| f.take(4096).read_to_end(&mut head))
        .is_ok_and(|_| {
            let head = String::from_utf8_lossy(&head);
            head.contains("\nleafdesk: notes/") || head.contains(MARK)
        })
}

fn clean(text: &str) -> String {
    text.trim_start_matches('\u{feff}').replace("\r\n", "\n")
}

/// A page as Leafdesk writes it: cleaned, ending in exactly one newline.
fn normal(text: &str) -> String {
    let mut text = clean(text);
    text.truncate(text.trim_end_matches('\n').len());
    text.push('\n');
    text
}

fn blank(line: &str) -> bool {
    line.trim().is_empty()
}

fn trim_blank<'a, 'b>(mut lines: &'a [&'b str]) -> &'a [&'b str] {
    while lines.first().is_some_and(|l| blank(l)) {
        lines = &lines[1..];
    }
    while lines.last().is_some_and(|l| blank(l)) {
        lines = &lines[..lines.len() - 1];
    }
    lines
}

fn valid_tag(tag: &str) -> bool {
    !tag.is_empty() && tag.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

/// The block id that ends a line, as in `> some words ^6f1c2a9e`.
fn trailing_tag(line: &str) -> Option<&str> {
    let line = line.trim_end();
    let at = line.rfind('^')?;
    let before = &line[..at];
    (valid_tag(&line[at + 1..]) && (before.is_empty() || before.ends_with([' ', '\t', '>'])))
        .then(|| &line[at + 1..])
}

/// A blockquote line, indented by up to three spaces as Markdown allows.
fn is_quote(line: &str) -> bool {
    let rest = line.trim_start_matches(' ');
    line.len() - rest.len() <= 3 && rest.starts_with('>')
}

/// The run of backticks or tildes that opens or closes a fenced code block on this line.
fn fence(line: &str) -> Option<(char, usize, &str)> {
    let line = line.trim_start();
    let mark = line.chars().next().filter(|c| "`~".contains(*c))?;
    let run = line.chars().take_while(|&c| c == mark).count();
    let rest = &line[run..];
    // Backticks later on the line make it inline code, not a fence.
    (run >= 3 && !(mark == '`' && rest.contains('`'))).then_some((mark, run, rest))
}

/// Follows fenced code blocks down a run of lines, as Markdown does: a block closes on a
/// run of the same mark at least as long as the one that opened it, with nothing after it.
#[derive(Default)]
struct Fences {
    open: Option<(char, usize)>,
}

impl Fences {
    /// Takes the next line. True when it is a fence line or inside a code block.
    fn inside(&mut self, line: &str) -> bool {
        match (self.open, fence(line)) {
            (None, Some((mark, run, _))) => {
                self.open = Some((mark, run));
                true
            }
            (Some((mark, run)), Some((m, r, rest))) if m == mark && r >= run && blank(rest) => {
                self.open = None;
                true
            }
            (open, _) => open.is_some(),
        }
    }
}

/// A heading or a horizontal rule: where a comment under a quotation stops.
fn is_break(line: &str) -> bool {
    let line = line.trim();
    let hashes = line.chars().take_while(|&c| c == '#').count();
    if (1..=6).contains(&hashes) && line[hashes..].chars().next().is_none_or(|c| c == ' ') {
        return true;
    }
    let marks: Vec<char> = line.chars().filter(|c| !c.is_whitespace()).collect();
    marks.len() >= 3 && "-*_".contains(marks[0]) && marks.iter().all(|&c| c == marks[0])
}

/// For a blockquote starting at `start`: the line after it and the block id it carries, if
/// `wanted` accepts one. The id may end any line of the quotation (an attribution may follow
/// it) or stand on its own line just after, the other form Obsidian accepts.
fn quote_run<'b>(
    lines: &[&'b str],
    start: usize,
    wanted: &dyn Fn(&str) -> bool,
) -> (usize, Option<&'b str>) {
    let mut end = start;
    while end < lines.len() && is_quote(lines[end]) {
        end += 1;
    }
    let inside = lines[start..end]
        .iter()
        .rev()
        .find_map(|l| trailing_tag(l).filter(|t| wanted(t)));
    if inside.is_some() {
        return (end, inside);
    }
    let next = end + usize::from(lines.get(end).is_some_and(|l| blank(l)));
    match lines.get(next).and_then(|l| l.trim().strip_prefix('^')) {
        Some(tag) if valid_tag(tag) && wanted(tag) => (next + 1, Some(tag)),
        _ => (end, None),
    }
}

enum Segment<'a, 'b> {
    Text(&'a [&'b str]),
    Note {
        tag: &'b str,
        quote: &'a [&'b str],
        body: &'a [&'b str],
    },
}

/// Splits a page into the notes Leafdesk knows (by block id) and everything else. A note is
/// a tagged blockquote and the comment under it, which runs to the next note, or to a heading
/// or horizontal rule outside a code block. The first quotation to carry a block id is the
/// note. A known block id always starts a note, even below a code block left open, so that a
/// slip in one comment cannot swallow the notes after it.
fn segments<'a, 'b>(lines: &'a [&'b str], known: &HashSet<&str>) -> Vec<Segment<'a, 'b>> {
    let mut used: HashSet<&str> = HashSet::new();
    let mut out = Vec::new();
    let (mut i, mut text) = (0, 0);
    while i < lines.len() {
        if !is_quote(lines[i]) {
            i += 1;
            continue;
        }
        let (end, tag) = quote_run(lines, i, &|t| known.contains(t) && !used.contains(t));
        let Some(tag) = tag else {
            i = end;
            continue;
        };
        used.insert(tag);
        if text < i {
            out.push(Segment::Text(&lines[text..i]));
        }
        let mut stop = end;
        let mut code = Fences::default();
        while stop < lines.len() {
            if is_quote(lines[stop]) {
                let (next, other) =
                    quote_run(lines, stop, &|t| known.contains(t) && !used.contains(t));
                if other.is_some() {
                    break;
                }
                stop = next;
            } else if !code.inside(lines[stop]) && is_break(lines[stop]) {
                break;
            } else {
                stop += 1;
            }
        }
        out.push(Segment::Note {
            tag,
            quote: &lines[i..end],
            body: &lines[end..stop],
        });
        (i, text) = (stop, stop);
    }
    if text < lines.len() {
        out.push(Segment::Text(&lines[text..]));
    }
    out
}

fn quote_lines(note: &Note, tag: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    if note.pictures.is_empty() || !note.exact.trim().is_empty() {
        lines.extend(
            note.exact
                .split('\n')
                .map(|l| format!("> {l}").trim_end().to_owned()),
        );
    }
    for picture in &note.pictures {
        if !lines.is_empty() {
            lines.push(">".to_owned());
        }
        lines.push(format!("> {}", picture_link(picture)));
    }
    let last = lines.last_mut().expect("split yields a line");
    last.push_str(&format!(" ^{tag}"));
    lines
}

/// A picture as Markdown shows it, linked to the copy beside the page.
fn picture_link(picture: &Picture) -> String {
    let mut alt = String::new();
    for c in picture
        .alt
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
    {
        if matches!(c, '\\' | '[' | ']' | '`' | '*' | '_' | '<') {
            alt.push('\\');
        }
        alt.push(c);
    }
    const PLAIN: percent_encoding::AsciiSet = percent_encoding::NON_ALPHANUMERIC
        .remove(b'/')
        .remove(b'.')
        .remove(b'-')
        .remove(b'_');
    let file = percent_encoding::utf8_percent_encode(&picture.file, &PLAIN);
    format!("![{alt}]({file})")
}

/// The folder beside a notes page that holds the pictures its highlights keep.
fn picture_folder(page: &Path) -> PathBuf {
    page.with_extension("")
}

/// Keeps a copy of a picture beside a notes page, and returns its path from the page. The
/// name carries a code made from the picture itself, so the same picture is kept once and two
/// devices that save it agree.
pub fn keep_picture(page: &Path, src: &str, kind: &str, bytes: &[u8]) -> Result<String> {
    use sha2::{Digest, Sha256};
    let stem: String = Path::new(src)
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
        .take(40)
        .collect();
    let stem = if stem.is_empty() { "picture" } else { &stem };
    let code = format!("{:x}", Sha256::digest(bytes));
    let name = format!("{stem}-{}.{kind}", &code[..8]);
    let folder = picture_folder(page);
    std::fs::create_dir_all(&folder)
        .with_context(|| format!("Could not make {}", folder.display()))?;
    let path = folder.join(&name);
    if !std::fs::read(&path).is_ok_and(|old| old == bytes) {
        let mut temp = tempfile::NamedTempFile::new_in(&folder)?;
        temp.write_all(bytes)?;
        temp.as_file().sync_all()?;
        temp.persist(&path)
            .with_context(|| format!("Could not save {}", path.display()))?;
    }
    let folder = folder.file_name().unwrap_or_default().to_string_lossy();
    Ok(format!("{folder}/{name}"))
}

/// The name of a saved picture, when it is one `keep_picture` could have made.
fn picture_name(file: &str) -> Option<&str> {
    let (_, name) = file.rsplit_once('/')?;
    let plain = |c: char| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.');
    (!name.is_empty() && !name.starts_with('.') && name.chars().all(plain)).then_some(name)
}

/// The bytes of a picture kept with a page's notes. Only its own picture folder is read.
pub fn kept_picture(page: &Path, file: &str) -> Option<Vec<u8>> {
    std::fs::read(picture_folder(page).join(picture_name(file)?)).ok()
}

/// Deletes the saved pictures of a highlight that has been removed, except any that the notes
/// page or another highlight still names. Only files in the page's own picture folder are
/// touched, whatever the locator file says.
pub fn drop_pictures(page: &Path, note: &Note) {
    let folder = picture_folder(page);
    // When either file cannot be read, nothing can be said to be unused.
    let (Ok(text), Ok(locators)) = (
        std::fs::read_to_string(page),
        std::fs::read_to_string(locator_path(page)),
    ) else {
        return;
    };
    for picture in &note.pictures {
        let Some(name) = picture_name(&picture.file) else {
            continue;
        };
        if !text.contains(name) && !locators.contains(name) {
            let _ = std::fs::remove_file(folder.join(name));
        }
    }
    // Fails, as it should, while anything is left in it.
    let _ = std::fs::remove_dir(&folder);
}

/// A comment as it is shown on the page: without blank lines at either end, and with any line
/// that would be read as structure (a heading, a rule, another note's block id, a code fence
/// left open) escaped so that Markdown shows it literally.
fn shown(body: &str, known: &HashSet<&str>) -> Vec<String> {
    let lines: Vec<&str> = body.split('\n').map(|l| l.trim_end_matches('\r')).collect();
    let lines = trim_blank(&lines);
    let mut escaped: HashSet<usize> = HashSet::new();
    // A fence that never closes would run on into what follows, so it is shown literally,
    // and the lines after it are read again without it.
    loop {
        let mut code = Fences::default();
        let mut opened = None;
        let mut next = escaped.clone();
        for (i, line) in lines.iter().enumerate() {
            if escaped.contains(&i) {
                continue;
            }
            let tagged = (is_quote(line) && trailing_tag(line).is_some_and(|t| known.contains(t)))
                || line
                    .trim()
                    .strip_prefix('^')
                    .is_some_and(|t| known.contains(t));
            if is_quote(line) {
                if tagged {
                    next.insert(i);
                }
                continue;
            }
            let was_open = code.open.is_some();
            let in_code = code.inside(line);
            if !was_open && code.open.is_some() {
                opened = Some(i);
            }
            if tagged || (!in_code && is_break(line)) {
                next.insert(i);
            }
        }
        match opened.filter(|_| code.open.is_some()) {
            Some(at) => {
                escaped.insert(at);
            }
            None => {
                escaped = next;
                break;
            }
        }
    }
    lines
        .iter()
        .enumerate()
        .map(|(i, line)| {
            if escaped.contains(&i) {
                format!("\\{line}")
            } else {
                (*line).to_owned()
            }
        })
        .collect()
}

/// True when the page shows this comment. Whether a line naming a block id was escaped
/// depends on which notes existed when it was written, so that difference is ignored.
fn same_comment(shown: &[String], on_page: &str) -> bool {
    let loose = |line: &str| -> String {
        let rest = line.strip_prefix('\\').unwrap_or(line);
        let names_a_block = (is_quote(rest) && trailing_tag(rest).is_some())
            || rest.trim().strip_prefix('^').is_some_and(valid_tag);
        if names_a_block { rest } else { line }.to_owned()
    };
    let shown: Vec<String> = shown.iter().map(|l| loose(l)).collect();
    let page: Vec<String> = on_page.split('\n').map(loose).collect();
    read_body(&shown) == read_body(&page)
}

/// The lines under a quotation: a blank line, then the comment and another blank line if
/// there is a comment.
fn body_lines(body: &str, known: &HashSet<&str>) -> Vec<String> {
    let mut out = vec![String::new()];
    out.extend(shown(body, known));
    if out.len() > 1 {
        out.push(String::new());
    }
    out
}

/// The comment a reader of the page would take from these lines.
fn read_body<S: AsRef<str>>(lines: &[S]) -> String {
    let lines: Vec<&str> = lines.iter().map(AsRef::as_ref).collect();
    trim_blank(&lines).join("\n")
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

/// Reads a locator from a JSON object, leaving the keys Leafdesk does not know in `map`.
/// The quotation and comment are returned apart, since either may be absent.
fn locator(map: &mut Map<String, Value>) -> Result<(Note, Option<String>, Option<String>)> {
    let exact = text(map, "exact")?;
    let body = text(map, "body")?;
    let note = Note {
        id: text(map, "id")?.context("\"id\" is missing")?,
        chapter: text(map, "chapter")?.unwrap_or_default(),
        start: offset(map, "start")?,
        end: offset(map, "end")?,
        prefix: text(map, "prefix")?.unwrap_or_default(),
        suffix: text(map, "suffix")?.unwrap_or_default(),
        exact: String::new(),
        body: String::new(),
        // A date in some other form is left with the keys Leafdesk does not know.
        created: match map.get("created") {
            Some(Value::String(_)) => text(map, "created")?,
            _ => None,
        },
        // So are pictures in a form this Leafdesk cannot read.
        pictures: match map.get("pictures").map(|v| Vec::deserialize(v)) {
            Some(Ok(pictures)) => {
                map.remove("pictures");
                pictures
            }
            _ => Vec::new(),
        },
        area: match map.get("area").map(|v| store::Area::deserialize(v)) {
            Some(Ok(area)) => {
                map.remove("area");
                Some(area)
            }
            _ => None,
        },
    };
    Ok((note, exact, body))
}

struct Entry {
    tag: String,
    note: Note,
    body: Option<String>,
    extra: Map<String, Value>,
    line: String,
}

struct Locators {
    position: Option<Stamped>,
    entries: Vec<Entry>,
    removed: Vec<Removed>,
    other: Vec<String>,
}

fn parse_locators(source: &str) -> Result<Locators> {
    let mut position: Option<Stamped> = None;
    let mut removed: Vec<Removed> = Vec::new();
    let mut other = Vec::new();
    let mut entries: Vec<Entry> = Vec::new();
    for line in clean(source).lines().filter(|l| !blank(l)) {
        let mut map: Map<String, Value> =
            serde_json::from_str(line).with_context(|| format!("Unreadable locator: {line}"))?;
        if let Some(version) = map.get("leafdesk") {
            ensure!(
                version.as_str() == Some(LOCATORS),
                "These notes use format {version}, which this Leafdesk cannot read"
            );
        } else if let Some(value) = map.remove("position") {
            // After a merge there may be a position from each device: the newest wins, and
            // of two equally old ones the later line. A reading position that cannot be read
            // is not worth refusing the notes for.
            let Value::Object(mut fields) = value else {
                continue;
            };
            let at = fields.remove("at").and_then(|v| v.as_u64());
            let Ok(found) = serde_json::from_value::<Position>(Value::Object(fields.clone()))
            else {
                continue;
            };
            fields.remove("chapter");
            fields.remove("offset");
            if position.as_ref().is_none_or(|p| at >= p.at) {
                position = Some(Stamped {
                    position: found,
                    at,
                    extra: fields,
                });
            }
        } else if let Some(Value::Object(gone)) = map.get("removed") {
            let field = |key: &str| gone.get(key).and_then(Value::as_str).map(str::to_owned);
            match (field("id"), field("tag")) {
                (Some(id), Some(tag)) if !removed.iter().any(|r| r.id == id) => {
                    removed.push(Removed {
                        id,
                        tag,
                        line: line.to_owned(),
                    })
                }
                (Some(_), Some(_)) => {}
                _ => other.push(line.to_owned()),
            }
        } else if map.contains_key("tag") {
            let entry = (|| -> Result<Entry> {
                let tag = text(&mut map, "tag")?.filter(|t| valid_tag(t));
                let (mut note, exact, body) = locator(&mut map)?;
                note.exact = exact.unwrap_or_default();
                Ok(Entry {
                    tag: tag.context("\"tag\" is not a block id")?,
                    note,
                    body,
                    extra: std::mem::take(&mut map),
                    line: line.to_owned(),
                })
            })()
            .with_context(|| format!("Unreadable locator: {line}"))?;
            // After a merge a note may appear twice. The later line wins.
            match entries.iter_mut().find(|e| e.note.id == entry.note.id) {
                Some(old) => *old = entry,
                None => entries.push(entry),
            }
        } else {
            // Not a line Leafdesk writes. Someone put it there, so it stays.
            other.push(line.to_owned());
        }
    }
    // A note removed on any device stays removed, wherever its old line ended up.
    entries.retain(|e| !removed.iter().any(|r| r.id == e.note.id));
    Ok(Locators {
        position,
        entries,
        removed,
        other,
    })
}

impl Doc {
    fn keep(&mut self, entry: Entry, body: String, on_page: bool) {
        let mut note = entry.note;
        note.body = body;
        if on_page {
            self.seen
                .insert(note.id.clone(), (note.exact.clone(), note.body.clone()));
        }
        self.tags.insert(note.id.clone(), entry.tag);
        if !entry.extra.is_empty() {
            self.extra.insert(note.id.clone(), entry.extra);
        }
        self.notes.push(note);
    }
}

/// Puts a page and its locators together. Notes come in page order, and the page is the
/// authority on what a comment says. A locator whose block id is not on the page is not a
/// note any more, but its line is kept: putting the block id back restores the highlight.
fn assemble(page: Option<&str>, locators: &str) -> Result<Doc> {
    let Locators {
        position,
        entries,
        removed,
        other,
    } = parse_locators(locators)?;
    let mut doc = Doc {
        position: position.as_ref().map(|p| p.position).unwrap_or_default(),
        read_position: position,
        ..Doc::default()
    };
    doc.foreign = other;
    let Some(page) = page else {
        // The page is gone but the locators are not: the quotations can still be recovered.
        for mut entry in entries {
            let body = entry.body.take().unwrap_or_default();
            doc.keep(entry, body, false);
        }
        doc.removed = removed;
        return Ok(doc);
    };
    doc.original = Some(page.to_owned());
    let page = clean(page);
    let lines: Vec<&str> = page.split('\n').collect();
    let mut by_tag: HashMap<String, Entry> = HashMap::new();
    for entry in entries {
        match by_tag.entry(entry.tag.clone()) {
            std::collections::hash_map::Entry::Vacant(slot) => {
                slot.insert(entry);
            }
            // Two notes were given one block id on different devices. Only one can be found
            // on the page; the other's locator is kept.
            std::collections::hash_map::Entry::Occupied(_) => {
                doc.orphans.push((entry.tag, entry.line))
            }
        }
    }
    let found: Vec<(String, String)> = {
        // A removed note's quotation that a merge put back still ends the comment above it.
        let known: HashSet<&str> = by_tag
            .keys()
            .map(String::as_str)
            .chain(removed.iter().map(|r| r.tag.as_str()))
            .collect();
        segments(&lines, &known)
            .into_iter()
            .filter_map(|s| match s {
                Segment::Note { tag, body, .. } => Some((tag.to_owned(), read_body(body))),
                Segment::Text(_) => None,
            })
            .collect()
    };
    let tags: Vec<String> = by_tag.keys().cloned().collect();
    let known: HashSet<&str> = tags.iter().map(String::as_str).collect();
    for (tag, on_page) in found {
        let Some(mut entry) = by_tag.remove(&tag) else {
            continue;
        };
        // A stored comment is the exact form of what the page shows (it may begin with a
        // blank line, say). Once the page says something else, the page is right.
        let body = match entry.body.take() {
            Some(stored) if same_comment(&shown(&stored, &known), &on_page) => stored,
            _ => on_page,
        };
        doc.keep(entry, body, true);
    }
    let mut rest: Vec<Entry> = by_tag.into_values().collect();
    rest.sort_by(|a, b| a.tag.cmp(&b.tag));
    doc.orphans
        .extend(rest.into_iter().map(|e| (e.tag, e.line)));
    doc.page = Some(page);
    doc.removed = removed;
    Ok(doc)
}

fn json(s: &str) -> String {
    serde_json::to_string(s).expect("strings serialize")
}

fn new_tag(id: &str, taken: &HashSet<String>, page: &str) -> String {
    let stem: String = id
        .rsplit(':')
        .next()
        .unwrap_or_default()
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_lowercase())
        .collect();
    let stem = if stem.is_empty() {
        "note".to_owned()
    } else {
        stem
    };
    let free = |tag: &str| !taken.contains(tag) && !page.contains(&format!("^{tag}"));
    for len in 8.min(stem.len())..=stem.len() {
        if free(&stem[..len]) {
            return stem[..len].to_owned();
        }
    }
    (2..)
        .map(|n| format!("{stem}-{n}"))
        .find(|tag| free(tag))
        .expect("some number is free")
}

/// Writes out the page and the locator file. Lines on the page are only touched for a note
/// that changed: a new note is added at the end, a removed one is cut out with its comment,
/// and one whose words changed has just those lines rewritten.
pub fn compose(doc: &Doc, meta: &Meta) -> (String, String) {
    let page = doc
        .page
        .clone()
        .unwrap_or_else(|| format!("# Notes on {}\n", meta.title));
    let mut tags = doc.tags.clone();
    let mut taken: HashSet<String> = tags.values().cloned().collect();
    taken.extend(doc.orphans.iter().map(|(tag, _)| tag.clone()));
    taken.extend(doc.removed.iter().map(|r| r.tag.clone()));
    // Notes read from the files and gone now were removed in the app. A note put back in
    // the app on purpose is no longer removed.
    let mut removed = doc.removed.clone();
    removed.retain(|r| !doc.notes.iter().any(|n| n.id == r.id));
    let mut gone: Vec<(&String, &String)> = doc
        .tags
        .iter()
        .filter(|(id, _)| !doc.notes.iter().any(|n| &n.id == *id))
        .filter(|(id, _)| !removed.iter().any(|r| &r.id == *id))
        .collect();
    gone.sort();
    let at = now_ms();
    for (id, tag) in gone {
        removed.push(Removed {
            id: id.clone(),
            tag: tag.clone(),
            line: format!(
                "{{\"removed\":{{\"id\":{},\"tag\":{},\"at\":{at}}}}}",
                json(id),
                json(tag)
            ),
        });
    }
    for note in &doc.notes {
        if !tags.contains_key(&note.id) {
            let tag = new_tag(&note.id, &taken, &page);
            taken.insert(tag.clone());
            tags.insert(note.id.clone(), tag);
        }
    }
    let lines: Vec<&str> = page.split('\n').collect();
    // A removed note's block id counts as known, so its quotation and comment are cut out,
    // including when a merge has put them back.
    let known: HashSet<&str> = tags
        .values()
        .map(String::as_str)
        .chain(removed.iter().map(|r| r.tag.as_str()))
        .collect();
    // Block ids a comment must not appear to carry: every note's, and every kept locator's.
    let mut named = known.clone();
    named.extend(doc.orphans.iter().map(|(tag, _)| tag.as_str()));
    let by_tag: HashMap<&str, &Note> = doc
        .notes
        .iter()
        .map(|n| (tags[&n.id].as_str(), n))
        .collect();
    let mut out: Vec<String> = Vec::new();
    // What the page says each note's comment is, to tell whether the locator must carry it.
    let mut on_page: HashMap<&str, String> = HashMap::new();
    for segment in segments(&lines, &known) {
        match segment {
            Segment::Text(text) => out.extend(text.iter().map(|l| (*l).to_owned())),
            Segment::Note { tag, quote, body } => {
                // A block id with no note left is a note removed in the app: cut its lines.
                let Some(note) = by_tag.get(tag) else {
                    continue;
                };
                let seen = doc.seen.get(&note.id);
                if seen.is_some_and(|s| s.0 == note.exact) {
                    out.extend(quote.iter().map(|l| (*l).to_owned()));
                } else {
                    out.extend(quote_lines(note, tag));
                }
                if seen.is_some_and(|s| s.1 == note.body) {
                    on_page.insert(&note.id, read_body(body));
                    out.extend(body.iter().map(|l| (*l).to_owned()));
                } else {
                    let lines = body_lines(&note.body, &named);
                    on_page.insert(&note.id, read_body(&lines));
                    out.extend(lines);
                }
            }
        }
    }
    for note in &doc.notes {
        if on_page.contains_key(note.id.as_str()) {
            continue;
        }
        if out.last().is_some_and(|l| !l.is_empty()) {
            out.push(String::new());
        }
        out.extend(quote_lines(note, &tags[&note.id]));
        let lines = body_lines(&note.body, &named);
        on_page.insert(&note.id, read_body(&lines));
        out.extend(lines);
    }
    let page = normal(&out.join("\n"));

    // The position keeps the time it was set unless it moved, so a device that did not
    // read on never outranks one that did.
    let read = doc.read_position.clone().unwrap_or_default();
    let at = match &doc.read_position {
        Some(p) if p.position == doc.position => p.at,
        _ => Some(now_ms()),
    };
    // Written as text, not through a JSON value, so the offset keeps its short form.
    let mut position = serde_json::to_string(&doc.position).expect("positions serialize");
    position.pop();
    if let Some(at) = at {
        position.push_str(&format!(",\"at\":{at}"));
    }
    for (key, value) in &read.extra {
        if !matches!(key.as_str(), "chapter" | "offset" | "at") {
            position.push_str(&format!(",{}:{value}", json(key)));
        }
    }
    position.push('}');
    let mut locators = format!(
        "{{\"leafdesk\":{},\"source\":{},\"edition\":{}}}\n{{\"position\":{position}}}\n",
        json(LOCATORS),
        json(&meta.source),
        json(&meta.edition),
    );
    for note in &doc.notes {
        locators.push_str(&format!(
            "{{\"tag\":{},\"id\":{},\"chapter\":{},\"start\":{},\"end\":{},\"exact\":{},\"prefix\":{},\"suffix\":{}",
            json(&tags[&note.id]),
            json(&note.id),
            json(&note.chapter),
            note.start,
            note.end,
            json(&note.exact),
            json(&note.prefix),
            json(&note.suffix)
        ));
        // A comment the page cannot carry exactly also travels here.
        if on_page[note.id.as_str()] != note.body {
            locators.push_str(&format!(",\"body\":{}", json(&note.body)));
        }
        if let Some(created) = &note.created {
            locators.push_str(&format!(",\"created\":{}", json(created)));
        }
        if !note.pictures.is_empty() {
            let pictures = serde_json::to_string(&note.pictures).expect("pictures serialize");
            locators.push_str(&format!(",\"pictures\":{pictures}"));
        }
        // Apart from the picture it belongs to, so that Leafdesk 0.4.0, which knows pictures
        // but not areas, carries it through.
        if let Some([left, top, width, height]) = note.area {
            locators.push_str(&format!(",\"area\":[{left},{top},{width},{height}]"));
        }
        for (key, value) in doc.extra.get(&note.id).into_iter().flatten() {
            locators.push_str(&format!(",{}:{value}", json(key)));
        }
        locators.push_str("}\n");
    }
    for line in doc
        .orphans
        .iter()
        .map(|(_, line)| line)
        .chain(removed.iter().map(|r| &r.line))
        .chain(&doc.foreign)
    {
        locators.push_str(line);
        locators.push('\n');
    }
    (page, locators)
}

/// Reads a work's notes from its page and locator file, or from the earlier single-file
/// Markdown. `None` when there is neither.
pub fn load(page: &Path) -> Result<Option<Doc>> {
    let read = |path: &Path| match std::fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(anyhow::Error::from(e)),
    };
    let text = read(page)?;
    let locators = read(&locator_path(page))?;
    Ok(match (locators, text) {
        // A page still in the single-file format holds its own notes. Locators beside it
        // mean a save stopped halfway, so any note only they know is added.
        (locators, Some(text)) if is_v1(&text) => {
            let mut doc = parse_v1(&text)?;
            if let Some(locators) = locators {
                let later = assemble(None, &locators)?;
                doc.position = later.position;
                doc.read_position = later.read_position;
                doc.removed = later.removed;
                for note in later.notes {
                    if !doc.notes.iter().any(|n| n.id == note.id) {
                        doc.notes.push(note);
                    }
                }
                doc.tags = later.tags;
                doc.foreign = later.foreign;
            }
            Some(doc)
        }
        (Some(locators), text) => Some(assemble(text.as_deref(), &locators)?),
        (None, Some(text)) => Some(parse_v1(&text)?),
        (None, None) => None,
    })
}

/// True for a page in the single-file format: its front matter says so and it has a marker.
fn is_v1(text: &str) -> bool {
    let text = clean(text);
    let mut lines = text.split('\n');
    lines.next().is_some_and(|l| l.trim_end() == "---")
        && lines
            .by_ref()
            .take_while(|l| l.trim_end() != "---")
            .any(|l| l.starts_with("leafdesk: notes/"))
        && lines.any(|l| l.trim().starts_with(MARK) && l.trim().ends_with(MARK_END))
}

/// True when a page exists but holds no notes Leafdesk can find and has no locators, so an
/// older sidecar beside it is still the place the notes are.
pub fn is_bare(doc: &Doc, page: &Path) -> bool {
    doc.bare && doc.notes.is_empty() && !locator_path(page).exists()
}

/// A locator file's text with a date added to each note that has none and is named in `dates`,
/// and how many were. Every other line stays as it is.
pub(crate) fn with_dates(source: &str, dates: &HashMap<String, String>) -> (String, usize) {
    let mut count = 0;
    let lines: Vec<String> = source
        .split('\n')
        .map(|line| {
            let date = serde_json::from_str::<Map<String, Value>>(line)
                .ok()
                .filter(|map| map.contains_key("tag") && !map.contains_key("created"))
                .and_then(|map| dates.get(map.get("id")?.as_str()?));
            match (date, line.trim_end().strip_suffix('}')) {
                (Some(date), Some(open)) => {
                    count += 1;
                    format!("{open},\"created\":{}}}", json(date))
                }
                _ => line.to_owned(),
            }
        })
        .collect();
    (lines.join("\n"), count)
}

pub(crate) fn replace(path: &Path, text: &str) -> Result<()> {
    if std::fs::read_to_string(path).is_ok_and(|old| old == text) {
        return Ok(());
    }
    let mut temp = tempfile::NamedTempFile::new_in(path.parent().context("No notes directory")?)?;
    temp.write_all(text.as_bytes())?;
    temp.as_file().sync_all()?;
    temp.persist(path)
        .with_context(|| format!("Could not save notes to {}", path.display()))?;
    Ok(())
}

/// Saves a work's notes. Each file is swapped in whole, and a file that would not change is
/// left alone, so turning a page in the book does not touch the notes page.
pub fn save(doc: &Doc, meta: &Meta, page: &Path) -> Result<()> {
    let (mut text, locators) = compose(doc, meta);
    replace(&locator_path(page), &locators)?;
    merge_rule(page);
    if let Some(original) = &doc.original {
        if normal(original) == text {
            return Ok(());
        }
        // Keep the page in the form its editor saved it.
        if original.contains("\r\n") {
            text = text.replace('\n', "\r\n");
        }
        if original.starts_with('\u{feff}') {
            text.insert(0, '\u{feff}');
        }
    }
    replace(page, &text)
}

const MERGE_RULE: [&str; 4] = [
    "*.notes.md",
    "*.notes.jsonl",
    "leafdesk-notes.md",
    "leafdesk-notes.jsonl",
];

/// When notes are saved inside a Git repository, tells Git to keep both sides when two
/// devices add notes to the same book, instead of stopping with a conflict. It is a few
/// lines in the repository's `.gitattributes`, added once; a rule already there for a notes
/// file is left as it is. Nothing is written outside a repository, and a failure here never
/// stops a save.
fn merge_rule(page: &Path) {
    static DONE: std::sync::Mutex<Option<HashSet<PathBuf>>> = std::sync::Mutex::new(None);
    let Some(root) = page
        .ancestors()
        .skip(1)
        .find(|dir| dir.join(".git").exists())
    else {
        return;
    };
    if let Ok(mut done) = DONE.lock()
        && !done.get_or_insert_default().insert(root.to_owned())
    {
        return;
    }
    let file = root.join(".gitattributes");
    let existing = match std::fs::read_to_string(&file) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(_) => return,
    };
    let ruled: HashSet<&str> = existing
        .lines()
        .filter_map(|l| l.split_whitespace().next())
        .collect();
    let missing: Vec<&str> = MERGE_RULE
        .into_iter()
        .filter(|p| {
            !(ruled.contains(p) || p.starts_with("leafdesk-") && ruled.contains("leafdesk-notes.*"))
        })
        .collect();
    if missing.is_empty() {
        return;
    }
    let mut text = existing.clone();
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    text.push_str("# Leafdesk: notes added on two devices merge without a conflict.\n");
    for pattern in missing {
        text.push_str(&format!("{pattern} merge=union\n"));
    }
    let _ = replace(&file, &text);
}

/// Reads the single-file format Leafdesk wrote briefly (`leafdesk: notes/1`): a hidden marker
/// line with the locator above each blockquote. What the reader wrote above the first note
/// becomes the start of the new page.
fn parse_v1(raw: &str) -> Result<Doc> {
    let source = clean(raw);
    let lines: Vec<&str> = source.split('\n').collect();
    let is_marker = |line: &str| {
        let line = line.trim();
        line.starts_with(MARK) && line.ends_with(MARK_END)
    };
    let mut doc = Doc::default();
    let mut front: Vec<&str> = Vec::new();
    let mut body = &lines[..];
    let mut ours = false;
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
                "leafdesk" => {
                    ensure!(
                        value.trim() == V1_SCHEMA,
                        "This notes file uses format {}, which this Leafdesk cannot read",
                        value.trim()
                    );
                    ours = true;
                }
                "source" | "edition" if ours => {}
                "position" => {
                    let number = |name: &str| {
                        let rest = value.split_once(name)?.1.trim_start();
                        let rest = rest.strip_prefix(':')?.trim_start();
                        let end = rest.find([',', '}', ' ']).unwrap_or(rest.len());
                        Some(&rest[..end])
                    };
                    doc.position = Position {
                        chapter: number("chapter")
                            .and_then(|s| s.parse().ok())
                            .unwrap_or_default(),
                        offset: number("offset")
                            .and_then(|s| s.parse().ok())
                            .unwrap_or_default(),
                    };
                }
                _ => front.push(line),
            }
        }
        body = &lines[end + 2..];
    }
    let marks: Vec<usize> = (0..body.len()).filter(|&i| is_marker(body[i])).collect();
    if !ours && marks.is_empty() {
        // Not a file Leafdesk wrote. It is someone's page, and it stays exactly as it is.
        return Ok(Doc {
            page: Some(normal(&source)),
            original: Some(raw.to_owned()),
            bare: true,
            ..Doc::default()
        });
    }
    for (n, &at) in marks.iter().enumerate() {
        let line = body[at].trim();
        let mut map: Map<String, Value> =
            serde_json::from_str(&line[MARK.len()..line.len() - MARK_END.len()])
                .with_context(|| format!("Unreadable note locator: {line}"))?;
        let block = &body[at + 1..marks.get(n + 1).copied().unwrap_or(body.len())];
        let block = &block[block.iter().take_while(|l| blank(l)).count()..];
        let quoted = block.iter().take_while(|l| l.starts_with('>')).count();
        let quote: Vec<&str> = block[..quoted]
            .iter()
            .map(|l| l[1..].strip_prefix(' ').unwrap_or(&l[1..]))
            .collect();
        let (mut note, exact, written) =
            locator(&mut map).with_context(|| format!("Unreadable note locator: {line}"))?;
        // A stored string wins over the visible text, which could not carry it exactly.
        note.exact = exact.unwrap_or(quote.join("\n"));
        note.body = written.unwrap_or(trim_blank(&block[quoted..]).join("\n"));
        if let Some(same) = doc.notes.iter().find(|other| other.id == note.id) {
            if *same == note {
                continue;
            }
            // Two versions of one note survived a merge. Keep both.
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
    let preamble = body[..marks.first().copied().unwrap_or(body.len())].join("\n");
    let mut page = String::new();
    if !front.is_empty() {
        page = format!("---\n{}\n---\n\n", front.join("\n"));
    }
    page.push_str(preamble.trim_matches('\n'));
    page.push('\n');
    doc.page = Some(page);
    Ok(doc)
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

/// Writes the notes page and locator file for one old sidecar. The JSON file is only read,
/// and existing notes are never replaced. Returns a line describing what happened.
pub fn convert(sidecar: &Path) -> Result<String> {
    let book_path =
        book_for(sidecar).with_context(|| format!("No book found for {}", sidecar.display()))?;
    let book = crate::book::load(&book_path)?;
    let (notes, position) = store::load_legacy(sidecar)?;
    let target = store::write_path(&book);
    let same = |doc: &Doc| {
        let by_id = |notes: &[Note]| {
            let mut notes = notes.to_vec();
            notes.sort_by(|a, b| a.id.cmp(&b.id));
            notes
        };
        by_id(&doc.notes) == by_id(&notes) && doc.position == position
    };
    if target.exists() || locator_path(&target).exists() {
        return Ok(if load(&target).ok().flatten().is_some_and(|d| same(&d)) {
            format!("already converted  {}", target.display())
        } else {
            format!(
                "skipped  {} (different notes already exist at {})",
                sidecar.display(),
                target.display()
            )
        });
    }
    let count = notes.len();
    let (page, locators) = compose(&Doc::new(notes.clone(), position), &Meta::of(&book));
    ensure!(
        same(&assemble(Some(&page), &locators)?),
        "Conversion of {} would lose information; nothing was written",
        sidecar.display()
    );
    let dir = target.parent().context("No notes directory")?;
    std::fs::create_dir_all(dir)?;
    for (path, text) in [(locator_path(&target), locators), (target.clone(), page)] {
        let mut temp = tempfile::NamedTempFile::new_in(dir)?;
        temp.write_all(text.as_bytes())?;
        temp.as_file().sync_all()?;
        temp.persist_noclobber(&path)
            .with_context(|| format!("Could not write {}", path.display()))?;
    }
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
                    "The JSON files were left untouched. Leafdesk reads the Markdown page once it exists."
                )?;
            }
            ensure!(failed == 0, "{failed} sidecar(s) could not be converted");
        }
        _ => bail!("{USAGE}"),
    }
    Ok(())
}
