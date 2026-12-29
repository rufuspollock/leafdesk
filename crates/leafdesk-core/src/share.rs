//! A note, or a book's notes, made ready to give to someone else: rendered once as Markdown and
//! as HTML, always with its source (title, author, page or chapter) and a link to get the book.
//! Copy with source, share links and (later) quote cards all start here. A book's share holds
//! the tagged notes and their comments only, in book order, never the free prose of the notes
//! page, which may be private. See docs/plans/2026-12-24-sharing-notes.md.
use crate::book::Book;
use anyhow::{Context, Result};
use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};

pub mod site;
#[cfg(test)]
mod tests;

/// Where the notes come from, as the source line says it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Source {
    pub title: String,
    /// The authors as they are written in a line: "Ada Finch and Tom Reed".
    pub authors: String,
    pub year: Option<u64>,
    /// Where to get the book: its DOI or publisher's page, Open Library by ISBN, or a search.
    pub link: String,
}

/// One note as a share shows it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Quote {
    /// The note's block id on the notes page, or its id when it has none yet.
    pub tag: String,
    pub id: String,
    pub exact: String,
    /// The reader's comment, in Markdown. Empty for a bare highlight.
    pub body: String,
    /// Where in the book: "p. 12" for a page of a PDF, otherwise the chapter's title.
    pub place: String,
}

/// A share, ready to copy or publish.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rendered {
    pub markdown: String,
    /// A fragment (no `<html>` or `<body>`) for the clipboard or a page.
    pub html: String,
    /// A title for a page or a link preview.
    pub title: String,
    /// A line for a link preview: the quote, cut short.
    pub description: String,
    /// How many notes it holds.
    pub count: usize,
}

impl Source {
    /// A source from what is known of a work. `doi`, `isbn` and `url` lead to a copy, in that
    /// order; with none of them the link is a search on the title.
    pub fn new(
        title: &str,
        authors: &[String],
        year: Option<u64>,
        doi: Option<&str>,
        isbn: Option<&str>,
        url: Option<&str>,
    ) -> Self {
        let title = tidy(title);
        let authors = names(authors);
        let link = if let Some(doi) = doi.map(str::trim).filter(|d| !d.is_empty()) {
            let doi = doi
                .trim_start_matches("https://doi.org/")
                .trim_start_matches("doi:");
            format!("https://doi.org/{doi}")
        } else if let Some(url) = url.map(str::trim).filter(|u| publisher_page(u)) {
            url.to_owned()
        } else if let Some(isbn) = isbn.map(str::trim).filter(|i| !i.is_empty()) {
            format!("https://openlibrary.org/isbn/{isbn}")
        } else {
            let words = [title.as_str(), authors.as_str()]
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(" ");
            format!(
                "https://openlibrary.org/search?q={}",
                utf8_percent_encode(&words, NON_ALPHANUMERIC)
            )
        };
        Self {
            title,
            authors,
            year,
            link,
        }
    }

    /// The source of a book: its library record when it has one, otherwise what the file says.
    pub fn of(book: &Book) -> Self {
        // Our own record is the authority: the book's, or the library book a copy elsewhere
        // on disk folds onto, before what the file itself says.
        let record = crate::library::capture::managed_record(&book.path)
            .or_else(|| crate::library::index::twin_of(&book.path))
            .or_else(|| Some(book.path.clone()))
            .and_then(|p| crate::library::capture::record_citation(&p));
        match record {
            Some(c) => {
                let title = if c.title.trim().is_empty() {
                    &book.title
                } else {
                    &c.title
                };
                let authors = if c.authors.is_empty() {
                    split_authors(&book.author)
                } else {
                    c.authors.clone()
                };
                Self::new(
                    title,
                    &authors,
                    c.year,
                    c.doi.as_deref(),
                    c.isbn.as_deref(),
                    c.url.as_deref(),
                )
            }
            None => Self::new(
                &book.title,
                &split_authors(&book.author),
                None,
                None,
                None,
                None,
            ),
        }
    }

    /// "*The Garden*, Ada Finch (2001)" with the given place after it, in Markdown.
    fn line_markdown(&self, place: &str) -> String {
        let mut line = format!("*{}*", escape_markdown(&self.title));
        if !self.authors.is_empty() {
            line.push_str(&format!(", {}", escape_markdown(&self.authors)));
        }
        if let Some(year) = self.year {
            line.push_str(&format!(" ({year})"));
        }
        if !place.is_empty() {
            line.push_str(&format!(", {}", escape_markdown(place)));
        }
        format!("{line}. [Get the book]({})", self.link)
    }

    fn line_html(&self, place: &str) -> String {
        let mut line = format!("<em>{}</em>", escape_html(&self.title));
        if !self.authors.is_empty() {
            line.push_str(&format!(", {}", escape_html(&self.authors)));
        }
        if let Some(year) = self.year {
            line.push_str(&format!(" ({year})"));
        }
        if !place.is_empty() {
            line.push_str(&format!(", {}", escape_html(place)));
        }
        format!(
            "{line}. <a href=\"{}\">Get the book</a>",
            escape_html(&self.link)
        )
    }
}

