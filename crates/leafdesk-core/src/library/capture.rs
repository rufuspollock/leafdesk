//! A source record is portable Markdown. Attachments are copied separately and may be synced independently.
use crate::RealPath as _;
use anyhow::{Context, Result, bail, ensure};
use fs2::FileExt;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::{self, File, OpenOptions};
use std::io::{BufRead, BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;
use tempfile::{Builder, NamedTempFile};
use url::Url;

const LIMIT: u64 = 64 * 1024 * 1024;
const TYPE: &str = "leafdesk-source";

#[derive(Serialize, Deserialize)]
pub(super) struct Record {
    #[serde(rename = "type")]
    pub(super) kind: String,
    pub(super) id: String,
    pub(super) title: String,
    pub(super) source: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) attachment: Option<String>,
    #[serde(flatten, default)]
    pub(super) extra: std::collections::BTreeMap<String, serde_yaml_ng::Value>,
}

#[derive(Clone)]
pub struct Capture {
    pub record: PathBuf,
    pub attachment: Option<PathBuf>,
    pub title: String,
    pub warning: Option<String>,
    /// The library already held this: nothing new was added.
    pub existing: bool,
}

/// The folders of a library. Older libraries used capitalised names (`Sources/`, `Files/`,
/// `Collections/`); both are read, and new ones are made lower-case.
pub const SOURCES: &str = "sources";
pub const FILES: &str = "files";
pub const COLLECTIONS: &str = "collections";

/// A library folder as it is spelled on disk, which in an older library is capitalised. Names
/// are compared without regard to case, since macOS treats `Files` and `files` as one folder.
pub fn folder(root: &Path, name: &str) -> PathBuf {
    if let Ok(entries) = fs::read_dir(root) {
        for entry in entries.flatten() {
            let found = entry.file_name();
            if found.to_str().is_some_and(|f| f.eq_ignore_ascii_case(name)) && entry.path().is_dir()
            {
                return root.join(found);
            }
        }
    }
    root.join(name)
}
/// Whether a folder's name is that of a library folder, in either spelling.
pub fn is_folder(dir: Option<&std::ffi::OsStr>, name: &str) -> bool {
    dir.and_then(|d| d.to_str())
        .is_some_and(|d| d.eq_ignore_ascii_case(name))
}

pub fn vault_root() -> Result<PathBuf> {
    let dir = crate::data_dir();
    match fs::read(dir.join("vault.json")) {
        Ok(bytes) => Ok(serde_json::from_slice(&bytes).context("Invalid vault preference")?),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            if Some(dir.clone()) == dirs::data_dir().map(|p| p.join("Leafdesk")) {
                // A folder of its own, out of Documents: Documents is often synced to iCloud,
                // which would copy every cached book a second time.
                Ok(dirs::home_dir()
                    .context("Cannot locate the home folder")?
                    .join(".leafdesk")
                    .join("library"))
            } else {
                Ok(dir.join("Library"))
            }
        }
        Err(e) => Err(e.into()),
    }
}
pub fn set_vault_root(path: &Path) -> Result<()> {
    fs::create_dir_all(path)?;
    let dir = path.real_path()?;
    initialize(&dir)?;
    fs::create_dir_all(crate::data_dir())?;
    write_atomic(
        &crate::data_dir().join("vault.json"),
        &serde_json::to_vec_pretty(&dir)?,
    )?;
    Ok(())
}
fn write_atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut tmp = NamedTempFile::new_in(path.parent().context("Missing parent directory")?)?;
    tmp.write_all(bytes)?;
    tmp.as_file().sync_all()?;
    tmp.persist(path)?;
    Ok(())
}
fn initialize(root: &Path) -> Result<()> {
    fs::create_dir_all(folder(&root, SOURCES))?;
    fs::create_dir_all(folder(&root, FILES))?;
    let mut ignore = NamedTempFile::new_in(root)?;
    ignore.write_all(b"/files/\n/Files/\n.leafdesk-capture.lock\n.*.leafdesk.json.lock\n")?;
    // Notes added on two devices both survive a Git merge.
    let mut attributes = NamedTempFile::new_in(root)?;
    attributes.write_all(
        b"*.notes.md merge=union\n*.notes.jsonl merge=union\nleafdesk-notes.md merge=union\nleafdesk-notes.jsonl merge=union\n",
    )?;
    match attributes.persist_noclobber(root.join(".gitattributes")) {
        Ok(_) => {}
        Err(e) if e.error.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(e) => return Err(e.into()),
    }
    match ignore.persist_noclobber(root.join(".gitignore")) {
        Ok(_) => Ok(()),
        Err(e) if e.error.kind() == std::io::ErrorKind::AlreadyExists => Ok(()),
        Err(e) => Err(e.into()),
    }
}

