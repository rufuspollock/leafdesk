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

mod hosting {
    use super::super::site::*;
    use super::*;

    fn shared(page: &str, at: u64, book: &str, note: Option<&str>) -> Event {
        Event::Shared(Shared {
            page: page.into(),
            url: format!("https://x/{page}"),
            at,
            book: book.into(),
            note: note.map(str::to_owned),
            count: 1,
            text: format!("text of {page}\n"),
        })
    }
    fn unshared(page: &str, at: u64) -> Event {
        Event::Unshared(Unshared {
            page: page.into(),
            at,
        })
    }

    #[test]
    fn the_newest_event_for_a_page_wins_whatever_the_line_order() {
        // As after a union merge: an older share line lands after the unshare.
        let events = vec![
            shared("n/a.md", 10, "B", Some("1")),
            unshared("n/a.md", 30),
            shared("n/a.md", 20, "B", Some("1")),
            shared("n/b.md", 5, "B", Some("2")),
            shared("n/b.md", 40, "B", Some("2")),
        ];
        let now = current(&events);
        assert_eq!(now.keys().collect::<Vec<_>>(), ["n/b.md"]);
        assert_eq!(now["n/b.md"].at, 40);
        assert!(page_for(&now, "B", Some("2")).is_some());
        assert!(page_for(&now, "B", Some("1")).is_none());
        assert!(page_for(&now, "B", None).is_none());
    }

    #[test]
    fn the_list_round_trips_and_skips_lines_it_does_not_know() {
        let tmp = tempfile::tempdir().unwrap();
        record(tmp.path(), &shared("n/a.md", 1, "B", Some("1"))).unwrap();
        std::fs::OpenOptions::new()
            .append(true)
            .open(tmp.path().join(LIST))
            .and_then(|mut f| std::io::Write::write_all(&mut f, b"{\"other\":1}\n"))
            .unwrap();
        record(tmp.path(), &unshared("n/a.md", 2)).unwrap();
        let read = events(tmp.path()).unwrap();
        assert_eq!(read.len(), 2);
        assert!(current(&read).is_empty());
        let line = std::fs::read_to_string(tmp.path().join(LIST)).unwrap();
        assert!(line.starts_with("{\"shared\":{\"page\":\"n/a.md\""));
    }

    #[test]
    fn page_names_are_short_and_unique() {
        // Another book's page, since taken down: its name is never reused.
        let events = vec![
            shared("b/the-garden.md", 1, "OTHER", None),
            unshared("b/the-garden.md", 2),
        ];
        let note = note_page(&Default::default());
        assert!(note.starts_with("n/") && note.ends_with(".md") && note.len() == 13);
        assert_eq!(
            book_page(&events, "The Garden", "MINE"),
            "b/the-garden-2.md"
        );
        assert_eq!(book_page(&events, "The Garden", "OTHER"), "b/the-garden.md");
        assert_eq!(
            book_page(&events, "Ça: 1177 B.C.!", "X"),
            "b/ca-1177-b-c.md"
        );
    }

    #[test]
    fn a_page_has_preview_front_matter_and_one_heading() {
        let source = Source::new("The Garden", &["Ada Finch".into()], None, None, None, None);
        let book = notes(&source, &[quote("a \"quoted\" line", "", "p. 1")]);
        let text = page_text(&book, true);
        assert!(text.starts_with(
            "---\ntitle: \"Notes on The Garden\"\ndescription: \"a \\\"quoted\\\" line\"\n---\n\n*The Garden*"
        ));
        assert!(!text.contains("# Notes on"));
        assert!(text.contains("leafdesk.app"));
        let one = page_text(&note(&source, &quote("x", "", "")), false);
        assert!(one.contains("title: \"From The Garden\""));
    }

