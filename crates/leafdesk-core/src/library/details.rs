//! A new book's title, authors and year, filled in with no form. What the file and its name say
//! comes first; then an ISBN or DOI printed in it is looked up at Open Library or Crossref.
//! Only that identifier is ever sent: never the file's name, its title or its text. An answer
//! is used only when its title is found in the file's name or opening pages, because a paper
//! can print the DOI of another. The record's `details` field says where each value came from.
use super::{
    capture::{self, Record},
    identifiers,
};
use crate::book::{self, Book};
use anyhow::Result;
use regex::Regex;
use serde_json::Value as Json;
use serde_yaml_ng::Value;
use std::{
    collections::{BTreeMap, HashSet},
    io::Read,
    path::Path,
    sync::LazyLock,
    time::Duration,
};

pub const DETAILS: &str = "details";
const WAITING: &str = "waiting";
const FILE_NAME: &str = "file name";
const BOOK_FILE: &str = "book file";
/// How many identifiers from one file are tried before giving up.
const TRIES: usize = 4;

/// What a file says about itself, before anything is looked up.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Local {
    pub title: String,
    pub authors: Vec<String>,
    pub year: Option<u64>,
    /// The title is the file's name, for want of a usable one inside.
    pub from_name: bool,
}

#[derive(Clone, Debug, PartialEq)]
enum Id {
    Isbn(String),
    Doi(String),
}

/// A catalogue's answer.
#[derive(Clone, Debug, Default, PartialEq)]
struct Found {
    title: String,
    authors: Vec<String>,
    year: Option<u64>,
    publication: String,
    publisher: String,
}

fn words(text: &str) -> Vec<String> {
    use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};
    text.nfkd()
        .filter(|c| !is_combining_mark(*c) && !matches!(c, '\'' | '’' | '\u{ad}'))
        .collect::<String>()
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_owned)
        .collect()
}
fn tidy(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A title without the ISBN some publishers put after it.
fn without_isbn(title: &str) -> String {
    static TAIL: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\s*[(\[](ISBN\s*)?97[89][\d-]{10,14}[)\]]\s*$").unwrap());
    tidy(&TAIL.replace(title, ""))
}
/// "ADA FINCH" as "Ada Finch"; a name with any small letters is left as it is.
fn small_caps(name: String) -> String {
    if name.chars().any(char::is_lowercase)
        || name.chars().filter(|c| c.is_alphabetic()).count() < 5
    {
        return name;
    }
    let mut start = true;
    let mut out = String::new();
    for c in name.chars() {
        if start {
            out.push(c);
        } else {
            out.extend(c.to_lowercase());
        }
        start = !c.is_alphabetic();
    }
    out
}

/// A title some program left in the file, not one a person gave it.
fn junk(title: &str) -> bool {
    let t = title.trim().to_lowercase();
    t.starts_with("microsoft word")
        || t.starts_with("untitled")
        || [
            ".doc", ".docx", ".pdf", ".indd", ".qxd", ".tex", ".dvi", ".rtf",
        ]
        .iter()
        .any(|end| t.ends_with(end))
        || !t.chars().any(char::is_alphabetic)
        || (!t.contains(' ') && t.chars().any(|c| c.is_ascii_digit()))
}

/// "McAdam - Freedom Summer (1988)" and "Freedom Summer -- Doug McAdam -- 1988 -- …" say who
/// and when as well as what. Anything else is only a title.
fn from_name(name: &str) -> Local {
    static AUTHOR_TITLE_YEAR: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^([^0-9()]+?) - (.+?)\s*\((\d{4})\b[^)]*\)$").unwrap());
    let stem = Path::new(name)
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    // What download sites add at either end: "[Series] … [10.2307_j.x] - libgen.li".
    static CLUTTER: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?i)^\[[^\]]*\]\s*|(\s*\[[^\]]*\])?\s*-?\s*(libgen\.\w+|z-lib(rary)?(\.\w+)?)$",
        )
        .unwrap()
    });
    let stem = CLUTTER.replace_all(&stem, "").trim().to_owned();
    let clean = |s: &str| tidy(&s.replace("_ ", ": ").replace('_', " "));
    let mut local = Local {
        from_name: true,
        ..Default::default()
    };
    if let Some(m) = AUTHOR_TITLE_YEAR.captures(&stem)
        && m[1].split_whitespace().count() <= 8
    {
        let who = clean(&m[1]);
        local.title = clean(&m[2]);
        local.authors = if who.contains(" and ") || who.contains(" & ") {
            who.replace(" and ", ", ")
                .replace(" & ", ", ")
                .split(", ")
                .map(|s| s.trim().to_owned())
                .filter(|s| !s.is_empty())
                .collect()
        } else {
            vec![who]
        };
        local.year = m[3].parse().ok();
        return local;
    }
    let parts: Vec<_> = stem.split(" -- ").collect();
    if parts.len() >= 3 {
        local.title = clean(parts[0]);
        local.authors = parts[1]
            .split(';')
            .map(clean)
            .filter(|s| !s.is_empty())
            .collect();
        return local;
    }
    local.title = clean(&stem);
    local
}

