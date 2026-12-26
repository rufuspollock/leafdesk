//! Bring Apple Books highlights and notes across. Apple Books keeps them in two SQLite files in
//! its container: `AEAnnotation/AEAnnotation*.sqlite` (the highlights, each with an EPUB CFI,
//! the selected text, the sentence around it and the note) and `BKLibrary/BKLibrary*.sqlite`
//! (the books, with title, author, EPUB identifier and where the book is on disk). Both are
//! copied to a temporary folder and the copies are read, so nothing of Apple's is opened for
//! writing.
//!
//! Each book is matched to a work in the library: by an `apple_books:` field in a record, then
//! by ISBN, then by title and author. A book the library lacks is added from Apple's own copy;
//! a protected or missing one gets a record of its own with the highlights quoted. Highlights
//! become margin notes: the CFI names the chapter and the selected text, found within the
//! sentence Apple saved around it, gives the place. A highlight that cannot be placed is quoted
//! in the work's record, so nothing is lost. `apple-books-import.json` in the library folder
//! remembers what has come across, so a later run adds only what is new and never restores a
//! note the reader deleted.
use crate::library::capture::{self, SOURCES};
use crate::store::{Note, State};
use anyhow::{Context, Result, bail};
use rusqlite::{Connection, OpenFlags};
use serde_yaml_ng::Value;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::ffi::OsString;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

#[cfg(test)]
mod tests;

/// Apple counts seconds from the start of 2001.
const APPLE_EPOCH: i64 = 978_307_200;
const LEDGER: &str = "apple-books-import.json";
const HEADING: &str = "## Highlights from Apple Books";
/// The front-matter field that ties a record to a book in Apple Books.
const FIELD: &str = "apple_books";

/// One highlight or note as Apple Books holds it.
#[derive(Clone, Debug)]
pub struct Highlight {
    pub uuid: String,
    pub cfi: String,
    pub text: String,
    /// The sentence or so around the highlight, which tells a repeated phrase apart.
    pub context: String,
    pub note: String,
    /// When it was made, as `2026-11-22T22:57:40Z`.
    pub created: Option<String>,
}

/// One book in Apple Books that has highlights.
#[derive(Clone, Debug)]
pub struct Work {
    pub asset: String,
    pub title: String,
    pub author: String,
    pub epub_id: String,
    pub path: Option<PathBuf>,
    pub store: bool,
    pub highlights: Vec<Highlight>,
}

pub struct Source {
    pub works: Vec<Work>,
    /// Highlights whose book Apple Books no longer lists.
    pub orphans: usize,
}

impl Source {
    pub fn highlights(&self) -> usize {
        self.works.iter().map(|w| w.highlights.len()).sum()
    }
}

#[derive(Debug, Default)]
pub struct Report {
    /// Highlights from earlier runs that were given their date this time.
    pub dated: usize,
    pub books: usize,
    pub highlights: usize,
    /// Books that went to a work already in the library.
    pub matched: usize,
    /// Books added with Apple's copy of the file.
    pub added: usize,
    /// Books added as a record with quotes only, with why.
    pub without_file: Vec<(String, String)>,
    /// New this run: placed in the book, or quoted in the record.
    pub placed: usize,
    pub quoted: usize,
    /// Brought across on an earlier run.
    pub earlier: usize,
    pub orphans: usize,
    pub warnings: Vec<String>,
}

/// Where Apple Books keeps its data on a Mac.
pub fn default_dir() -> Option<PathBuf> {
    dirs::home_dir().map(|h| h.join("Library/Containers/com.apple.iBooksX/Data/Documents"))
}

/// Copy the newest database in `dir` whose name starts with `prefix`, with its log files.
fn copy_db(dir: &Path, prefix: &str, to: &Path) -> Result<PathBuf> {
    let mut found: Vec<PathBuf> = fs::read_dir(dir)
        .with_context(|| format!("Cannot read {}", dir.display()))?
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with(prefix) && n.ends_with(".sqlite"))
        })
        .collect();
    found.sort_by_key(|p| fs::metadata(p).and_then(|m| m.modified()).ok());
    let db = found
        .pop()
        .with_context(|| format!("No {prefix}…sqlite in {}", dir.display()))?;
    let name = db.file_name().context("No file name")?.to_owned();
    for suffix in ["", "-wal", "-shm"] {
        let mut from = db.clone().into_os_string();
        from.push(suffix);
        let from = PathBuf::from(from);
        if from.is_file() {
            let mut target = name.clone();
            target.push(suffix);
            fs::copy(&from, to.join(target))
                .with_context(|| format!("Cannot copy {}", from.display()))?;
        }
    }
    Ok(to.join(name))
}

