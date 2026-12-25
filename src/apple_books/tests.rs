use super::*;

/// A small Apple Books data folder: the two databases, with only the columns the import reads.
struct Apple {
    dir: PathBuf,
}

impl Apple {
    fn new(dir: &Path) -> Self {
        fs::create_dir_all(dir.join("AEAnnotation")).unwrap();
        fs::create_dir_all(dir.join("BKLibrary")).unwrap();
        let a = Connection::open(dir.join("AEAnnotation/AEAnnotation_v1_local.sqlite")).unwrap();
        a.execute_batch(
            "CREATE TABLE ZAEANNOTATION (Z_PK INTEGER PRIMARY KEY, ZANNOTATIONDELETED INTEGER,
                ZANNOTATIONSTYLE INTEGER, ZANNOTATIONTYPE INTEGER, ZPLLOCATIONRANGESTART INTEGER,
                ZANNOTATIONCREATIONDATE TIMESTAMP, ZANNOTATIONMODIFICATIONDATE TIMESTAMP,
                ZANNOTATIONASSETID VARCHAR, ZANNOTATIONLOCATION VARCHAR, ZANNOTATIONNOTE VARCHAR,
                ZANNOTATIONSELECTEDTEXT VARCHAR, ZANNOTATIONREPRESENTATIVETEXT VARCHAR,
                ZANNOTATIONUUID VARCHAR);",
        )
        .unwrap();
        let b = Connection::open(dir.join("BKLibrary/BKLibrary-1-1.sqlite")).unwrap();
        b.execute_batch(
            "CREATE TABLE ZBKLIBRARYASSET (Z_PK INTEGER PRIMARY KEY, ZASSETID VARCHAR,
                ZTITLE VARCHAR, ZAUTHOR VARCHAR, ZEPUBID VARCHAR, ZPATH VARCHAR, ZSTOREID VARCHAR);",
        )
        .unwrap();
        Self { dir: dir.into() }
    }
    fn book(
        &self,
        asset: &str,
        title: &str,
        author: &str,
        epub_id: &str,
        path: &Path,
        store: &str,
    ) {
        Connection::open(self.dir.join("BKLibrary/BKLibrary-1-1.sqlite"))
            .unwrap()
            .execute(
                "INSERT INTO ZBKLIBRARYASSET (ZASSETID, ZTITLE, ZAUTHOR, ZEPUBID, ZPATH, ZSTOREID)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                rusqlite::params![asset, title, author, epub_id, path.to_string_lossy(), store],
            )
            .unwrap();
    }
    fn highlight(&self, asset: &str, uuid: &str, cfi: &str, text: &str, note: &str) {
        self.row(asset, uuid, cfi, text, "", note, 2, false);
    }
    #[allow(clippy::too_many_arguments)]
    fn row(
        &self,
        asset: &str,
        uuid: &str,
        cfi: &str,
        text: &str,
        context: &str,
        note: &str,
        kind: i64,
        deleted: bool,
    ) {
        Connection::open(self.dir.join("AEAnnotation/AEAnnotation_v1_local.sqlite"))
            .unwrap()
            .execute(
                "INSERT INTO ZAEANNOTATION (ZANNOTATIONDELETED, ZANNOTATIONSTYLE, ZANNOTATIONTYPE,
                    ZPLLOCATIONRANGESTART, ZANNOTATIONASSETID, ZANNOTATIONLOCATION,
                    ZANNOTATIONNOTE, ZANNOTATIONSELECTEDTEXT, ZANNOTATIONREPRESENTATIVETEXT,
                    ZANNOTATIONUUID, ZANNOTATIONCREATIONDATE)
                 VALUES (?1, 3, ?2, 0, ?3, ?4, ?5, ?6, ?7, ?8, 817081060.25)",
                rusqlite::params![deleted as i64, kind, asset, cfi, note, text, context, uuid],
            )
            .unwrap();
    }
}