    #[test]
    fn the_folder_holds_exactly_the_shared_pages_and_keeps_its_link() {
        let tmp = tempfile::tempdir().unwrap();
        let folder = tmp.path().join("site");
        std::fs::create_dir_all(folder.join("n")).unwrap();
        std::fs::write(folder.join(".flowershow"), "{}").unwrap();
        std::fs::write(folder.join("n/stale.md"), "old").unwrap();
        let events = vec![
            shared("n/a.md", 1, "B", Some("1")),
            shared("n/b.md", 1, "B", Some("2")),
            unshared("n/b.md", 2),
        ];
        let mut events = events;
        events.push(shared("b/garden.md", 3, "B", None));
        let pages = build(&folder, &events).unwrap();
        assert_eq!(pages, ["b/garden.md", "n/a.md"]);
        assert!(!folder.join("n/stale.md").exists());
        assert!(!folder.join("n/b.md").exists());
        assert_eq!(
            std::fs::read_to_string(folder.join("n/a.md")).unwrap(),
            "text of n/a.md\n"
        );
        assert!(folder.join(".flowershow").exists());
        assert_eq!(
            std::fs::read_to_string(folder.join("robots.txt")).unwrap(),
            "User-agent: *\nDisallow: /\n"
        );
        let config = std::fs::read_to_string(folder.join("config.json")).unwrap();
        assert!(
            config.contains("\"enableRss\": false") && config.contains("\"enableLlmsTxt\": false")
        );
        // A page must not lead to the others: no sidebar, search or breadcrumbs.
        let config: serde_json::Value = serde_json::from_str(&config).unwrap();
        assert_eq!(config["showSidebar"], false);
        assert_eq!(config["enableSearch"], false);
        assert_eq!(config["showBreadcrumbs"], false);
    }

    #[test]
    fn a_sync_that_would_drop_a_page_without_an_unshare_is_refused() {
        let tmp = tempfile::tempdir().unwrap();
        let folder = tmp.path().join("site");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(tmp.path().join("site.sent.json"), r#"["n/a.md","n/b.md"]"#).unwrap();
        // The list lost n/b.md (another Mac's lines not merged in yet).
        let lost = vec![shared("n/a.md", 1, "B", Some("1"))];
        let error = build(&folder, &lost).unwrap_err().to_string();
        assert!(error.contains("n/b.md"), "{error}");
        // Taken down on purpose: fine.
        let fine = vec![shared("n/a.md", 1, "B", Some("1")), unshared("n/b.md", 2)];
        assert_eq!(build(&folder, &fine).unwrap(), ["n/a.md"]);
    }

    #[test]
    fn a_bad_page_name_in_the_list_leaves_the_folder_alone() {
        let tmp = tempfile::tempdir().unwrap();
        let folder = tmp.path().join("site");
        std::fs::create_dir_all(folder.join("n")).unwrap();
        std::fs::write(folder.join("n/keep.md"), "kept").unwrap();
        for bad in ["n/../../x.md", "x/a.md", "n/a.txt"] {
            assert!(build(&folder, &[shared(bad, 1, "B", None)]).is_err());
        }
        assert!(folder.join("n/keep.md").exists());
    }

    #[test]
    fn shares_merge_by_union_in_a_git_library() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(tmp.path().join(".git")).unwrap();
        std::fs::write(tmp.path().join(".gitattributes"), "*.notes.md merge=union").unwrap();
        record(tmp.path(), &shared("n/a.md", 1, "B", Some("1"))).unwrap();
        record(tmp.path(), &unshared("n/a.md", 2)).unwrap();
        let rules = std::fs::read_to_string(tmp.path().join(".gitattributes")).unwrap();
        assert_eq!(rules.matches("shares.jsonl merge=union").count(), 1);
        assert!(rules.starts_with("*.notes.md merge=union\n"));
    }

    #[test]
    fn page_urls_drop_the_extension() {
        assert_eq!(
            page_url("https://leafdesk-notes-x.flowershow.me", "n/k3v9q2xa.md"),
            "https://leafdesk-notes-x.flowershow.me/n/k3v9q2xa"
        );
    }
}

/// Share and Unshare start to finish, with a stand-in `fl` that publishes nothing: it answers
/// `whoami`, notes each sync and the files it was handed, and links the folder to its site as
/// the real one does.
mod publishing {
    use super::super::site::*;
    use super::*;
    use std::path::PathBuf;
    use std::time::Duration;