fn open(path: &Path) -> Result<Connection> {
    // The copy is opened read-write so SQLite folds in the write-ahead log that came with it.
    let conn = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    conn.pragma_update(None, "query_only", true)?;
    Ok(conn)
}

/// Read Apple Books' highlights from its data folder (see `default_dir`).
pub fn read(dir: &Path) -> Result<Source> {
    let tmp = tempfile::tempdir()?;
    let annotations = open(&copy_db(
        &dir.join("AEAnnotation"),
        "AEAnnotation",
        tmp.path(),
    )?)?;
    let library = open(&copy_db(&dir.join("BKLibrary"), "BKLibrary", tmp.path())?)?;
    let text = |r: &rusqlite::Row, i: usize| -> rusqlite::Result<String> {
        Ok(r.get::<_, Option<String>>(i)?.unwrap_or_default())
    };
    let mut statement = annotations
        .prepare(
            "SELECT ZANNOTATIONASSETID, ZANNOTATIONUUID, ZANNOTATIONLOCATION,
                    ZANNOTATIONSELECTEDTEXT, ZANNOTATIONREPRESENTATIVETEXT, ZANNOTATIONNOTE,
                    ZANNOTATIONCREATIONDATE
             FROM ZAEANNOTATION
             WHERE ZANNOTATIONDELETED = 0 AND ZANNOTATIONTYPE = 2
               AND ZANNOTATIONASSETID IS NOT NULL AND ZANNOTATIONUUID IS NOT NULL
             ORDER BY ZANNOTATIONASSETID, Z_PK",
        )
        .context("Unexpected Apple Books annotation database layout")?;
    let mut by_asset: BTreeMap<String, Vec<Highlight>> = BTreeMap::new();
    for row in statement.query_map([], |r| {
        Ok((
            text(r, 0)?,
            Highlight {
                uuid: text(r, 1)?,
                cfi: text(r, 2)?,
                text: text(r, 3)?.trim().to_owned(),
                context: text(r, 4)?.trim().to_owned(),
                note: text(r, 5)?.trim().to_owned(),
                created: r
                    .get::<_, Option<f64>>(6)?
                    .map(|at| crate::store::utc(at as i64 + APPLE_EPOCH)),
            },
        ))
    })? {
        let (asset, h) = row?;
        if !h.text.is_empty() || !h.note.is_empty() {
            by_asset.entry(asset).or_default().push(h);
        }
    }
    let mut statement = library
        .prepare("SELECT ZASSETID, ZTITLE, ZAUTHOR, ZEPUBID, ZPATH, ZSTOREID FROM ZBKLIBRARYASSET")
        .context("Unexpected Apple Books library database layout")?;
    let mut assets: HashMap<String, Work> = HashMap::new();
    for row in statement.query_map([], |r| {
        let path = text(r, 4)?;
        Ok(Work {
            asset: text(r, 0)?,
            title: text(r, 1)?.trim().to_owned(),
            author: text(r, 2)?.trim().to_owned(),
            epub_id: text(r, 3)?.trim().to_owned(),
            path: (!path.is_empty()).then(|| PathBuf::from(path)),
            store: !text(r, 5)?.trim().is_empty(),
            highlights: Vec::new(),
        })
    })? {
        let work = row?;
        assets.insert(work.asset.clone(), work);
    }
    let (mut works, mut orphans) = (Vec::new(), 0);
    for (asset, highlights) in by_asset {
        match assets.remove(&asset) {
            Some(mut work) => {
                work.highlights = highlights;
                works.push(work);
            }
            None => orphans += highlights.len(),
        }
    }
    works.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
    Ok(Source { works, orphans })
}

// ---- matching ----

/// Lower-case words of letters and digits.
fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect()
}

/// A title's words in full and its main title alone (before a colon, dash or bracket), without
/// a series name in square brackets in front or in round brackets behind.
fn title_keys(title: &str) -> (Vec<String>, Vec<String>) {
    let mut t = title.trim();
    if t.starts_with('[')
        && let Some((_, rest)) = t.split_once(']')
    {
        t = rest;
    }
    let t = t.trim_start_matches(|c: char| !c.is_alphanumeric());
    let t = match t
        .trim_end()
        .strip_suffix(')')
        .and_then(|s| s.rsplit_once('('))
    {
        Some((head, _)) if !head.trim().is_empty() => head,
        _ => t,
    };
    let main = t
        .split([':', '(', '—', '–', '·'])
        .next()
        .unwrap_or(t)
        .split(" - ")
        .next()
        .unwrap_or(t);
    (words(t), words(main))
}