/// An EPUB unpacked into a folder, as Apple Books keeps books added from files.
fn unpacked(dir: &Path, title: &str, isbn: &str, chapters: &[&str]) {
    fs::create_dir_all(dir.join("META-INF")).unwrap();
    fs::create_dir_all(dir.join("OEBPS")).unwrap();
    fs::write(dir.join("mimetype"), "application/epub+zip").unwrap();
    fs::write(
        dir.join("META-INF/container.xml"),
        r#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#,
    )
    .unwrap();
    let mut manifest = String::new();
    let mut spine = String::new();
    for (i, body) in chapters.iter().enumerate() {
        manifest.push_str(&format!(
            r#"<item id="c{i}" href="ch{i}.xhtml" media-type="application/xhtml+xml"/>"#
        ));
        spine.push_str(&format!(r#"<itemref idref="c{i}"/>"#));
        fs::write(
            dir.join(format!("OEBPS/ch{i}.xhtml")),
            format!(
                r#"<?xml version="1.0"?><html xmlns="http://www.w3.org/1999/xhtml"><head><title>c</title></head><body><p>{body}</p></body></html>"#
            ),
        )
        .unwrap();
    }
    fs::write(
        dir.join("OEBPS/content.opf"),
        format!(
            r#"<?xml version="1.0"?><package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="id"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:title>{title}</dc:title><dc:creator>A. Writer</dc:creator><dc:identifier id="id">urn:isbn:{isbn}</dc:identifier></metadata><manifest>{manifest}</manifest><spine>{spine}</spine></package>"#
        ),
    )
    .unwrap();
}

/// Every file under a folder with its contents, to show a second run changed nothing.
fn snapshot(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut out = BTreeMap::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in fs::read_dir(&d).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if !e.file_name().to_string_lossy().starts_with('.') {
                out.insert(p.clone(), fs::read(&p).unwrap());
            }
        }
    }
    out
}

#[test]
fn isbns_and_titles_normalise() {
    assert_eq!(
        isbn13("urn:isbn:978-0-8348-2108-8").as_deref(),
        Some("9780834821088")
    );
    assert_eq!(isbn13("0834821087").as_deref(), Some("9780834821088"));
    assert_eq!(
        isbn13("ISBN: 978-0-8348-2108-8").as_deref(),
        Some("9780834821088")
    );
    assert_eq!(isbn13("9780834821089"), None, "wrong check digit");
    assert_eq!(isbn13("5704413"), None);
    assert_eq!(isbn13("e6f602ba-0df5-4c50-b3a6-f7c0f866dccc"), None);

    assert_eq!(title_keys("[Asian Saga 01]• Shogun").0, vec!["shogun"]);
    assert_eq!(
        title_keys("The Innovator's Dilemma: When New (Management of Innovation)").1,
        vec!["the", "innovator", "s", "dilemma"]
    );
}

#[test]
fn cfi_names_the_chapter() {
    let p = Package {
        spine: vec![
            ("a".into(), "OEBPS/a.xhtml".into()),
            ("b".into(), "OEBPS/b.xhtml".into()),
        ],
        isbns: vec![],
    };
    assert_eq!(
        cfi_chapter("epubcfi(/6/4[b]!/4/2,/1:0,/1:5)", &p).as_deref(),
        Some("OEBPS/b.xhtml")
    );
    assert_eq!(
        cfi_chapter("epubcfi(/6/2!/4/2,/1:0,/1:5)", &p).as_deref(),
        Some("OEBPS/a.xhtml")
    );
    assert_eq!(cfi_chapter("nonsense", &p), None);
}

#[test]
fn packing_is_the_same_bytes_each_time() {
    let tmp = tempfile::tempdir().unwrap();
    let book = tmp.path().join("Book.epub");
    unpacked(&book, "Book", "9780000000002", &["one", "two"]);
    pack(&book, &tmp.path().join("a.epub")).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(1100));
    pack(&book, &tmp.path().join("b.epub")).unwrap();
    assert_eq!(
        fs::read(tmp.path().join("a.epub")).unwrap(),
        fs::read(tmp.path().join("b.epub")).unwrap()
    );
}