    const FAKE_FL: &str = r#"#!/bin/sh
dir="${FL_DIR:-$(dirname "$0")}"
if [ "$1" = whoami ]; then
  if [ -f "$dir/signed-out" ]; then echo "Not authenticated"; exit 1; fi
  echo "Logged in as: tester"; exit 0
fi
echo "$@" >> "$dir/calls"
if [ -f "$dir/fail" ]; then echo "Error: no network" >&2; exit 1; fi
name=""; folder=""
while [ $# -gt 0 ]; do
  case "$1" in --name) name="$2"; shift ;; --*) ;; *) folder="$1" ;; esac
  shift
done
[ -f "$folder/.flowershow" ] || echo "{\"name\":\"$name\"}" > "$folder/.flowershow"
(cd "$folder" && find . -type f ! -name .flowershow | sort) > "$dir/sent"
echo '{"url":"https://test-site.example/"}'
"#;

    struct Mac {
        _tmp: tempfile::TempDir,
        bin: PathBuf,
        library: PathBuf,
    }

    impl Mac {
        /// A Mac whose library folder does not exist yet, as before anything was saved.
        fn new() -> Self {
            let tmp = tempfile::tempdir().unwrap();
            let bin = tmp.path().join("bin");
            std::fs::create_dir_all(&bin).unwrap();
            let fl = bin.join("fl");
            std::fs::write(&fl, FAKE_FL).unwrap();
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&fl, std::fs::Permissions::from_mode(0o755)).unwrap();
            }
            // Windows runs a script only by its extension; this one hands on to Git's sh.
            #[cfg(windows)]
            std::fs::write(
                bin.join("fl.cmd"),
                "@set \"FL_DIR=%~dp0.\"\r\n@sh \"%~dp0fl\" %*\r\n",
            )
            .unwrap();
            let library = tmp.path().join("data").join("Library");
            Self {
                _tmp: tmp,
                bin,
                library,
            }
        }
        fn fl(&self) -> PathBuf {
            self.bin.join(if cfg!(windows) { "fl.cmd" } else { "fl" })
        }
        fn share(&self, note: Option<&str>) -> anyhow::Result<Done> {
            let rendered = Rendered {
                markdown: "> At dawn the garden held its breath.\n\n— *A Small Garden*\n".into(),
                html: "<blockquote><p>At dawn</p></blockquote>".into(),
                title: "From A Small Garden".into(),
                description: "At dawn the garden held its breath.".into(),
                count: 1,
            };
            let book = super::super::site::Book {
                id: "urn:garden".into(),
                title: "A Small Garden".into(),
            };
            share_with(
                &self.fl(),
                Duration::ZERO,
                &self.library,
                "test-site",
                &book,
                &rendered,
                note,
            )
        }
        fn unshare(&self, page: &str) -> anyhow::Result<Done> {
            unshare_with(&self.fl(), &self.library, "test-site", page)
        }
        fn calls(&self) -> Vec<String> {
            std::fs::read_to_string(self.bin.join("calls"))
                .unwrap_or_default()
                .lines()
                .map(str::to_owned)
                .collect()
        }
        fn sent(&self) -> String {
            std::fs::read_to_string(self.bin.join("sent")).unwrap_or_default()
        }
        fn shares(&self) -> Vec<String> {
            current(&events(&self.library).unwrap())
                .into_keys()
                .collect()
        }
        fn folder(&self) -> PathBuf {
            folder(&self.library, "test-site")
        }
    }

    #[test]
    fn a_first_share_makes_the_site_records_the_share_and_keeps_the_link() {
        let mac = Mac::new();
        let done = mac.share(Some("aa11bb22")).unwrap();
        assert!(done.page.starts_with("n/") && done.page.ends_with(".md"));
        assert_eq!(
            done.url,
            format!(
                "https://test-site.example/{}",
                done.page.trim_end_matches(".md")
            )
        );
        // The first sync names the site; the page and the site's own files went.
        assert_eq!(mac.calls().len(), 1);
        assert!(mac.calls()[0].contains("--name test-site"));
        let sent = mac.sent();
        for file in [
            "./robots.txt",
            "./config.json",
            "./index.md",
            "./custom.css",
        ] {
            assert!(sent.contains(file), "{file} not sent: {sent}");
        }
        assert!(sent.contains(&format!("./{}", done.page)));
        // The list says so, and the site link is kept in the library for other Macs.
        assert_eq!(mac.shares(), [done.page.clone()]);
        assert!(mac.library.join("shares.test-site.flowershow").exists());
    }

    #[test]
    fn sharing_again_updates_the_same_site_and_the_same_page() {
        let mac = Mac::new();
        let first = mac.share(Some("aa11bb22")).unwrap();
        let again = mac.share(Some("aa11bb22")).unwrap();
        assert_eq!(first.page, again.page);
        let book = mac.share(None).unwrap();
        assert_eq!(book.page, "b/a-small-garden.md");
        let calls = mac.calls();
        assert_eq!(calls.len(), 3);
        assert!(calls[1..].iter().all(|c| !c.contains("--name")));
        assert_eq!(mac.shares().len(), 2);
        assert!(mac.sent().contains("./n/") && mac.sent().contains("./b/a-small-garden.md"));
    }

    #[test]
    fn unshare_takes_the_page_out_of_the_site_and_the_list() {
        let mac = Mac::new();
        let note = mac.share(Some("aa11bb22")).unwrap();
        let book = mac.share(None).unwrap();
        mac.unshare(&note.page).unwrap();
        assert_eq!(mac.shares(), [book.page.clone()]);
        assert!(!mac.sent().contains(&note.page));
        assert!(!mac.folder().join(&note.page).exists());
        assert!(mac.sent().contains(&book.page));
    }

    #[test]
    fn a_failed_publish_records_nothing_and_a_failed_unshare_keeps_the_page_listed() {
        let mac = Mac::new();
        std::fs::write(mac.bin.join("fail"), "").unwrap();
        let error = mac.share(Some("aa11bb22")).unwrap_err().to_string();
        assert!(
            error.contains("Flowershow did not take the page"),
            "{error}"
        );
        assert!(error.contains("no network"), "{error}");
        assert!(mac.shares().is_empty());

        std::fs::remove_file(mac.bin.join("fail")).unwrap();
        let note = mac.share(Some("aa11bb22")).unwrap();
        std::fs::write(mac.bin.join("fail"), "").unwrap();
        assert!(mac.unshare(&note.page).is_err());
        assert_eq!(mac.shares(), [note.page.clone()]);
    }

    #[test]
    fn sharing_when_signed_out_says_how_to_sign_in_and_sends_nothing() {
        let mac = Mac::new();
        std::fs::write(mac.bin.join("signed-out"), "").unwrap();
        let error = mac.share(Some("aa11bb22")).unwrap_err().to_string();
        assert!(error.contains("fl login"), "{error}");
        assert!(mac.calls().is_empty());
        assert!(mac.shares().is_empty());
    }

    #[test]
    fn a_second_mac_updates_the_same_site_and_keeps_the_first_macs_pages() {
        let first = Mac::new();
        let shared = first.share(Some("aa11bb22")).unwrap();
        // The second Mac has the synced library (list and site link) but no shares folder.
        let second = Mac::new();
        std::fs::create_dir_all(&second.library).unwrap();
        for file in ["shares.jsonl", "shares.test-site.flowershow"] {
            std::fs::copy(first.library.join(file), second.library.join(file)).unwrap();
        }
        let book = second.share(None).unwrap();
        let calls = second.calls();
        assert_eq!(calls.len(), 1);
        assert!(
            !calls[0].contains("--name"),
            "made a new site: {}",
            calls[0]
        );
        assert!(second.sent().contains(&shared.page));
        assert!(second.sent().contains(&book.page));
    }
}
