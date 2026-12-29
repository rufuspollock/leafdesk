use super::*;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::Read;
use zip::ZipArchive;

type Archive = ZipArchive<File>;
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
pub fn read(path: &Path, images: bool) -> Result<(String, String, Vec<Chapter>, Vec<Entry>)> {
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
    let mut author = meta("creator");
    // Calibre keeps a second author only in the sort name of the first ("Acemoglu, Daron &
    // Robinson, James A."), so a lone creator may be hiding the rest.
    let creators: Vec<_> = metadata
        .into_iter()
        .flat_map(|m| m.children())
        .filter(|n| n.has_tag_name("creator"))
        .collect();
    if let [one] = creators.as_slice()
        && let Some(file_as) = one.attributes().find(|a| a.name() == "file-as")
        && let Some(all) = fuller_authors(&author, file_as.value())
    {
        author = all;
    }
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
    let mut links = contents(&mut archive, &items);
    indent_flat(&mut links);
    let titles = file_titles(&links);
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
    // Contents that name one file, or few of those with a heading, are no guide to the book.
    let named = chapters.iter().filter(|c| !c.title.is_empty()).count();
    let useful = titles.len() > 1 && titles.len() * 2 >= named;
    name_untitled(&mut chapters, useful, &title);
    // A package can begin with blank separators or non-text cover markup. Keep these out
    // of the opening spread, while retaining actual illustrations when available.
    if images {
        chapters.retain(|c| !c.text.trim().is_empty() || c.html.contains("<img "));
    }
    let places: HashMap<&str, usize> = chapters
        .iter()
        .enumerate()
        .rev()
        .map(|(i, c)| (c.id.as_str(), i))
        .collect();
    let entries = links
        .into_iter()
        .filter(|_| useful)
        .filter_map(|link| {
            Some(Entry {
                chapter: *places.get(link.path.as_str())?,
                title: link.title,
                fragment: link.fragment,
                depth: link.depth,
            })
        })
        .collect();
    Ok((
        if title.is_empty() {
            file_title(path)
        } else {
            title
        },
        author,
        chapters,
        entries,
    ))
}

