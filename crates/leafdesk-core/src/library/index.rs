use crate::RealPath as _;
use crate::book;
use anyhow::{Context, Result, anyhow};
use regex::Regex;
use rusqlite::{Connection, OptionalExtension, params};
use std::collections::BTreeSet;
use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

#[derive(Debug, Clone)]
pub struct Passage {
    pub chapter: String,
    pub quote: String,
}
#[derive(Debug, Clone)]
pub struct SearchHit {
    pub title: String,
    pub author: String,
    pub path: PathBuf,
    pub reading_path: PathBuf,
    pub snippet: String,
    pub passage: Option<Passage>,
    pub format: String,
    pub cover: Option<PathBuf>,
    /// The folder the reader added that holds this work, when there is one.
    pub root: Option<PathBuf>,
    /// How many highlights and notes the reader has made in it.
    pub notes: usize,
    /// How far through, from 0 to 1, once the book has been started.
    pub progress: Option<f32>,
    pub chapters: usize,
}

/// Which books the library list shows.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum Shelf {
    #[default]
    All,
    Reading,
    WithNotes,
    AddedLately,
    /// Things added by hand that have not been dealt with yet: the inbox.
    Unfiled,
    /// Files that came across with no details of their own, known only by a file name.
    Unsorted,
    Folder(PathBuf),
    /// A named set of records: an imported Zotero collection.
    Set(String, Vec<PathBuf>),
}

/// The counts beside each line of the sidebar.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Tally {
    pub all: usize,
    pub reading: usize,
    pub with_notes: usize,
    pub added: usize,
    pub unfiled: usize,
    pub unsorted: usize,
    pub folders: Vec<(PathBuf, usize)>,
}

const LATELY: i64 = 14 * 24 * 60 * 60;
/// The library's own records, among all the paths in the index.
#[cfg(not(windows))]
macro_rules! records {
    () => {
        "'%/sources/%.md'"
    };
}
#[cfg(windows)]
macro_rules! records {
    () => {
        r"'%\sources\%.md'"
    };
}
const RECORDS: &str = records!();
/// A managed record with no author whose title is still a file name, such as `2008ar.pdf`:
/// an attachment that came across from Zotero without a parent item.
pub(super) const LOOSE: &str = concat!("(works.path LIKE ", records!(), " AND catalog.author IN ('','Unknown')
    AND (catalog.title GLOB '*.[A-Za-z0-9][A-Za-z0-9][A-Za-z0-9]' OR catalog.title GLOB '*.[A-Za-z0-9][A-Za-z0-9][A-Za-z0-9][A-Za-z0-9]'))");
/// A book that is the very same file as a library record, found somewhere else (an indexed
/// folder, a file opened from Finder, the library's own `files/`): the record stands for it,
/// so the copy is left out of search and the shelves. Opening it opens the record anyway.
/// A likely copy (same title and author, other bytes: another download, an EPUB beside a PDF)
/// folds the same way; the record's margin lists it among the book's other files.
/// So does a second library record of the same file (see `find_doubles`), unless it has notes:
/// a record with notes is never left out.
pub(super) const FOLDED: &str = concat!(
    "(
    (works.path NOT LIKE ",
    records!(),
    " AND coalesce(works.sha,'') <> '' AND EXISTS (SELECT 1 FROM works lib WHERE lib.sha=works.sha AND lib.id<>works.id AND lib.path LIKE ",
    records!(),
    "))
    OR (works.twin IS NOT NULL AND EXISTS (SELECT 1 FROM works lib WHERE lib.path=works.twin)
        AND NOT (works.path LIKE ",
    records!(),
    " AND EXISTS (SELECT 1 FROM marks own WHERE own.work=works.id AND own.notes > 0))))"
);
const STARTED: &str = "marks.progress > 0.004 AND marks.progress < 0.995";

fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}

pub fn connect() -> Result<Connection> {
    let dir = crate::data_dir();
    fs::create_dir_all(&dir)?;
    let conn = Connection::open(dir.join("catalog.sqlite3"))?;
    setup(&conn)?;
    Ok(conn)
}

fn setup(conn: &Connection) -> Result<()> {
    conn.busy_timeout(Duration::from_secs(8))?;
    conn.execute_batch("PRAGMA journal_mode=WAL;
        CREATE TABLE IF NOT EXISTS roots(path TEXT PRIMARY KEY, folder INTEGER NOT NULL);
        CREATE TABLE IF NOT EXISTS works(id INTEGER PRIMARY KEY, path TEXT UNIQUE NOT NULL, stamp TEXT NOT NULL, format TEXT NOT NULL);
        CREATE TABLE IF NOT EXISTS members(root TEXT NOT NULL, work INTEGER NOT NULL, PRIMARY KEY(root,work));
        CREATE TABLE IF NOT EXISTS covers(work INTEGER PRIMARY KEY, path TEXT);
        CREATE TABLE IF NOT EXISTS spines(work INTEGER PRIMARY KEY, starts TEXT NOT NULL);
        CREATE TABLE IF NOT EXISTS marks(work INTEGER PRIMARY KEY, notes INTEGER NOT NULL, progress REAL, stamp TEXT NOT NULL, text TEXT NOT NULL);
        CREATE VIRTUAL TABLE IF NOT EXISTS catalog USING fts5(title,author,body,tokenize='unicode61 remove_diacritics 2');")?;
    // Added for the redesigned library: when a work arrived and when it was last opened; and
    // whether its record waits in Unfiled, copied from the record's front matter.
    for column in ["added", "opened", "unfiled"] {
        let known: bool = conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM pragma_table_info('works') WHERE name=?1)",
            [column],
            |r| r.get(0),
        )?;
        if !known {
            conn.execute_batch(&format!("ALTER TABLE works ADD COLUMN {column} INTEGER"))?;
        }
    }
    // The SHA-256 of the book's file, so a copy elsewhere on disk folds onto the library's
    // record (see FOLDED). '' once looked at and none found; NULL not yet looked at.
    // tkey: the title as a key for spotting a likely copy (see title_key); twin: the library
    // record a copy elsewhere is likely a copy of, by title and author, or the record that
    // stands for a second record of the same file.
    for column in ["sha", "tkey", "twin"] {
        let known: bool = conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM pragma_table_info('works') WHERE name=?1)",
            [column],
            |r| r.get(0),
        )?;
        if !known {
            conn.execute_batch(&format!("ALTER TABLE works ADD COLUMN {column} TEXT"))?;
        }
    }
    conn.execute_batch("CREATE INDEX IF NOT EXISTS works_sha ON works(sha)")?;
    Ok(())
}

pub fn search(query: &str) -> Result<Vec<SearchHit>> {
    results(&connect()?, query, None, None)
}

pub fn results(
    conn: &Connection,
    query: &str,
    root: Option<&Path>,
    limit: Option<usize>,
) -> Result<Vec<SearchHit>> {
    // All excerpts and chapter maps belong to the same snapshot as the ranking.
    let snapshot = conn.unchecked_transaction()?;
    let conn = &snapshot;
    let mut words = query
        .split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>();
    if !query.trim().is_empty() && words.is_empty() {
        return Ok(Vec::new());
    }
    let terms = words
        .iter()
        .map(|s| format!("\"{s}\"*"))
        .collect::<Vec<_>>()
        .join(" AND ");
    // Rank the whole work (including terms from different chapters). Excerpt
    // extraction happens after ranking so SQLite never sorts entire book texts.
    let collection = format!(
        " AND (?2 IS NULL OR EXISTS (SELECT 1 FROM members WHERE members.work=works.id AND members.root=?2)) AND (?2 IS NOT NULL OR NOT {FOLDED}) "
    );
    let sql = if words.is_empty() {
        format!(
            "{COLS} WHERE ?1='' {collection} ORDER BY catalog.title COLLATE NOCASE,works.path LIMIT ?3"
        )
    } else {
        format!(
            "{COLS} WHERE catalog MATCH ?1 {collection} ORDER BY bm25(catalog,9,5,1),works.path LIMIT ?3"
        )
    };
    let mut statement = conn.prepare(&sql)?;
    let records = statement
        .query_map(
            params![
                terms,
                root.map(Path::to_string_lossy),
                limit.map_or(-1, |n| n as i64)
            ],
            hit,
        )?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut materialize=conn.prepare_cached("SELECT catalog.body,spines.starts FROM catalog JOIN spines ON spines.work=catalog.rowid WHERE catalog.rowid=?1")?;
    let mut accented=conn.prepare_cached("SELECT snippet(catalog,2,char(2),char(3),' … ',8) FROM catalog WHERE rowid=?1 AND catalog MATCH ?2")?;
    let mut patterns = Vec::new();
    if words.len() > 1 {
        patterns.push(Regex::new(&format!("(?i){}", words.join(r"\s+")))?);
    }
    words.sort_by_key(|s| std::cmp::Reverse(s.len()));
    for word in words {
        patterns.push(Regex::new(&format!("(?i){word}"))?);
    }
    let mut hits = Vec::with_capacity(records.len());
    for (id, mut hit) in records {
        if !patterns.is_empty() {
            let mut rows = materialize.query([id])?;
            if let Some(row) = rows.next()? {
                let body = row.get_ref(0)?.as_str()?;
                let spine = row.get_ref(1)?.as_str()?;
                let mut range = locate(body, &patterns);
                // FTS folds diacritics (cafe matches café). When an exact
                // spelling isn't present, ask SQLite for the source spelling.
                if range.is_none() {
                    let sample: String = accented.query_row(params![id, terms], |r| r.get(0))?;
                    if let Some((_, tail)) = sample.split_once('\x02')
                        && let Some((matched, _)) = tail.split_once('\x03')
                        && let Some(start) = body.find(matched)
                    {
                        range = Some(start..start + matched.len());
                    }
                }
                if let Some(found) = range {
                    hit.passage = excerpt(body, spine, found)?;
                }
                if let Some(passage) = &hit.passage {
                    hit.snippet = passage
                        .quote
                        .split_whitespace()
                        .collect::<Vec<_>>()
                        .join(" ");
                }
            }
        }
        hits.push(hit);
    }
    Ok(hits)
}