pub fn web_url(input: &str) -> Option<Url> {
    let s = input.trim();
    if s.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return None;
    }
    Url::parse(s).ok().filter(|u| {
        matches!(u.scheme(), "http" | "https")
            && u.has_host()
            && u.username().is_empty()
            && u.password().is_none()
    })
}
fn extension(name: &str) -> Option<&'static str> {
    match Path::new(name)
        .extension()?
        .to_str()?
        .to_ascii_lowercase()
        .as_str()
    {
        "pdf" => Some("pdf"),
        "epub" => Some("epub"),
        "md" | "markdown" | "mdown" => Some("md"),
        _ => None,
    }
}
fn slug(name: &str) -> String {
    let slug = name
        .split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    let slug = slug.chars().take(40).collect::<String>().to_lowercase();
    if slug.is_empty() {
        "source".into()
    } else {
        slug
    }
}
fn url_title(url: &Url) -> String {
    let name = url
        .path_segments()
        .and_then(|mut s| s.rfind(|s| !s.is_empty()))
        .unwrap_or_else(|| url.host_str().unwrap_or("Source"));
    percent_encoding::percent_decode_str(name)
        .decode_utf8_lossy()
        .replace(['_', '-'], " ")
}
fn id(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn read_record(path: &Path) -> Result<(Record, BufReader<File>)> {
    let mut file = BufReader::new(File::open(path)?);
    let mut line = String::new();
    file.read_line(&mut line)?;
    ensure!(line.trim_end() == "---", "Missing source frontmatter");
    let mut yaml = String::new();
    loop {
        line.clear();
        ensure!(
            file.read_line(&mut line)? > 0 && yaml.len() < 65536,
            "Invalid source frontmatter"
        );
        if line.trim_end() == "---" {
            break;
        }
        yaml.push_str(&line);
    }
    let record: Record = serde_yaml_ng::from_str(&yaml)?;
    ensure!(record.kind == TYPE, "Unsupported source record");
    Ok((record, file))
}
/// The front-matter field that puts a record in Unfiled: something added by drop, paste or
/// capture that has not yet been dealt with. Imports never set it.
pub const UNFILED: &str = "unfiled";

/// The fields a record starts with when something new is added by hand: it waits in Unfiled.
/// A record that already exists keeps its own fields, so adding it again does not put it back.
fn arrival() -> std::collections::BTreeMap<String, serde_yaml_ng::Value> {
    [(UNFILED.to_owned(), serde_yaml_ng::Value::Bool(true))].into()
}

/// Whether a record is waiting in Unfiled.
pub fn is_unfiled(path: &Path) -> bool {
    if !is_folder(path.parent().and_then(Path::file_name), SOURCES)
        || path.extension().is_none_or(|e| e != "md")
    {
        return false;
    }
    read_record(path).is_ok_and(|(record, _)| {
        record.extra.get(UNFILED) == Some(&serde_yaml_ng::Value::Bool(true))
    })
}

/// A library record's fields.
pub(super) fn record(path: &Path) -> Result<Record> {
    Ok(read_record(path)?.0)
}

/// Change a record's fields in place, when `change` says it did. Its body stays as it is, but
/// for the heading that repeats the title.
pub(super) fn revise(path: &Path, change: impl FnOnce(&mut Record) -> bool) -> Result<bool> {
    let root = path
        .parent()
        .and_then(Path::parent)
        .context("Not a library record")?;
    let _lock = {
        let f = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(root.join(".leafdesk-capture.lock"))?;
        f.lock_exclusive()?;
        f
    };
    let (mut record, mut reader) = read_record(path)?;
    let title = record.title.clone();
    if !change(&mut record) {
        return Ok(false);
    }
    let mut body = String::new();
    reader.read_to_string(&mut body)?;
    // Windows does not replace a file that is still open.
    drop(reader);
    if record.title != title
        && let Some(rest) = body.strip_prefix(&format!("\n# {title}\n"))
    {
        body = format!("\n# {}\n{rest}", record.title);
    }
    let yaml = serde_yaml_ng::to_string(&record)?;
    write_atomic(path, format!("---\n{yaml}---\n{body}").as_bytes())?;
    Ok(true)
}

/// Take a record out of Unfiled. Its body, notes and other fields stay as they are.
pub fn mark_filed(path: &Path) -> Result<()> {
    revise(path, |record| record.extra.remove(UNFILED).is_some()).map(|_| ())
}

pub fn record_isbn(path: &Path) -> Option<String> {
    if !is_folder(Some(path.parent()?.file_name()?), SOURCES) || path.extension()? != "md" {
        return None;
    }
    let (record, _) = read_record(path).ok()?;
    if let Some(value) = record.extra.get("isbn") {
        let text = value
            .as_str()
            .map(str::to_string)
            .or_else(|| value.as_u64().map(|n| n.to_string()));
        if let Some(id) = text.and_then(|s| super::identifiers::isbn(&s)) {
            return Some(id);
        }
    }
    let u = web_url(record.url.as_deref()?)?;
    if !matches!(
        u.host_str(),
        Some("openlibrary.org" | "www.openlibrary.org")
    ) {
        return None;
    }
    super::identifiers::isbn(u.path().strip_prefix("/isbn/")?.trim_end_matches('/'))
}

/// What a record says about its work, for a source line: who wrote it, when, and the
/// identifiers that lead to a copy.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Citation {
    pub title: String,
    pub authors: Vec<String>,
    pub year: Option<u64>,
    pub doi: Option<String>,
    pub isbn: Option<String>,
    pub url: Option<String>,
}