/// A book's notes as shares show them, in book order.
pub fn quotes(book: &Book) -> Result<Vec<Quote>> {
    let page = crate::store::sidecar_path(book);
    let doc = crate::notes::load(&page)
        .with_context(|| format!("Couldn’t read the notes in {}", page.display()))?;
    let (notes, doc) = match doc {
        Some(doc) if !doc.notes.is_empty() => (doc.notes.clone(), Some(doc)),
        // A book whose notes are still in an older file.
        _ => (crate::store::State::load(book)?.notes, None),
    };
    let mut quotes = in_book_order(book, &notes);
    if let Some(doc) = doc {
        for quote in &mut quotes {
            if let Some(tag) = doc.tag(&quote.id) {
                quote.tag = tag.to_owned();
            }
        }
    }
    Ok(quotes)
}

/// Notes as shares show them, in book order. Their tags are their ids until the notes page
/// gives them block ids (see `quotes`).
pub fn in_book_order(book: &Book, notes: &[crate::store::Note]) -> Vec<Quote> {
    let chapter_index = |id: &str| book.chapters.iter().position(|c| c.id == id);
    let mut quotes: Vec<(usize, usize, Quote)> = notes
        .iter()
        .map(|note| {
            let index = chapter_index(&note.chapter);
            (
                index.unwrap_or(usize::MAX),
                note.start,
                Quote {
                    tag: note.id.clone(),
                    id: note.id.clone(),
                    exact: note.words(),
                    body: note.body.clone(),
                    place: index.map_or(String::new(), |i| place_in(book, i)),
                },
            )
        })
        .collect();
    quotes.sort_by_key(|(chapter, start, _)| (*chapter, *start));
    quotes.into_iter().map(|(_, _, q)| q).collect()
}

/// A passage that is not a note, such as a selection: its words and where it is.
pub fn passage(book: &Book, exact: &str, chapter: usize) -> Quote {
    Quote {
        exact: exact.to_owned(),
        place: if chapter < book.chapters.len() {
            place_in(book, chapter)
        } else {
            String::new()
        },
        ..Quote::default()
    }
}

/// Where chapter `index` is, as a source line says it.
pub fn place_in(book: &Book, index: usize) -> String {
    place(&book.chapters[index].title, index)
}

/// The note named by its block id or its id (the end of it will do).
pub fn find<'a>(quotes: &'a [Quote], name: &str) -> Option<&'a Quote> {
    let name = name.trim().trim_start_matches('^');
    quotes
        .iter()
        .find(|q| q.tag == name || q.id == name)
        .or_else(|| {
            let mut ends = quotes.iter().filter(|q| q.id.ends_with(name));
            ends.next()
                .filter(|_| ends.next().is_none() && name.len() >= 6)
        })
}

/// "Page 12" as "p. 12"; a chapter's own title as it is, or "chapter 3" for one without.
fn place(title: &str, index: usize) -> String {
    let title = tidy(title);
    if let Some(page) = title.strip_prefix("Page ") {
        format!("p. {page}")
    } else if title.is_empty() {
        format!("chapter {}", index + 1)
    } else {
        title
    }
}

/// One note: the quote, the comment, and the source line with its place.
pub fn note(source: &Source, quote: &Quote) -> Rendered {
    let mut markdown = quote_markdown(&quote.exact);
    let mut html = quote_html(&quote.exact, None);
    if !quote.body.trim().is_empty() {
        markdown.push_str(&format!("\n{}\n", quote.body.trim()));
        html.push_str(&comment_html(&quote.body));
    }
    markdown.push_str(&format!("\n— {}\n", source.line_markdown(&quote.place)));
    html.push_str(&format!(
        "<p><small>— {}</small></p>\n",
        source.line_html(&quote.place)
    ));
    Rendered {
        markdown,
        html,
        title: format!("From {}", source.title),
        description: preview(&quote.exact),
        count: 1,
    }
}

/// A book's notes: a title, the source once, then each quote with its place and comment.
pub fn notes(source: &Source, quotes: &[Quote]) -> Rendered {
    let title = format!("Notes on {}", source.title);
    let mut markdown = format!(
        "# Notes on *{}*\n\n{}\n",
        escape_markdown(&source.title),
        source.line_markdown("")
    );
    let mut html = format!(
        "<h1>Notes on <em>{}</em></h1>\n<p><small>{}</small></p>\n",
        escape_html(&source.title),
        source.line_html("")
    );
    for quote in quotes {
        markdown.push('\n');
        markdown.push_str(&quote_markdown(&quote.exact));
        if !quote.place.is_empty() {
            markdown.push_str(&format!(">\n> — {}\n", escape_markdown(&quote.place)));
        }
        html.push_str(&quote_html(
            &quote.exact,
            Some(&quote.place).filter(|p| !p.is_empty()),
        ));
        if !quote.body.trim().is_empty() {
            markdown.push_str(&format!("\n{}\n", quote.body.trim()));
            html.push_str(&comment_html(&quote.body));
        }
    }
    Rendered {
        markdown,
        html,
        title,
        description: quotes
            .first()
            .map_or_else(String::new, |q| preview(&q.exact)),
        count: quotes.len(),
    }
}