/// An ISBN as thirteen digits, if the text is one with a correct check digit.
fn isbn13(raw: &str) -> Option<String> {
    let upper = raw.trim().to_ascii_uppercase();
    let rest = upper
        .trim_start_matches("URN:")
        .trim_start_matches("ISBN")
        .trim_start_matches([':', ' ']);
    if rest
        .chars()
        .any(|c| !(c.is_ascii_digit() || c == 'X' || c == '-' || c == ' '))
    {
        return None;
    }
    let digits: String = rest.chars().filter(|c| *c != '-' && *c != ' ').collect();
    let check13 = |body: &str| -> char {
        let sum: u32 = body
            .chars()
            .enumerate()
            .map(|(i, c)| c.to_digit(10).unwrap_or(0) * if i % 2 == 0 { 1 } else { 3 })
            .sum();
        char::from_digit((10 - sum % 10) % 10, 10).unwrap_or('0')
    };
    match digits.len() {
        13 if (digits.starts_with("978") || digits.starts_with("979"))
            && digits[..12].chars().all(|c| c.is_ascii_digit())
            && digits.ends_with(check13(&digits[..12])) =>
        {
            Some(digits)
        }
        10 if digits[..9].chars().all(|c| c.is_ascii_digit()) => {
            let sum: u32 = digits
                .chars()
                .enumerate()
                .map(|(i, c)| {
                    (10 - i as u32)
                        * if c == 'X' {
                            10
                        } else {
                            c.to_digit(10).unwrap_or(99)
                        }
                })
                .sum();
            if sum % 11 != 0 {
                return None;
            }
            let body = format!("978{}", &digits[..9]);
            Some(format!("{body}{}", check13(&body)))
        }
        _ => None,
    }
}

/// The surnames in an author line: "Ken Wilber; Wilber, Ken & J. Smith" gives wilber, smith.
/// First names are left out, so two Johns are not taken for one author.
fn author_words(author: &str) -> HashSet<String> {
    let lower = author.to_lowercase();
    if matches!(lower.trim(), "" | "unknownauthor" | "unknown" | "anonymous") {
        return HashSet::new();
    }
    lower
        .split([';', '&'])
        .flat_map(|names| names.split(" and "))
        .filter_map(|name| {
            let name = name.trim();
            let surname = match name.split_once(',') {
                Some((last, _)) => last,
                None => name.rsplit(' ').find(|w| {
                    !matches!(w.trim_matches('.'), "jr" | "sr" | "ii" | "iii" | "phd" | "")
                })?,
            };
            let surname = words(surname).join(" ");
            (surname.chars().count() >= 2).then_some(surname)
        })
        .collect()
}

/// A work in the library, as far as matching needs.
#[derive(Clone, Debug)]
struct Record {
    stem: String,
    title: String,
    authors: HashSet<String>,
    isbns: Vec<String>,
    /// The book file named in the record, whether or not it is on this machine.
    attachment: Option<String>,
    /// The Apple Books book this record was made for or tied to by hand.
    asset: Option<String>,
}

fn records(root: &Path) -> Vec<Record> {
    let mut out = Vec::new();
    let Ok(entries) = fs::read_dir(capture::folder(root, SOURCES)) else {
        return out;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if !name.ends_with(".md") || name.ends_with(crate::notes::SUFFIX) || name.starts_with('.') {
            continue;
        }
        let mut head = Vec::new();
        let Ok(file) = fs::File::open(entry.path()) else {
            continue;
        };
        if file.take(65536).read_to_end(&mut head).is_err() {
            continue;
        }
        let head = String::from_utf8_lossy(&head);
        let Some(yaml) = head
            .strip_prefix("---\n")
            .and_then(|rest| rest.split_once("\n---").map(|(y, _)| y))
        else {
            continue;
        };
        let Ok(Value::Mapping(map)) = serde_yaml_ng::from_str::<Value>(yaml) else {
            continue;
        };
        let strings = |k: &str| -> Vec<String> {
            match map.get(k) {
                Some(Value::String(s)) => vec![s.clone()],
                Some(Value::Sequence(items)) => items
                    .iter()
                    .filter_map(|i| i.as_str().map(str::to_owned))
                    .collect(),
                Some(Value::Number(n)) => vec![n.to_string()],
                _ => Vec::new(),
            }
        };
        out.push(Record {
            stem: name.trim_end_matches(".md").to_owned(),
            title: strings("title").join(" "),
            authors: author_words(&strings("authors").join("; ")),
            isbns: strings("isbn")
                .iter()
                .flat_map(|s| s.split([',', ';']))
                .filter_map(isbn13)
                .collect(),
            attachment: strings("attachment")
                .first()
                .and_then(|a| capture::attachment_name(a).map(str::to_owned)),
            asset: strings(FIELD).into_iter().next(),
        });
    }
    out.sort_by(|a, b| a.stem.cmp(&b.stem));
    out
}

