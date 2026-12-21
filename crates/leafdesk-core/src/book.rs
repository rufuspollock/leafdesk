use anyhow::{Context, Result, bail, ensure};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

mod epub;
pub mod find;
pub use epub::cover_metadata;
pub use markup::target as member_path;
mod markdown;
mod markup;
#[cfg(target_os = "macos")]
mod pdf;
#[cfg(not(target_os = "macos"))]
#[path = "book/pdf_portable.rs"]
mod pdf;
#[cfg(test)]
mod tests;

#[derive(Clone, Debug)]
pub struct Book {
    pub path: PathBuf,
    pub title: String,
    pub author: String,
    pub chapters: Vec<Chapter>,
    pub id: String,
    pub format: String,
    /// The book's own table of contents. Empty when it has none worth using, and the chapters
    /// stand in for it.
    pub contents: Vec<Entry>,
}

/// A line of the book's table of contents.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Entry {
    pub title: String,
    /// Which chapter it opens, and where in it when not at the top.
    pub chapter: usize,
    pub fragment: String,
    /// How far in it is set: 0 for a part, 1 for a chapter of that part.
    pub depth: usize,
}

#[derive(Clone, Debug)]
pub struct Chapter {
    pub id: String,
    pub title: String,
    pub html: String,
    pub text: String,
    /// A file that carries on the chapter before it, whose title it shares.
    pub continued: bool,
}

pub fn load(path: &Path) -> Result<Book> {
    open(path, true, true)
}
pub fn load_for_search(path: &Path) -> Result<Book> {
    open(path, false, true)
}

pub fn load_for_reader(path: &Path) -> Result<Book> {
    open(path, true, false)
}

pub fn pdf_page_html(book: &Book, index: usize) -> Result<String> {
    pdf::page_html(book, index)
}

/// The text of a PDF's pages, which reading it page by page leaves out.
pub fn pdf_text(path: &Path) -> Result<Vec<String>> {
    let (_, _, pages) = pdf::read(path, true)?;
    Ok(pages.into_iter().map(|page| page.text).collect())
}

fn open(path: &Path, images: bool, extract_pdf_text: bool) -> Result<Book> {
    let path = path
        .canonicalize()
        .with_context(|| format!("Cannot open {}", path.display()))?;
    let ext = extension(&path);
    let mut contents = Vec::new();
    let (format, title, author, chapters) = if path.is_dir() {
        let (title, author, chapters) = markdown::folder(&path, images)?;
        ("Markdown", title, author, chapters)
    } else {
        match ext.as_str() {
            "epub" => {
                let (title, author, chapters, entries) = epub::read(&path, images)?;
                contents = entries;
                ("EPUB", title, author, chapters)
            }
            "md" | "markdown" | "mdown" => {
                let (title, author, chapters) = markdown::single(&path, images)?;
                ("Markdown", title, author, chapters)
            }
            "pdf" => {
                let (title, author, chapters) = pdf::read(&path, extract_pdf_text)?;
                ("PDF", title, author, chapters)
            }
            _ => bail!(
                "Choose an EPUB, Markdown document, text-backed PDF, or Markdown book folder."
            ),
        }
    };
    ensure!(!chapters.is_empty(), "This book has no readable chapters");
    let mut digest = Sha256::new();
    if format == "PDF" {
        std::io::copy(&mut std::fs::File::open(&path)?, &mut digest)?;
    } else {
        for chapter in &chapters {
            for s in [&chapter.id, &chapter.text] {
                digest.update((s.len() as u64).to_le_bytes());
                digest.update(s);
            }
        }
    }
    Ok(Book {
        path,
        title,
        author,
        chapters,
        id: format!("{:x}", digest.finalize()),
        format: format.to_owned(),
        contents,
    })
}

fn extension(path: &Path) -> String {
    path.extension()
        .and_then(|s| s.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase()
}
fn file_title(path: &Path) -> String {
    path.file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .replace(['_', '-'], " ")
}
pub fn to_markdown(book: &Book) -> String {
    let mut out = format!("# {}\n\n", book.title);
    if !book.author.is_empty() {
        out.push_str(&format!("{}\n\n", book.author));
    }
    for chapter in &book.chapters {
        out.push_str(&markup::markdown_export(chapter));
        out.push_str("\n\n");
    }
    out
}