pub(super) const COLS: &str = "SELECT works.id,catalog.title,catalog.author,works.path,works.format,covers.path,
    (SELECT members.root FROM members JOIN roots ON roots.path=members.root WHERE members.work=works.id AND roots.folder=1 ORDER BY length(members.root) DESC LIMIT 1),
    coalesce(marks.notes,0),marks.progress,coalesce(json_array_length(spines.starts),0)
    FROM catalog JOIN works ON works.id=catalog.rowid LEFT JOIN covers ON covers.work=works.id
    LEFT JOIN marks ON marks.work=works.id LEFT JOIN spines ON spines.work=works.id ";

pub(super) fn hit(row: &rusqlite::Row) -> rusqlite::Result<(i64, SearchHit)> {
    let path = PathBuf::from(row.get::<_, String>(3)?);
    let reading_path = super::capture::reading_path(&path).unwrap_or_else(|| path.clone());
    Ok((
        row.get::<_, i64>(0)?,
        SearchHit {
            title: row.get(1)?,
            author: row.get(2)?,
            path,
            reading_path,
            format: row.get(4)?,
            cover: row
                .get::<_, Option<String>>(5)?
                .map(PathBuf::from)
                .filter(|p| p.is_file()),
            root: row.get::<_, Option<String>>(6)?.map(PathBuf::from),
            notes: row.get::<_, i64>(7)? as usize,
            progress: row.get::<_, Option<f64>>(8)?.map(|p| p as f32),
            chapters: row.get::<_, i64>(9)? as usize,
            snippet: String::new(),
            passage: None,
        },
    ))
}

/// The books on one shelf, most recently opened first.
pub fn shelf(conn: &Connection, shelf: &Shelf, limit: usize) -> Result<Vec<SearchHit>> {
    let recent =
        "ORDER BY works.opened IS NULL,works.opened DESC,catalog.title COLLATE NOCASE,works.path";
    let (filter, order, root) = match shelf {
        Shelf::All => (format!("WHERE NOT {LOOSE} AND NOT {FOLDED}"), recent, None),
        Shelf::Set(..) => (String::new(), recent, None),
        Shelf::Unsorted => (format!("WHERE {LOOSE}"), recent, None),
        Shelf::Reading => (format!("WHERE {STARTED} AND NOT {FOLDED}"), recent, None),
        Shelf::WithNotes => (
            format!("WHERE marks.notes > 0 AND NOT {FOLDED}"),
            recent,
            None,
        ),
        Shelf::AddedLately => (
            format!("WHERE works.added > {} AND NOT {FOLDED}", now() - LATELY),
            "ORDER BY works.added DESC,catalog.title COLLATE NOCASE",
            None,
        ),
        Shelf::Unfiled => (
            "WHERE works.unfiled = 1".into(),
            "ORDER BY works.added DESC,catalog.title COLLATE NOCASE",
            None,
        ),
        Shelf::Folder(path) => (
            "WHERE EXISTS (SELECT 1 FROM members WHERE members.work=works.id AND members.root=?1)"
                .into(),
            recent,
            Some(path.to_string_lossy().into_owned()),
        ),
    };
    let mut statement = conn.prepare(&format!("{COLS} {filter} {order}"))?;
    let rows = match root {
        Some(root) => statement
            .query_map([root], hit)?
            .collect::<rusqlite::Result<Vec<_>>>()?,
        None => statement
            .query_map([], hit)?
            .collect::<rusqlite::Result<Vec<_>>>()?,
    };
    let mut hits: Vec<SearchHit> = rows.into_iter().map(|(_, hit)| hit).collect();
    if let Shelf::Set(_, paths) = shelf {
        let wanted: std::collections::HashSet<&PathBuf> = paths.iter().collect();
        hits.retain(|hit| wanted.contains(&hit.path));
    }
    hits.truncate(limit);
    Ok(hits)
}

/// The books opened most recently, newest first: what the home screen offers to keep reading.
pub fn recent(conn: &Connection, limit: usize) -> Result<Vec<SearchHit>> {
    let mut statement = conn.prepare(&format!(
        "{COLS} WHERE works.opened IS NOT NULL AND NOT {FOLDED} ORDER BY works.opened DESC LIMIT ?1"
    ))?;
    let rows = statement
        .query_map([limit as i64], hit)?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(rows.into_iter().map(|(_, hit)| hit).collect())
}

pub fn tally(conn: &Connection) -> Result<Tally> {
    let one = |sql: &str| -> Result<usize> {
        Ok(conn.query_row(sql, [], |r| r.get::<_, i64>(0))? as usize)
    };
    let mut folders = conn.prepare("SELECT roots.path,(SELECT count(*) FROM members WHERE members.root=roots.path) FROM roots WHERE roots.folder=1 ORDER BY roots.path COLLATE NOCASE")?;
    Ok(Tally {
        all: one(&format!(
            "SELECT count(*) FROM catalog JOIN works ON works.id=catalog.rowid WHERE NOT {LOOSE} AND NOT {FOLDED}"
        ))?,
        unsorted: one(&format!(
            "SELECT count(*) FROM catalog JOIN works ON works.id=catalog.rowid WHERE {LOOSE}"
        ))?,
        reading: one(&format!(
            "SELECT count(*) FROM marks JOIN works ON works.id=marks.work WHERE {STARTED} AND NOT {FOLDED}"
        ))?,
        with_notes: one(&format!(
            "SELECT count(*) FROM marks JOIN works ON works.id=marks.work WHERE notes > 0 AND NOT {FOLDED}"
        ))?,
        added: one(&format!(
            "SELECT count(*) FROM works WHERE added > {} AND NOT {FOLDED}",
            now() - LATELY
        ))?,
        unfiled: one(
            "SELECT count(*) FROM catalog JOIN works ON works.id=catalog.rowid WHERE works.unfiled = 1",
        )?,
        folders: folders
            .query_map([], |r| {
                Ok((
                    PathBuf::from(r.get::<_, String>(0)?),
                    r.get::<_, i64>(1)? as usize,
                ))
            })?
            .collect::<rusqlite::Result<_>>()?,
    })
}

pub fn opened(conn: &Connection, path: &Path) -> Result<()> {
    let record = super::capture::managed_record(path).unwrap_or_else(|| path.to_owned());
    conn.execute(
        "UPDATE works SET opened=?2 WHERE path=?1",
        params![record.to_string_lossy(), now()],
    )?;
    Ok(())
}

