use super::*;
use crate::store::{Note, Position};
use std::path::Path;

fn quote(exact: &str, body: &str, place: &str) -> Quote {
    Quote {
        tag: "6f1c2a9e".into(),
        id: "urn:uuid:6f1c2a9e-0000".into(),
        exact: exact.into(),
        body: body.into(),
        place: place.into(),
    }
}

#[test]
fn the_link_prefers_doi_then_publisher_then_isbn_then_a_search() {
    let authors = vec!["Ada Finch".to_owned()];
    let all = Source::new(
        "The Garden",
        &authors,
        Some(2001),
        Some("10.1038/nature11421"),
        Some("9780140449136"),
        Some("https://example.org/garden"),
    );
    assert_eq!(all.link, "https://doi.org/10.1038/nature11421");
    let publisher = Source::new(
        "The Garden",
        &authors,
        None,
        None,
        Some("9780140449136"),
        Some("https://example.org/garden"),
    );
    assert_eq!(publisher.link, "https://example.org/garden");
    // An Open Library ISBN page is a catalogue, so the ISBN itself is used.
    let isbn = Source::new(
        "The Garden",
        &authors,
        None,
        None,
        Some("9780140449136"),
        Some("https://openlibrary.org/isbn/9780140449136"),
    );
    assert_eq!(isbn.link, "https://openlibrary.org/isbn/9780140449136");
    let neither = Source::new("The Garden", &authors, None, None, None, None);
    assert_eq!(
        neither.link,
        "https://openlibrary.org/search?q=The%20Garden%20Ada%20Finch"
    );
}

#[test]
fn authors_read_as_a_line() {
    let s = |names: &[&str]| {
        Source::new(
            "T",
            &names.iter().map(|n| n.to_string()).collect::<Vec<_>>(),
            None,
            None,
            None,
            None,
        )
        .authors
    };
    assert_eq!(s(&[]), "");
    assert_eq!(s(&["Ada Finch"]), "Ada Finch");
    assert_eq!(s(&["Ada Finch", "Tom Reed"]), "Ada Finch and Tom Reed");
    assert_eq!(s(&["A", "B", "C"]), "A, B and C");
    assert_eq!(s(&["A", "B", "C", "D"]), "A et al.");
    assert_eq!(split_authors("Finch, Ada"), vec!["Finch, Ada"]);
    assert_eq!(
        split_authors("Ada Finch; Tom Reed"),
        vec!["Ada Finch", "Tom Reed"]
    );
}

#[test]
fn one_note_carries_its_quote_comment_and_source() {
    let source = Source::new(
        "The Garden",
        &["Ada Finch".into()],
        Some(2001),
        None,
        Some("9780140449136"),
        None,
    );
    let shared = note(
        &source,
        &quote(
            "a garden is a slow argument with the weather",
            "Compare *chapter 5*.",
            "p. 12",
        ),
    );
    assert_eq!(
        shared.markdown,
        "> a garden is a slow argument with the weather\n\nCompare *chapter 5*.\n\n— *The Garden*, Ada Finch (2001), p. 12. [Get the book](https://openlibrary.org/isbn/9780140449136)\n"
    );
    assert_eq!(
        shared.html,
        "<blockquote><p>a garden is a slow argument with the weather</p></blockquote>\n<p>Compare <em>chapter 5</em>.</p>\n<p><small>— <em>The Garden</em>, Ada Finch (2001), p. 12. <a href=\"https://openlibrary.org/isbn/9780140449136\">Get the book</a></small></p>\n"
    );
    assert_eq!(shared.title, "From The Garden");
    assert_eq!(
        shared.description,
        "a garden is a slow argument with the weather"
    );
    assert!(!shared.markdown.contains("^6f1c2a9e"));
}

#[test]
fn a_bare_highlight_without_isbn_or_doi_links_to_a_search() {
    let source = Source::new(
        "Walden",
        &["Henry David Thoreau".into()],
        None,
        None,
        None,
        None,
    );
    let shared = note(&source, &quote("I went to the woods", "", "Where I Lived"));
    assert_eq!(
        shared.markdown,
        "> I went to the woods\n\n— *Walden*, Henry David Thoreau, Where I Lived. [Get the book](https://openlibrary.org/search?q=Walden%20Henry%20David%20Thoreau)\n"
    );
}

#[test]
fn markup_in_quotes_and_comments_is_shown_not_run() {
    let source = Source::new("A <b> & *c*", &[], None, None, None, None);
    let shared = note(
        &source,
        &quote(
            "1. first <script>x</script>\n# not a heading",
            "<img src=x> ok",
            "",
        ),
    );
    assert!(shared.html.contains("A &lt;b&gt; &amp; *c*"));
    assert!(shared.html.contains("&lt;script&gt;"));
    assert!(shared.html.contains("&lt;img src=x&gt; ok"));
    assert!(!shared.html.contains("<img"));
    assert!(
        shared
            .markdown
            .contains("> 1\\. first \\<script>x\\</script>\n>\n> \\# not a heading\n")
    );
    assert!(shared.markdown.contains("*A \\<b> & \\*c\\**"));
}