/// What the file says by itself. `name` is the name it arrived under.
pub fn local(book: &Book, name: &str) -> Local {
    let own = without_isbn(&book.title);
    let stem = book.path.file_stem().unwrap_or_default().to_string_lossy();
    if own.is_empty() || junk(&own) || words(&own) == words(&stem) {
        let mut local = from_name(name);
        // The file's own word on its author is better than its name's.
        if !book.author.trim().is_empty() {
            local.authors.clear();
        }
        return local;
    }
    Local {
        title: own,
        ..Default::default()
    }
}

/// The identifiers printed where a book or paper gives its own: the package of an EPUB, the
/// opening pages, and the last ones.
fn identifiers_in(book: &Book) -> Vec<Id> {
    static ISBN: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)ISBN[^0-9]{0,24}((?:97[89][ \-‐‑–]?)?[0-9][0-9 \-‐‑–]{7,24}[0-9Xx])")
            .unwrap()
    });
    static DOI: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r#"\b10\.\d{4,9}/[^\s"<>]+"#).unwrap());
    let doi = |text: &str| -> Vec<Id> {
        DOI.find_iter(text)
            .map(|m| {
                m.as_str()
                    .trim_end_matches(['.', ',', ';', ':', ')', ']', '}', '\''])
            })
            .map(|s| Id::Doi(s.to_lowercase()))
            .collect()
    };
    let isbn = |text: &str| -> Vec<Id> {
        ISBN.captures_iter(text)
            .filter_map(|m| {
                identifiers::isbn(&m[1]).or_else(|| {
                    // "ISBN 978-0-… 1. Title": the number may have run on into what follows.
                    let digits: String = m[1].chars().filter(|c| c.is_ascii_digit()).collect();
                    [13, 10]
                        .into_iter()
                        .find_map(|n| identifiers::isbn(digits.get(..n)?))
                })
            })
            .map(Id::Isbn)
            .collect()
    };
    let mut ids = Vec::new();
    if book.format == "EPUB"
        && let Ok((_, given)) = book::cover_metadata(&book.path)
    {
        for text in given {
            let text = text.trim();
            let bare = text.strip_prefix("urn:isbn:").unwrap_or(text);
            ids.extend(identifiers::isbn(bare).map(Id::Isbn));
            ids.extend(doi(text));
        }
    }
    let n = book.chapters.len();
    let pages = |range: std::ops::Range<usize>| -> Vec<&str> {
        book.chapters[range.start.min(n)..range.end.min(n)]
            .iter()
            .map(|c| c.text.as_str())
            .collect()
    };
    let papers: Vec<_> = pages(0..2).into_iter().flat_map(doi).collect();
    let books: Vec<_> = pages(0..10)
        .into_iter()
        .chain(pages(n.saturating_sub(4).max(10)..n))
        .flat_map(isbn)
        .collect();
    if book.format == "PDF" && n <= 80 {
        ids.extend(papers);
        ids.extend(books);
    } else {
        ids.extend(books);
        ids.extend(papers);
    }
    let mut unique: Vec<Id> = Vec::new();
    for id in ids {
        if !unique.contains(&id) {
            unique.push(id);
        }
    }
    unique.truncate(TRIES);
    unique
}

/// Whether a catalogue's title is this file's: most of its words are in the file's name or own
/// title, or it stands word for word in the opening pages.
fn is_this(found: &Found, names: &str, opening: &str) -> bool {
    let main = words(found.title.split(':').next().unwrap_or_default());
    if main.is_empty() {
        return false;
    }
    let known: HashSet<_> = words(names).into_iter().collect();
    let telling: Vec<_> = main.iter().filter(|w| w.len() > 3).collect();
    let telling = if telling.is_empty() {
        main.iter().collect()
    } else {
        telling
    };
    let hits = telling.iter().filter(|w| known.contains(**w)).count();
    if hits * 10 >= telling.len() * 7 {
        return true;
    }
    main.len() >= 2
        && format!(" {} ", words(opening).join(" ")).contains(&format!(" {} ", main.join(" ")))
}