/// Stop showing a folder. Its books stay on disk untouched; only the index forgets them.
pub fn forget_folder(conn: &mut Connection, path: &Path) -> Result<()> {
    let root = path.to_string_lossy();
    let tx = conn.transaction()?;
    let works: Vec<(String, i64)> = tx
        .prepare("SELECT works.path,works.id FROM works JOIN members ON members.work=works.id WHERE members.root=?1")?
        .query_map([&root], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    tx.execute("DELETE FROM members WHERE root=?1", [&root])?;
    tx.execute("DELETE FROM roots WHERE path=?1", [&root])?;
    for (path, id) in works {
        let orphan: bool = tx.query_row(
            "SELECT NOT EXISTS(SELECT 1 FROM members WHERE work=?1)",
            [id],
            |r| r.get(0),
        )?;
        if orphan {
            remove_work(&tx, Path::new(&path))?;
        }
    }
    tx.commit()?;
    Ok(())
}

/// Where the notes on a work are kept, from its path alone (see `store::sidecar_path`).
pub fn notes_file(path: &Path) -> PathBuf {
    if path.is_dir() {
        return path.join(crate::notes::FOLDER_FILE);
    }
    let Some(file) = super::capture::reading_path(path) else {
        // A record whose book file is away (in storage, or not yet on this device) keeps its
        // notes where they are when the file is here: beside the record, named after it.
        if super::capture::has_attachment(path) {
            return path.with_extension(&crate::notes::SUFFIX[1..]);
        }
        let mut name = path.file_name().unwrap_or_default().to_owned();
        name.push(crate::notes::SUFFIX);
        return path.with_file_name(name);
    };
    if let Some(record) = super::capture::managed_record(&file) {
        return record.with_extension(&crate::notes::SUFFIX[1..]);
    }
    let mut name = file.file_name().unwrap_or_default().to_owned();
    name.push(crate::notes::SUFFIX);
    let near = file.with_file_name(name);
    if near.exists() || crate::notes::locator_path(&near).exists() {
        return near;
    }
    super::capture::vault_root()
        .ok()
        .and_then(|library| crate::store::calibre_notes(&file, &library))
        .unwrap_or(near)
}

/// Reads every work's notes file that has changed, so the list can show the note count and
/// the progress line, and the find bar can search the reader's own words.
pub fn refresh_marks(conn: &Connection) -> Result<()> {
    let works: Vec<(i64, String, i64, Option<String>)> = conn
        .prepare("SELECT works.id,works.path,coalesce(json_array_length(spines.starts),1),marks.stamp FROM works LEFT JOIN spines ON spines.work=works.id LEFT JOIN marks ON marks.work=works.id")?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?
        .collect::<rusqlite::Result<_>>()?;
    let tx = conn.unchecked_transaction()?;
    for (id, path, chapters, old) in works {
        let file = notes_file(Path::new(&path));
        // The page holds the words and the locator file beside it holds the place reached,
        // so a change to either is a change.
        let stamp = [file.clone(), crate::notes::locator_path(&file)]
            .iter()
            .filter_map(|file| {
                let meta = fs::metadata(file).ok()?;
                let modified = meta
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                    .map_or(0, |d| d.as_nanos());
                Some(format!("{}-{modified}", meta.len()))
            })
            .reduce(|a, b| format!("{a}+{b}"));
        if stamp == old {
            continue;
        }
        let doc = stamp
            .as_ref()
            .and_then(|_| crate::notes::load(&file).ok().flatten());
        match (stamp, doc) {
            (Some(stamp), Some(doc)) => {
                let through = (doc.position.chapter as f32 + doc.position.offset.clamp(0., 1.))
                    / chapters.max(1) as f32;
                let text: Vec<(&str, String, &str)> = doc
                    .notes
                    .iter()
                    .filter(|n| !n.body.trim().is_empty())
                    .map(|n| (n.chapter.as_str(), n.words(), n.body.as_str()))
                    .collect();
                tx.execute(
                    "INSERT OR REPLACE INTO marks(work,notes,progress,stamp,text) VALUES(?1,?2,?3,?4,?5)",
                    params![id, doc.notes.len() as i64, through.clamp(0., 1.) as f64, stamp, serde_json::to_string(&text)?],
                )?;
            }
            _ => {
                tx.execute("DELETE FROM marks WHERE work=?1", [id])?;
            }
        }
    }
    tx.commit()?;
    Ok(())
}

/// The latest notes written in a work, newest first, as (passage, note).
pub fn latest_notes(path: &Path, limit: usize) -> Vec<(String, String)> {
    crate::notes::load(&notes_file(path))
        .ok()
        .flatten()
        .map(|doc| {
            doc.notes
                .iter()
                .rev()
                .filter(|n| !n.body.trim().is_empty())
                .take(limit)
                .map(|n| {
                    (
                        n.words().split_whitespace().collect::<Vec<_>>().join(" "),
                        n.body.trim().to_owned(),
                    )
                })
                .collect()
        })
        .unwrap_or_default()
}

fn locate(body: &str, patterns: &[Regex]) -> Option<std::ops::Range<usize>> {
    patterns
        .iter()
        .find_map(|pattern| {
            pattern.find_iter(body).find(|m| {
                body[..m.start()]
                    .chars()
                    .next_back()
                    .is_none_or(|c| !c.is_alphanumeric())
            })
        })
        .map(|found| found.range())
}

fn excerpt(body: &str, spine: &str, found: std::ops::Range<usize>) -> Result<Option<Passage>> {
    let chapters: Vec<(usize, String)> = serde_json::from_str(spine)?;
    let Some(i) = chapters
        .partition_point(|(start, _)| *start <= found.start)
        .checked_sub(1)
    else {
        return Ok(None);
    };
    let chapter_start = chapters[i].0;
    let chapter_end = chapters
        .get(i + 1)
        .map_or(body.len(), |(n, _)| n.saturating_sub(2));
    if found.end > chapter_end {
        return Ok(None);
    }
    let before = &body[chapter_start..found.start];
    let after = &body[found.end..chapter_end];
    let mut left = before.char_indices().rev().nth(54).map_or(0, |(i, _)| i);
    if left > 0
        && let Some((i, c)) = before[left..]
            .char_indices()
            .find(|(_, c)| c.is_whitespace())
    {
        left += i + c.len_utf8();
    }
    let mut right = after
        .char_indices()
        .nth(105)
        .map_or(after.len(), |(i, _)| i);
    if right < after.len()
        && let Some((i, _)) = after[..right]
            .char_indices()
            .rev()
            .find(|(_, c)| c.is_whitespace())
    {
        right = i;
    }
    Ok(Some(Passage {
        chapter: chapters[i].1.clone(),
        quote: body[chapter_start + left..found.end + right]
            .trim()
            .to_owned(),
    }))
}

pub fn roots(conn: &Connection) -> Result<Vec<(PathBuf, bool)>> {
    let mut stmt = conn.prepare("SELECT path,folder FROM roots ORDER BY path COLLATE NOCASE")?;
    Ok(stmt
        .query_map([], |row| {
            Ok((PathBuf::from(row.get::<_, String>(0)?), row.get(1)?))
        })?
        .collect::<rusqlite::Result<_>>()?)
}

fn extension(path: &Path) -> String {
    path.extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
}

fn entries(path: &Path) -> Result<Vec<PathBuf>> {
    let mut paths = Vec::new();
    for entry in fs::read_dir(path).with_context(|| format!("Reading {}", path.display()))? {
        let entry = entry?;
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.starts_with('.')
            || matches!(name.as_ref(), "node_modules" | "target" | "__pycache__")
            || entry.file_type()?.is_symlink()
        {
            continue;
        }
        paths.push(entry.path());
    }
    paths.sort();
    Ok(paths)
}

/// Finds the works under a path. A folder gives up its EPUBs and PDFs and nothing else: a
/// folder of someone's work is full of Markdown that is not a book, so Markdown is only taken
/// when it is named itself (`named`), or is a record Leafdesk wrote for something added.
fn discover(path: &Path, named: bool, found: &mut BTreeSet<PathBuf>) -> Result<()> {
    if path.is_dir() {
        if named && (path.join("SUMMARY.md").is_file() || path.join("src/SUMMARY.md").is_file()) {
            found.insert(path.to_owned());
        } else {
            for entry in entries(path)? {
                discover(&entry, false, found)?;
            }
        }
    } else if path.is_file() && !crate::notes::is_notes_file(path) {
        let wanted = match extension(path).as_str() {
            "epub" | "pdf" => true,
            "md" | "markdown" | "mdown" => named || super::capture::is_record(path),
            _ => false,
        };
        if wanted {
            found.insert(super::capture::managed_record(path).unwrap_or_else(|| path.to_owned()));
        }
    }
    Ok(())
}

fn fingerprint(path: &Path, hasher: &mut DefaultHasher) -> Result<()> {
    if path.is_dir() {
        for entry in entries(path)? {
            if entry.is_dir()
                || matches!(extension(&entry).as_str(), "md" | "markdown" | "mdown")
                    && !crate::notes::is_notes_file(&entry)
            {
                fingerprint(&entry, hasher)?;
            }
        }
    } else {
        let meta = fs::metadata(path)?;
        path.hash(hasher);
        meta.len().hash(hasher);
        meta.modified()?
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
            .hash(hasher);
    }
    Ok(())
}

fn read_work(conn: &mut Connection, path: &Path, root: &str) -> Result<()> {
    let mut hash = DefaultHasher::new();
    fingerprint(path, &mut hash)?;
    let attachment = super::capture::reading_path(path);
    if let Some(p) = attachment.as_ref() {
        fingerprint(p, &mut hash)?;
    }
    // A book kept in storage is listed as what it is, not as its record.
    let stored = super::capture::stored_format(path);
    stored.hash(&mut hash);
    let stamp = format!("covers1-{}", hash.finish());
    let path_str = path.to_str().context("The book path is not UTF-8")?;
    let old = conn
        .query_row(
            "SELECT id,stamp FROM works JOIN spines ON spines.work=works.id WHERE path=?1",
            [path_str],
            |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)),
        )
        .optional()?;
    let unfiled = super::capture::is_unfiled(path);
    if let Some((id, last)) = old
        && last == stamp
    {
        conn.execute(
            "INSERT OR IGNORE INTO members(root,work) VALUES(?1,?2)",
            params![root, id],
        )?;
        // Indexed before hashes and title keys were kept: work them out once.
        let (no_sha, no_key): (bool, bool) = conn.query_row(
            "SELECT sha IS NULL,tkey IS NULL FROM works WHERE id=?1",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        if no_sha {
            conn.execute(
                "UPDATE works SET sha=?2 WHERE id=?1",
                params![id, file_hash(path)],
            )?;
        }
        if no_key {
            let title: String = conn
                .query_row("SELECT title FROM catalog WHERE rowid=?1", [id], |r| {
                    r.get(0)
                })
                .unwrap_or_default();
            conn.execute(
                "UPDATE works SET tkey=?2 WHERE id=?1",
                params![id, title_key(&title)],
            )?;
        }
        conn.execute(
            "UPDATE works SET unfiled=?2 WHERE id=?1 AND unfiled IS NOT ?2",
            params![id, unfiled],
        )?;
        return Ok(());
    }

    let file = attachment.as_deref().unwrap_or(path);
    let mut book = book::load_for_search(file)?;
    let cover = super::covers::indexed(path, file);
    if attachment.is_some()
        && let Ok(record) = book::load_for_search(path)
    {
        book.title = record.title;
        if !record.author.is_empty() {
            book.author = record.author;
        }
    }
    let mut text = String::new();
    let mut spine = Vec::with_capacity(book.chapters.len());
    for chapter in &book.chapters {
        if !spine.is_empty() {
            text.push_str("\n\n");
        }
        spine.push((text.len(), &chapter.id));
        text.push_str(&chapter.text);
    }
    let spine = serde_json::to_string(&spine)?;
    let sha = file_hash(path);
    let tx = conn.transaction()?;
    let id: i64=tx.query_row("INSERT INTO works(path,stamp,format,added,unfiled,sha,tkey) VALUES(?1,?2,?3,?4,?5,?6,?7) ON CONFLICT(path) DO UPDATE SET stamp=excluded.stamp,format=excluded.format,unfiled=excluded.unfiled,sha=excluded.sha,tkey=excluded.tkey RETURNING id",params![path_str,stamp,stored.unwrap_or(&book.format),now(),unfiled,sha,title_key(&book.title)], |r|r.get(0))?;
    tx.execute(
        "INSERT OR REPLACE INTO covers(work,path) VALUES(?1,?2)",
        params![id, cover.as_ref().and_then(|p| p.to_str())],
    )?;
    tx.execute(
        "INSERT OR REPLACE INTO spines(work,starts) VALUES(?1,?2)",
        params![id, spine],
    )?;
    tx.execute("DELETE FROM catalog WHERE rowid=?1", [id])?;
    tx.execute(
        "INSERT INTO catalog(rowid,title,author,body) VALUES(?1,?2,?3,?4)",
        params![id, book.title, book.author, text],
    )?;
    tx.execute(
        "INSERT OR IGNORE INTO members(root,work) VALUES(?1,?2)",
        params![root, id],
    )?;
    tx.commit()?;
    Ok(())
}