#[test]
fn a_books_notes_give_the_source_once_and_each_place() {
    let source = Source::new(
        "The Garden",
        &["Ada Finch".into()],
        None,
        Some("10.1/x"),
        None,
        None,
    );
    let quotes = vec![
        quote("first passage", "", "Spring"),
        quote("second passage\nsecond paragraph", "My **view**.", "p. 40"),
    ];
    let shared = notes(&source, &quotes);
    assert_eq!(
        shared.markdown,
        "# Notes on *The Garden*\n\n*The Garden*, Ada Finch. [Get the book](https://doi.org/10.1/x)\n\n> first passage\n>\n> — Spring\n\n> second passage\n>\n> second paragraph\n>\n> — p. 40\n\nMy **view**.\n"
    );
    assert!(
        shared
            .html
            .starts_with("<h1>Notes on <em>The Garden</em></h1>\n")
    );
    assert!(shared.html.contains("<blockquote><p>second passage</p><p>second paragraph</p><p><small>— p. 40</small></p></blockquote>\n<p>My <strong>view</strong>.</p>\n"));
    assert_eq!(shared.count, 2);
    assert_eq!(shared.title, "Notes on The Garden");
}

#[test]
fn a_long_quote_is_cut_short_for_a_preview() {
    let long = "word ".repeat(80);
    let p = preview(&long);
    assert!(p.ends_with('…'));
    assert!(p.chars().count() <= 201);
}

#[test]
fn quotes_come_in_book_order_with_tags_and_no_free_prose() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("garden.epub");
    std::fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/garden.epub"),
        &path,
    )
    .unwrap();
    let book = crate::book::load(&path).unwrap();
    let second = &book.chapters[1].id;
    let first = &book.chapters[0].id;
    let make = |chapter: &str, exact: &str, start: usize, body: &str| {
        Note::new(
            chapter.into(),
            exact.into(),
            String::new(),
            String::new(),
            start,
            start + exact.len(),
            body.into(),
        )
    };
    let made = vec![
        make(second, "later words", 5, "a later comment"),
        make(first, "middle words", 50, ""),
        make(first, "early words", 10, "an early comment"),
    ];
    let page = crate::store::sidecar_path(&book);
    crate::notes::save(
        &crate::notes::Doc::new(made, Position::default()),
        &crate::notes::Meta::of(&book),
        &page,
    )
    .unwrap();
    // Prose of the reader's own between notes never goes out.
    let mut text = std::fs::read_to_string(&page).unwrap();
    text.push_str("\n## My heading\n\nA private thought.\n");
    std::fs::write(&page, text).unwrap();

    let found = quotes(&book).unwrap();
    let words: Vec<&str> = found.iter().map(|q| q.exact.as_str()).collect();
    assert_eq!(words, ["early words", "middle words", "later words"]);
    assert_eq!(found[0].place, book.chapters[0].title);
    assert!(
        found
            .iter()
            .all(|q| q.tag.len() >= 6 && !q.tag.contains(':'))
    );
    let tag = found[1].tag.clone();
    assert_eq!(
        find(&found, &format!("^{tag}")).unwrap().exact,
        "middle words"
    );
    assert!(find(&found, "nonesuch").is_none());

    let source = Source::of(&book);
    assert_eq!(source.title, book.title);
    let shared = notes(&source, &found);
    assert!(!shared.markdown.contains("private thought"));
    assert!(!shared.markdown.contains("My heading"));
    assert!(shared.markdown.contains("an early comment"));
}

#[test]
fn a_library_record_gives_the_source() {
    let tmp = tempfile::tempdir().unwrap();
    let sources = tmp.path().join("sources");
    std::fs::create_dir_all(&sources).unwrap();
    let record = sources.join("garden.md");
    std::fs::write(
        &record,
        "---\ntype: leafdesk-source\nid: abc\ntitle: The Garden\nsource: file\nisbn: '9780140449136'\nauthors:\n- Ada Finch\n- Tom Reed\nyear: 2001\n---\n",
    )
    .unwrap();
    let citation = crate::library::capture::record_citation(&record).unwrap();
    assert_eq!(citation.authors, vec!["Ada Finch", "Tom Reed"]);
    assert_eq!(citation.year, Some(2001));
    assert_eq!(citation.isbn.as_deref(), Some("9780140449136"));
}
