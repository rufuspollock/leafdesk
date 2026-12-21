use super::*;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::Read;
use zip::ZipArchive;

type Archive = ZipArchive<File>;
/// Ends the title of a file that carries on the chapter before it. The reading page
/// (src/reader/page.js) takes it off to list a chapter's notes together.
const CONTINUED: &str = " (continued)";
const ENTRY_LIMIT: u64 = 32 * 1024 * 1024;
const BOOK_LIMIT: usize = 256 * 1024 * 1024;

fn bytes(zip: &mut Archive, name: &str, limit: u64) -> Result<Vec<u8>> {
    let member = zip
        .by_name(name)
        .with_context(|| format!("Missing EPUB member {name}"))?;
    ensure!(
        member.size() <= limit,
        "EPUB member {name} exceeds the reading limit"
    );
    let mut buffer = Vec::new();
    member.take(limit + 1).read_to_end(&mut buffer)?;
    ensure!(
        buffer.len() as u64 <= limit,
        "EPUB member {name} exceeds the reading limit"
    );
    Ok(buffer)
}

fn xml(s: &str) -> Result<roxmltree::Document<'_>> {
    Ok(roxmltree::Document::parse_with_options(
        s,
        roxmltree::ParsingOptions {
            allow_dtd: true,
            ..Default::default()
        },
    )?)
}

#[derive(Clone)]
struct Item {
    path: String,
    kind: String,
    properties: String,
}

fn package_document(archive: &mut Archive) -> Result<(String, String)> {
    let container = String::from_utf8(bytes(archive, "META-INF/container.xml", ENTRY_LIMIT)?)?;
    let package = xml(&container)?
        .descendants()
        .find(|n| n.has_tag_name("rootfile"))
        .and_then(|n| n.attribute("full-path"))
        .context("Missing EPUB package location")?
        .to_owned();
    let opf = String::from_utf8(bytes(archive, &package, ENTRY_LIMIT)?)?;
    Ok((package, opf))
}

