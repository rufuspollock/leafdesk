use super::*;
use std::collections::HashMap;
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

pub(super) fn read(path: &Path, images: bool) -> Result<(String, String, Vec<Chapter>)> {
    let mut archive =
        ZipArchive::new(File::open(path)?).context("This file is not a readable EPUB archive")?;
    let container = String::from_utf8(bytes(&mut archive, "META-INF/container.xml", ENTRY_LIMIT)?)?;
    let package = xml(&container)?
        .descendants()
        .find(|n| n.has_tag_name("rootfile"))
        .and_then(|n| n.attribute("full-path"))
        .context("Missing EPUB package location")?
        .to_owned();
    let opf = String::from_utf8(bytes(&mut archive, &package, ENTRY_LIMIT)?)?;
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