/// The citation in a record under a library's sources.
pub fn record_citation(path: &Path) -> Option<Citation> {
    if !is_folder(Some(path.parent()?.file_name()?), SOURCES) || path.extension()? != "md" {
        return None;
    }
    let (record, _) = read_record(path).ok()?;
    let text = |key: &str| {
        record.extra.get(key).and_then(|v| {
            v.as_str()
                .map(str::to_owned)
                .or_else(|| v.as_u64().map(|n| n.to_string()))
                .map(|s| s.trim().to_owned())
                .filter(|s| !s.is_empty())
        })
    };
    let authors = match record.extra.get("authors") {
        Some(serde_yaml_ng::Value::Sequence(list)) => list
            .iter()
            .filter_map(|v| v.as_str())
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty())
            .collect(),
        Some(serde_yaml_ng::Value::String(one)) if !one.trim().is_empty() => {
            vec![one.trim().to_owned()]
        }
        _ => Vec::new(),
    };
    let year = text("year").and_then(|y| y.get(..4).and_then(|y| y.parse().ok()));
    Some(Citation {
        title: record.title.clone(),
        authors,
        year,
        doi: text("doi"),
        isbn: record_isbn(path),
        url: record.url.clone().filter(|u| web_url(u).is_some()),
    })
}

/// The file's name from a record's `attachment: ../files/NAME` (or the older `../Files/NAME`).
pub fn attachment_name(attachment: &str) -> Option<&str> {
    let (dir, name) = attachment.strip_prefix("../")?.split_once('/')?;
    (dir.eq_ignore_ascii_case(FILES)
        && !name.is_empty()
        && !name.contains(['/', '\\'])
        && name != "."
        && name != "..")
        .then_some(name)
}

fn attachment_path(path: &Path, record: &Record) -> Option<PathBuf> {
    let name = attachment_name(record.attachment.as_deref()?)?;
    Some(folder(path.parent()?.parent()?, FILES).join(name))
}

/// For a record whose file is not on this machine (kept in storage until it is opened), the
/// kind of book that file is, from its name.
pub fn stored_format(path: &Path) -> Option<&'static str> {
    if !is_folder(path.parent()?.file_name(), SOURCES) || path.extension()? != "md" {
        return None;
    }
    let (record, _) = read_record(path).ok()?;
    let file = attachment_path(path, &record)?;
    if file.is_file() {
        return None;
    }
    match file.extension()?.to_str()?.to_ascii_lowercase().as_str() {
        "pdf" => Some("PDF"),
        "epub" => Some("EPUB"),
        _ => None,
    }
}

/// Open managed records at their attachment, and keep offline references readable as Markdown.
pub fn reading_path(path: &Path) -> Option<PathBuf> {
    if !is_folder(Some(path.parent()?.file_name()?), SOURCES) || path.extension()? != "md" {
        return None;
    }
    let (record, _) = read_record(path).ok()?;
    attachment_path(path, &record).filter(|p| p.is_file())
}

/// True for a record under a library's sources that names a book file, whether or not the file
/// is on this device: one kept in storage, or not yet fetched to a phone.
pub fn has_attachment(path: &Path) -> bool {
    path.parent()
        .and_then(Path::file_name)
        .is_some_and(|n| is_folder(Some(n), SOURCES))
        && read_record(path).is_ok_and(|(record, _)| record.attachment.is_some())
}

/// True for a record Leafdesk wrote under a library's sources for something that was added, and
/// that belongs in the list: one with a book file (here or in storage), or one the reader added
/// by hand. A reference brought in by an import with no file stays in the folder, out of the list.
pub fn is_record(path: &Path) -> bool {
    path.parent()
        .and_then(Path::file_name)
        .is_some_and(|n| is_folder(Some(n), SOURCES))
        && read_record(path)
            .is_ok_and(|(record, _)| record.attachment.is_some() || record.source != "zotero")
}

/// True for a file in a library's own `files` folder, which the reader never has to find.
pub fn managed_folder(path: &Path) -> bool {
    is_folder(path.parent().and_then(Path::file_name), FILES)
}

pub fn managed_record(path: &Path) -> Option<PathBuf> {
    if !is_folder(Some(path.parent()?.file_name()?), FILES) {
        return None;
    }
    let record = folder(path.parent()?.parent()?, SOURCES)
        .join(path.file_stem()?)
        .with_extension("md");
    (reading_path(&record).as_deref() == Some(path)).then_some(record)
}