/// The package identifies its cover explicitly in EPUB 2 or EPUB 3.
pub fn cover_metadata(path: &Path) -> Result<(Option<Vec<u8>>, Vec<String>)> {
    let mut archive = ZipArchive::new(File::open(path)?)?;
    let (package, opf) = package_document(&mut archive)?;
    let opf = xml(&opf)?;
    let legacy = opf
        .descendants()
        .find(|n| n.has_tag_name("meta") && n.attribute("name") == Some("cover"))
        .and_then(|n| n.attribute("content"));
    let cover = opf
        .descendants()
        .filter(|n| n.has_tag_name("item"))
        .find(|n| {
            n.attribute("properties")
                .is_some_and(|p| p.split_whitespace().any(|v| v == "cover-image"))
                || legacy.is_some_and(|id| n.attribute("id") == Some(id))
        })
        .and_then(|n| n.attribute("href"))
        .and_then(|href| markup::target(&package, href))
        .and_then(|(member, _)| bytes(&mut archive, &member, 8 * 1024 * 1024).ok());
    let ids = opf
        .descendants()
        .filter(|n| n.has_tag_name("identifier"))
        .filter_map(|n| n.text())
        .map(str::to_owned)
        .collect();
    Ok((cover, ids))
}
pub fn read(path: &Path, images: bool) -> Result<(String, String, Vec<Chapter>)> {
    let mut archive =
        ZipArchive::new(File::open(path)?).context("This file is not a readable EPUB archive")?;
    let (package, opf) = package_document(&mut archive)?;
    let opf = xml(&opf).context("Invalid EPUB package metadata")?;
    let metadata = opf.descendants().find(|n| n.has_tag_name("metadata"));
    let meta = |name: &str| {
        metadata
            .into_iter()
            .flat_map(|m| m.children())
            .filter(|n| n.has_tag_name(name))
            .filter_map(|n| n.text())
            .map(str::trim)
            .collect::<Vec<_>>()
            .join(", ")
    };
    let title = meta("title");
    let author = meta("creator");
    let items: HashMap<_, _> = opf
        .descendants()
        .filter(|n| n.has_tag_name("item"))
        .filter_map(|n| {
            Some((
                n.attribute("id")?,
                Item {
                    path: markup::target(&package, n.attribute("href")?)?.0,
                    kind: n.attribute("media-type").unwrap_or_default().into(),
                    properties: n.attribute("properties").unwrap_or_default().into(),
                },
            ))
        })
        .collect();
    let titles = nav_titles(&mut archive, &items);
    let mut inset = HashSet::new();
    for item in items.values().filter(|i| i.kind == "text/css") {
        if let Ok(data) = bytes(&mut archive, &item.path, ENTRY_LIMIT) {
            inset.extend(inset_classes(&String::from_utf8_lossy(&data)));
        }
    }
    let mut chapters = Vec::new();
    let mut size = 0;
    for spine in opf.descendants().filter(|n| n.has_tag_name("itemref")) {
        let idref = spine
            .attribute("idref")
            .context("EPUB spine entry is missing its idref")?;
        let item = items
            .get(idref)
            .with_context(|| format!("EPUB spine entry {idref} has no manifest item"))?;
        if !matches!(
            item.kind.as_str(),
            "application/xhtml+xml" | "text/html" | "application/xml"
        ) {
            continue;
        }
        let data = bytes(&mut archive, &item.path, ENTRY_LIMIT)?;
        size += data.len();
        ensure!(
            size <= BOOK_LIMIT,
            "EPUB exceeds the reading budget of 256 MiB uncompressed content"
        );
        let chapter = markup::clean(
            &item.path,
            titles
                .get(&item.path)
                .map(String::as_str)
                .unwrap_or_default(),
            &String::from_utf8_lossy(&data),
            &inset,
            &mut |path| {
                if !images || size >= BOOK_LIMIT {
                    return None;
                }
                let raw = bytes(&mut archive, path, 8 * 1024 * 1024).ok()?;
                size += raw.len();
                markup::image_data(path, raw)
            },
        );
        chapters.push(chapter);
    }
    name_untitled(&mut chapters, !titles.is_empty(), &title);
    // A package can begin with blank separators or non-text cover markup. Keep these out
    // of the opening spread, while retaining actual illustrations when available.
    if images {
        chapters.retain(|c| !c.text.trim().is_empty() || c.html.contains("<img "));
    }
    Ok((
        if title.is_empty() {
            file_title(path)
        } else {
            title
        },
        author,
        chapters,
    ))
}

/// Names the chapters that have neither an entry in the book's contents nor a heading. Tools
/// such as calibre cut a long chapter into several files and list only the first, so a file
/// after a named one continues it; one before them all is the book's front matter. The file's
/// own name ("index split 048") is the last resort, for a book with no contents at all.
fn name_untitled(chapters: &mut [Chapter], has_contents: bool, book: &str) {
    let mut current: Option<String> = None;
    for chapter in chapters {
        if !chapter.title.is_empty() {
            current = Some(chapter.title.clone());
            continue;
        }
        chapter.title = match &current {
            Some(title) if has_contents => format!("{title}{CONTINUED}"),
            None if has_contents && !book.is_empty() => book.to_owned(),
            _ => file_title(Path::new(&chapter.id)),
        };
    }
}