fn text_of(json: &Json) -> String {
    static TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"</?[a-zA-Z][^>]*>").unwrap());
    let text = json
        .as_str()
        .or_else(|| json.get(0).and_then(Json::as_str))
        .unwrap_or_default();
    tidy(
        &TAG.replace_all(text, "")
            .replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&amp;", "&"),
    )
}
fn with_subtitle(title: String, subtitle: String) -> String {
    if subtitle.is_empty() || words(&title).ends_with(&words(&subtitle)) {
        title
    } else {
        format!("{title}: {subtitle}")
    }
}
fn open_library(json: &Json, isbn: &str) -> Option<Found> {
    static YEAR: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\b(1[4-9]\d\d|20\d\d)\b").unwrap());
    let book = json.get(format!("ISBN:{isbn}"))?;
    let names = |key: &str| -> Vec<String> {
        book[key]
            .as_array()
            .into_iter()
            .flatten()
            .map(|a| text_of(&a["name"]))
            .filter(|s| !s.is_empty())
            .collect()
    };
    Some(Found {
        title: with_subtitle(text_of(&book["title"]), text_of(&book["subtitle"])),
        authors: names("authors"),
        year: YEAR
            .find(book["publish_date"].as_str().unwrap_or_default())
            .and_then(|m| m.as_str().parse().ok()),
        publication: String::new(),
        publisher: names("publishers").into_iter().next().unwrap_or_default(),
    })
}
fn crossref(json: &Json) -> Option<Found> {
    let work = json.get("message")?;
    Some(Found {
        title: with_subtitle(text_of(&work["title"]), text_of(&work["subtitle"])),
        authors: work["author"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|a| {
                let whole = text_of(&a["name"]);
                if whole.is_empty() {
                    small_caps(tidy(&format!(
                        "{} {}",
                        text_of(&a["given"]),
                        text_of(&a["family"])
                    )))
                } else {
                    whole
                }
            })
            .filter(|s| !s.is_empty())
            .collect(),
        year: work["issued"]["date-parts"][0][0].as_u64(),
        publication: text_of(&work["container-title"]),
        publisher: text_of(&work["publisher"]),
    })
}

/// Fetches a catalogue's JSON; `None` when it does not know the identifier.
type Get<'a> = &'a dyn Fn(&str) -> Result<Option<Json>>;

fn fetch(url: &str) -> Result<Option<Json>> {
    let agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(12)))
        .build()
        .new_agent();
    match agent.get(url).header("User-Agent", "Leafdesk/0.1").call() {
        Ok(mut response) => {
            let mut data = Vec::new();
            response
                .body_mut()
                .as_reader()
                .take(4 * 1024 * 1024)
                .read_to_end(&mut data)?;
            Ok(Some(serde_json::from_slice(&data)?))
        }
        Err(ureq::Error::StatusCode(400 | 404)) => Ok(None),
        Err(e) => Err(e.into()),
    }
}
fn ask(id: &Id, get: Get) -> Result<Option<Found>> {
    let found = match id {
        Id::Isbn(isbn) => get(&format!(
            "https://openlibrary.org/api/books?bibkeys=ISBN:{isbn}&jscmd=data&format=json"
        ))?
        .and_then(|j| open_library(&j, isbn)),
        Id::Doi(doi) => {
            let doi =
                percent_encoding::utf8_percent_encode(doi, percent_encoding::NON_ALPHANUMERIC);
            get(&format!("https://api.crossref.org/works/{doi}"))?.and_then(|j| crossref(&j))
        }
    };
    Ok(found.filter(|f| !f.title.is_empty()))
}

/// The identifier a pasted DOI or ISBN was saved under.
fn id_of_link(url: &str) -> Option<Id> {
    let url = url::Url::parse(url).ok()?;
    let path = percent_encoding::percent_decode_str(url.path().trim_start_matches('/'))
        .decode_utf8()
        .ok()?;
    match url.host_str()? {
        "doi.org" | "dx.doi.org" if path.starts_with("10.") => Some(Id::Doi(path.to_lowercase())),
        "openlibrary.org" | "www.openlibrary.org" => {
            identifiers::isbn(path.strip_prefix("isbn/")?.trim_end_matches('/')).map(Id::Isbn)
        }
        _ => None,
    }
}

