use super::*;
use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag};
use std::collections::HashSet;
use std::fs;

fn frontmatter(source: &str) -> (serde_yaml_ng::Value, &str) {
    if let Some(after) = source.strip_prefix("---\n")
        && let Some((header, body)) = after.split_once("\n---\n")
        && let Ok(meta) = serde_yaml_ng::from_str(header)
    {
        return (meta, body);
    }
    (serde_yaml_ng::Value::Null, source)
}
fn meta_string(meta: &serde_yaml_ng::Value, key: &str) -> String {
    match &meta[key] {
        serde_yaml_ng::Value::String(s) => s.clone(),
        serde_yaml_ng::Value::Sequence(rows) => rows
            .iter()
            .filter_map(|s| s.as_str())
            .collect::<Vec<_>>()
            .join(", "),
        _ => String::new(),
    }
}
fn render(id: &str, title: &str, body: &str, root: &Path, images: bool) -> Chapter {
    let opts = Options::ENABLE_TABLES
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_HEADING_ATTRIBUTES;
    let mut html = String::new();
    pulldown_cmark::html::push_html(&mut html, Parser::new_ext(body, opts));
    markup::clean(id, title, &html, &Default::default(), &mut |path| {
        if !images {
            return None;
        }
        let image = root.join(path).canonicalize().ok()?;
        if !image.starts_with(root) || fs::metadata(&image).ok()?.len() > 8 * 1024 * 1024 {
            return None;
        }
        markup::image_data(path, fs::read(image).ok()?)
    })
}

pub(super) fn single(path: &Path, images: bool) -> Result<(String, String, Vec<Chapter>)> {
    let source = fs::read_to_string(path)?.replace("\r\n", "\n");
    let (meta, body) = frontmatter(&source);
    let id = path.file_name().unwrap_or_default().to_string_lossy();
    let mut ranges = vec![0];
    // books-for-bots emits large single files with a chapter map. Divide them at
    // real Markdown headings so code fences and quoted headings stay intact.
    if meta["chapters"].is_sequence() && body.len() > 32000 {
        for (event, span) in Parser::new(body).into_offset_iter() {
            if matches!(
                event,
                Event::Start(Tag::Heading {
                    level: HeadingLevel::H2,
                    ..
                })
            ) && span.start > 0
            {
                ranges.push(span.start);
            }
        }
    }
    ranges.push(body.len());
    let root = path.parent().context("No document directory")?;
    let chapters: Vec<_> = ranges
        .windows(2)
        .enumerate()
        .map(|(i, r)| {
            let chapter_id = if i == 0 {
                id.to_string()
            } else {
                format!("{id}::section-{i}")
            };
            render(&chapter_id, "", &body[r[0]..r[1]], root, images)
        })
        .collect();
    let title = meta_string(&meta, "title");
    let author = meta_string(&meta, "authors");
    Ok((
        if title.is_empty() {
            chapters[0].title.clone()
        } else {
            title
        },
        if author.is_empty() {
            meta_string(&meta, "author")
        } else {
            author
        },
        chapters,
    ))
}

fn listed_files(root: &Path, summary: &Path) -> Result<Vec<(String, PathBuf)>> {
    let id = summary
        .strip_prefix(root)?
        .to_string_lossy()
        .replace(std::path::MAIN_SEPARATOR, "/");
    let md = fs::read_to_string(summary)?;
    let mut html = String::new();
    pulldown_cmark::html::push_html(&mut html, Parser::new(&md));
    let dom = scraper::Html::parse_fragment(&html);
    let mut files = Vec::new();
    let mut seen = HashSet::new();
    for a in dom.select(&scraper::Selector::parse("a[href]").unwrap()) {
        let href = a.value().attr("href").unwrap();
        let Some((relative, _)) = markup::target(&id, href) else {
            continue;
        };
        if !is_markdown(Path::new(&relative)) {
            continue;
        }
        let path = root
            .join(&relative)
            .canonicalize()
            .with_context(|| format!("Missing chapter {relative} in {}", summary.display()))?;
        ensure!(
            path.starts_with(root),
            "Chapter outside the Markdown book: {relative}"
        );
        if path != summary && seen.insert(path.clone()) {
            files.push((a.text().collect::<String>(), path));
        }
    }
    Ok(files)
}

fn is_markdown(path: &Path) -> bool {
    matches!(extension(path).as_str(), "md" | "markdown" | "mdown")
}
fn walk(dir: &Path, files: &mut Vec<(String, PathBuf)>) -> Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name();
        if name.to_string_lossy().starts_with('.') || name == "node_modules" || name == "target" {
            continue;
        }
        let kind = entry.file_type()?;
        if kind.is_dir() {
            walk(&entry.path(), files)?
        } else if kind.is_file()
            && is_markdown(&entry.path())
            && !crate::notes::is_notes_file(&entry.path())
        {
            files.push((String::new(), entry.path()))
        }
    }
    Ok(())
}

pub(super) fn folder(root: &Path, images: bool) -> Result<(String, String, Vec<Chapter>)> {
    let summary = [root.join("SUMMARY.md"), root.join("src/SUMMARY.md")]
        .into_iter()
        .find(|p| p.is_file());
    let files = if let Some(summary) = summary {
        listed_files(root, &summary)?
    } else {
        let mut files = Vec::new();
        walk(root, &mut files)?;
        files.sort_by(|a, b| a.1.cmp(&b.1));
        files
    };
    ensure!(
        !files.is_empty(),
        "No Markdown chapters found in {}",
        root.display()
    );
    let mut chapters = Vec::new();
    for (name, path) in files {
        let id = path
            .strip_prefix(root)?
            .to_string_lossy()
            .replace(std::path::MAIN_SEPARATOR, "/");
        let md = fs::read_to_string(&path)?.replace("\r\n", "\n");
        let (_, body) = frontmatter(&md);
        chapters.push(render(&id, &name, body, root, images));
    }
    Ok((
        root.file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .replace(['-', '_'], " "),
        String::new(),
        chapters,
    ))
}