struct Document {
    file: NamedTempFile,
    ext: &'static str,
    title: String,
    hash: String,
}
fn document(dir: &Path, ext: &'static str, mut input: impl Read) -> Result<Document> {
    let mut file = Builder::new()
        .prefix(".capture-")
        .suffix(&format!(".{ext}"))
        .tempfile_in(dir)?;
    let mut digest = Sha256::new();
    let mut total = 0;
    let mut buffer = [0; 65536];
    {
        let mut out = BufWriter::new(file.as_file_mut());
        loop {
            let n = input.read(&mut buffer)?;
            if n == 0 {
                break;
            }
            total += n as u64;
            ensure!(total <= LIMIT, "Attachment exceeds the 64 MiB limit");
            digest.update(&buffer[..n]);
            out.write_all(&buffer[..n])?;
        }
        out.flush()?;
    }
    ensure!(total > 0, "Empty document");
    if ext == "md" {
        let start = fs::read_to_string(file.path()).context("Markdown must contain UTF-8 text")?;
        let start = start
            .trim_start_matches('\u{feff}')
            .trim_start()
            .to_ascii_lowercase();
        ensure!(
            !start.starts_with("<!doctype html")
                && !start.starts_with("<html")
                && !start.contains('\0'),
            "The attachment is not a Markdown document"
        );
    }
    let book = crate::book::load_for_search(file.path()).context("Unreadable attachment")?;
    Ok(Document {
        file,
        ext,
        title: book.title,
        hash: format!("{:x}", digest.finalize()),
    })
}

fn fetch(root: &Path, url: &Url) -> Result<(String, Option<Document>)> {
    let agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(18)))
        .max_redirects(5)
        .build()
        .new_agent();
    let mut response = agent
        .get(url.as_str())
        .header("User-Agent", "Leafdesk/0.1")
        .call()?;
    let mime = response
        .body()
        .mime_type()
        .unwrap_or("")
        .to_ascii_lowercase();
    let requested = extension(url.path());
    let by_mime = match mime.as_str() {
        "application/pdf" => Some("pdf"),
        "application/epub+zip" => Some("epub"),
        "text/markdown" | "text/x-markdown" => Some("md"),
        _ => None,
    };
    if matches!(mime.as_str(), "text/html" | "application/xhtml+xml") {
        ensure!(
            requested.is_none(),
            "Server returned a web page instead of the requested document"
        );
        let mut bytes = Vec::new();
        response
            .body_mut()
            .as_reader()
            .take(512 * 1024)
            .read_to_end(&mut bytes)?;
        let dom = scraper::Html::parse_document(&String::from_utf8_lossy(&bytes));
        let title = dom
            .select(&scraper::Selector::parse("title").unwrap())
            .next()
            .map(|x| x.text().collect::<String>())
            .unwrap_or_default();
        let title = title
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .chars()
            .take(350)
            .collect::<String>();
        return Ok((
            if title.is_empty() {
                url_title(url)
            } else {
                title
            },
            None,
        ));
    }
    if let Some(ext) = by_mime.or(requested) {
        let doc = document(&folder(&root, FILES), ext, response.body_mut().as_reader())?;
        let title = if doc.title.starts_with(".capture ") || doc.title.starts_with(".capture-") {
            url_title(url)
        } else {
            doc.title.clone()
        };
        return Ok((title, Some(doc)));
    }
    Ok((url_title(url), None))
}

fn find_record(root: &Path, key: &str, name: &str) -> Result<PathBuf> {
    let suffix = format!("-{}.md", &key[..20]);
    let dir = folder(&root, SOURCES);
    let candidate = dir.join(format!("{}{suffix}", slug(name)));
    if candidate.exists() {
        return Ok(candidate);
    }
    for entry in fs::read_dir(&dir)? {
        let entry = entry?;
        if entry.file_name().to_string_lossy().ends_with(&suffix) {
            return Ok(entry.path());
        }
    }
    Ok(candidate)
}
/// The SHA-256 of each book file the library holds, with its record. A record made by dropping
/// is named after its file's hash; one from an import (Zotero, Apple Books) is named by another
/// id and keeps the hash in `attachment_sha256`. Both count, so a file is known whichever way it
/// came in. Reads only the front matter, line by line, since this runs over every record.
pub fn held_files(root: &Path) -> std::collections::HashMap<String, PathBuf> {
    let mut held = std::collections::HashMap::new();
    let Ok(entries) = fs::read_dir(folder(root, SOURCES)) else {
        return held;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if !name.ends_with(".md") || name.ends_with(".notes.md") {
            continue;
        }
        for sha in record_hashes(&path) {
            held.entry(sha).or_insert_with(|| path.clone());
        }
    }
    held
}