fn is_epub(record: &Record) -> bool {
    record
        .attachment
        .as_deref()
        .is_some_and(|a| a.to_ascii_lowercase().ends_with(".epub"))
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Via {
    /// The record says which Apple Books book it is, or an earlier run said so.
    Known,
    Isbn,
    Title,
}

/// The library's record for an Apple Books work, by ISBN, then by title and author. A guess:
/// a title match needs an author in common, or, when Apple has no author, the whole title.
fn guess<'a>(work: &Work, isbns: &[String], records: &'a [Record]) -> Option<(&'a Record, Via)> {
    let rank = |r: &Record| (is_epub(r), r.attachment.is_some());
    if let Some(found) = records
        .iter()
        .filter(|r| r.isbns.iter().any(|i| isbns.contains(i)))
        .max_by_key(|r| rank(r))
    {
        return Some((found, Via::Isbn));
    }
    let (full, main) = title_keys(&work.title);
    if full.is_empty() {
        return None;
    }
    let authors = author_words(&work.author);
    records
        .iter()
        .filter_map(|r| {
            let (rfull, rmain) = title_keys(&r.title);
            let level = if rfull == full {
                3
            } else if rmain == main && !main.is_empty() {
                2
            } else {
                let (short, long) = if rfull.len() < full.len() {
                    (&rfull, &full)
                } else {
                    (&full, &rfull)
                };
                if short.len() >= 3 && long.starts_with(short) {
                    1
                } else {
                    0
                }
            };
            let shared = !authors.is_disjoint(&r.authors);
            let ok = level > 0 && (shared || (authors.is_empty() && level == 3 && full.len() >= 2));
            ok.then_some((r, level))
        })
        .max_by_key(|(r, level)| (*level, rank(r)))
        .map(|(r, _)| (r, Via::Title))
}

// ---- Apple's copy of the book ----

/// A file inside a book Apple keeps unpacked as a folder, or packed as an EPUB.
fn member(book: &Path, name: &str) -> Option<String> {
    if book.is_dir() {
        fs::read_to_string(book.join(name)).ok()
    } else {
        let mut zip = zip::ZipArchive::new(fs::File::open(book).ok()?).ok()?;
        let mut s = String::new();
        zip.by_name(name).ok()?.read_to_string(&mut s).ok()?;
        Some(s)
    }
}

/// Why Apple's copy of a book cannot be brought across, if it cannot.
fn unusable(work: &Work) -> Option<String> {
    let Some(path) = &work.path else {
        return Some(if work.store {
            "bought from the Apple Books store and not downloaded".into()
        } else {
            "Apple Books has no file for it".into()
        });
    };
    if !path.exists() {
        return Some("not on this Mac (in iCloud only)".into());
    }
    if member(path, "META-INF/sinf.xml").is_some() {
        return Some("bought from the Apple Books store, so protected by Apple".into());
    }
    if let Some(xml) = member(path, "META-INF/encryption.xml") {
        // Fonts scrambled so they cannot be lifted out are harmless; anything else is DRM.
        let fonts_only = xml
            .split("Algorithm=\"")
            .skip(1)
            .filter_map(|s| s.split('"').next())
            .all(|a| {
                matches!(
                    a,
                    "http://www.idpf.org/2008/embedding" | "http://ns.adobe.com/pdf/enc#RC"
                )
            });
        if !fonts_only {
            return Some("protected (encrypted)".into());
        }
    }
    if !path.is_dir()
        && !path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("epub"))
    {
        return Some("not an EPUB".into());
    }
    None
}

/// Apple keeps books added from files unpacked as folders. Pack one into an EPUB, the same
/// bytes each time.
fn pack(dir: &Path, target: &Path) -> Result<()> {
    use zip::write::SimpleFileOptions;
    fn walk(dir: &Path, base: &Path, out: &mut Vec<(String, PathBuf)>) -> Result<()> {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') || name.ends_with(".icloud") {
                continue;
            }
            if entry.file_type()?.is_dir() {
                walk(&path, base, out)?;
            } else {
                let rel = path
                    .strip_prefix(base)?
                    .to_string_lossy()
                    .replace('\\', "/");
                out.push((rel, path));
            }
        }
        Ok(())
    }
    let mut members = Vec::new();
    walk(dir, dir, &mut members)?;
    members.sort();
    let mut zip = zip::ZipWriter::new(fs::File::create(target)?);
    let at = zip::DateTime::default();
    zip.start_file(
        "mimetype",
        SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored)
            .last_modified_time(at),
    )?;
    zip.write_all(b"application/epub+zip")?;
    for (name, path) in members {
        if name == "mimetype" || name.starts_with("iTunesMetadata") {
            continue;
        }
        zip.start_file(
            name,
            SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Deflated)
                .last_modified_time(at),
        )?;
        zip.write_all(&fs::read(&path)?)?;
    }
    zip.finish()?;
    Ok(())
}