/// Names the chapters that have neither an entry in the book's contents nor a heading. Tools
/// such as calibre cut a long chapter into several files and list only the first, so a file
/// after a named one continues it; one before them all is the book's front matter. A book
/// whose contents say nothing gets plain numbers, never a file name ("index split 048").
fn name_untitled(chapters: &mut [Chapter], has_contents: bool, book: &str) {
    let mut current: Option<String> = None;
    for (i, chapter) in chapters.iter_mut().enumerate() {
        if !chapter.title.is_empty() {
            current = Some(chapter.title.clone());
            continue;
        }
        chapter.title = match &current {
            Some(title) if has_contents => {
                chapter.continued = true;
                title.clone()
            }
            None if has_contents && !book.is_empty() => book.to_owned(),
            _ => format!("Section {}", i + 1),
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
        let value = |key: &str| {
            declarations
                .iter()
                .rev()
                .find(|(k, _)| *k == key)
                .map(|(_, v)| *v)
        };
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
            let class = selector.strip_prefix('.').or_else(|| {
                selector
                    .strip_prefix("p.")
                    .or_else(|| selector.strip_prefix("div."))
            });
            if let Some(class) = class
                && !class.is_empty()
                && class
                    .chars()
                    .all(|c| c.is_alphanumeric() || c == '-' || c == '_')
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
        rest = rest[start + 2..]
            .find("*/")
            .map_or("", |end| &rest[start + 2 + end + 2..]);
    }
    out.push_str(rest);
    out
}

/// A left margin wide enough to read as set in: about an em and a half or more.
fn indents(value: &str) -> bool {
    let value = value.trim_end_matches("!important").trim();
    let number: String = value
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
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

/// A line of the contents as the book gives it, before its file is matched to a chapter.
struct Link {
    title: String,
    path: String,
    fragment: String,
    depth: usize,
}

/// The book's table of contents, from the EPUB 3 navigation page or the older NCX file.
fn contents(archive: &mut Archive, items: &HashMap<&str, Item>) -> Vec<Link> {
    let words = |text: String| text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut found = Vec::new();
    if let Some(nav) = items
        .values()
        .find(|i| i.properties.split_whitespace().any(|p| p == "nav"))
        && let Ok(data) = bytes(archive, &nav.path, ENTRY_LIMIT)
    {
        let doc = scraper::Html::parse_document(&String::from_utf8_lossy(&data));
        let any = scraper::Selector::parse("nav").unwrap();
        let line = scraper::Selector::parse("li").unwrap();
        let link = scraper::Selector::parse("a[href]").unwrap();
        // The page may also hold a list of printed pages and of landmarks.
        let toc = doc
            .select(&any)
            .find(|n| {
                n.value()
                    .attr("epub:type")
                    .is_some_and(|t| t.split_whitespace().any(|t| t == "toc"))
            })
            .or_else(|| doc.select(&any).next());
        for li in toc.iter().flat_map(|nav| nav.select(&line)) {
            // A part may be a bare name; it then opens where its first chapter does.
            let label = li
                .children()
                .filter_map(scraper::ElementRef::wrap)
                .find(|e| !matches!(e.value().name(), "ol" | "ul"));
            let (Some(label), Some(first)) = (label, li.select(&link).next()) else {
                continue;
            };
            let title = words(label.text().collect());
            let target = markup::target(&nav.path, first.value().attr("href").unwrap_or(""));
            if let (Some((path, fragment)), false) = (target, title.is_empty()) {
                let depth = li
                    .ancestors()
                    .filter_map(scraper::ElementRef::wrap)
                    .filter(|e| e.value().name() == "li")
                    .count();
                found.push(Link {
                    title,
                    path,
                    fragment,
                    depth,
                });
            }
        }
    }
    if !found.is_empty() {
        return found;
    }
    if let Some(ncx) = items
        .values()
        .find(|i| i.kind == "application/x-dtbncx+xml")
        && let Ok(data) = bytes(archive, &ncx.path, ENTRY_LIMIT)
        && let Ok(doc) = xml(std::str::from_utf8(&data).unwrap_or_default())
    {
        for point in doc.descendants().filter(|n| n.has_tag_name("navPoint")) {
            let target = point
                .children()
                .find(|n| n.has_tag_name("content"))
                .and_then(|n| n.attribute("src"))
                .and_then(|h| markup::target(&ncx.path, h));
            let title = point
                .children()
                .find(|n| n.has_tag_name("navLabel"))
                .and_then(|n| n.descendants().find(|n| n.has_tag_name("text")))
                .and_then(|n| n.text())
                .map(|t| words(t.to_owned()))
                .filter(|t| !t.is_empty());
            if let (Some((path, fragment)), Some(title)) = (target, title) {
                found.push(Link {
                    title,
                    path,
                    fragment,
                    depth: point
                        .ancestors()
                        .skip(1)
                        .filter(|n| n.has_tag_name("navPoint"))
                        .count(),
                });
            }
        }
    }
    found
}

/// Some converted books list chapters and their sections at one level. There, an entry for the
/// top of a file is a chapter, and those after it that point inside the same file are its
/// sections. Contents with levels of their own are left alone, and so are flat ones where this
/// reading would put numbered chapters under another entry, or everything under one title.
fn indent_flat(links: &mut [Link]) {
    if links.iter().any(|l| l.depth > 0) {
        return;
    }
    let mut sections = Vec::new();
    let mut parents = 0;
    let mut top: Option<usize> = None;
    for (i, link) in links.iter().enumerate() {
        if link.fragment.is_empty() {
            top = Some(i);
        } else if let Some(at) = top.filter(|&at| links[at].path == link.path) {
            if numbered_chapter(&link.title) {
                return;
            }
            parents += usize::from(at + 1 == i);
            sections.push(i);
        } else {
            top = None;
        }
    }
    if parents > 1 {
        for i in sections {
            links[i].depth = 1;
        }
    }
}

/// "Chapter 3", "PART TWO", "7. Title", "IV" or "12", but not a section's "3.1 Title".
fn numbered_chapter(title: &str) -> bool {
    let first = title.split_whitespace().next().unwrap_or("");
    let bare = first.trim_end_matches(['.', ':', ')']);
    let lower = bare.to_lowercase();
    matches!(lower.as_str(), "chapter" | "part" | "book")
        || (!bare.is_empty()
            && (bare.chars().all(|c| c.is_ascii_digit())
                || (bare.chars().all(|c| "IVXLC".contains(c))
                    && (bare != first || bare == title.trim()))))
}

/// What each file is called: its first entry in the contents. Two entries for the top of one
/// file ("PART ONE", "Dawns and Ends") are a number and a name, and are read together.
fn file_titles(links: &[Link]) -> HashMap<String, String> {
    let mut titles: HashMap<String, String> = HashMap::new();
    for (i, link) in links.iter().enumerate() {
        let paired = i > 0
            && links[i - 1].path == link.path
            && links[i - 1].fragment.is_empty()
            && link.fragment.is_empty();
        match titles.get_mut(&link.path) {
            Some(title) if paired => *title = format!("{title}: {}", link.title),
            Some(_) => {}
            None => {
                titles.insert(link.path.clone(), link.title.clone());
            }
        }
    }
    titles
}

/// All the authors from a sort name that joins several with "&", written as they read
/// ("Daron Acemoglu and James A. Robinson"), when it starts with the one creator named.
fn fuller_authors(creator: &str, file_as: &str) -> Option<String> {
    let names: Vec<String> = file_as
        .split('&')
        .map(|n| match n.split_once(',') {
            Some((last, first)) => format!("{} {}", first.trim(), last.trim()),
            None => n.trim().to_owned(),
        })
        .filter(|n| !n.is_empty())
        .collect();
    (names.len() > 1 && names[0].eq_ignore_ascii_case(creator.trim())).then(|| names.join(" and "))
}

#[cfg(test)]
mod tests {
    #[test]
    fn sort_name_brings_the_other_authors() {
        assert_eq!(
            super::fuller_authors("Daron Acemoglu", "Acemoglu, Daron & Robinson, James A."),
            Some("Daron Acemoglu and James A. Robinson".to_owned())
        );
        assert_eq!(
            super::fuller_authors("Daron Acemoglu", "Acemoglu, Daron"),
            None
        );
        assert_eq!(
            super::fuller_authors("Ada Finch", "Reed, Tom & Finch, Ada"),
            None
        );
    }
    use super::*;

    fn depths(lines: &[(&str, &str, usize)]) -> Vec<usize> {
        let mut links: Vec<Link> = lines
            .iter()
            .map(|(title, href, depth)| {
                let (path, fragment) = href.split_once('#').unwrap_or((href, ""));
                Link {
                    title: title.to_string(),
                    path: path.into(),
                    fragment: fragment.into(),
                    depth: *depth,
                }
            })
            .collect();
        indent_flat(&mut links);
        links.iter().map(|l| l.depth).collect()
    }

    #[test]
    fn flat_contents_put_sections_under_their_chapter() {
        let crunch = [
            ("14. The strategic picture", "a", 0),
            ("Collaboration", "a#1", 0),
            ("Working together", "a#2", 0),
            ("15. Crunch time", "b", 0),
            ("15.1 What is to be done?", "b#1", 0),
            ("Notes", "c", 0),
        ];
        assert_eq!(depths(&crunch), [0, 1, 1, 0, 1, 0]);
        // Chapters that share a file with another entry are not its sections.
        let shared = [
            ("Preface", "a", 0),
            ("Chapter 1", "a#1", 0),
            ("II. Roots", "b", 0),
            ("III. Leaves", "b#1", 0),
        ];
        assert_eq!(depths(&shared), [0; 4]);
        // One file for the whole book says nothing about levels.
        let single = [("Title", "a", 0), ("Seeds", "a#1", 0), ("Roots", "a#2", 0)];
        assert_eq!(depths(&single), [0; 3]);
        // The book's own levels stand.
        let own = [
            ("Part", "a", 0),
            ("Seeds", "a#1", 1),
            ("Roots", "b", 0),
            ("Sap", "b#1", 0),
        ];
        assert_eq!(depths(&own), [0, 1, 0, 0]);
    }
}