fn record(
    stem: &str,
    title: &str,
    authors: &[&str],
    isbn: &str,
    attachment: Option<&str>,
) -> Record {
    Record {
        stem: stem.into(),
        title: title.into(),
        authors: author_words(&authors.join("; ")),
        isbns: isbn13(isbn).into_iter().collect(),
        attachment: attachment.map(str::to_owned),
        asset: None,
    }
}
fn work(title: &str, author: &str) -> Work {
    Work {
        asset: "A".into(),
        title: title.into(),
        author: author.into(),
        epub_id: String::new(),
        path: None,
        store: false,
        highlights: vec![],
    }
}

#[test]
fn matching_guesses_well_and_not_too_far() {
    let library = vec![
        record(
            "gift",
            "The Gift: How the Creative Spirit Transforms the World",
            &["Lewis Hyde"],
            "",
            Some("gift.epub"),
        ),
        record(
            "ses",
            "Sex, Ecology, Spirituality The Spirit of Evolution, Second Edition.",
            &["Ken Wilber"],
            "978-0-8348-2108-8",
            Some("ses.epub"),
        ),
        record(
            "china",
            "China: A New History",
            &["John King Fairbank"],
            "",
            Some("china.pdf"),
        ),
        record("chinatown", "Chinatown", &[], "", None),
        record(
            "kennedy",
            "Profiles in Courage",
            &["John F. Kennedy"],
            "",
            None,
        ),
        record("quakers", "The Quakers", &[], "", None),
    ];
    let stem = |w: &Work, isbns: &[&str]| {
        let isbns: Vec<String> = isbns.iter().filter_map(|i| isbn13(i)).collect();
        guess(w, &isbns, &library).map(|(r, via)| (r.stem.clone(), via))
    };
    // A shorter main title and an author in common, whatever the order of the name.
    assert_eq!(
        stem(
            &work(
                "The Gift: Creativity and the Artist in the Modern World",
                "Hyde, Lewis"
            ),
            &[]
        ),
        Some(("gift".into(), Via::Title))
    );
    // ISBN first.
    assert_eq!(
        stem(&work("Something Else", ""), &["9780834821088"]),
        Some(("ses".into(), Via::Isbn))
    );
    // Same title, author unrelated: no match. "Ken" is not "Kennedy".
    assert_eq!(stem(&work("China", "John Keay"), &[]), None);
    assert_eq!(stem(&work("Profiles", "Ken Wilber"), &[]), None);
    // No word-prefix inside a word.
    assert_eq!(stem(&work("China", ""), &[]), None);
    assert_eq!(
        author_words("Thoreau, Henry; Shanley, J. Lyndon"),
        HashSet::from(["thoreau".into(), "shanley".into()])
    );
    assert_eq!(author_words("Ken Wilber"), HashSet::from(["wilber".into()]));
    // No author anywhere: only the whole title, of two words or more.
    assert_eq!(
        stem(&work("The Quakers", "UnknownAuthor"), &[]),
        Some(("quakers".into(), Via::Title))
    );
}

/// The library folder and the data folder of a small Apple Books.
struct Setup {
    _tmp: tempfile::TempDir,
    root: PathBuf,
    apple: Apple,
    books: PathBuf,
}
fn setup() -> Setup {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("library");
    fs::create_dir_all(&root).unwrap();
    let apple = Apple::new(&tmp.path().join("apple"));
    let books = tmp.path().join("books");
    fs::create_dir_all(&books).unwrap();
    Setup {
        root,
        apple,
        books,
        _tmp: tmp,
    }
}
fn run_import(s: &Setup) -> Report {
    let source = read(&s.apple.dir).unwrap();
    import(&source, &s.root).unwrap()
}
fn notes_of(record: &Path) -> String {
    fs::read_to_string(record.with_extension("notes.md")).unwrap_or_default()
}
fn locators_of(record: &Path) -> String {
    fs::read_to_string(record.with_extension("notes.jsonl")).unwrap_or_default()
}
fn only_record(root: &Path) -> PathBuf {
    let found: Vec<PathBuf> = fs::read_dir(root.join("sources"))
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.extension().is_some_and(|e| e == "md") && !p.to_string_lossy().ends_with(".notes.md")
        })
        .collect();
    assert_eq!(found.len(), 1, "{found:?}");
    found[0].clone()
}

