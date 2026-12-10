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
}

pub(super) fn connect() -> Result<Connection> {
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
        CREATE VIRTUAL TABLE IF NOT EXISTS catalog USING fts5(title,author,body,tokenize='unicode61 remove_diacritics 2');")?;
    Ok(())
}

pub fn search(query: &str) -> Result<Vec<SearchHit>> {
    results(&connect()?, query, None, None)
}

pub(super) fn results(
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
    let cols = "SELECT works.id,catalog.title,catalog.author,works.path,works.format,covers.path FROM catalog JOIN works ON works.id=catalog.rowid LEFT JOIN covers ON covers.work=works.id ";
    let collection = " AND (?2 IS NULL OR EXISTS (SELECT 1 FROM members WHERE members.work=works.id AND members.root=?2)) ";
    let sql = if words.is_empty() {
        format!(
            "{cols} WHERE ?1='' {collection} ORDER BY catalog.title COLLATE NOCASE,works.path LIMIT ?3"
        )
    } else {
        format!(
            "{cols} WHERE catalog MATCH ?1 {collection} ORDER BY bm25(catalog,9,5,1),works.path LIMIT ?3"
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
            |row| {
                let path = PathBuf::from(row.get::<_, String>(3)?);
                let reading_path =
                    super::capture::reading_path(&path).unwrap_or_else(|| path.clone());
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
                        snippet: String::new(),
                        passage: None,
                    },
                ))
            },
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

pub(super) fn roots(conn: &Connection) -> Result<Vec<(PathBuf, bool)>> {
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

fn discover(path: &Path, found: &mut BTreeSet<PathBuf>) -> Result<()> {
    if path.is_dir() {
        if path.join("SUMMARY.md").is_file() || path.join("src/SUMMARY.md").is_file() {
            found.insert(path.to_owned());
        } else {
            for entry in entries(path)? {
                discover(&entry, found)?;
            }
        }
    } else if path.is_file()
        && !crate::notes::is_notes_file(path)
        && matches!(
            extension(path).as_str(),
            "md" | "markdown" | "mdown" | "epub" | "pdf"
        )
    {
        found.insert(super::capture::managed_record(path).unwrap_or_else(|| path.to_owned()));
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
    let stamp = format!("covers1-{}", hash.finish());
    let path_str = path.to_str().context("The book path is not UTF-8")?;
    let old = conn
        .query_row(
            "SELECT id,stamp FROM works JOIN spines ON spines.work=works.id WHERE path=?1",
            [path_str],
            |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)),
        )
        .optional()?;
    if let Some((id, last)) = old
        && last == stamp
    {
        conn.execute(
            "INSERT OR IGNORE INTO members(root,work) VALUES(?1,?2)",
            params![root, id],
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
    let tx = conn.transaction()?;
    let id: i64=tx.query_row("INSERT INTO works(path,stamp,format) VALUES(?1,?2,?3) ON CONFLICT(path) DO UPDATE SET stamp=excluded.stamp,format=excluded.format RETURNING id",params![path_str,stamp,book.format], |r|r.get(0))?;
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
        conn.execute("DELETE FROM members WHERE work=?1", [id])?;
        conn.execute("DELETE FROM works WHERE id=?1", [id])?;
    }
    Ok(())
}

fn index(conn: &mut Connection, path: &Path) -> Result<Vec<String>> {
    index_as(conn, path, path.is_dir(), |_, _| {})
}

pub(super) fn index_as(
    conn: &mut Connection,
    path: &Path,
    collection: bool,
    mut progress: impl FnMut(usize, usize),
) -> Result<Vec<String>> {
    // When a mounted library disappears, keep its last known collection intact.
    let path = match path.canonicalize() {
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
        discover(&path, &mut found)?;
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
    Ok(errors)
}

pub fn index_path(path: &Path) -> Result<Vec<String>> {
    index(&mut connect()?, path)
}

#[cfg(test)]
mod tests {
    use super::*;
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
        assert_eq!(hits[0].path, saved.record.canonicalize().unwrap());
        assert_eq!(hits[0].format, "EPUB");
        assert!(hits[0].passage.is_some());
    }

    #[test]
    fn deleted_loose_files_and_changed_unreadable_files_leave_no_stale_hits() {
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().canonicalize().unwrap().join("a.md");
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
    fn search_private_folder_cleanup_and_overlapping_collections() {
        let tmp = tempfile::tempdir().unwrap();
        let sub = tmp.path().join("papers");
        fs::create_dir(&sub).unwrap();
        let paper = sub.join("my-paper.md");
        fs::write(&paper, "# A paper\n\nCafé phenomenology lives here.").unwrap();
        let mut db = Connection::open_in_memory().unwrap();
        setup(&db).unwrap();
        index(&mut db, tmp.path()).unwrap();
        index(&mut db, &sub).unwrap();
        let query = |db: &Connection, s: &str| results(db, s, None, None).unwrap();
        let localized = query(&db, "cafe");
        assert_eq!(localized.len(), 1);
        let passage = localized[0].passage.as_ref().unwrap();
        assert_eq!(passage.chapter, "my-paper.md");
        assert!(passage.quote.contains("Café"));
        assert!(
            book::load(&paper).unwrap().chapters[0]
                .text
                .contains(&passage.quote)
        );
        assert_eq!(query(&db, "cafe pheno").len(), 1);
        assert!(query(&db, "-").is_empty());
        fs::write(&paper, "# Revision\n\nGround squirrels.").unwrap();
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