/// The SHA-256 of the book file a record holds, from its front matter: `attachment_sha256`,
/// and for a dropped file the record's id, which is the file's hash. Empty for a record with
/// no file. Reads the front matter line by line.
pub fn record_hashes(path: &Path) -> Vec<String> {
    let Ok(file) = File::open(path) else {
        return Vec::new();
    };
    let (mut id, mut sha, mut attachment) = (None, None, false);
    for (n, line) in BufReader::new(file)
        .lines()
        .map_while(Result::ok)
        .enumerate()
    {
        if (n > 0 && line.trim_end() == "---") || n > 400 {
            break;
        }
        if let Some(v) = line.strip_prefix("attachment_sha256:") {
            sha = Some(v.trim().trim_matches(['\'', '"']).to_ascii_lowercase());
        } else if let Some(v) = line.strip_prefix("id:") {
            id = Some(v.trim().trim_matches(['\'', '"']).to_ascii_lowercase());
        } else if line.starts_with("attachment:") {
            attachment = true;
        }
    }
    if !attachment {
        return Vec::new();
    }
    let hex = |s: &String| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit());
    let mut out: Vec<String> = sha.into_iter().filter(hex).collect();
    if let Some(id) = id.filter(hex)
        && !out.contains(&id)
    {
        out.push(id);
    }
    out
}

/// The record whose book file has exactly these bytes, if the library holds one.
pub fn holding(root: &Path, sha256: &str) -> Option<PathBuf> {
    held_files(root).remove(&sha256.to_ascii_lowercase())
}

/// For a book opened from somewhere else on disk (double-clicked in Finder, say): the library
/// record that holds the very same bytes, so the book opens with the notes kept there and one
/// copy of a book never has two sets of notes. When the record's own file is away in storage,
/// the bytes just opened are put in its place, since they are known to be the same.
pub fn library_copy(path: &Path) -> Option<PathBuf> {
    library_copy_in(&vault_root().ok()?, path).map(standing)
}

/// Of several records of the same file, the one the library shows.
fn standing(record: PathBuf) -> PathBuf {
    let known = record.real_path().unwrap_or_else(|_| record.clone());
    super::index::twin_of(&known).unwrap_or(record)
}

fn library_copy_in(root: &Path, path: &Path) -> Option<PathBuf> {
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    if !matches!(ext.as_str(), "epub" | "pdf")
        || !path.is_file()
        || managed_folder(path)
        || is_folder(path.parent()?.file_name(), SOURCES)
    {
        return None;
    }
    let mut digest = Sha256::new();
    std::io::copy(&mut File::open(path).ok()?, &mut digest).ok()?;
    let record = holding(root, &format!("{:x}", digest.finalize()))?;
    let (fields, _) = read_record(&record).ok()?;
    if let Some(file) = attachment_path(&record, &fields)
        && file.symlink_metadata().is_err()
        && let Some(dir) = file.parent()
        && let Ok(temp) = Builder::new().prefix(".capture-").tempfile_in(dir)
        && fs::copy(path, temp.path()).is_ok()
    {
        // If this fails the file is fetched from storage instead, as before.
        let _ = temp.persist_noclobber(&file);
    }
    Some(record)
}

/// A file already in the library, by its bytes: the record that holds it, as a capture that
/// added nothing.
fn already_held(root: &Path, doc: &Document) -> Option<Capture> {
    let record = standing(holding(root, &doc.hash)?);
    let (fields, _) = read_record(&record).ok()?;
    Some(Capture {
        attachment: attachment_path(&record, &fields).filter(|p| p.exists()),
        title: fields.title,
        record,
        warning: None,
        existing: true,
    })
}