const GARDEN: [&str; 2] = [
    "The garden was quiet. A garden is a slow argument with the weather, she said.",
    "Later came the birches. The pale birches stood. Again the pale birches stood by the gate.",
];

#[test]
fn a_book_the_library_lacks_comes_in_with_its_highlights_once() {
    let s = setup();
    let book = s.books.join("Garden.epub");
    unpacked(&book, "The Garden", "9780000000002", &GARDEN);
    s.apple
        .book("A1", "The Garden", "Ann Gardener", "x-1", &book, "");
    s.apple.highlight(
        "A1",
        "U1",
        "epubcfi(/6/2[c0]!/4/2,/1:21,/1:66)",
        "a slow argument with the weather",
        "Lovely.",
    );
    // A repeated phrase, told apart by the sentence around it.
    s.apple.row(
        "A1",
        "U2",
        "epubcfi(/6/4[c1]!/4/2,/1:0,/1:5)",
        "pale birches",
        "Again the pale birches stood by the gate.",
        "",
        2,
        false,
    );
    s.apple.highlight(
        "A1",
        "U3",
        "epubcfi(/6/4[c1]!/4/2,/1:0,/1:5)",
        "words that are not in the book",
        "Kept anyway.",
    );
    // Deleted rows, bookmarks and empty rows are left out.
    s.apple.row("A1", "U4", "", "deleted", "", "", 2, true);
    s.apple.row("A1", "U5", "", "", "", "", 2, false);
    s.apple.row("A1", "U6", "", "bookmark", "", "", 1, false);
    let apple_before = snapshot(&s.apple.dir);

    let report = run_import(&s);
    assert_eq!((report.books, report.highlights, report.added), (1, 3, 1));
    assert_eq!((report.placed, report.quoted), (2, 1));
    let record = only_record(&s.root);
    let text = fs::read_to_string(&record).unwrap();
    assert!(text.contains("apple_books: A1"), "{text}");
    assert!(
        text.contains("isbn: '9780000000002'")
            || text.contains("isbn: \"9780000000002\"")
            || text.contains("isbn: 9780000000002"),
        "{text}"
    );
    assert!(
        text.contains(
            "## Highlights from Apple Books\n\n> words that are not in the book\n\nKept anyway."
        ),
        "{text}"
    );
    let notes = notes_of(&record);
    assert!(
        notes.contains("> a slow argument with the weather"),
        "{notes}"
    );
    assert!(notes.contains("Lovely."), "{notes}");
    // Offsets are those of the chapter text: the second "pale birches", not the first.
    let file = s
        .root
        .join("files")
        .join(record.with_extension("epub").file_name().unwrap());
    let loaded = crate::book::load_for_search(&file).unwrap();
    let shown: Vec<char> = crate::zotero::shown_text(&loaded.chapters[1].html)
        .chars()
        .collect();
    let second = shown
        .iter()
        .collect::<String>()
        .rfind("pale birches")
        .unwrap();
    let second = shown.iter().collect::<String>()[..second].chars().count();
    let locators = locators_of(&record);
    assert!(
        locators.contains(&format!("\"start\":{second},")),
        "{locators}"
    );
    assert!(
        locators.contains("\"chapter\":\"OEBPS/ch1.xhtml\""),
        "{locators}"
    );

    // A second run changes nothing at all, and Apple's folder was never touched.
    let before = snapshot(&s.root);
    let again = run_import(&s);
    assert_eq!(
        (again.placed, again.quoted, again.added, again.earlier),
        (0, 0, 0, 3)
    );
    assert_eq!(before, snapshot(&s.root));
    assert_eq!(apple_before, snapshot(&s.apple.dir));

    // Highlights that came across before dates were kept are given theirs, and only that.
    let path = record.with_extension("notes.jsonl");
    let dated = fs::read_to_string(&path).unwrap();
    let date = ",\"created\":\"2026-11-22T22:57:40Z\"";
    assert_eq!(dated.matches(date).count(), 2, "{dated}");
    fs::write(&path, dated.replace(date, "")).unwrap();
    assert_eq!(run_import(&s).dated, 2);
    assert_eq!(before, snapshot(&s.root));

    // Without the ledger the record is found again by its id, and nothing is doubled.
    fs::remove_file(s.root.join(LEDGER)).unwrap();
    run_import(&s);
    assert_eq!(only_record(&s.root), record);
    assert_eq!(notes_of(&record).matches("slow argument").count(), 1);
    assert_eq!(
        fs::read_to_string(&record)
            .unwrap()
            .matches("Kept anyway.")
            .count(),
        1
    );
}