/// Whether online lookups are allowed. Turning online covers off turns these off as well.
fn online() -> bool {
    let dir = crate::data_dir();
    !dir.join("disable-online-details").is_file() && !dir.join("disable-online-covers").is_file()
}
pub fn set_enabled(enabled: bool) -> Result<()> {
    let dir = crate::data_dir();
    std::fs::create_dir_all(&dir)?;
    let flag = dir.join("disable-online-details");
    if !enabled {
        std::fs::write(flag, b"")?;
    } else if flag.exists() {
        std::fs::remove_file(flag)?;
    }
    Ok(())
}

fn noted(record: &Record, field: &str) -> Option<String> {
    Some(record.extra.get(DETAILS)?.get(field)?.as_str()?.to_owned())
}
/// A record that has not had its details filled in: added by hand, not brought by an import
/// with details of its own, and not done already.
fn wants(record: &Record) -> bool {
    !["zotero", "apple_books", "item_type"]
        .iter()
        .any(|k| record.extra.contains_key(*k))
        && (!record.extra.contains_key(DETAILS) || noted(record, "lookup").is_some())
}

/// Fill in a new record. True when it changed. With no connection, what the file says is kept
/// and the lookup is left for another time; values changed by hand since are not touched.
pub fn fill(record: &Path) -> Result<bool> {
    let get: Get = if online() { &fetch } else { &|_| Ok(None) };
    fill_with(record, get)
}
fn fill_with(path: &Path, get: Get) -> Result<bool> {
    let record = capture::record(path)?;
    if !wants(&record) {
        return Ok(false);
    }
    let book = capture::reading_path(path)
        .filter(|p| p != path)
        .and_then(|p| book::load_for_search(&p).ok());
    let given = record.url.as_deref().and_then(id_of_link);
    let local = book.as_ref().map(|b| local(b, &record.source));
    let mut ids: Vec<Id> = given.iter().cloned().collect();
    let (mut names, mut opening) = (record.source.clone(), String::new());
    if let Some(book) = &book {
        ids.extend(identifiers_in(book));
        names = format!("{names} {}", book.title);
        for chapter in book.chapters.iter().take(4) {
            opening.extend(chapter.text.chars().take(6000));
            opening.push(' ');
        }
    }
    let mut hit = None;
    let mut waiting = false;
    for id in &ids {
        match ask(id, get) {
            Ok(Some(found)) if given.as_ref() == Some(id) || is_this(&found, &names, &opening) => {
                hit = Some((id.clone(), found));
                break;
            }
            Ok(_) => {}
            Err(_) => waiting = true,
        }
    }
    waiting &= hit.is_none();
    let first = !record.extra.contains_key(DETAILS);
    capture::revise(path, |record| {
        // Somebody else filled it in, or it was filed, while the catalogue was asked.
        if !wants(record) {
            return false;
        }
        let was = record.extra.get(DETAILS).cloned();
        let before = (record.title.clone(), record.extra.clone());
        let mut from: BTreeMap<String, String> = was
            .and_then(|v| serde_yaml_ng::from_value(v).ok())
            .unwrap_or_default();
        from.remove("lookup");
        let source = hit.as_ref().map(|(id, _)| match id {
            Id::Isbn(_) => "Open Library",
            Id::Doi(_) => "Crossref",
        });
        // Only a title nobody chose may be replaced.
        let placeholder = match &local {
            Some(l) => l.from_name && (first || words(&record.title) == words(&l.title)),
            None => {
                given.is_some()
                    && (first
                        || record.title.starts_with("DOI ")
                        || record.title.starts_with("ISBN "))
            }
        };
        let mut set = |record: &mut Record, key: &str, value: Value, source: &str| {
            let ours = !record.extra.contains_key(key) || from.contains_key(key);
            if ours {
                record.extra.insert(key.into(), value);
                from.insert(key.into(), source.into());
            }
        };
        let list = |names: &[String]| {
            Value::Sequence(names.iter().map(|n| Value::String(n.clone())).collect())
        };
        if let Some(l) = &local {
            if !l.authors.is_empty() {
                set(record, "authors", list(&l.authors), FILE_NAME);
            }
            if let Some(year) = l.year {
                set(record, "year", year.into(), FILE_NAME);
            }
        }
        if let (Some((id, found)), Some(source)) = (&hit, source) {
            if !found.authors.is_empty() {
                set(record, "authors", list(&found.authors), source);
            }
            if let Some(year) = found.year {
                set(record, "year", year.into(), source);
            }
            for (key, value) in [
                ("publication", &found.publication),
                ("publisher", &found.publisher),
            ] {
                if !value.is_empty() {
                    set(record, key, value.clone().into(), source);
                }
            }
            let (key, value) = match id {
                Id::Isbn(v) => ("isbn", v),
                Id::Doi(v) => ("doi", v),
            };
            set(record, key, value.clone().into(), source);
        }
        if placeholder {
            if let (Some((_, found)), Some(source)) = (&hit, source) {
                record.title = found.title.clone();
                from.insert("title".into(), source.into());
            } else if let Some(l) = local.as_ref().filter(|l| !l.title.is_empty()) {
                record.title = l.title.clone();
                from.insert("title".into(), FILE_NAME.into());
            }
        } else if first && let Some(l) = &local {
            record.title = l.title.clone();
            from.insert("title".into(), BOOK_FILE.into());
        }
        if waiting {
            from.insert("lookup".into(), WAITING.into());
        }
        if let Ok(value) = serde_yaml_ng::to_value(&from) {
            record.extra.insert(DETAILS.into(), value);
        }
        (record.title.clone(), record.extra.clone()) != before
    })
}