/// The spine of Apple's copy, as manifest id and path in the package, and the ISBNs it names.
#[derive(Default)]
struct Package {
    spine: Vec<(String, String)>,
    isbns: Vec<String>,
}

fn package(book: &Path) -> Option<Package> {
    let container = member(book, "META-INF/container.xml")?;
    let doc = roxmltree::Document::parse(&container).ok()?;
    let opf_path = doc
        .descendants()
        .find(|n| n.has_tag_name("rootfile"))?
        .attribute("full-path")?
        .to_owned();
    let opf = member(book, &opf_path)?;
    let doc = roxmltree::Document::parse(&opf).ok()?;
    let items: HashMap<&str, &str> = doc
        .descendants()
        .filter(|n| n.has_tag_name("item"))
        .filter_map(|n| Some((n.attribute("id")?, n.attribute("href")?)))
        .collect();
    let spine = doc
        .descendants()
        .filter(|n| n.has_tag_name("itemref"))
        .filter_map(|n| {
            let idref = n.attribute("idref")?;
            let path = crate::book::member_path(&opf_path, items.get(idref)?)?.0;
            Some((idref.to_owned(), path))
        })
        .collect();
    let isbns = doc
        .descendants()
        .filter(|n| n.has_tag_name("identifier"))
        .filter_map(|n| n.text())
        .filter_map(isbn13)
        .collect();
    Some(Package { spine, isbns })
}

/// The package path of the chapter a CFI points into: `epubcfi(/6/14[ch3]!/4/2…)` names the
/// seventh spine item, whose manifest id is `ch3`.
fn cfi_chapter(cfi: &str, package: &Package) -> Option<String> {
    let rest = cfi.strip_prefix("epubcfi(/6/")?;
    let step: String = rest.chars().take_while(char::is_ascii_digit).collect();
    let after = &rest[step.len()..];
    if let Some((id, _)) = after.strip_prefix('[').and_then(|s| s.split_once(']'))
        && let Some((_, path)) = package.spine.iter().find(|(idref, _)| idref == id)
    {
        return Some(path.clone());
    }
    let index = step.parse::<usize>().ok()?.checked_div(2)?.checked_sub(1)?;
    package.spine.get(index).map(|(_, path)| path.clone())
}

// ---- writing ----

#[derive(serde::Serialize, serde::Deserialize, Default)]
struct Ledger {
    #[serde(default)]
    about: String,
    /// The library record each Apple Books book went to, by Apple's asset id.
    #[serde(default)]
    books: BTreeMap<String, String>,
    /// Apple's ids of the highlights brought across, as margin notes or quotes.
    #[serde(default)]
    imported: BTreeSet<String>,
}

fn note_id(uuid: &str) -> String {
    format!("urn:applebooks:{uuid}")
}

fn quote(h: &Highlight) -> String {
    let mut out = String::new();
    for line in h.text.lines() {
        let line = line.trim_end();
        out.push_str(if line.is_empty() { ">" } else { "> " });
        out.push_str(line);
        out.push('\n');
    }
    if !out.is_empty() {
        out.push('\n');
    }
    if !h.note.is_empty() {
        out.push_str(&h.note);
        out.push_str("\n\n");
    }
    out
}

/// Add highlights with no place in the book to the end of the record, under one heading. One
/// already there, say from a run that stopped before it could note it, is not added again.
fn quote_in_record(record: &Path, loose: &[&Highlight]) -> Result<()> {
    let mut text = fs::read_to_string(record)?;
    let fresh: Vec<String> = loose
        .iter()
        .map(|h| quote(h))
        .filter(|q| !text.contains(q.trim_end()))
        .collect();
    if fresh.is_empty() {
        return Ok(());
    }
    if !text.ends_with('\n') {
        text.push('\n');
    }
    if !text.contains(&format!("\n{HEADING}\n")) {
        text.push_str(&format!("\n{HEADING}\n\n"));
    } else if !text.ends_with("\n\n") {
        text.push('\n');
    }
    for q in fresh {
        text.push_str(&q);
    }
    let mut tmp = tempfile::NamedTempFile::new_in(record.parent().context("No folder")?)?;
    tmp.write_all(text.trim_end().as_bytes())?;
    tmp.write_all(b"\n")?;
    tmp.persist(record)?;
    Ok(())
}