/// A title as a key for spotting the same book in two files: the main title (before a colon
/// or dash), folded, without a leading article, with any volume number kept. A match by key
/// also needs an author in common, so one-word titles count too.
pub fn title_key(title: &str) -> String {
    let title = regex::Regex::new(r"(?i)\s*\([^)]*\.(pdf|epub|docx?|djvu|mobi|azw3?)\)\s*$")
        .unwrap()
        .replace(title, "");
    let folded = crate::book::find::fold(&title);
    let volume = regex::Regex::new(r"\b(?:vol(?:ume)?|part|book|tome)\.?\s*([0-9]+|[ivx]+)\b")
        .unwrap()
        .captures(&folded)
        .map(|c| c[1].to_owned());
    let main = folded
        .split([':', '—', '–', ';', '('])
        .next()
        .unwrap_or_default()
        .split(" - ")
        .next()
        .unwrap_or_default();
    let mut words: Vec<&str> = main
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    if matches!(words.first(), Some(&("the" | "a" | "an"))) {
        words.remove(0);
    }
    let key = words.join(" ");
    match volume {
        Some(v) => format!("{key} #{v}"),
        None => key,
    }
}

/// Whether two lists of authors share a name: a word of three letters or more in both, so
/// "Acemoglu, Daron" and "Daron Acemoglu and James Robinson" agree. An unknown author agrees
/// with nothing.
pub fn same_author(a: &str, b: &str) -> bool {
    const NOT_NAMES: [&str; 8] = [
        "and",
        "the",
        "eds",
        "editor",
        "editors",
        "unknown",
        "translator",
        "trans",
    ];
    let names = |s: &str| -> std::collections::HashSet<String> {
        crate::book::find::fold(s)
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| w.chars().count() >= 3 && !NOT_NAMES.contains(w))
            .map(str::to_owned)
            .collect()
    };
    !names(a).is_disjoint(&names(b))
}

/// Whether two records of the very same file are the same work. The same bytes are not enough:
/// the wrong file can be attached to a book, and chapters of one volume can share its file.
/// Their titles must agree: the same main title, or one the start of the other, or one of them
/// only a file's name that has the other's main title, or at least half its words.
fn same_work(a: &Double, b: &Double) -> bool {
    fn words(text: &str) -> Vec<String> {
        crate::book::find::fold(text)
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .map(str::to_owned)
            .collect()
    }
    let (one, two) = (words(&a.key), words(&b.key));
    if one.is_empty() || two.is_empty() {
        return false;
    }
    if one == two {
        return true;
    }
    if a.loose == b.loose {
        return !a.loose
            && same_author(&a.author, &b.author)
            && !a.key.contains('#')
            && !b.key.contains('#')
            && (one.starts_with(&two) || two.starts_with(&one));
    }
    let (name, title) = if a.loose { (a, b) } else { (b, a) };
    let name = words(&name.title);
    let main = words(&title.key);
    if main.len() > 1 && main.iter().all(|w| name.contains(w)) {
        return true;
    }
    let title: Vec<String> = words(&title.title)
        .into_iter()
        .filter(|w| w.chars().count() > 2 && !matches!(w.as_str(), "the" | "and" | "for"))
        .collect();
    let shared = title.iter().filter(|w| name.contains(w)).count();
    shared > 0 && shared * 2 >= title.len()
}

/// A library record whose file another record also holds.
struct Double {
    id: i64,
    path: String,
    sha: String,
    key: String,
    title: String,
    author: String,
    /// Named after its file, with no author: see LOOSE.
    loose: bool,
    notes: bool,
    was: Option<String>,
}