/// Classes the book's stylesheet sets in from the left, such as an extract quoted at length
/// ("p.Block1 { margin-left: 2.5em }"). The page keeps their indent and nothing else.
pub fn inset_classes(css: &str) -> HashSet<String> {
    let mut found = HashSet::new();
    let css = strip_comments(css);
    for rule in css.split('}') {
        let Some((selectors, body)) = rule.split_once('{') else {
            continue;
        };
        let body = body.to_ascii_lowercase();
        let declarations: Vec<(&str, &str)> = body
            .split(';')
            .filter_map(|d| d.split_once(':'))
            .map(|(k, v)| (k.trim(), v.trim()))
            .collect();
        let value = |key: &str| declarations.iter().rev().find(|(k, _)| *k == key).map(|(_, v)| *v);
        if value("text-align").is_some_and(|v| v.starts_with("center") || v.starts_with("right")) {
            continue;
        }
        let left = value("margin-left")
            .or_else(|| {
                value("margin").and_then(|m| {
                    let parts: Vec<&str> = m.split_whitespace().collect();
                    match parts.len() {
                        2 | 3 => Some(parts[1]),
                        4 => Some(parts[3]),
                        _ => None,
                    }
                })
            })
            .or_else(|| value("padding-left"));
        if !left.is_some_and(indents) {
            continue;
        }
        for selector in selectors.split(',') {
            let selector = selector.trim();
            let class = selector
                .strip_prefix('.')
                .or_else(|| selector.strip_prefix("p.").or_else(|| selector.strip_prefix("div.")));
            if let Some(class) = class
                && !class.is_empty()
                && class.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_')
            {
                found.insert(class.to_owned());
            }
        }
    }
    found
}

fn strip_comments(css: &str) -> String {
    let mut out = String::with_capacity(css.len());
    let mut rest = css;
    while let Some(start) = rest.find("/*") {
        out.push_str(&rest[..start]);
        rest = rest[start + 2..].find("*/").map_or("", |end| &rest[start + 2 + end + 2..]);
    }
    out.push_str(rest);
    out
}

/// A left margin wide enough to read as set in: about an em and a half or more.
fn indents(value: &str) -> bool {
    let value = value.trim_end_matches("!important").trim();
    let number: String = value.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
    let Ok(n) = number.parse::<f32>() else {
        return false;
    };
    match &value[number.len()..] {
        "em" | "rem" => n >= 1.2,
        "px" | "pt" => n >= 18.,
        "%" => n >= 4.,
        _ => false,
    }
}

fn nav_titles(archive: &mut Archive, items: &HashMap<&str, Item>) -> HashMap<String, String> {
    let mut titles = HashMap::new();
    if let Some(nav) = items
        .values()
        .find(|i| i.properties.split_whitespace().any(|p| p == "nav"))
        && let Ok(data) = bytes(archive, &nav.path, ENTRY_LIMIT)
    {
        let doc = scraper::Html::parse_document(&String::from_utf8_lossy(&data));
        let links = scraper::Selector::parse("nav a[href]").unwrap();
        for link in doc.select(&links) {
            if let Some((path, _)) =
                markup::target(&nav.path, link.value().attr("href").unwrap_or(""))
            {
                let name = link.text().collect::<String>().trim().to_owned();
                if !name.is_empty() {
                    titles.entry(path).or_insert(name);
                }
            }
        }
    }
    if let Some(ncx) = items
        .values()
        .find(|i| i.kind == "application/x-dtbncx+xml")
        && let Ok(data) = bytes(archive, &ncx.path, ENTRY_LIMIT)
        && let Ok(doc) = xml(std::str::from_utf8(&data).unwrap_or_default())
    {
        for point in doc.descendants().filter(|n| n.has_tag_name("navPoint")) {
            let href = point
                .children()
                .find(|n| n.has_tag_name("content"))
                .and_then(|n| n.attribute("src"));
            let label = point
                .children()
                .find(|n| n.has_tag_name("navLabel"))
                .and_then(|n| n.descendants().find(|n| n.has_tag_name("text")))
                .and_then(|n| n.text());
            if let (Some((path, _)), Some(label)) =
                (href.and_then(|h| markup::target(&ncx.path, h)), label)
            {
                titles
                    .entry(path)
                    .or_insert_with(|| label.trim().to_owned());
            }
        }
    }
    titles
}