/// Find a highlight in a chapter's shown text: within the sentence Apple saved around it when
/// that is found, so a phrase that occurs twice lands on the right one, else anywhere.
fn find_in(text: &[char], h: &Highlight) -> Option<(usize, usize)> {
    let shown: String = text.iter().collect();
    if !h.context.is_empty()
        && h.context.len() > h.text.len()
        && let Some((cs, ce)) = crate::zotero::locate(&shown, &h.context)
    {
        let around: String = text[cs..ce].iter().collect();
        if let Some((s, e)) = crate::zotero::locate(&around, &h.text) {
            return Some((cs + s, cs + e));
        }
    }
    crate::zotero::locate(&shown, &h.text)
}

/// Place highlights in a book. Returns margin notes, in book order, and the ones with no place.
fn place<'a>(
    book: &crate::book::Book,
    package: Option<&Package>,
    highlights: &[&'a Highlight],
) -> (Vec<Note>, Vec<&'a Highlight>) {
    let mut pages: HashMap<usize, Vec<char>> = HashMap::new();
    let mut page = |i: usize| -> Vec<char> {
        pages
            .entry(i)
            .or_insert_with(|| {
                crate::zotero::shown_text(&book.chapters[i].html)
                    .chars()
                    .collect()
            })
            .clone()
    };
    let (mut notes, mut loose) = (Vec::new(), Vec::new());
    for h in highlights {
        let mut find = |i: usize| {
            let text = page(i);
            find_in(&text, h).map(|(s, e)| (i, text, s, e))
        };
        let named = package
            .and_then(|p| cfi_chapter(&h.cfi, p))
            .and_then(|path| book.chapters.iter().position(|c| c.id == path));
        let hit = if h.text.is_empty() {
            None
        } else {
            // Apple names the chapter. Failing that, accept the passage only where it occurs
            // in one chapter, so a repeated phrase is never pinned to the wrong place.
            named.and_then(&mut find).or_else(|| {
                let mut hits = (0..book.chapters.len()).filter_map(&mut find);
                let first = hits.next();
                if hits.next().is_some() { None } else { first }
            })
        };
        match hit {
            Some((i, text, start, end)) => notes.push((
                i,
                Note {
                    id: note_id(&h.uuid),
                    chapter: book.chapters[i].id.clone(),
                    exact: text[start..end].iter().collect(),
                    prefix: text[start.saturating_sub(40)..start].iter().collect(),
                    suffix: text[end..(end + 40).min(text.len())].iter().collect(),
                    start,
                    end,
                    body: h.note.clone(),
                    created: h.created.clone(),
                    pictures: Vec::new(),
                    area: None,
                },
            )),
            None => loose.push(*h),
        }
    }
    notes.sort_by_key(|(i, n)| (*i, n.start));
    (notes.into_iter().map(|(_, n)| n).collect(), loose)
}

/// The id of the record made for an Apple Books book, the same on every run, so the book is
/// never added twice and a record made without its file takes the file when it arrives.
fn record_id(asset: &str) -> String {
    format!(
        "{:x}",
        Sha256::digest(format!("apple-books\0{asset}").as_bytes())
    )
}

/// Make (or find again) the record for an Apple Books book, with Apple's copy of the file
/// when it can be used. Returns the record and the book file.
fn add(
    root: &Path,
    work: &Work,
    isbns: &[String],
    edition_of: Option<&str>,
    tmp: &Path,
) -> Result<(PathBuf, Option<PathBuf>)> {
    let packed;
    let file = match (&work.path, unusable(work)) {
        (Some(path), None) if path.is_dir() => {
            packed = tmp.join(format!("{}.epub", record_id(&work.asset)));
            pack(path, &packed)?;
            Some(packed.as_path())
        }
        (Some(path), None) => Some(path.as_path()),
        _ => None,
    };
    let mut extra = BTreeMap::new();
    let authors: Vec<Value> = work
        .author
        .split(';')
        .map(str::trim)
        .filter(|a| !author_words(a).is_empty())
        .map(|a| Value::String(a.to_owned()))
        .collect();
    if !authors.is_empty() {
        extra.insert("authors".into(), Value::Sequence(authors));
    }
    if let Some(isbn) = isbns.first() {
        extra.insert("isbn".into(), Value::String(isbn.clone()));
    }
    if let Some(stem) = edition_of {
        extra.insert("edition_of".into(), Value::String(format!("[[{stem}]]")));
    }
    extra.insert(FIELD.into(), Value::String(work.asset.clone()));
    let title = if work.title.is_empty() {
        "Untitled"
    } else {
        &work.title
    };
    let captured = capture::capture_as(
        root,
        &record_id(&work.asset),
        title,
        "apple-books",
        file,
        extra,
    )?;
    Ok((captured.record, captured.attachment))
}