/// Library records of the very same file and the same work, as Zotero makes when an item is
/// saved twice or sits in two libraries: one stands for the rest, which get it as their
/// `twin`. A record with proper details comes before one named after its file, then one with
/// notes, then the one read most lately. Only the catalog changes, never the records.
fn find_doubles(conn: &Connection) -> Result<()> {
    let doubles = conn
        .prepare(&format!(
            "SELECT works.id,works.path,works.sha,coalesce(works.tkey,''),catalog.title,catalog.author,{LOOSE},coalesce(marks.notes,0)>0,works.twin
             FROM works JOIN catalog ON catalog.rowid=works.id LEFT JOIN marks ON marks.work=works.id
             WHERE works.path LIKE {RECORDS} AND (works.twin IS NOT NULL OR (coalesce(works.sha,'')<>''
               AND EXISTS (SELECT 1 FROM works o WHERE o.sha=works.sha AND o.id<>works.id AND o.path LIKE {RECORDS})))
             ORDER BY works.sha,{LOOSE},coalesce(marks.notes,0)>0 DESC,marks.progress IS NULL,coalesce(works.opened,0) DESC,works.path"
        ))?
        .query_map([], |r| {
            Ok(Double {
                id: r.get(0)?,
                path: r.get(1)?,
                sha: r.get::<_, Option<String>>(2)?.unwrap_or_default(),
                key: r.get(3)?,
                title: r.get(4)?,
                author: r.get(5)?,
                loose: r.get(6)?,
                notes: r.get(7)?,
                was: r.get(8)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut leads: Vec<&Double> = Vec::new();
    for record in &doubles {
        let lead = leads
            .iter()
            .find(|l| {
                !record.notes
                    && !record.sha.is_empty()
                    && l.sha == record.sha
                    && same_work(l, record)
            })
            .map(|l| l.path.clone());
        if lead.is_none() {
            leads.push(record);
        }
        if lead != record.was {
            conn.execute(
                "UPDATE works SET twin=?2 WHERE id=?1",
                params![record.id, lead],
            )?;
        }
    }
    Ok(())
}

/// For each book found through `root` outside the library, the library record it is likely a
/// copy of: the same title key and an author in common. Remembered as `twin`, so the copy folds
/// onto the record and shows among its files.
fn find_twins(conn: &Connection, root: &str) -> Result<()> {
    let mut library: std::collections::HashMap<String, Vec<(String, String)>> = Default::default();
    let mut rows = conn.prepare(
        &format!("SELECT works.path,works.tkey,catalog.author FROM works JOIN catalog ON catalog.rowid=works.id
         WHERE works.path LIKE {RECORDS} AND coalesce(works.tkey,'')<>'' AND works.twin IS NULL"),
    )?;
    for row in rows.query_map([], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
        ))
    })? {
        let (path, key, author) = row?;
        library.entry(key).or_default().push((path, author));
    }
    let mut copies = conn.prepare(&format!(
        "SELECT works.id,coalesce(works.tkey,''),catalog.author,works.twin FROM works
         JOIN members ON members.work=works.id JOIN catalog ON catalog.rowid=works.id
         WHERE members.root=?1 AND works.path NOT LIKE {RECORDS}"
    ))?;
    let found = copies
        .query_map([root], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, Option<String>>(3)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    for (id, key, author, was) in found {
        let by_author = |records: &Vec<(String, String)>| {
            records
                .iter()
                .find(|(_, a)| same_author(a, &author))
                .map(|(path, _)| path.clone())
        };
        // The same main title; or, failing that, one title that starts with the whole of the
        // other, for a title whose subtitle lost its colon ("Sex, Ecology, Spirituality The
        // Spirit of Evolution"). Two words at least, and an author in common either way.
        let twin = library.get(&key).and_then(by_author).or_else(|| {
            if key.split(' ').count() < 2 {
                return None;
            }
            library
                .iter()
                .filter(|(other, _)| {
                    other.split(' ').count() >= 2
                        && (other.starts_with(&format!("{key} "))
                            || key.starts_with(&format!("{other} ")))
                })
                .find_map(|(_, records)| by_author(records))
        });
        if twin != was {
            conn.execute("UPDATE works SET twin=?2 WHERE id=?1", params![id, twin])?;
        }
    }
    Ok(())
}

/// Another file of a library book, found elsewhere on disk: the very same bytes, or likely the
/// same book by its title and author.
#[derive(Debug, Clone, PartialEq)]
pub struct OtherFile {
    pub path: PathBuf,
    pub format: String,
    /// The very same bytes as the library's file.
    pub same: bool,
    pub notes: usize,
}

/// The library book a file elsewhere on disk is likely a copy of, as the catalog last found it.
/// Read only, so a reader opening a file never waits on or changes the catalog.
pub fn twin_of(path: &Path) -> Option<PathBuf> {
    let db = crate::data_dir().join("catalog.sqlite3");
    let conn = Connection::open_with_flags(db, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).ok()?;
    twin_in(&conn, path)
}

fn twin_in(conn: &Connection, path: &Path) -> Option<PathBuf> {
    let twin: String = conn
        .query_row(
            &format!("SELECT twin FROM works WHERE path=?1 AND twin IS NOT NULL
             AND NOT (path LIKE {RECORDS} AND EXISTS (SELECT 1 FROM marks WHERE marks.work=works.id AND marks.notes > 0))"),
            [path.to_string_lossy()],
            |r| r.get(0),
        )
        .ok()?;
    let twin = PathBuf::from(twin);
    twin.is_file().then_some(twin)
}

/// A library record's other files: copies elsewhere on disk that fold onto it.
pub fn other_files(conn: &Connection, record: &Path) -> Result<Vec<OtherFile>> {
    let mut rows = conn.prepare(
        &format!("SELECT w.path,w.format,(coalesce(r.sha,'')<>'' AND w.sha=r.sha),coalesce(marks.notes,0)
         FROM works r JOIN works w ON w.id<>r.id
           AND ((w.path NOT LIKE {RECORDS} AND coalesce(r.sha,'')<>'' AND w.sha=r.sha) OR w.twin=r.path)
         LEFT JOIN marks ON marks.work=w.id
         WHERE r.path=?1 ORDER BY w.path"),
    )?;
    let found = rows
        .query_map([record.to_string_lossy()], |r| {
            Ok(OtherFile {
                path: PathBuf::from(r.get::<_, String>(0)?),
                format: r.get(1)?,
                same: r.get(2)?,
                notes: r.get::<_, i64>(3)? as usize,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    // The record's own file in the library's files/, opened by itself once, is not another.
    Ok(found
        .into_iter()
        .filter(|f| super::capture::managed_record(&f.path).as_deref() != Some(record))
        .collect())
}

/// For something just added, a book already in the library that it is likely a copy of: the
/// same title key and an author in common (or no author known on the new one).
pub fn likely_copy(
    conn: &Connection,
    record: &Path,
    title: &str,
    author: &str,
) -> Result<Option<(PathBuf, String)>> {
    let key = title_key(title);
    if key.is_empty() {
        return Ok(None);
    }
    let mut rows = conn.prepare(
        &format!("SELECT works.path,catalog.title,catalog.author FROM works JOIN catalog ON catalog.rowid=works.id
         WHERE works.tkey=?1 AND works.path LIKE {RECORDS} AND works.path<>?2 AND works.twin IS NULL"),
    )?;
    let found = rows
        .query_map(params![key, record.to_string_lossy()], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(found
        .into_iter()
        // With no author to go by, only a long title is telling enough.
        .find(|(_, _, a)| {
            if author.trim().is_empty() {
                key.split(' ').count() >= 3
            } else {
                same_author(a, author)
            }
        })
        .map(|(p, t, _)| (PathBuf::from(p), t)))
}

/// The SHA-256 of a work's book file: for a library record, the one its front matter names;
/// for an EPUB or PDF anywhere else, its bytes. '' for anything else.
fn file_hash(path: &Path) -> String {
    if super::capture::is_folder(
        path.parent().and_then(Path::file_name),
        super::capture::SOURCES,
    ) && path.extension().is_some_and(|e| e == "md")
    {
        return super::capture::record_hashes(path)
            .into_iter()
            .next()
            .unwrap_or_default();
    }
    let book = path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("epub") || e.eq_ignore_ascii_case("pdf"));
    if !book || !path.is_file() {
        return String::new();
    }
    use sha2::{Digest, Sha256};
    let mut digest = Sha256::new();
    match fs::File::open(path).and_then(|mut f| std::io::copy(&mut f, &mut digest)) {
        Ok(_) => format!("{:x}", digest.finalize()),
        Err(_) => String::new(),
    }
}

fn remove_work(conn: &Connection, path: &Path) -> Result<()> {
    let path = path.to_string_lossy();
    if let Some(id) = conn
        .query_row("SELECT id FROM works WHERE path=?1", [&path], |r| {
            r.get::<_, i64>(0)
        })
        .optional()?
    {
        conn.execute("DELETE FROM catalog WHERE rowid=?1", [id])?;
        conn.execute("DELETE FROM spines WHERE work=?1", [id])?;
        conn.execute("DELETE FROM covers WHERE work=?1", [id])?;
        conn.execute("DELETE FROM marks WHERE work=?1", [id])?;
        conn.execute("DELETE FROM members WHERE work=?1", [id])?;
        conn.execute("DELETE FROM works WHERE id=?1", [id])?;
    }
    Ok(())
}

fn index(conn: &mut Connection, path: &Path) -> Result<Vec<String>> {
    index_as(conn, path, path.is_dir(), |_, _| {})
}

pub fn index_as(
    conn: &mut Connection,
    path: &Path,
    collection: bool,
    mut progress: impl FnMut(usize, usize),
) -> Result<Vec<String>> {
    // When a mounted library disappears, keep its last known collection intact.
    let path = match path.real_path() {
        Ok(p) => p,
        Err(e)
            if e.kind() == std::io::ErrorKind::NotFound
                && !collection
                && path.parent().is_some_and(Path::is_dir) =>
        {
            // A loose file removed from an accessible directory is no longer
            // searchable. A missing mounted collection keeps its cached index.
            let absolute = std::path::absolute(path)?;
            let tx = conn.transaction()?;
            let removed = tx.execute(
                "DELETE FROM roots WHERE path=?1 AND folder=0",
                [absolute.to_string_lossy()],
            )?;
            if removed > 0 {
                remove_work(&tx, &absolute)?;
                tx.commit()?;
                return Ok(Vec::new());
            }
            return Err(e).with_context(|| format!("Can't read {}", path.display()));
        }
        Err(e) => return Err(e).with_context(|| format!("Can't read {}", path.display())),
    };
    let root = path.to_str().context("The collection path is not UTF-8")?;
    let mut found = BTreeSet::new();
    if path.is_dir() && !collection {
        // Explicitly opened loose Markdown chapters are one working book.
        found.insert(path.clone());
    } else {
        discover(&path, true, &mut found)?;
    }
    if path.is_file() && found.is_empty() {
        return Err(anyhow!("Choose an EPUB, Markdown or PDF file."));
    }
    conn.execute(
        "INSERT INTO roots(path,folder) VALUES(?1,?2) ON CONFLICT(path) DO UPDATE SET folder=excluded.folder",
        params![root, collection],
    )?;
    let mut errors = Vec::new();
    let mut last_update = std::time::Instant::now();
    for (i, file) in found.iter().enumerate() {
        if let Err(e) = read_work(conn, file, root) {
            errors.push(format!("{}: {e:#}", file.display()));
            let tx = conn.transaction()?;
            remove_work(&tx, file)?;
            tx.commit()?;
        }
        if i + 1 < found.len() && (i == 0 || last_update.elapsed() >= Duration::from_millis(450)) {
            progress(i + 1, found.len());
            last_update = std::time::Instant::now();
        }
    }
    let mut old=conn.prepare("SELECT works.path,works.id FROM works JOIN members ON members.work=works.id WHERE members.root=?1")?;
    let old = old
        .query_map([root], |r| {
            Ok((PathBuf::from(r.get::<_, String>(0)?), r.get::<_, i64>(1)?))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let tx = conn.unchecked_transaction()?;
    for (p, id) in old {
        if !found.contains(&p) {
            tx.execute(
                "DELETE FROM members WHERE root=?1 AND work=?2",
                params![root, id],
            )?;
            let orphan: bool = tx.query_row(
                "SELECT NOT EXISTS(SELECT 1 FROM members WHERE work=?1)",
                [id],
                |r| r.get(0),
            )?;
            let missing = p.try_exists().is_ok_and(|exists| !exists);
            if missing {
                tx.execute(
                    "DELETE FROM roots WHERE path=?1 AND folder=0",
                    [p.to_string_lossy()],
                )?;
            }
            if orphan || missing {
                remove_work(&tx, &p)?;
            }
        }
    }
    tx.commit()?;
    find_doubles(conn)?;
    find_twins(conn, root)?;
    Ok(errors)
}

/// Drop a folder from the index, with every work found only through it. The folder need not
/// exist any more: this is how a library that has moved is let go.
pub fn forget_path(path: &Path) -> Result<bool> {
    let mut conn = connect()?;
    let root = path.to_string_lossy();
    let known: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM roots WHERE path=?1)",
        [&root],
        |r| r.get(0),
    )?;
    if known {
        forget_folder(&mut conn, path)?;
    }
    Ok(known)
}

pub fn index_path(path: &Path) -> Result<Vec<String>> {
    index(&mut connect()?, path)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_book_whose_file_is_away_keeps_its_notes_beside_its_record() {
        let tmp = tempfile::tempdir().unwrap();
        let sources = tmp.path().join("sources");
        fs::create_dir_all(&sources).unwrap();
        fs::create_dir_all(tmp.path().join("files")).unwrap();
        let record = sources.join("garden.md");
        fs::write(&record, "---\ntype: leafdesk-source\nid: g\ntitle: G\nsource: capture\nattachment: ../files/garden.epub\n---\n").unwrap();
        let beside = sources.join("garden.notes.md");
        assert_eq!(notes_file(&record), beside, "file away");
        fs::copy(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/garden.epub"),
            tmp.path().join("files/garden.epub"),
        )
        .unwrap();
        assert_eq!(notes_file(&record), beside, "file here");
    }
    /// A one-chapter EPUB, since a folder only gives up EPUBs and PDFs.
    fn epub(path: &Path, title: &str, body: &str) {
        epub_by(path, title, "", body)
    }
    fn epub_by(path: &Path, title: &str, author: &str, body: &str) {
        use std::io::Write;
        let creator = if author.is_empty() {
            String::new()
        } else {
            format!("<dc:creator>{author}</dc:creator>")
        };
        let mut zip = zip::ZipWriter::new(fs::File::create(path).unwrap());
        let plain = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        for (name, text) in [
            ("mimetype", "application/epub+zip".to_owned()),
            (
                "META-INF/container.xml",
                r#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#.to_owned(),
            ),
            (
                "content.opf",
                format!(r#"<?xml version="1.0"?><package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="id"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="id">urn:test:{title}</dc:identifier><dc:title>{title}</dc:title>{creator}<dc:language>en</dc:language></metadata><manifest><item id="ch" href="ch.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="ch"/></spine></package>"#),
            ),
            (
                "ch.xhtml",
                format!(r#"<?xml version="1.0"?><html xmlns="http://www.w3.org/1999/xhtml"><head><title>{title}</title></head><body><h1>{title}</h1><p>{body}</p></body></html>"#),
            ),
        ] {
            zip.start_file(name, plain).unwrap();
            zip.write_all(text.as_bytes()).unwrap();
        }
        zip.finish().unwrap();
    }
    #[test]
    fn a_folder_gives_up_its_epubs_and_pdfs_and_markdown_only_when_named() {
        let tmp = tempfile::tempdir().unwrap();
        let folder = tmp.path().real_path().unwrap();
        epub(
            &folder.join("gift.epub"),
            "The Gift",
            "A gift keeps moving.",
        );
        fs::write(folder.join("README.md"), "# Readme\n\nNot a book.").unwrap();
        fs::create_dir_all(folder.join("book/src")).unwrap();
        fs::write(folder.join("book/SUMMARY.md"), "- [One](one.md)").unwrap();
        fs::write(folder.join("book/one.md"), "# One\n\nA chapter.").unwrap();
        let mut db = Connection::open_in_memory().unwrap();
        setup(&db).unwrap();
        index(&mut db, &folder).unwrap();
        let titles = |db: &Connection| -> Vec<String> {
            shelf(db, &Shelf::All, 10)
                .unwrap()
                .into_iter()
                .map(|w| w.title)
                .collect()
        };
        assert_eq!(titles(&db), ["The Gift"]);
        // Naming the page, or the folder that is a book, adds it; reading the folder again
        // does not take it away.
        index(&mut db, &folder.join("README.md")).unwrap();
        index(&mut db, &folder.join("book")).unwrap();
        index(&mut db, &folder).unwrap();
        assert_eq!(titles(&db).len(), 3);
    }
    #[test]
    fn managed_vault_registers_one_searchable_document_even_when_both_folders_indexed() {
        let tmp = tempfile::tempdir().unwrap();
        let vault = tmp.path().join("vault");
        let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/garden.epub");
        let saved = crate::library::capture::capture_file(&vault, &file).unwrap();
        let mut db = Connection::open_in_memory().unwrap();
        setup(&db).unwrap();
        assert!(index(&mut db, &vault).unwrap().is_empty());
        assert_eq!(results(&db, "", None, None).unwrap().len(), 1);
        let hits = results(&db, "garden", None, None).unwrap();
        assert_eq!(hits[0].path, saved.record.real_path().unwrap());
        assert_eq!(hits[0].format, "EPUB");
        assert!(hits[0].passage.is_some());
    }

    #[test]
    fn a_folder_copy_of_a_library_book_is_listed_once_as_the_library_book() {
        let tmp = tempfile::tempdir().unwrap();
        let vault = tmp.path().join("vault");
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/garden.epub");
        // An imported record: named by its own id, the file's hash in its front matter, the
        // file itself away in storage.
        let sha = file_hash(&fixture);
        let sources = vault.join("sources");
        fs::create_dir_all(&sources).unwrap();
        fs::create_dir_all(vault.join("files")).unwrap();
        let record = sources.join("garden-z1.md");
        fs::write(
            &record,
            format!("---\ntype: leafdesk-source\nid: z1\ntitle: The Garden\nsource: zotero\nattachment: ../files/garden-z1.epub\nattachment_sha256: {sha}\n---\n\n# The Garden\n"),
        )
        .unwrap();
        // A folder of books read in place: one the same bytes, one another book.
        let books = tmp.path().join("books");
        fs::create_dir_all(books.join("garden/raw")).unwrap();
        fs::copy(&fixture, books.join("garden/raw/garden.epub")).unwrap();
        epub(
            &books.join("other.epub"),
            "Another Book",
            "Words of another book.",
        );
        let mut db = Connection::open_in_memory().unwrap();
        setup(&db).unwrap();
        index(&mut db, &vault).unwrap();
        index(&mut db, &books).unwrap();
        let all = results(&db, "", None, None).unwrap();
        let titles: Vec<_> = all.iter().map(|h| h.title.as_str()).collect();
        assert_eq!(all.len(), 2, "{titles:?}");
        assert!(titles.contains(&"The Garden") && titles.contains(&"Another Book"));
        let garden: Vec<_> = all.iter().filter(|h| h.title == "The Garden").collect();
        assert_eq!(garden[0].path, record.real_path().unwrap());
        assert_eq!(shelf(&db, &Shelf::All, 10).unwrap().len(), 2);
        assert_eq!(tally(&db).unwrap().all, 2);
        // The folder's own shelf still shows everything in it.
        let folder = books.real_path().unwrap();
        assert_eq!(
            shelf(&db, &Shelf::Folder(folder.clone()), 10)
                .unwrap()
                .len(),
            2
        );
        // A catalog made before hashes were kept learns them on the next pass.
        db.execute("UPDATE works SET sha=NULL", []).unwrap();
        assert_eq!(results(&db, "", None, None).unwrap().len(), 3);
        index(&mut db, &vault).unwrap();
        index(&mut db, &books).unwrap();
        assert_eq!(results(&db, "", None, None).unwrap().len(), 2);
    }

    #[test]
    fn library_records_of_the_same_file_and_work_are_listed_once() {
        let tmp = tempfile::tempdir().unwrap();
        let vault = tmp.path().join("vault");
        let sources = vault.join("sources");
        fs::create_dir_all(&sources).unwrap();
        fs::create_dir_all(vault.join("files")).unwrap();
        let record = |id: &str, title: &str, author: &str, sha: &str| {
            let path = sources.join(format!("{id}.md"));
            let authors = if author.is_empty() {
                String::new()
            } else {
                format!("authors:\n- {author}\n")
            };
            fs::write(
                &path,
                format!("---\ntype: leafdesk-source\nid: {id}\ntitle: '{title}'\nsource: zotero\n{authors}attachment: ../files/{id}.pdf\nattachment_sha256: {}\n---\n", sha.repeat(64)),
            )
            .unwrap();
            path.real_path().unwrap()
        };
        // Saved twice, and once more as a bare file.
        let first = record("plain-a", "A Darkling Plain", "Philip Reeve", "a");
        let second = record("plain-b", "A Darkling Plain", "Philip Reeve", "a");
        let bare = record("plain-c", "[Reeve_Philip]_A_Darkling_Plain.epub", "", "a");
        // A file's name with the main title of a book whose subtitle is long.
        record(
            "coders",
            "Coders at Work: Reflections on the Craft of Programming",
            "Peter Seibel",
            "c",
        );
        record(
            "coders-b",
            "[Peter_Seibel]_Coders_At_Work(BookZZ.org).pdf",
            "",
            "c",
        );
        // Two different books that someone gave the same file: both stay.
        record(
            "memory",
            "Cultural Memory and Early Civilization",
            "Jan Assmann",
            "b",
        );
        record(
            "transmission",
            "Cultural Transmission and Evolution",
            "Marcus Feldman",
            "b",
        );
        let mut db = Connection::open_in_memory().unwrap();
        setup(&db).unwrap();
        index(&mut db, &vault).unwrap();
        let shown = |db: &Connection| -> Vec<PathBuf> {
            results(db, "darkling", None, None)
                .unwrap()
                .into_iter()
                .map(|h| h.path)
                .collect()
        };
        assert_eq!(shown(&db), [first.clone()]);
        assert_eq!(results(&db, "cultural", None, None).unwrap().len(), 2);
        assert_eq!(results(&db, "coders", None, None).unwrap().len(), 1);
        assert_eq!(tally(&db).unwrap().all, 4);
        assert_eq!(
            super::super::titles::find(&db, "darkling plain", 10)
                .unwrap()
                .1,
            1
        );
        // The others are listed with it, and know which record stands for them.
        let others: Vec<_> = other_files(&db, &first)
            .unwrap()
            .into_iter()
            .map(|o| (o.path, o.same))
            .collect();
        assert_eq!(others, [(second.clone(), true), (bare.clone(), true)]);
        assert_eq!(twin_in(&db, &second), Some(first.clone()));

        // Notes on one that was left out: it shows at once, and stands for the rest after the
        // next pass.
        let id: i64 = db
            .query_row(
                "SELECT id FROM works WHERE path=?1",
                [second.to_string_lossy()],
                |r| r.get(0),
            )
            .unwrap();
        db.execute(
            "INSERT INTO marks(work,notes,progress,stamp,text) VALUES(?1,3,0.2,'','[]')",
            [id],
        )
        .unwrap();
        assert!(shown(&db).contains(&second));
        assert_eq!(twin_in(&db, &second), None);
        find_doubles(&db).unwrap();
        assert_eq!(shown(&db), [second.clone()]);
        // The one that stood for them goes away: another takes its place.
        fs::remove_file(&second).unwrap();
        index(&mut db, &vault).unwrap();
        assert_eq!(shown(&db), [first]);
    }

    #[test]
    fn a_likely_copy_folds_onto_the_library_book_and_is_listed_among_its_files() {
        let tmp = tempfile::tempdir().unwrap();
        let vault = tmp.path().join("vault");
        let sources = vault.join("sources");
        fs::create_dir_all(&sources).unwrap();
        fs::create_dir_all(vault.join("files")).unwrap();
        // The library's book: its file away in storage, so its hash is all we have.
        let record = sources.join("the-narrow-corridor-a1.md");
        fs::write(
            &record,
            format!("---\ntype: leafdesk-source\nid: a1\ntitle: The Narrow Corridor\nsource: apple-books\nauthors:\n- Daron Acemoglu\nattachment: ../files/the-narrow-corridor-a1.epub\nattachment_sha256: {}\n---\n\n# The Narrow Corridor\n", "a".repeat(64)),
        )
        .unwrap();
        let books = tmp.path().join("books");
        fs::create_dir_all(&books).unwrap();
        // Another download of the same book, and another book of the same name.
        epub_by(
            &books.join("acemoglu-narrow-corridor.epub"),
            "The Narrow Corridor: States, Societies, and the Fate of Liberty",
            "Acemoglu, Daron; Robinson, James A.",
            "Liberty is hardly the natural order of things.",
        );
        epub_by(
            &books.join("namesake.epub"),
            "The Narrow Corridor",
            "Ann Novelist",
            "A novel.",
        );
        // A title whose subtitle lost its colon still finds the book.
        let wilber = sources.join("sex-ecology-spirituality-w1.md");
        fs::write(
            &wilber,
            format!("---\ntype: leafdesk-source\nid: w1\ntitle: Sex, Ecology, Spirituality The Spirit of Evolution, Second Edition.\nsource: zotero\nauthors:\n- Ken Wilber\nattachment: ../files/sex-ecology-spirituality-w1.epub\nattachment_sha256: {}\n---\n", "b".repeat(64)),
        )
        .unwrap();
        epub_by(
            &books.join("wilber-ses.epub"),
            "Sex, Ecology, Spirituality",
            "Ken Wilber",
            "Kosmos.",
        );
        let mut db = Connection::open_in_memory().unwrap();
        setup(&db).unwrap();
        index(&mut db, &vault).unwrap();
        index(&mut db, &books).unwrap();
        let record = record.real_path().unwrap();
        let all = results(&db, "", None, None).unwrap();
        let paths: Vec<_> = all.iter().map(|h| h.path.clone()).collect();
        assert_eq!(all.len(), 3, "{paths:?}");
        assert_eq!(
            other_files(&db, &wilber.real_path().unwrap())
                .unwrap()
                .len(),
            1
        );
        assert!(paths.contains(&record));
        assert!(paths.iter().any(|p| p.ends_with("namesake.epub")));
        // The copy knows its book, so it can share the book's notes; the namesake does not.
        let copy = books
            .join("acemoglu-narrow-corridor.epub")
            .real_path()
            .unwrap();
        assert_eq!(twin_in(&db, &copy), Some(record.clone()));
        let namesake = books.join("namesake.epub").real_path().unwrap();
        assert_eq!(twin_in(&db, &namesake), None);
        // The box on Home finds it once too.
        let (found, total) = super::super::titles::find(&db, "narrow corridor", 10).unwrap();
        assert_eq!(total, 2);
        assert!(found.iter().any(|h| h.path == record));
        // The library book lists the other file, as another copy rather than the same bytes.
        let others = other_files(&db, &record).unwrap();
        assert_eq!(others.len(), 1, "{others:?}");
        assert!(others[0].path.ends_with("acemoglu-narrow-corridor.epub"));
        assert!(!others[0].same);
        // Something just added that looks like it.
        let added = sources.join("narrow-corridor-new.md");
        let likely = likely_copy(&db, &added, "The narrow corridor", "Daron Acemoglu").unwrap();
        assert_eq!(likely.map(|(p, _)| p), Some(record.clone()));
        assert_eq!(
            likely_copy(&db, &added, "The narrow corridor", "Someone Else").unwrap(),
            None
        );
        assert_eq!(
            likely_copy(&db, &record, "The narrow corridor", "Daron Acemoglu").unwrap(),
            None
        );
    }

    #[test]
    fn title_keys_keep_the_main_title_and_the_volume() {
        assert_eq!(
            title_key("The Narrow Corridor: States, Societies"),
            "narrow corridor"
        );
        assert_eq!(
            title_key("Superintelligence: Paths, Dangers, Strategies"),
            "superintelligence"
        );
        assert_eq!(
            title_key("A pattern language (Alexander et al. - 1977 - A pattern language.pdf)"),
            "pattern language"
        );
        assert_ne!(
            title_key("The Kibbutz Movement, Volume 1: Origins"),
            title_key("The Kibbutz Movement, Volume 2: Crisis")
        );
        assert!(same_author(
            "Acemoglu, Daron",
            "Daron Acemoglu, James A. Robinson"
        ));
        assert!(!same_author("Unknown", "Unknown"));
    }

    #[test]
    fn unfiled_shelf_holds_new_arrivals_until_they_are_marked_filed() {
        let tmp = tempfile::tempdir().unwrap();
        let vault = tmp.path().join("vault");
        let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/garden.epub");
        let saved = crate::library::capture::capture_file(&vault, &file).unwrap();
        crate::library::capture::capture_as(
            &vault,
            "zotero-0000000000000000000002",
            "An imported paper",
            "zotero",
            None,
            Default::default(),
        )
        .unwrap();
        let mut db = Connection::open_in_memory().unwrap();
        setup(&db).unwrap();
        index(&mut db, &vault).unwrap();
        assert_eq!(tally(&db).unwrap().unfiled, 1);
        let waiting = shelf(&db, &Shelf::Unfiled, 10).unwrap();
        assert_eq!(waiting.len(), 1);
        assert_eq!(waiting[0].path, saved.record.real_path().unwrap());
        crate::library::capture::mark_filed(&saved.record).unwrap();
        index(&mut db, &vault).unwrap();
        assert_eq!(tally(&db).unwrap().unfiled, 0);
        assert!(shelf(&db, &Shelf::Unfiled, 10).unwrap().is_empty());
    }

    #[test]
    fn deleted_loose_files_and_changed_unreadable_files_leave_no_stale_hits() {
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().real_path().unwrap().join("a.md");
        let mut db = Connection::open_in_memory().unwrap();
        setup(&db).unwrap();
        fs::write(&file, "# Cats").unwrap();
        index(&mut db, &file).unwrap();
        fs::write(&file, [0xff, 0xff]).unwrap();
        assert_eq!(index(&mut db, &file).unwrap().len(), 1);
        assert!(results(&db, "cats", None, None).unwrap().is_empty());
        fs::write(&file, "# Birds").unwrap();
        index(&mut db, &file).unwrap();
        assert_eq!(results(&db, "birds", None, None).unwrap().len(), 1);
        fs::remove_file(&file).unwrap();
        index(&mut db, &file).unwrap();
        assert!(results(&db, "", None, None).unwrap().is_empty());
        assert!(roots(&db).unwrap().is_empty());
    }

    #[test]
    fn shelves_counts_notes_and_progress_come_from_the_files_beside_the_books() {
        let tmp = tempfile::tempdir().unwrap();
        let folder = tmp.path().real_path().unwrap().join("papers");
        fs::create_dir(&folder).unwrap();
        epub(
            &folder.join("commons.epub"),
            "The Commons",
            "A pasture open to all.",
        );
        epub(
            &folder.join("gift.epub"),
            "The Gift",
            "A gift keeps moving.",
        );
        let mut db = Connection::open_in_memory().unwrap();
        setup(&db).unwrap();
        index(&mut db, &folder).unwrap();
        // The notes file is found from the path alone and is never listed as a book.
        let book = book::load(&folder.join("commons.epub")).unwrap();
        let note = crate::store::Note::new(
            book.chapters[0].id.clone(),
            "A pasture open to all".into(),
            String::new(),
            ".".into(),
            13,
            34,
            "Ostrom answers this sentence.".into(),
        );
        let doc = crate::notes::Doc::new(
            vec![note],
            crate::store::Position {
                chapter: 0,
                offset: 0.5,
            },
        );
        let file = notes_file(&folder.join("commons.epub"));
        assert_eq!(file, folder.join("commons.epub.notes.md"));
        crate::notes::save(&doc, &crate::notes::Meta::of(&book), &file).unwrap();
        index(&mut db, &folder).unwrap();
        refresh_marks(&db).unwrap();
        let counts = tally(&db).unwrap();
        assert_eq!(
            (counts.all, counts.reading, counts.with_notes, counts.added),
            (2, 1, 1, 2)
        );
        assert_eq!(counts.folders, vec![(folder.clone(), 2)]);
        let all = shelf(&db, &Shelf::All, 10).unwrap();
        assert_eq!(all.len(), 2);
        let noted = shelf(&db, &Shelf::WithNotes, 10).unwrap();
        assert_eq!(noted.len(), 1);
        assert_eq!(noted[0].title, "The Commons");
        assert_eq!(noted[0].notes, 1);
        assert_eq!(noted[0].progress, Some(0.5));
        assert_eq!(noted[0].root.as_deref(), Some(folder.as_path()));
        assert_eq!(shelf(&db, &Shelf::Reading, 10).unwrap().len(), 1);
        assert_eq!(
            shelf(&db, &Shelf::Folder(folder.clone()), 10)
                .unwrap()
                .len(),
            2
        );
        // An opened book comes first.
        opened(&db, &folder.join("gift.epub")).unwrap();
        assert_eq!(shelf(&db, &Shelf::All, 10).unwrap()[0].title, "The Gift");
        // And is the one book the home screen offers to carry on with.
        let again = recent(&db, 5).unwrap();
        assert_eq!(again.len(), 1);
        assert_eq!(again[0].title, "The Gift");
        // Finding by title and author never looks inside a book.
        let (found, total) = super::super::titles::find(&db, "gift", 10).unwrap();
        assert_eq!((found[0].title.as_str(), total), ("The Gift", 1));
        assert!(found[0].passage.is_none());
        assert_eq!(super::super::titles::find(&db, "pasture", 10).unwrap().1, 0);
        assert_eq!(latest_notes(&folder.join("commons.epub"), 3).len(), 1);
        // Deleting the notes page and its locator file clears the marks; forgetting the
        // folder leaves the files.
        fs::remove_file(&file).unwrap();
        let _ = fs::remove_file(crate::notes::locator_path(&file));
        refresh_marks(&db).unwrap();
        assert_eq!(tally(&db).unwrap().with_notes, 0);
        forget_folder(&mut db, &folder).unwrap();
        assert_eq!(tally(&db).unwrap(), Tally::default());
        assert!(folder.join("gift.epub").is_file());
    }
    #[test]
    fn files_known_only_by_a_file_name_are_kept_out_of_all_books() {
        let db = Connection::open_in_memory().unwrap();
        setup(&db).unwrap();
        for (id, path, title, author) in [
            (
                1,
                "/lib/sources/2008ar-pdf-7be6.md",
                "2008ar.pdf",
                "Unknown",
            ),
            (
                2,
                "/lib/sources/ostrom-1990.md",
                "Governing the Commons",
                "Elinor Ostrom",
            ),
            // A title that ends like a file name but has an author is a real work.
            (
                3,
                "/lib/sources/notes.md",
                "Notes on index.html",
                "Tim Berners-Lee",
            ),
            // A file in a folder of the reader's own is theirs to name.
            (4, "/papers/draft.pdf", "draft.pdf", ""),
        ] {
            let path = path.replace('/', std::path::MAIN_SEPARATOR_STR);
            db.execute(
                "INSERT INTO works(id,path,stamp,format) VALUES(?1,?2,'','PDF')",
                params![id, path],
            )
            .unwrap();
            db.execute(
                "INSERT INTO catalog(rowid,title,author,body) VALUES(?1,?2,?3,'')",
                params![id, title, author],
            )
            .unwrap();
        }
        let titles = |shelf_: Shelf| -> Vec<String> {
            let mut t: Vec<String> = shelf(&db, &shelf_, 10)
                .unwrap()
                .into_iter()
                .map(|h| h.title)
                .collect();
            t.sort();
            t
        };
        assert_eq!(titles(Shelf::Unsorted), ["2008ar.pdf"]);
        assert_eq!(
            titles(Shelf::All),
            ["Governing the Commons", "Notes on index.html", "draft.pdf"]
        );
        let counts = tally(&db).unwrap();
        assert_eq!((counts.all, counts.unsorted), (3, 1));
    }

    #[test]
    fn search_private_folder_cleanup_and_overlapping_collections() {
        let tmp = tempfile::tempdir().unwrap();
        let sub = tmp.path().join("papers");
        fs::create_dir(&sub).unwrap();
        let paper = sub.join("my-paper.epub");
        epub(&paper, "A paper", "Café phenomenology lives here.");
        let mut db = Connection::open_in_memory().unwrap();
        setup(&db).unwrap();
        index(&mut db, tmp.path()).unwrap();
        index(&mut db, &sub).unwrap();
        let query = |db: &Connection, s: &str| results(db, s, None, None).unwrap();
        let localized = query(&db, "cafe");
        assert_eq!(localized.len(), 1);
        let passage = localized[0].passage.as_ref().unwrap();
        assert_eq!(passage.chapter, "ch.xhtml");
        assert!(passage.quote.contains("Café"));
        assert!(
            book::load(&paper).unwrap().chapters[0]
                .text
                .contains(&passage.quote)
        );
        assert_eq!(query(&db, "cafe pheno").len(), 1);
        assert!(query(&db, "-").is_empty());
        epub(&paper, "Revision", "Ground squirrels.");
        index(&mut db, &sub).unwrap();
        assert!(query(&db, "pheno").is_empty());
        assert_eq!(query(&db, "ground").len(), 1);
        fs::remove_file(paper).unwrap();
        index(&mut db, tmp.path()).unwrap();
        assert!(query(&db, "ground").is_empty());
        index(&mut db, &sub).unwrap();
        assert!(query(&db, "ground").is_empty());
    }
}