/// The quote as a Markdown block quote, paragraph breaks kept.
fn quote_markdown(exact: &str) -> String {
    paragraphs(exact)
        .iter()
        .map(|p| format!("> {}\n", escape_markdown_block(p)))
        .collect::<Vec<_>>()
        .join(">\n")
}

fn quote_html(exact: &str, place: Option<&String>) -> String {
    let mut out = String::from("<blockquote>");
    for p in paragraphs(exact) {
        out.push_str(&format!("<p>{}</p>", escape_html(&p)));
    }
    if let Some(place) = place {
        out.push_str(&format!("<p><small>— {}</small></p>", escape_html(place)));
    }
    out.push_str("</blockquote>\n");
    out
}

/// The comment's Markdown as HTML, with any raw HTML in it shown as text.
fn comment_html(body: &str) -> String {
    use pulldown_cmark::{Event, Options, Parser, html};
    let events = Parser::new_ext(body.trim(), Options::ENABLE_STRIKETHROUGH).map(|e| match e {
        Event::Html(t) | Event::InlineHtml(t) => Event::Text(t),
        other => other,
    });
    let mut out = String::new();
    html::push_html(&mut out, events);
    out
}

/// The quote's paragraphs: lines with a blank line between them, each run together.
fn paragraphs(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = Vec::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            if !current.is_empty() {
                out.push(current.join(" "));
                current.clear();
            }
        } else {
            current.push(line.trim());
        }
    }
    if !current.is_empty() {
        out.push(current.join(" "));
    }
    // A highlight across paragraphs is often kept as one line per paragraph.
    if out.len() == 1 && text.trim().contains('\n') {
        return text
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(str::to_owned)
            .collect();
    }
    out
}

/// A line for a link preview: the quote's words, cut at about 200 characters.
fn preview(exact: &str) -> String {
    let words = tidy(exact);
    if words.chars().count() <= 200 {
        return words;
    }
    let mut cut: String = words.chars().take(200).collect();
    if let Some(space) = cut.rfind(' ') {
        cut.truncate(space);
    }
    format!("{}…", cut.trim_end_matches([',', ';', ':', '.']))
}

fn tidy(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// "Ada Finch; Tom Reed" or "Ada Finch, Tom Reed" as a list. A single "Finch, Ada" stays whole.
fn split_authors(author: &str) -> Vec<String> {
    let author = tidy(author);
    if author.is_empty() {
        return Vec::new();
    }
    let parts: Vec<String> = if author.contains(';') {
        author.split(';').map(|s| s.trim().to_owned()).collect()
    } else if author.contains(" and ") || author.contains(" & ") {
        author
            .replace(" & ", " and ")
            .split(" and ")
            .flat_map(|s| s.split(", "))
            .map(|s| s.trim().to_owned())
            .collect()
    } else {
        vec![author]
    };
    parts.into_iter().filter(|s| !s.is_empty()).collect()
}

/// Names as a line: "A", "A and B", "A, B and C", and "A et al." for more than three.
fn names(authors: &[String]) -> String {
    let authors: Vec<String> = authors
        .iter()
        .map(|a| tidy(a))
        .filter(|a| !a.is_empty())
        .collect();
    match authors.as_slice() {
        [] => String::new(),
        [one] => one.clone(),
        [a, b] => format!("{a} and {b}"),
        [a, b, c] => format!("{a}, {b} and {c}"),
        [a, ..] => format!("{a} et al."),
    }
}

/// A web page that is the work itself or its publisher's, not a catalogue search.
fn publisher_page(url: &str) -> bool {
    crate::library::capture::web_url(url).is_some_and(|u| {
        !matches!(
            u.host_str(),
            Some("openlibrary.org" | "www.openlibrary.org")
        ) || u.path().starts_with("/works/")
            || u.path().starts_with("/books/")
    })
}

fn escape_html(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Text inside a line of Markdown, so `*`, `_` and brackets show as themselves.
fn escape_markdown(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if matches!(c, '\\' | '*' | '_' | '[' | ']' | '`' | '<') {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// A quote's paragraph, which must not start a heading or a list inside the block quote.
fn escape_markdown_block(text: &str) -> String {
    let text = escape_markdown(text);
    if let Some((n, rest)) = text.split_once(". ")
        && !n.is_empty()
        && n.chars().all(|c| c.is_ascii_digit())
    {
        return format!("{n}\\. {rest}");
    }
    if text.starts_with(['#', '-', '+', '>', '=']) {
        format!("\\{text}")
    } else {
        text
    }
}