pub fn import(source: &Source, root: &Path) -> Result<Report> {
    let ledger_path = root.join(LEDGER);
    let mut ledger: Ledger = match fs::read_to_string(&ledger_path) {
        Ok(text) => serde_json::from_str(&text)
            .with_context(|| format!("{} is damaged", ledger_path.display()))?,
        Err(_) => Ledger::default(),
    };
    ledger.about = "What leafdesk apple-books-import has already brought in. Keep it so a later run adds only what is new.".into();
    let mut report = Report {
        books: source.works.len(),
        highlights: source.highlights(),
        orphans: source.orphans,
        ..Default::default()
    };
    let mut library = records(root);
    let tmp = tempfile::tempdir()?;
    for work in &source.works {
        let new: Vec<&Highlight> = work
            .highlights
            .iter()
            .filter(|h| !ledger.imported.contains(&h.uuid))
            .collect();
        report.earlier += work.highlights.len() - new.len();
        if new.is_empty() {
            continue;
        }
        match bring(
            root,
            work,
            &new,
            &mut ledger,
            &mut library,
            &mut report,
            tmp.path(),
        ) {
            Ok(()) => write_ledger(&ledger_path, &ledger)?,
            Err(e) => report.warnings.push(format!(
                "{}: not brought across this time: {e:#}",
                work.title
            )),
        }
    }
    write_ledger(&ledger_path, &ledger)?;
    // Highlights brought across before Leafdesk kept dates get theirs now.
    let dates = source
        .works
        .iter()
        .flat_map(|w| &w.highlights)
        .filter_map(|h| Some((note_id(&h.uuid), h.created.clone()?)))
        .collect();
    let sources = capture::folder(root, SOURCES);
    if sources.is_dir() {
        report.dated = crate::store::date_notes(&sources, &dates)?;
    }
    Ok(report)
}

/// One book's new highlights.
fn bring(
    root: &Path,
    work: &Work,
    new: &[&Highlight],
    ledger: &mut Ledger,
    library: &mut Vec<Record>,
    report: &mut Report,
    tmp: &Path,
) -> Result<()> {
    let sources = capture::folder(root, SOURCES);
    let usable = unusable(work).is_none();
    let package = work.path.as_deref().filter(|_| usable).and_then(package);
    let mut isbns: Vec<String> = isbn13(&work.epub_id).into_iter().collect();
    if let Some(p) = &package {
        isbns.extend(p.isbns.iter().cloned());
    }
    let known = library
        .iter()
        .find(|r| r.asset.as_deref() == Some(work.asset.as_str()))
        .or_else(|| {
            let stem = ledger.books.get(&work.asset)?;
            library.iter().find(|r| &r.stem == stem)
        })
        .map(|r| (r, Via::Known));
    let matched = known
        .or_else(|| guess(work, &isbns, library))
        .map(|(r, via)| (r.clone(), via));

    // Where the highlights go: a record, and the book file to place them in if there is one.
    let mut target: Option<(PathBuf, Option<PathBuf>)> = None;
    let mut placed_notes = None;
    let mut matched_count = false;
    if let Some((record, via)) = &matched {
        let path = sources.join(format!("{}.md", record.stem));
        if is_epub(record) {
            let file = crate::storage::ensure_local(&path)?;
            if file == path || !file.is_file() {
                bail!("its book file is not on this machine and could not be fetched");
            }
            let book = crate::book::load_for_search(&file)
                .with_context(|| format!("{} could not be read", file.display()))?;
            let (notes, loose) = place(&book, package.as_ref(), new);
            let texts = new.iter().filter(|h| !h.text.is_empty()).count();
            // A guess by title that places none of several highlights is the wrong book.
            if *via == Via::Title && notes.is_empty() && texts >= 3 && usable {
                report.warnings.push(format!(
                    "{}: looked like {} but none of its highlights are in that book, so Apple's copy was added",
                    work.title, record.stem
                ));
            } else {
                placed_notes = Some((book, notes, loose));
                target = Some((path, Some(file)));
                matched_count = true;
            }
        } else if !usable {
            // Only a PDF or no file in the library, and no usable copy from Apple: quote here.
            target = Some((path, None));
            matched_count = true;
        }
    }
    if target.is_none() {
        // Add the book from Apple's copy, as a further file of a matched work when there is
        // one, or a record with quotes when Apple's copy cannot be used.
        let edition_of = matched
            .as_ref()
            .filter(|(r, _)| !is_epub(r))
            .map(|(r, _)| r.stem.clone());
        let (record, file) = add(root, work, &isbns, edition_of.as_deref(), tmp)?;
        let fresh = !ledger.books.contains_key(&work.asset);
        match (&file, fresh) {
            (Some(_), true) => report.added += 1,
            (None, true) => report
                .without_file
                .push((work.title.clone(), unusable(work).unwrap_or_default())),
            _ => {}
        }
        *library = records(root);
        target = Some((record, file));
    }
    let (record, file) = target.context("No record")?;
    if matched_count && !ledger.books.contains_key(&work.asset) {
        report.matched += 1;
    }
    let stem = record
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    ledger.books.insert(work.asset.clone(), stem);

    let (book, notes, mut loose) = match placed_notes {
        Some((book, notes, loose)) => (Some(book), notes, loose),
        None => match file.as_deref() {
            Some(file) => {
                let book = crate::book::load_for_search(file)
                    .with_context(|| format!("{} could not be read", file.display()))?;
                let (notes, loose) = place(&book, package.as_ref(), new);
                (Some(book), notes, loose)
            }
            None => (None, Vec::new(), new.to_vec()),
        },
    };
    let mut placed = Vec::new();
    if let Some(book) = &book {
        let mut state = State::load(book)?;
        for note in notes {
            let here =
                |n: &Note| n.chapter == note.chapter && n.start == note.start && n.end == note.end;
            if state.notes.iter().any(|n| n.id == note.id) {
                // Already brought across by a run that stopped before it could record it.
            } else if let Some(mine) = state.notes.iter_mut().find(|n| here(n)) {
                // The passage has a note from elsewhere: keep it, and Apple's comment with it.
                if mine.body.trim().is_empty() {
                    mine.body = note.body.clone();
                } else if !mine.body.contains(note.body.trim()) {
                    mine.body = format!("{}\n\n{}", mine.body.trim_end(), note.body);
                }
            } else {
                state.notes.push(note.clone());
            }
            placed.push(note);
        }
        state.save(book)?;
    }
    loose.retain(|h| !placed.iter().any(|n| n.id == note_id(&h.uuid)));
    quote_in_record(&record, &loose)?;
    report.placed += placed.len();
    report.quoted += loose.len();
    ledger.imported.extend(new.iter().map(|h| h.uuid.clone()));
    Ok(())
}