fn commit(
    root: &Path,
    mut record: Record,
    doc: Option<Document>,
    warning: Option<String>,
    initial_body: Option<&str>,
) -> Result<Capture> {
    let _lock = {
        let f = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(root.join(".leafdesk-capture.lock"))?;
        f.lock_exclusive()?;
        f
    };
    let path = find_record(root, &record.id, &record.title)?;
    let existing = path.exists();
    let mut body = if existing {
        let (old, mut reader) = read_record(&path)?;
        let mut body = String::new();
        reader.read_to_string(&mut body)?;
        ensure!(old.id == record.id, "Conflicting source record");
        record = old;
        body
    } else if let Some(text) = initial_body {
        text.to_owned()
    } else {
        let title = record.title.replace(['\n', '\r'], " ");
        let mut body = format!("\n# {title}\n");
        if let Some(url) = &record.url {
            body.push_str(&format!("\n[Open source](<{url}>)\n"));
        }
        body
    };
    let mut changed = !existing;
    if let Some(doc) = doc {
        let name = format!(
            "{}.{}",
            path.file_stem().unwrap().to_string_lossy(),
            doc.ext
        );
        let target = folder(&root, FILES).join(&name);
        ensure!(
            record.attachment.is_none()
                || attachment_path(&path, &record).as_ref() == Some(&target),
            "Attachment format changed since the previous capture"
        );
        if !target.exists() {
            doc.file.persist_noclobber(&target)?;
        }
        if record.attachment.is_none() {
            record.attachment = Some(format!("../files/{name}"));
            body.push_str(&format!("\n[Open attachment](<../files/{name}>)\n"));
            changed = true;
        }
    }
    if changed {
        let yaml = serde_yaml_ng::to_string(&record)?;
        write_atomic(&path, format!("---\n{yaml}---\n{body}").as_bytes())?;
    }
    Ok(Capture {
        attachment: attachment_path(&path, &record).filter(|p| p.exists()),
        record: path,
        title: record.title,
        warning,
        existing,
    })
}
pub fn capture_url(root: &Path, input: &str) -> Result<Capture> {
    let normalized =
        super::identifiers::source_url(input).context("Enter an HTTP link, DOI or ISBN")?;
    let url = Url::parse(&normalized)?;
    initialize(root)?;
    let key = id(url.as_str().as_bytes());
    let path = find_record(root, &key, &url_title(&url))?;
    if path.is_file() {
        let (r, _) = read_record(&path)?;
        ensure!(r.id == key, "Conflicting source record");
        if let Some(a) = attachment_path(&path, &r).filter(|p| p.is_file()) {
            return Ok(Capture {
                record: path,
                attachment: Some(a),
                title: r.title,
                warning: None,
                existing: true,
            });
        }
    }
    let (title, doc, warning) = match fetch(root, &url) {
        Ok((title, doc)) => (title, doc, None),
        Err(e) => (
            url_title(&url),
            None,
            Some(format!("Source saved; could not fetch the link: {e:#}")),
        ),
    };
    // A link to a file the library already holds, by its bytes, adds nothing new.
    if !path.is_file()
        && let Some(held) = doc.as_ref().and_then(|d| already_held(root, d))
    {
        return Ok(held);
    }
    commit(
        root,
        Record {
            kind: TYPE.into(),
            id: key,
            title: super::identifiers::landing_title(&url, &title),
            source: "web".into(),
            url: Some(url.into()),
            attachment: None,
            extra: arrival(),
        },
        doc,
        warning,
        None,
    )
}
pub fn capture_file(root: &Path, path: &Path) -> Result<Capture> {
    ensure!(path.is_file(), "Choose an EPUB, PDF or Markdown file");
    let name = path
        .file_name()
        .context("File name is missing")?
        .to_string_lossy();
    let Some(ext) = extension(&name) else {
        bail!("Choose an EPUB, PDF or Markdown file")
    };
    ensure!(
        fs::metadata(path)?.len() <= LIMIT,
        "Attachment exceeds the 64 MiB limit"
    );
    initialize(root)?;
    let doc = document(&folder(&root, FILES), ext, File::open(path)?)?;
    if let Some(held) = already_held(root, &doc) {
        return Ok(held);
    }
    let title = if doc.title.starts_with(".capture ") || doc.title.starts_with(".capture-") {
        path.file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned()
    } else {
        doc.title.clone()
    };
    let record = Record {
        kind: TYPE.into(),
        id: doc.hash.clone(),
        title,
        source: name.into_owned(),
        url: None,
        attachment: None,
        extra: arrival(),
    };
    commit(root, record, Some(doc), None, None)
}

/// A record an importer names itself, with a fixed id so that every run finds the same record,
/// the importer's own title and front-matter fields, and the book file when there is one. A
/// record that exists is kept as it is; one that had no file gets the file when it arrives.
pub fn capture_as(
    root: &Path,
    id: &str,
    title: &str,
    source: &str,
    file: Option<&Path>,
    extra: std::collections::BTreeMap<String, serde_yaml_ng::Value>,
) -> Result<Capture> {
    initialize(root)?;
    let doc = match file {
        Some(path) => {
            let name = path
                .file_name()
                .context("File name is missing")?
                .to_string_lossy();
            let ext = extension(&name).context("Choose an EPUB, PDF or Markdown file")?;
            ensure!(
                fs::metadata(path)?.len() <= LIMIT,
                "Attachment exceeds the 64 MiB limit"
            );
            Some(document(&folder(&root, FILES), ext, File::open(path)?)?)
        }
        None => None,
    };
    let record = Record {
        kind: TYPE.into(),
        id: id.into(),
        title: title.replace(['\n', '\r'], " "),
        source: source.into(),
        url: None,
        attachment: None,
        extra,
    };
    commit(root, record, doc, None, None)
}