#[test]
fn deleted_notes_stay_deleted_and_new_highlights_come_alone() {
    let s = setup();
    let book = s.books.join("Garden.epub");
    unpacked(&book, "The Garden", "9780000000002", &GARDEN);
    s.apple
        .book("A1", "The Garden", "Ann Gardener", "", &book, "");
    s.apple.highlight(
        "A1",
        "U1",
        "epubcfi(/6/2[c0]!/4)",
        "a slow argument with the weather",
        "",
    );
    run_import(&s);
    let record = only_record(&s.root);
    // The reader removes the note in Leafdesk.
    let file = s
        .root
        .join("files")
        .join(record.with_extension("epub").file_name().unwrap());
    let loaded = crate::book::load_for_search(&file).unwrap();
    let mut state = State::load(&loaded).unwrap();
    state.notes.clear();
    state.save(&loaded).unwrap();
    // A highlight made in Apple Books since.
    s.apple.highlight(
        "A1",
        "U2",
        "epubcfi(/6/4[c1]!/4)",
        "Later came the birches",
        "",
    );
    let report = run_import(&s);
    assert_eq!((report.placed, report.earlier), (1, 1));
    let notes = notes_of(&record);
    assert!(!notes.contains("slow argument"), "{notes}");
    assert!(notes.contains("Later came the birches"), "{notes}");
}

#[test]
fn a_book_already_in_the_library_gets_the_notes_beside_its_record() {
    let s = setup();
    let book = s.books.join("Garden.epub");
    unpacked(&book, "The Garden", "9780000000002", &GARDEN);
    // The library has the same book, from Zotero say, under its ISBN.
    let packed = s.books.join("garden-copy.epub");
    pack(&book, &packed).unwrap();
    let mut extra = BTreeMap::new();
    extra.insert("isbn".into(), Value::String("978-0-00-000000-2".into()));
    let existing = capture::capture_as(
        &s.root,
        &"f".repeat(64),
        "The Garden: A Novel",
        "zotero",
        Some(&packed),
        extra,
    )
    .unwrap();
    s.apple.book(
        "A1",
        "Garden",
        "Someone",
        "urn:isbn:9780000000002",
        &book,
        "",
    );
    s.apple.highlight(
        "A1",
        "U1",
        "epubcfi(/6/2[c0]!/4)",
        "a slow argument with the weather",
        "Mine.",
    );
    let report = run_import(&s);
    assert_eq!((report.matched, report.added, report.placed), (1, 0, 1));
    assert_eq!(only_record(&s.root), existing.record);
    assert!(notes_of(&existing.record).contains("Mine."));
}

#[test]
fn a_work_held_only_as_a_pdf_gets_apples_copy_as_a_further_file() {
    let s = setup();
    let book = s.books.join("Garden.epub");
    unpacked(&book, "The Garden", "9780000000002", &GARDEN);
    let sources = s.root.join("sources");
    fs::create_dir_all(&sources).unwrap();
    let pdf_record = "---\ntype: leafdesk-source\nid: abc\ntitle: The Garden\nauthors:\n- Ann Gardener\nattachment: ../files/garden.pdf\n---\n\n# The Garden\n";
    fs::write(sources.join("the-garden-abc.md"), pdf_record).unwrap();
    s.apple
        .book("A1", "The Garden", "Gardener, Ann", "", &book, "");
    s.apple.highlight(
        "A1",
        "U1",
        "epubcfi(/6/2[c0]!/4)",
        "a slow argument with the weather",
        "",
    );
    let report = run_import(&s);
    assert_eq!((report.added, report.placed), (1, 1));
    assert_eq!(
        fs::read_to_string(sources.join("the-garden-abc.md")).unwrap(),
        pdf_record
    );
    let added: Vec<String> = fs::read_dir(&sources)
        .unwrap()
        .flatten()
        .map(|e| fs::read_to_string(e.path()).unwrap())
        .filter(|t| t.contains("apple_books: A1"))
        .collect();
    assert_eq!(added.len(), 1);
    assert!(
        added[0].contains("edition_of: '[[the-garden-abc]]'"),
        "{}",
        added[0]
    );
}