fn write_ledger(path: &Path, ledger: &Ledger) -> Result<()> {
    let text = serde_json::to_string_pretty(ledger)? + "\n";
    if fs::read_to_string(path).ok().as_deref() == Some(&text) {
        return Ok(());
    }
    let mut tmp = tempfile::NamedTempFile::new_in(path.parent().context("No folder")?)?;
    tmp.write_all(text.as_bytes())?;
    tmp.persist(path)?;
    Ok(())
}

/// What happened, in a sentence or two, for the command line and the app.
pub fn summary(report: &Report) -> String {
    let mut out = format!(
        "{} highlights in {} books in Apple Books. This time: {} placed in their books, {} quoted in the book's record because their place could not be found; {} were brought across before.",
        report.highlights, report.books, report.placed, report.quoted, report.earlier
    );
    if report.matched + report.added + report.without_file.len() > 0 {
        out.push_str(&format!(
            " {} books matched works already in the library, {} were added from Apple Books, {} added without their file.",
            report.matched,
            report.added,
            report.without_file.len()
        ));
    }
    if report.dated > 0 {
        out.push_str(&format!(
            " {} brought across before now have the date they were made.",
            report.dated
        ));
    }
    if report.orphans > 0 {
        out.push_str(&format!(
            " {} highlights belong to books Apple Books no longer lists, so were left out.",
            report.orphans
        ));
    }
    out
}

/// `leafdesk apple-books-import [--from FOLDER] [--to FOLDER]`
pub fn run(args: &[OsString], out: &mut dyn Write) -> Result<()> {
    let (mut from, mut to) = (None, None);
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let mut value = |name: &str| {
            args.next()
                .cloned()
                .with_context(|| format!("{name} needs a value"))
        };
        match arg.to_str() {
            Some("--from") => from = Some(PathBuf::from(value("--from")?)),
            Some("--to") => to = Some(PathBuf::from(value("--to")?)),
            _ => bail!("Use leafdesk apple-books-import [--from FOLDER] [--to FOLDER]."),
        }
    }
    let from = match from {
        Some(p) => p,
        None => default_dir().context("Cannot locate the home folder")?,
    };
    let root = match to {
        Some(p) => p,
        None => capture::vault_root()?,
    };
    let source = read(&from)?;
    let report = import(&source, &root)?;
    writeln!(out, "{}", summary(&report))?;
    for (title, why) in &report.without_file {
        writeln!(out, "Without its file: {title} ({why})")?;
    }
    for warning in &report.warnings {
        writeln!(out, "Note: {warning}")?;
    }
    writeln!(out, "Apple Books was not changed.")?;
    Ok(())
}