pub fn capture_markdown(root: &Path, text: &str) -> Result<Capture> {
    ensure!(
        text.len() as u64 <= LIMIT,
        "Pasted Markdown exceeds the 64 MiB limit"
    );
    let title = text
        .trim_start()
        .lines()
        .next()
        .and_then(|s| s.strip_prefix("# "))
        .context("Pasted Markdown needs a heading")?
        .trim()
        .to_owned();
    initialize(root)?;
    let mut hash = Sha256::new();
    hash.update(b"clipboard-markdown\0");
    hash.update(text.as_bytes());
    let record = Record {
        kind: TYPE.into(),
        id: format!("{:x}", hash.finalize()),
        title,
        source: "clipboard".into(),
        url: None,
        attachment: None,
        extra: arrival(),
    };
    commit(root, record, None, None, Some(text))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn things_added_by_hand_wait_in_unfiled_until_marked_filed() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("vault");
        let file = tmp.path().join("arrival.md");
        fs::write(&file, "# New arrival\n\nJust downloaded.").unwrap();
        let saved = capture_file(&root, &file).unwrap();
        assert!(is_unfiled(&saved.record));
        let pasted = capture_markdown(&root, "# A pasted note\n\nText.\n").unwrap();
        assert!(is_unfiled(&pasted.record));
        let mut notes = fs::read_to_string(&saved.record).unwrap();
        notes.push_str("\nMy own note.\n");
        fs::write(&saved.record, &notes).unwrap();
        mark_filed(&saved.record).unwrap();
        assert!(!is_unfiled(&saved.record));
        let after = fs::read_to_string(&saved.record).unwrap();
        assert!(after.contains("My own note.") && !after.contains("unfiled"));
        // Adding the same file again does not put it back.
        assert_eq!(capture_file(&root, &file).unwrap().record, saved.record);
        assert!(!is_unfiled(&saved.record));
        // Marking twice is harmless.
        mark_filed(&saved.record).unwrap();
        // An import never starts in Unfiled.
        let imported = capture_as(
            &root,
            "zotero-0000000000000000000001",
            "Imported",
            "zotero",
            None,
            Default::default(),
        )
        .unwrap();
        assert!(!is_unfiled(&imported.record));
    }
    #[test]
    fn a_file_held_by_an_imported_record_adds_nothing() {
        // An import names its record by its own id and keeps the file's hash in
        // attachment_sha256; the file itself may be away in storage.
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("vault");
        let book = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/garden.epub");
        let sha = format!("{:x}", Sha256::digest(fs::read(&book).unwrap()));
        initialize(&root).unwrap();
        let record = folder(&root, SOURCES).join("garden-zotero-0000000000000000000001.md");
        fs::write(
            &record,
            format!("---\ntype: leafdesk-source\nid: zotero-0000000000000000000001\ntitle: The Garden\nsource: zotero\nattachment: ../files/garden-zotero-0000000000000000000001.epub\nattachment_sha256: {sha}\n---\n\n# The Garden\n"),
        )
        .unwrap();
        let before = fs::read_to_string(&record).unwrap();
        let copy = tmp.path().join("Downloads-garden.epub");
        fs::copy(&book, &copy).unwrap();
        let saved = capture_file(&root, &copy).unwrap();
        assert!(saved.existing);
        assert_eq!(saved.record, record);
        assert_eq!(saved.title, "The Garden");
        let records: Vec<_> = fs::read_dir(folder(&root, SOURCES))
            .unwrap()
            .flatten()
            .filter(|e| e.path().extension().is_some_and(|x| x == "md"))
            .collect();
        assert_eq!(records.len(), 1, "no second record");
        let files: Vec<_> = fs::read_dir(folder(&root, FILES))
            .unwrap()
            .flatten()
            .filter(|e| !e.file_name().to_string_lossy().starts_with('.'))
            .collect();
        assert!(files.is_empty(), "no second copy of the file");
        assert_eq!(
            fs::read_to_string(&record).unwrap(),
            before,
            "record untouched"
        );
        assert_eq!(holding(&root, &sha), Some(record));
    }
    #[test]
    fn a_copy_elsewhere_on_disk_opens_as_the_library_record() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("vault");
        let book = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/garden.epub");
        let sha = format!("{:x}", Sha256::digest(fs::read(&book).unwrap()));
        initialize(&root).unwrap();
        let record = folder(&root, SOURCES).join("garden-z1.md");
        fs::write(
            &record,
            format!("---\ntype: leafdesk-source\nid: z1\ntitle: The Garden\nsource: zotero\nattachment: ../files/garden-z1.epub\nattachment_sha256: {sha}\n---\n"),
        )
        .unwrap();
        let elsewhere = tmp.path().join("books/garden/raw/garden.epub");
        fs::create_dir_all(elsewhere.parent().unwrap()).unwrap();
        fs::copy(&book, &elsewhere).unwrap();
        // The library's file is away in storage: the same bytes take its place.
        assert_eq!(library_copy_in(&root, &elsewhere), Some(record.clone()));
        let placed = folder(&root, FILES).join("garden-z1.epub");
        assert_eq!(fs::read(&placed).unwrap(), fs::read(&book).unwrap());
        assert_eq!(reading_path(&record), Some(placed));
        // The library's own file, and a book the library does not hold, open as themselves.
        assert_eq!(
            library_copy_in(&root, &folder(&root, FILES).join("garden-z1.epub")),
            None
        );
        let other = tmp.path().join("other.epub");
        let mut bytes = fs::read(&book).unwrap();
        bytes.push(0);
        fs::write(&other, bytes).unwrap();
        assert_eq!(library_copy_in(&root, &other), None);
    }
    #[test]
    fn adding_a_dropped_file_again_says_it_was_already_there() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("vault");
        let file = tmp.path().join("note.md");
        fs::write(&file, "# A note\n\nText.").unwrap();
        assert!(!capture_file(&root, &file).unwrap().existing);
        assert!(capture_file(&root, &file).unwrap().existing);
    }
    use std::{net::TcpListener, thread};
    fn server(listener: TcpListener, mime: &'static str, data: Vec<u8>) -> thread::JoinHandle<()> {
        thread::spawn(move || {
            let (mut client, _) = listener.accept().unwrap();
            let mut reader = BufReader::new(&client);
            let mut header = String::new();
            while reader.read_line(&mut header).unwrap() > 0 {
                if header.trim().is_empty() {
                    break;
                }
                header.clear();
            }
            write!(client,"HTTP/1.1 200 OK\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", data.len()).unwrap();
            client.write_all(&data).unwrap();
        })
    }
    #[test]
    fn copied_files_share_one_record_and_keep_annotations_beside_notes() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("vault");
        let file = tmp.path().join("first.md");
        let renamed = tmp.path().join("renamed.md");
        fs::write(&file, "# The birches\n\nPale green.").unwrap();
        fs::copy(&file, &renamed).unwrap();
        let saved = capture_file(&root, &file).unwrap();
        let attachment = saved.attachment.unwrap();
        assert_eq!(fs::read(&attachment).unwrap(), fs::read(&file).unwrap());
        let mut notes = fs::read_to_string(&saved.record).unwrap();
        notes.push_str("\nMy edited note.");
        fs::write(&saved.record, &notes).unwrap();
        assert_eq!(capture_file(&root, &renamed).unwrap().record, saved.record);
        assert_eq!(fs::read_to_string(&saved.record).unwrap(), notes);
        assert_eq!(reading_path(&saved.record), Some(attachment.clone()));
        let book = crate::book::load(&attachment).unwrap();
        assert_eq!(crate::store::sidecar_path(&book).real_path().ok(), None);
        assert_eq!(
            crate::store::sidecar_path(&book),
            saved.record.real_path().unwrap().with_extension("notes.md")
        );
        assert_eq!(fs::read_dir(folder(&root, FILES)).unwrap().count(), 1);
    }
    #[test]
    fn captured_link_retains_user_metadata_when_attachment_becomes_available() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let socket = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/paper.epub", socket.local_addr().unwrap());
        let failed = server(
            socket.try_clone().unwrap(),
            "text/html",
            b"Try later".to_vec(),
        );
        let saved = capture_url(root, &url).unwrap();
        failed.join().unwrap();
        assert!(saved.warning.is_some() && saved.attachment.is_none());
        let mut notes = fs::read_to_string(&saved.record).unwrap().replacen(
            "type: ",
            "tags: [garden]\ntype: ",
            1,
        );
        notes.push_str("\nPersonal note.\n");
        fs::write(&saved.record, notes).unwrap();
        let ready = server(
            socket,
            "application/epub+zip",
            include_bytes!("../../tests/fixtures/garden.epub").to_vec(),
        );
        let retry = capture_url(root, &url).unwrap();
        ready.join().unwrap();
        assert_eq!(retry.record, saved.record);
        assert!(retry.warning.is_none() && retry.attachment.is_some());
        let notes = fs::read_to_string(&saved.record).unwrap();
        assert!(notes.contains("Personal note."));
        assert!(notes.contains("garden"));
        assert_eq!(
            capture_url(root, &url).unwrap().attachment,
            retry.attachment
        );
        assert!(
            fs::read_to_string(root.join(".gitignore"))
                .unwrap()
                .contains("/files/")
        );
    }
    #[test]
    fn bookmark_and_markdown_paste_remain_readable_without_attachments() {
        let tmp = tempfile::tempdir().unwrap();
        let socket = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/essay", socket.local_addr().unwrap());
        let ready = server(
            socket,
            "text/html",
            b"<title>Reading in winter</title>".to_vec(),
        );
        let bookmark = capture_url(tmp.path(), &url).unwrap();
        ready.join().unwrap();
        assert_eq!(bookmark.title, "Reading in winter");
        assert!(bookmark.attachment.is_none() && bookmark.warning.is_none());
        let text = "# A quick note\n\nThe violet woods.\n";
        let a = capture_markdown(tmp.path(), text).unwrap();
        assert_eq!(a.title, "A quick note");
        assert!(a.attachment.is_none());
        assert_eq!(capture_markdown(tmp.path(), text).unwrap().record, a.record);
        assert!(fs::read_to_string(&a.record).unwrap().ends_with(text));
    }
}
