use anyhow::{Context, Result, bail, ensure};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

mod epub;
mod markdown;
mod markup;
#[cfg(target_os = "macos")]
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
}

#[derive(Clone, Debug)]
pub struct Chapter {
    pub id: String,
    pub title: String,
    pub html: String,
    pub text: String,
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
    #[cfg(target_os = "macos")]
    {
        pdf::page_html(book, index)
    }
    #[cfg(not(target_os = "macos"))]
    {
        Ok(book
            .chapters
            .get(index)
            .context("Invalid PDF page")?
            .html
            .clone())
    }
}

fn open(path: &Path, images: bool, extract_pdf_text: bool) -> Result<Book> {
    let path = path
        .canonicalize()
        .with_context(|| format!("Cannot open {}", path.display()))?;
    let ext = extension(&path);
    let (format, title, author, chapters) = if path.is_dir() {
        let (title, author, chapters) = markdown::folder(&path, images)?;
        ("Markdown", title, author, chapters)
    } else {
        match ext.as_str() {
            "epub" => {
                let (title, author, chapters) = epub::read(&path, images)?;
                ("EPUB", title, author, chapters)
            }
            "md" | "markdown" | "mdown" => {
                let (title, author, chapters) = markdown::single(&path, images)?;
                ("Markdown", title, author, chapters)
            }
            "pdf" => {
                #[cfg(target_os = "macos")]
                let (title, author, chapters) = pdf::read(&path, extract_pdf_text)?;
                #[cfg(not(target_os = "macos"))]
                let (title, author, chapters) = {
                    let _ = extract_pdf_text;
                    (file_title(&path), String::new(), pdf_pages(&path)?)
                };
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

#[cfg(not(target_os = "macos"))]
fn pdf_pages(path: &Path) -> Result<Vec<Chapter>> {
    let mut result = None;
    // GUI processes launched by Finder do not inherit Homebrew's PATH.
    for bin in [
        "pdftotext",
        "/opt/homebrew/bin/pdftotext",
        "/usr/local/bin/pdftotext",
    ] {
        match std::process::Command::new(bin)
            .args(["-enc", "UTF-8"])
            .arg(path)
            .arg("-")
            .output()
        {
            Ok(output) => {
                result = Some(output);
                break;
            }
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => continue,
            Err(err) => return Err(err.into()),
        }
    }
    let output =
        result.context("PDF reading requires Poppler. Install it with brew install poppler.")?;
    ensure!(
        output.status.success(),
        "Could not read this PDF: {}",
        String::from_utf8_lossy(&output.stderr).trim()
    );
    let content = String::from_utf8(output.stdout)?;
    let pages: Vec<_> = content
        .trim_end_matches('\x0c')
        .split('\x0c')
        .enumerate()
        .map(|(i, page)| {
            let text = page.trim().to_owned();
            let html = text
                .split("\n\n")
                .filter(|p| !p.trim().is_empty())
                .map(|p| {
                    format!(
                        "<p>{}</p>",
                        markup::escape(&p.split_whitespace().collect::<Vec<_>>().join(" "))
                    )
                })
                .collect();
            Chapter {
                id: format!("page-{}", i + 1),
                title: format!("Page {}", i + 1),
                html,
                text,
            }
        })
        .collect();
    ensure!(
        pages.iter().any(|page| !page.text.is_empty()),
        "This PDF contains no extractable text. Scanned pages require OCR."
    );
    Ok(pages)
}