#[test]
fn a_protected_or_missing_book_gets_its_highlights_quoted_and_its_file_later() {
    let s = setup();
    let book = s.books.join("Locked.epub");
    unpacked(&book, "Locked", "9780000000002", &GARDEN);
    fs::write(
        book.join("META-INF/encryption.xml"),
        r#"<encryption><EncryptedData><EncryptionMethod Algorithm="http://www.w3.org/2001/04/xmlenc#aes128-cbc"/></EncryptedData></encryption>"#,
    )
    .unwrap();
    s.apple.book("A1", "Locked", "Ann Gardener", "", &book, "");
    s.apple.highlight(
        "A1",
        "U1",
        "epubcfi(/6/2[c0]!/4)",
        "a slow argument with the weather",
        "Note.",
    );
    let report = run_import(&s);
    assert_eq!(report.without_file.len(), 1);
    assert_eq!(report.quoted, 1);
    let record = only_record(&s.root);
    let text = fs::read_to_string(&record).unwrap();
    assert!(!text.contains("attachment:"), "{text}");
    assert!(
        text.contains("> a slow argument with the weather\n\nNote."),
        "{text}"
    );
    // The book turns up unprotected, with a new highlight: same record, now with its file.
    fs::remove_file(book.join("META-INF/encryption.xml")).unwrap();
    s.apple.highlight(
        "A1",
        "U2",
        "epubcfi(/6/4[c1]!/4)",
        "Later came the birches",
        "",
    );
    let again = run_import(&s);
    assert_eq!(only_record(&s.root), record);
    assert_eq!(again.placed, 1);
    let text = fs::read_to_string(&record).unwrap();
    assert!(text.contains("attachment:"), "{text}");
    assert_eq!(text.matches("Note.").count(), 1);
}

/// A passage may already carry a note from Zotero or the reader's own hand.
#[test]
fn a_comment_on_a_passage_already_noted_is_kept_once() {
    for (own, expected) in [
        ("", "From Apple."),
        ("My own.", "My own.\n\nFrom Apple."),
        ("From Apple.", "From Apple."),
    ] {
        let s = setup();
        let book = s.books.join("Garden.epub");
        unpacked(&book, "The Garden", "9780000000002", &GARDEN);
        s.apple
            .book("A1", "The Garden", "Ann Gardener", "", &book, "");
        let passage = "a slow argument with the weather";
        s.apple
            .highlight("A1", "U1", "epubcfi(/6/2[c0]!/4)", passage, "");
        run_import(&s);
        let record = only_record(&s.root);
        let file = s
            .root
            .join("files")
            .join(record.with_extension("epub").file_name().unwrap());
        let loaded = crate::book::load_for_search(&file).unwrap();
        // The same passage, as a note that did not come from Apple Books.
        let mut state = State::load(&loaded).unwrap();
        let mut mine = state.notes.remove(0);
        mine.id = "urn:uuid:mine".into();
        mine.body = own.into();
        state.save(&loaded).unwrap();
        state.notes.push(mine);
        state.save(&loaded).unwrap();
        s.apple
            .highlight("A1", "U2", "epubcfi(/6/2[c0]!/4)", passage, "From Apple.");
        run_import(&s);
        let notes = State::load(&loaded).unwrap().notes;
        assert_eq!(notes.len(), 1);
        assert_eq!(
            (notes[0].id.as_str(), notes[0].body.as_str()),
            ("urn:uuid:mine", expected)
        );
        // Nothing is added again when the import record is lost.
        fs::remove_file(s.root.join(LEDGER)).unwrap();
        run_import(&s);
        assert_eq!(State::load(&loaded).unwrap().notes[0].body, expected);
    }
}