/// Fill in what is still waiting in Unfiled: added before this existed, or while offline.
/// Returns how many changed.
pub fn fill_waiting(root: &Path) -> usize {
    let Ok(entries) = std::fs::read_dir(capture::folder(root, capture::SOURCES)) else {
        return 0;
    };
    entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| capture::is_unfiled(p) && fill(p).unwrap_or(false))
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::{cell::RefCell, fs, path::PathBuf};

    fn epub(dir: &Path, name: &str, title: &str, body: &str) -> PathBuf {
        use std::io::Write;
        let path = dir.join(name);
        let mut zip = zip::ZipWriter::new(fs::File::create(&path).unwrap());
        for (name, text) in [
            (
                "META-INF/container.xml",
                r#"<container><rootfile full-path="content.opf"/></container>"#.to_owned(),
            ),
            (
                "content.opf",
                format!(
                    r#"<package xmlns:dc="http://purl.org/dc/elements/1.1/"><metadata><dc:title>{title}</dc:title></metadata><manifest><item id="ch" href="ch.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="ch"/></spine></package>"#
                ),
            ),
            (
                "ch.xhtml",
                format!(
                    r#"<html xmlns="http://www.w3.org/1999/xhtml"><body><p>{body}</p></body></html>"#
                ),
            ),
        ] {
            zip.start_file(name, zip::write::SimpleFileOptions::default())
                .unwrap();
            zip.write_all(text.as_bytes()).unwrap();
        }
        zip.finish().unwrap();
        path
    }
    fn fox(_: &str) -> Result<Option<Json>> {
        Ok(Some(json!({"ISBN:9780140328721": {
            "title": "Fantastic Mr. Fox", "authors": [{"name": "Roald Dahl"}],
            "publish_date": "October 1, 1988", "publishers": [{"name": "Puffin"}]}})))
    }

    #[test]
    fn file_names_give_up_author_title_and_year() {
        let l =
            from_name("Morris - The Origins of the Civil Rights Movement (1984, 1986 reprint).pdf");
        assert_eq!(l.title, "The Origins of the Civil Rights Movement");
        assert_eq!((l.authors, l.year), (vec!["Morris".to_owned()], Some(1984)));
        let l = from_name("Richardson, Huynh and Sotto - Get Together (2019).pdf");
        assert_eq!(l.authors, ["Richardson", "Huynh", "Sotto"]);
        let l = from_name("The Witches_ A Tale -- Dahl, Roald; Blake, Quentin -- 2008 -- x.pdf");
        assert_eq!(l.title, "The Witches: A Tale");
        assert_eq!(l.authors, ["Dahl, Roald", "Blake, Quentin"]);
        let l = from_name(
            "Centola, Damon - How Behavior Spreads_ The Science (2018, Princeton University Press) [10.2307_j.x] - libgen.li.pdf",
        );
        assert_eq!(l.title, "How Behavior Spreads: The Science");
        assert_eq!(
            (l.authors, l.year),
            (vec!["Centola, Damon".to_owned()], Some(2018))
        );
        assert_eq!(
            without_isbn("Great Persuasion (9780674070493)"),
            "Great Persuasion"
        );
        assert_eq!(small_caps("HAHRIE HAN".into()), "Hahrie Han");
        let l = from_name("datopian-brand-ideas.pdf");
        assert_eq!(
            (l.title.as_str(), l.authors.len()),
            ("datopian-brand-ideas", 0)
        );
    }

    #[test]
    fn a_printed_isbn_fills_the_record_and_only_the_isbn_is_sent() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("library");
        let file = epub(
            tmp.path(),
            "scan0001.epub",
            "scan0001.pdf",
            "Fantastic Mr. Fox. Secret words. ISBN 978- 0- 14- 032872- 1 (alk. paper) 1. Free",
        );
        let saved = capture::capture_file(&root, &file).unwrap();
        let asked = RefCell::new(Vec::new());
        assert!(
            fill_with(&saved.record, &|url| {
                asked.borrow_mut().push(url.to_owned());
                fox(url)
            })
            .unwrap()
        );
        assert_eq!(
            *asked.borrow(),
            ["https://openlibrary.org/api/books?bibkeys=ISBN:9780140328721&jscmd=data&format=json"]
        );
        let r = capture::record(&saved.record).unwrap();
        assert_eq!(r.title, "Fantastic Mr. Fox");
        assert_eq!(r.extra["authors"][0], "Roald Dahl");
        assert_eq!(r.extra["year"], 1988);
        assert_eq!(noted(&r, "title").unwrap(), "Open Library");
        assert!(capture::is_unfiled(&saved.record));
        assert!(
            fs::read_to_string(&saved.record)
                .unwrap()
                .contains("\n# Fantastic Mr. Fox\n")
        );
        // Done once: not asked again.
        assert!(!fill_with(&saved.record, &|_| panic!("asked again")).unwrap());
    }

    #[test]
    fn another_books_identifier_is_not_believed() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("library");
        let file = epub(
            tmp.path(),
            "Finch - Night Gardens (2001).epub",
            "x1.pdf",
            "Night Gardens. See also ISBN 978-0-14-032872-1",
        );
        let saved = capture::capture_file(&root, &file).unwrap();
        fill_with(&saved.record, &fox).unwrap();
        let r = capture::record(&saved.record).unwrap();
        assert_eq!(r.title, "Night Gardens");
        assert_eq!(r.extra["authors"][0], "Finch");
        assert!(!r.extra.contains_key("isbn"));
    }

    #[test]
    fn offline_keeps_what_the_file_says_and_later_leaves_hand_edits_alone() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("library");
        let file = epub(
            tmp.path(),
            "Dahl - Mr Fox (1970).epub",
            "x1.pdf",
            "Fantastic Mr. Fox ISBN 9780140328721",
        );
        let saved = capture::capture_file(&root, &file).unwrap();
        fill_with(&saved.record, &|_| anyhow::bail!("offline")).unwrap();
        let r = capture::record(&saved.record).unwrap();
        assert_eq!(r.title, "Mr Fox");
        assert_eq!(noted(&r, "lookup").unwrap(), WAITING);
        capture::revise(&saved.record, |r| {
            r.title = "My own title".into();
            true
        })
        .unwrap();
        assert!(fill_with(&saved.record, &fox).unwrap());
        let r = capture::record(&saved.record).unwrap();
        assert_eq!(r.title, "My own title");
        assert_eq!(r.extra["authors"][0], "Roald Dahl");
        assert!(noted(&r, "lookup").is_none());
    }

    #[test]
    fn crossref_answers_are_read() {
        let found = crossref(&json!({"message": {
            "title": ["Night <i>Gardens</i> &amp; Paths"], "subtitle": [],
            "author": [{"given": "Ada", "family": "Finch"}, {"name": "Garden Society"}],
            "issued": {"date-parts": [[1986, 7]]}, "container-title": ["Journal of Gardens"]}}))
        .unwrap();
        assert_eq!(found.title, "Night Gardens & Paths");
        assert_eq!(found.authors, ["Ada Finch", "Garden Society"]);
        assert_eq!(
            (found.year, found.publication.as_str()),
            (Some(1986), "Journal of Gardens")
        );
        assert_eq!(
            id_of_link("https://doi.org/10.1086/228463"),
            Some(Id::Doi("10.1086/228463".into()))
        );
    }
}
