use super::*;
use std::collections::BTreeMap;

const LIBRARY: &str = include_str!("../../tests/fixtures/zotero/library.sql");
const EPUB: &[u8] = include_bytes!("../../tests/fixtures/garden.epub");
const PDF: &[u8] = include_bytes!("../../tests/fixtures/selection.pdf");
const MOTHS: &str = "# Moths at dusk\n\nThey gather where the wall is warm.\n";

struct Fixture {
    tmp: tempfile::TempDir,
    zotero: PathBuf,
    elsewhere: PathBuf,
    vault: PathBuf,
}
/// A Zotero data folder, a folder of files that already live on disk, and an empty library.
fn fixture() -> Fixture {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let (zotero, elsewhere) = (root.join("Zotero"), root.join("Books"));
    let put = |path: PathBuf, bytes: &[u8]| {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    };
    put(zotero.join("storage/ATTEPUB1/garden.epub"), EPUB);
    put(zotero.join("storage/ATTPDF01/walled.pdf"), PDF);
    put(zotero.join("storage/ATTMD001/moths.md"), MOTHS.as_bytes());
    put(
        zotero.join("storage/GRPTXT01/reading list.txt"),
        b"Bring the moth book.\n",
    );
    put(elsewhere.join("papers/moths-at-dusk.md"), MOTHS.as_bytes());
    put(
        elsewhere.join("field-notes.md"),
        b"# Field notes\n\nFrost on the north bed.\n",
    );
    let linked = elsewhere.join("field-notes.md");
    let conn = rusqlite::Connection::open(zotero.join("zotero.sqlite")).unwrap();
    conn.execute_batch(&LIBRARY.replace("{LINKED}", linked.to_str().unwrap()))
        .unwrap();
    drop(conn);
    Fixture {
        vault: root.join("Library"),
        zotero,
        elsewhere,
        tmp,
    }
}
/// Every file under a folder with its content hash and modification time.
fn snapshot(dir: &Path) -> BTreeMap<PathBuf, (String, Option<std::time::SystemTime>)> {
    let mut out = BTreeMap::new();
    let mut stack = vec![dir.to_owned()];
    while let Some(next) = stack.pop() {
        for entry in fs::read_dir(next).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else {
                let meta = fs::metadata(&path).unwrap();
                out.insert(
                    path.clone(),
                    (file_sha(&path).unwrap(), meta.modified().ok()),
                );
            }
        }
    }
    out
}
fn options(f: &Fixture) -> Options {
    Options {
        also_in: vec![f.elsewhere.clone()],
        ..Default::default()
    }
}
fn record(vault: &Path, slug: &str) -> (PathBuf, String) {
    let path = fs::read_dir(crate::library::capture::folder(
        &vault,
        crate::library::capture::SOURCES,
    ))
    .unwrap()
    .map(|e| e.unwrap().path())
    .find(|p| {
        let name = p.file_name().unwrap().to_string_lossy().into_owned();
        name.starts_with(&format!("{slug}-"))
            && name.ends_with(".md")
            && name.len() == slug.len() + 24
    })
    .unwrap_or_else(|| panic!("no record for {slug}"));
    let text = fs::read_to_string(&path).unwrap();
    (path, text)
}

#[test]
fn counts_match_the_source_and_zotero_is_untouched() {
    let f = fixture();
    let before = snapshot(&f.zotero);
    let source = read(&f.zotero, &options(&f)).unwrap();
    // Worked out by hand from tests/fixtures/zotero/library.sql.
    let expected = Counts {
        items: 6,
        files: 5,
        collections: 4,
        annotations: 4,
        notes: 2,
        tags: 1,
        missing_files: 1,
        snapshots: 1,
    };
    assert_eq!(source.counts(), expected);
    let report = import(&source, &f.vault, &options(&f)).unwrap();
    assert_eq!(report.source, expected);
    assert_eq!(report.imported, expected);
    assert!(report.complete());
    assert!(report.warnings.is_empty(), "{:?}", report.warnings);
    // Six works and one record for the book's second file.
    assert_eq!(report.new_records, 7);
    assert_eq!((report.copied, report.linked), (3, 2));
    assert_eq!((report.margin_notes, report.new_annotations), (2, 2));
    assert_eq!(report.new_collections, 4);
    assert_eq!(snapshot(&f.zotero), before);
    assert_eq!(
        fs::read_dir(crate::library::capture::folder(
            &f.vault,
            crate::library::capture::SOURCES
        ))
        .unwrap()
        .filter(|e| {
            // Records only: the note store keeps its own files beside them.
            let name = e
                .as_ref()
                .unwrap()
                .file_name()
                .to_string_lossy()
                .into_owned();
            name.ends_with(".md") && !name.ends_with(".notes.md")
        })
        .count(),
        7
    );
    assert_eq!(
        fs::read_dir(crate::library::capture::folder(
            &f.vault,
            crate::library::capture::COLLECTIONS
        ))
        .unwrap()
        .count(),
        4
    );
}

#[test]
fn running_again_changes_nothing() {
    let f = fixture();
    let source = read(&f.zotero, &options(&f)).unwrap();
    let first = import(&source, &f.vault, &options(&f)).unwrap();
    let (path, text) = record(&f.vault, "the-walled-garden");
    fs::write(&path, format!("{text}\nMy own thought.\n")).unwrap();
    let before = snapshot(&f.vault);
    let again = import(
        &read(&f.zotero, &options(&f)).unwrap(),
        &f.vault,
        &options(&f),
    )
    .unwrap();
    assert_eq!(again.imported, first.imported);
    assert!(again.complete());
    assert_eq!(
        (
            again.new_records,
            again.copied,
            again.linked,
            again.new_collections,
            again.new_annotations
        ),
        (0, 0, 0, 0, 0)
    );
    assert_eq!(again.margin_notes, 2);
    assert_eq!(snapshot(&f.vault), before);
}

#[test]
fn records_carry_metadata_notes_tags_collections_and_links() {
    let f = fixture();
    let source = read(&f.zotero, &options(&f)).unwrap();
    import(&source, &f.vault, &options(&f)).unwrap();
    let (path, book) = record(&f.vault, "the-walled-garden");
    let stem = path.file_stem().unwrap().to_string_lossy().into_owned();
    for expected in [
        "type: leafdesk-source",
        "title: The Walled Garden",
        "source: zotero",
        &format!("attachment: ../files/{stem}.epub"),
        "authors:\n- Rowan Vale",
        "year: 2021",
        "date: 2021-03",
        "isbn: 978-1-23456-789-7",
        "publisher: Hinge & Gate Press",
        "tags:\n- gardens",
        "collections:\n- Gardens / Walls",
        "library: My Library",
        "- Ada Finch (editor)",
        "## Abstract\n\nA year spent watching one wall.",
        "## Notes from Zotero\n\nA **slow** book, see [walls](<https://example.org/walls>).\n\n- the gate\n- the moths",
        "|walled.pdf]]",
    ] {
        assert!(book.contains(expected), "missing {expected:?} in:\n{book}");
    }
    // The automatic tag, the deleted collection and the saved web page stay behind.
    assert!(
        !book.contains("publisher\n- added")
            && !book.contains("Old sorting")
            && !book.contains("index.html")
    );
    // The record is one the rest of the app reads: it opens the EPUB.
    let epub = crate::library::capture::folder(&f.vault, crate::library::capture::FILES)
        .join(format!("{stem}.epub"));
    assert_eq!(
        crate::library::capture::reading_path(&path),
        Some(epub.clone())
    );
    assert_eq!(fs::read(&epub).unwrap(), EPUB);

    let (_, article) = record(&f.vault, "moths-at-dusk");
    for expected in [
        "authors:\n- Ines Calder\n- Tomas Reed",
        "doi: 10.1234/moths",
        "publication: Journal of Small Hours",
        "url: https://example.org/moths",
        "collections:\n- Gardens",
        "## Related\n\n- [[circle-reader-",
        &format!("- [[{stem}|The Walled Garden]]"),
    ] {
        assert!(
            article.contains(expected),
            "missing {expected:?} in:\n{article}"
        );
    }
    let (_, page) = record(&f.vault, "a-page-about-hedges");
    assert!(page.contains("- hedges.pdf") && !page.contains("attachment:"));
    let (_, note) = record(&f.vault, "seeds-to-order");
    assert!(note.contains("item_type: note") && note.contains("Poppy, flax."));
    let (group, text) = record(&f.vault, "circle-reader");
    assert!(text.contains("library: Reading Circle") && text.contains("collections:\n- Shared"));
    let other = format!(
        "{}--reading-list-txt-",
        group.file_stem().unwrap().to_string_lossy()
    );
    assert!(text.contains(&format!("- [reading list.txt](<../files/{other}")));
    assert!(
        !crate::library::capture::folder(&f.vault, crate::library::capture::SOURCES)
            .read_dir()
            .unwrap()
            .any(|e| {
                e.unwrap()
                    .file_name()
                    .to_string_lossy()
                    .starts_with("thrown-away")
            })
    );

    let walls = fs::read_dir(crate::library::capture::folder(
        &f.vault,
        crate::library::capture::COLLECTIONS,
    ))
    .unwrap()
    .map(|e| e.unwrap().path())
    .find(|p| {
        p.file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("walls-")
    })
    .unwrap();
    let walls = fs::read_to_string(walls).unwrap();
    assert!(
        walls.contains("path: Gardens / Walls")
            && walls.contains(&format!("- [[{stem}|The Walled Garden]]"))
    );
    assert!(walls.contains("In [[gardens-"));
}

#[cfg(unix)]
#[test]
fn files_already_on_disk_are_linked_not_copied() {
    let f = fixture();
    let source = read(&f.zotero, &options(&f)).unwrap();
    import(&source, &f.vault, &options(&f)).unwrap();
    for (slug, original) in [
        ("moths-at-dusk", "papers/moths-at-dusk.md"),
        ("field-notes", "field-notes.md"),
    ] {
        let (path, text) = record(&f.vault, slug);
        let file = crate::library::capture::folder(&f.vault, crate::library::capture::FILES)
            .join(path.file_name().unwrap());
        assert!(text.contains("attachment: ../files/"));
        assert_eq!(
            fs::read_link(&file).unwrap(),
            f.elsewhere.join(original),
            "{slug}"
        );
    }
    // A plain copy for everything else, and never a link back into Zotero.
    for entry in fs::read_dir(crate::library::capture::folder(
        &f.vault,
        crate::library::capture::FILES,
    ))
    .unwrap()
    {
        let path = entry.unwrap().path();
        assert!(!path.canonicalize().unwrap().starts_with(&f.zotero));
    }
    let inside = Options {
        also_in: vec![f.zotero.join("storage")],
        ..Default::default()
    };
    assert!(import(&source, &f.tmp.path().join("Other"), &inside).is_err());
}

#[test]
fn highlights_become_margin_notes_and_the_rest_are_quoted() {
    let f = fixture();
    let source = read(&f.zotero, &options(&f)).unwrap();
    import(&source, &f.vault, &options(&f)).unwrap();
    let (path, _) = record(&f.vault, "the-walled-garden");
    let stem = path.file_stem().unwrap().to_string_lossy().into_owned();
    let book = crate::book::load(
        &crate::library::capture::folder(&f.vault, crate::library::capture::FILES)
            .join(format!("{stem}.epub")),
    )
    .unwrap();
    // The notes sit beside the record in the library, where Git keeps them.
    let sidecar = crate::store::sidecar_path(&book);
    assert_eq!(sidecar.parent(), path.parent());
    assert!(
        sidecar.is_file()
            && sidecar
                .file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with(&stem)
    );
    let notes = State::load(&book).unwrap().notes;
    assert_eq!(notes.len(), 1);
    let note = &notes[0];
    assert_eq!(note.id, "urn:zotero:u:ANNOT010");
    assert_eq!(note.exact, "Water shone on the tips of the leaves.");
    assert_eq!(note.body, "Lovely.");
    assert_eq!(note.chapter, book.chapters[0].id);
    assert!(
        note.prefix.ends_with("held its breath. ")
            && note.end - note.start == note.exact.chars().count()
    );

    let (pdf_record, text) = record(&f.vault, "the-walled-garden-walled-pdf");
    assert!(
        text.contains(&format!("edition_of: '[[{stem}]]'"))
            || text.contains(&format!("edition_of: \"[[{stem}]]\"")),
        "{text}"
    );
    for expected in [
        "## Highlights from Zotero",
        "> words that are not on this page\n\np. 1: From the scan.",
        "p. 1: Remember the gate.",
    ] {
        assert!(text.contains(expected), "missing {expected:?} in:\n{text}");
    }
    let pdf =
        crate::book::load(&crate::library::capture::reading_path(&pdf_record).unwrap()).unwrap();
    let notes = State::load(&pdf).unwrap().notes;
    assert_eq!(notes.len(), 1);
    assert_eq!(
        (notes[0].exact.as_str(), notes[0].chapter.as_str()),
        ("reader", "page-1")
    );
}

#[test]
fn a_file_downloaded_later_joins_its_record() {
    let f = fixture();
    import(
        &read(&f.zotero, &options(&f)).unwrap(),
        &f.vault,
        &options(&f),
    )
    .unwrap();
    let (path, text) = record(&f.vault, "a-page-about-hedges");
    fs::write(&path, format!("{text}\nKeep this line.\n")).unwrap();
    fs::create_dir_all(f.zotero.join("storage/ATTMISS1")).unwrap();
    fs::write(f.zotero.join("storage/ATTMISS1/hedges.pdf"), PDF).unwrap();
    let report = import(
        &read(&f.zotero, &options(&f)).unwrap(),
        &f.vault,
        &options(&f),
    )
    .unwrap();
    assert_eq!(
        (
            report.imported.files,
            report.imported.missing_files,
            report.copied
        ),
        (6, 0, 1)
    );
    assert!(report.complete());
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains("Keep this line.") && text.contains("[Open attachment]"));
    assert!(crate::library::capture::reading_path(&path).is_some());
}

#[test]
fn library_and_tag_choices() {
    let f = fixture();
    let all_tags = Options {
        auto_tags: true,
        ..Default::default()
    };
    assert_eq!(read(&f.zotero, &all_tags).unwrap().counts().tags, 2);
    let group = Options {
        libraries: vec!["reading circle".into()],
        ..Default::default()
    };
    let source = read(&f.zotero, &group).unwrap();
    assert_eq!((source.items.len(), source.collections.len()), (1, 1));
    let none = Options {
        libraries: vec!["No such".into()],
        ..Default::default()
    };
    assert!(read(&f.zotero, &none).is_err());
}

#[test]
fn command_reports_matching_counts() {
    let f = fixture();
    let before = snapshot(&f.zotero);
    let args: Vec<OsString> = [
        f.zotero.as_os_str(),
        "--to".as_ref(),
        f.vault.as_os_str(),
        "--also-in".as_ref(),
        f.elsewhere.as_os_str(),
    ]
    .iter()
    .map(|s| s.to_os_string())
    .collect();
    let mut out = Vec::new();
    run(&args, &mut out).unwrap();
    let out = String::from_utf8(out).unwrap();
    for line in ["Items", "Files", "Collections", "Annotations"] {
        let row: Vec<&str> = out
            .lines()
            .find(|l| l.starts_with(line))
            .unwrap()
            .split_whitespace()
            .collect();
        assert_eq!(row[1], row[2], "{out}");
    }
    assert!(
        out.contains("Counts match") && out.contains("1 saved web pages were skipped"),
        "{out}"
    );
    let mut dry = Vec::new();
    run(
        &[
            f.zotero.clone().into(),
            "--dry-run".into(),
            "--to".into(),
            f.tmp.path().join("Never").into(),
        ],
        &mut dry,
    )
    .unwrap();
    assert!(
        String::from_utf8(dry)
            .unwrap()
            .contains("6 items, 5 files, 4 collections, 4 annotations")
    );
    assert!(!f.tmp.path().join("Never").exists());
    assert_eq!(snapshot(&f.zotero), before);
}

#[test]
fn bibtex_export_with_files() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("My Library");
    fs::create_dir_all(dir.join("files/12")).unwrap();
    fs::write(dir.join("files/12/calder-moths.md"), MOTHS).unwrap();
    fs::write(
        dir.join("My Library.bib"),
        r#"@comment{made up for the tests}
@article{calder_moths_2019,
  title = {Moths at {{Dusk}}: A \& B},
  author = {Calder, Ines and Reed, Tomas},
  year = 2019,
  journal = "Journal of " # {Small Hours},
  doi = {10.1234/moths},
  keywords = {gardens, night},
  note = {Read twice.},
  file = {Full Text:files/12/calder-moths.md:text/markdown;Snapshot:files/13/index.html:text/html}
}

@book{vale_walled_2021,
  title = {The Walled Garden},
  editor = {Finch, Ada},
  date = {2021-03},
  isbn = {978-1-23456-789-7},
}
"#,
    )
    .unwrap();
    let source = read(&dir, &Options::default()).unwrap();
    assert_eq!(
        source.counts(),
        Counts {
            items: 2,
            files: 1,
            notes: 1,
            tags: 2,
            snapshots: 1,
            ..Default::default()
        }
    );
    assert!(!source.caveats.is_empty());
    let vault = tmp.path().join("Library");
    let report = import(&source, &vault, &Options::default()).unwrap();
    assert!(report.complete());
    assert_eq!((report.new_records, report.copied), (2, 1));
    let (path, text) = record(&vault, "moths-at-dusk-a-b");
    for expected in [
        "title: 'Moths at Dusk: A & B'",
        "authors:\n- Ines Calder\n- Tomas Reed",
        "year: 2019",
        "publication: Journal of Small Hours",
        "doi: 10.1234/moths",
        "tags:\n- gardens\n- night",
        "Read twice.",
        "citationKey: calder_moths_2019",
    ] {
        assert!(text.contains(expected), "missing {expected:?} in:\n{text}");
    }
    assert!(crate::library::capture::reading_path(&path).is_some());
    let (_, book) = record(&vault, "the-walled-garden");
    assert!(
        book.contains("authors:\n- Ada Finch")
            && book.contains("date: 2021-03")
            && book.contains("year: 2021")
    );
    let again = import(
        &read(&dir.join("My Library.bib"), &Options::default()).unwrap(),
        &vault,
        &Options::default(),
    )
    .unwrap();
    assert_eq!((again.new_records, again.copied), (0, 0));
}

#[test]
fn csl_json_export() {
    let tmp = tempfile::tempdir().unwrap();
    let file = tmp.path().join("export.json");
    fs::write(
        &file,
        r#"[{"id":"http://zotero.org/users/1/items/AAAA1111","type":"article-journal","title":"Moths at Dusk",
            "author":[{"family":"Calder","given":"Ines"},{"literal":"The Night Garden Society"}],
            "issued":{"date-parts":[[2019,4]]},"DOI":"10.1234/moths","container-title":"Journal of Small Hours","abstract":"Short."}]"#,
    )
    .unwrap();
    let source = read(&file, &Options::default()).unwrap();
    let vault = tmp.path().join("Library");
    assert!(
        import(&source, &vault, &Options::default())
            .unwrap()
            .complete()
    );
    let (_, text) = record(&vault, "moths-at-dusk");
    for expected in [
        "authors:\n- Ines Calder\n- The Night Garden Society",
        "date: 2019-04",
        "year: 2019",
        "item_type: article-journal",
        "## Abstract\n\nShort.",
    ] {
        assert!(text.contains(expected), "missing {expected:?} in:\n{text}");
    }
}

#[test]
fn passages_are_found_despite_line_breaks_hyphens_and_page_ends() {
    let page = "🍎 The café\nwall kept  the heat. “Moths col-\nlected in the pale ﬂowers and the garden became";
    let slice = |(start, end): (usize, usize)| {
        page.chars()
            .skip(start)
            .take(end - start)
            .collect::<String>()
    };
    let found = locate(page, "café wall kept the heat.").unwrap();
    assert_eq!(found.0, 6);
    assert_eq!(slice(found), "café\nwall kept  the heat.");
    assert_eq!(
        slice(locate(page, "\"Moths collected in the pale").unwrap()),
        "“Moths col-\nlected in the pale"
    );
    // A highlight that carries on over the page is anchored to the part that is here.
    assert_eq!(
        slice(
            locate(
                page,
                "in the pale ﬂowers and the garden became theirs. Nobody minded."
            )
            .unwrap()
        ),
        "in the pale ﬂowers and the garden became"
    );
    assert_eq!(locate(page, "the cold"), None);
    assert_eq!(locate(page, " … "), None);
}

#[test]
fn a_later_run_adds_what_is_new_and_restores_nothing_the_reader_removed() {
    let f = fixture();
    import(
        &read(&f.zotero, &options(&f)).unwrap(),
        &f.vault,
        &options(&f),
    )
    .unwrap();
    // The reader edits the record and deletes the imported margin note.
    let (path, text) = record(&f.vault, "the-walled-garden");
    fs::write(&path, format!("{text}\nMy own thought.\n")).unwrap();
    let stem = path.file_stem().unwrap().to_string_lossy().into_owned();
    let book = crate::book::load(
        &crate::library::capture::folder(&f.vault, crate::library::capture::FILES)
            .join(format!("{stem}.epub")),
    )
    .unwrap();
    let mut state = State::load(&book).unwrap();
    state.notes.clear();
    state.save(&book).unwrap();
    // Meanwhile a note and a highlight with no place in the file are added in Zotero.
    let conn = rusqlite::Connection::open(f.zotero.join("zotero.sqlite")).unwrap();
    conn.execute_batch(
        "INSERT INTO items (itemID, itemTypeID, libraryID, key) VALUES (30, 4, 1, 'NOTELATE'), (31, 5, 1, 'ANNOLATE');
         INSERT INTO itemNotes VALUES (30, 1, '<p>Read it again in spring.</p>', '');
         INSERT INTO itemAnnotations (itemID, parentItemID, type, text, comment, pageLabel, sortIndex, position)
           VALUES (31, 2, 1, 'a passage that is not in this book', '', '', '00001|00000000', '{}');",
    )
    .unwrap();
    drop(conn);
    let report = import(
        &read(&f.zotero, &options(&f)).unwrap(),
        &f.vault,
        &options(&f),
    )
    .unwrap();
    assert!(report.complete(), "{report:?}");
    assert_eq!((report.imported.notes, report.imported.annotations), (3, 5));
    assert_eq!((report.new_records, report.new_annotations), (0, 0));
    let text = fs::read_to_string(&path).unwrap();
    let mine = text.find("My own thought.").unwrap();
    assert!(text.find("Read it again in spring.").unwrap() > mine);
    assert!(text.find("> a passage that is not in this book").unwrap() > mine);
    assert_eq!(text.matches("A **slow** book").count(), 1);
    assert!(State::load(&book).unwrap().notes.is_empty());
    // And once more changes nothing.
    let before = snapshot(&f.vault);
    import(
        &read(&f.zotero, &options(&f)).unwrap(),
        &f.vault,
        &options(&f),
    )
    .unwrap();
    assert_eq!(snapshot(&f.vault), before);
}

#[test]
fn the_library_cannot_be_put_inside_zotero() {
    let f = fixture();
    let before = snapshot(&f.zotero);
    let source = read(&f.zotero, &options(&f)).unwrap();
    assert!(
        import(
            &source,
            &f.zotero.join("Leafdesk/Library"),
            &Options::default()
        )
        .is_err()
    );
    assert_eq!(snapshot(&f.zotero), before);
}

#[test]
fn long_titles_in_any_script_make_file_names_that_fit() {
    let title = "庭".repeat(200);
    assert!(slug(&title).len() <= 60);
    let tmp = tempfile::tempdir().unwrap();
    let file = tmp
        .path()
        .join(format!("{}.verylongextension", "壁".repeat(60)));
    fs::write(&file, "x").unwrap();
    let source = Source {
        items: vec![Item {
            uid: "x:long".into(),
            title,
            creators: (0..400)
                .map(|n| Creator {
                    name: format!("Author Number {n}"),
                    role: "author".into(),
                })
                .collect(),
            attachments: vec![Attachment {
                uid: "x:long:file0".into(),
                file: Some(file),
                ..Default::default()
            }],
            ..Default::default()
        }],
        ..Default::default()
    };
    let vault = tmp.path().join("Library");
    let report = import(&source, &vault, &Options::default()).unwrap();
    assert!(
        report.complete() && report.warnings.is_empty(),
        "{report:?}"
    );
    let text = fs::read_to_string(
        fs::read_dir(crate::library::capture::folder(
            &vault,
            crate::library::capture::SOURCES,
        ))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path(),
    )
    .unwrap();
    assert!(text.contains("- Author Number 29\n") && !text.contains("- Author Number 30\n"));
    assert!(text.contains("All authors: Author Number 0, ") && text.contains("Author Number 399"));
}

/// A stand-in for Zotero's servers: the API answers with a redirect to a file host, and the
/// file host must never be shown the API key.
fn zotero_server(
    files: &[(&str, &[u8])],
) -> (String, std::sync::Arc<std::sync::Mutex<Vec<String>>>) {
    use std::io::{BufRead, BufReader};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let api = format!("http://{}", listener.local_addr().unwrap());
    let log = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let files: Vec<(String, Vec<u8>)> = files
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_vec()))
        .collect();
    let (base, seen) = (api.clone(), log.clone());
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut line = String::new();
            if reader.read_line(&mut line).unwrap_or(0) == 0 {
                continue;
            }
            let path = line.split_whitespace().nth(1).unwrap().to_owned();
            let mut key = None;
            loop {
                let mut header = String::new();
                reader.read_line(&mut header).unwrap();
                let Some((name, value)) = header.trim().split_once(':') else {
                    break;
                };
                if name.eq_ignore_ascii_case("zotero-api-key") {
                    key = Some(value.trim().to_owned());
                }
            }
            seen.lock()
                .unwrap()
                .push(format!("{path} key={}", key.is_some()));
            let (status, extra, body): (&str, String, Vec<u8>) = if let Some(name) =
                path.strip_prefix("/store/")
            {
                match files.iter().find(|(k, _)| k == name) {
                    Some((_, bytes)) if key.is_none() => ("200 OK", String::new(), bytes.clone()),
                    _ => ("403 Forbidden", String::new(), Vec::new()),
                }
            } else if key.as_deref() != Some("test-key") {
                ("403 Forbidden", String::new(), Vec::new())
            } else {
                let name = path
                    .trim_start_matches('/')
                    .trim_end_matches("/file")
                    .replace('/', "-");
                match files.iter().any(|(k, _)| *k == name) {
                    true => (
                        "302 Found",
                        format!("Location: {base}/store/{name}\r\n"),
                        Vec::new(),
                    ),
                    false => ("404 Not Found", String::new(), Vec::new()),
                }
            };
            write!(
                stream,
                "HTTP/1.1 {status}\r\n{extra}Content-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            )
            .unwrap();
            stream.write_all(&body).unwrap();
        }
    });
    (api, log)
}

#[test]
fn files_zotero_never_downloaded_are_fetched_from_its_servers() {
    let f = fixture();
    let before = snapshot(&f.zotero);
    let (api, log) = zotero_server(&[("users-4242-items-ATTMISS1", PDF)]);
    let mut opts = options(&f);
    opts.fetch = Some(Web {
        api,
        key: "test-key".into(),
    });
    let source = read(&f.zotero, &opts).unwrap();
    assert_eq!(source.counts().missing_files, 1);
    let report = import(&source, &f.vault, &opts).unwrap();
    assert!(
        report.complete() && report.warnings.is_empty(),
        "{report:?}"
    );
    assert_eq!(
        (
            report.fetched,
            report.source.files,
            report.imported.files,
            report.source.missing_files
        ),
        (1, 6, 6, 0)
    );
    let (path, text) = record(&f.vault, "a-page-about-hedges");
    assert!(!text.contains("did not have on this machine"));
    assert_eq!(
        fs::read(crate::library::capture::reading_path(&path).unwrap()).unwrap(),
        PDF
    );
    // The key went to Zotero and not to the file host; nothing waits in the holding folder.
    let seen = log.lock().unwrap().clone();
    assert_eq!(
        seen,
        [
            "/users/4242/items/ATTMISS1/file key=true",
            "/store/users-4242-items-ATTMISS1 key=false"
        ]
    );
    assert!(!f.vault.join("files/.incoming").exists());
    assert_eq!(snapshot(&f.zotero), before);
    // A second run asks Zotero for nothing.
    let again = import(&read(&f.zotero, &opts).unwrap(), &f.vault, &opts).unwrap();
    assert!(again.complete());
    assert_eq!(
        (again.fetched, again.imported.files, again.copied),
        (0, 6, 0)
    );
    assert_eq!(log.lock().unwrap().len(), 2);
}

#[test]
fn a_file_that_cannot_be_fetched_is_reported_and_stays_listed() {
    let f = fixture();
    // The server has a different file under that name: the hash Zotero recorded will not match.
    let (api, _) = zotero_server(&[("users-4242-items-ATTMISS1", b"not the pdf")]);
    let mut opts = options(&f);
    opts.fetch = Some(Web {
        api: api.clone(),
        key: "test-key".into(),
    });
    let report = import(&read(&f.zotero, &opts).unwrap(), &f.vault, &opts).unwrap();
    assert!(report.complete());
    assert_eq!(
        (
            report.fetched,
            report.imported.files,
            report.source.missing_files
        ),
        (0, 5, 1)
    );
    assert!(
        report
            .warnings
            .iter()
            .any(|w| w.contains("hedges.pdf") && w.contains("damaged")),
        "{:?}",
        report.warnings
    );
    assert!(
        record(&f.vault, "a-page-about-hedges")
            .1
            .contains("- hedges.pdf")
    );
    opts.fetch = Some(Web {
        api,
        key: "wrong".into(),
    });
    let report = import(&read(&f.zotero, &opts).unwrap(), &f.vault, &opts).unwrap();
    assert!(
        report.warnings.iter().any(|w| w.contains("may not read")),
        "{:?}",
        report.warnings
    );
    assert!(!format!("{opts:?}").contains("wrong"));
}

#[test]
fn imported_files_can_go_straight_to_storage_and_stay_there() {
    let f = fixture();
    let (bucket, endpoint) = crate::storage::testing::bucket();
    fs::create_dir_all(&f.vault).unwrap();
    fs::write(
        f.vault.join("storage.json"),
        format!(r#"{{"endpoint":"{endpoint}","bucket":"books","prefix":"files/"}}"#),
    )
    .unwrap();
    // Keys come from the environment, as they would under dotenvx.
    unsafe {
        std::env::set_var("LEAFDESK_STORAGE_ACCESS_KEY_ID", "key-id");
        std::env::set_var("LEAFDESK_STORAGE_SECRET_ACCESS_KEY", "secret");
    }
    let mut opts = options(&f);
    opts.offload = true;
    let report = import(&read(&f.zotero, &opts).unwrap(), &f.vault, &opts).unwrap();
    assert!(
        report.complete() && report.warnings.is_empty(),
        "{report:?}"
    );
    // The two copied books and the work's extra text file went to the bucket. Linked files stay.
    assert_eq!((report.offloaded, report.margin_notes), (3, 2));
    let files = crate::library::capture::folder(&f.vault, crate::library::capture::FILES);
    let extra: Vec<String> = bucket
        .objects
        .lock()
        .unwrap()
        .keys()
        .filter(|k| k.ends_with(".txt"))
        .cloned()
        .collect();
    assert_eq!(extra.len(), 1, "{extra:?}");
    let extra_name = extra[0].rsplit('/').next().unwrap().to_owned();
    assert!(!files.join(&extra_name).exists());
    let (path, text) = record(&f.vault, "the-walled-garden");
    let stem = path.file_stem().unwrap().to_string_lossy().into_owned();
    assert!(
        text.contains("attachment_sha256: ")
            && !crate::library::capture::folder(&f.vault, crate::library::capture::FILES)
                .join(format!("{stem}.epub"))
                .exists()
    );
    assert_eq!(
        bucket.objects.lock().unwrap()[&format!("/books/files/{stem}.epub")],
        EPUB
    );
    assert!(f.elsewhere.join("field-notes.md").is_file());
    // Running again neither copies the files back nor loses the margin notes.
    let before = snapshot(&f.vault);
    let again = import(&read(&f.zotero, &opts).unwrap(), &f.vault, &opts).unwrap();
    assert!(again.complete(), "{again:?}");
    assert_eq!(
        (
            again.copied,
            again.offloaded,
            again.margin_notes,
            again.imported.annotations
        ),
        (0, 0, 2, 4)
    );
    assert_eq!(snapshot(&f.vault), before);
    // The extra file comes back on request, checked against what storage says it holds.
    let store = crate::storage::Store::open(&f.vault).unwrap().unwrap();
    let back = crate::storage::fetch(&store, crate::storage::entries(&f.vault).unwrap(), |_| {});
    assert!(back.problems.is_empty(), "{back:?}");
    assert!(files.join(&extra_name).is_file());
    assert_eq!(
        crate::storage::evict(&store, crate::storage::entries(&f.vault).unwrap(), |_| {})
            .problems
            .len(),
        0
    );
    // And the book comes back when it is opened.
    let opened = crate::storage::ensure_local(&path).unwrap();
    assert_eq!(fs::read(&opened).unwrap(), EPUB);
    assert_eq!(
        State::load(&crate::book::load(&opened).unwrap())
            .unwrap()
            .notes
            .len(),
        1
    );
}

/// Zotero references without a book file are kept as records but not listed as books.
#[test]
fn references_without_a_file_are_not_listed_as_books() {
    let f = fixture();
    let opts = options(&f);
    import(&read(&f.zotero, &opts).unwrap(), &f.vault, &opts).unwrap();
    let sources = crate::library::capture::folder(&f.vault, crate::library::capture::SOURCES);
    let (with, without): (Vec<_>, Vec<_>) = fs::read_dir(&sources)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "md") && !crate::notes::is_notes_file(p))
        .partition(|p| fs::read_to_string(p).unwrap().contains("\nattachment: "));
    assert!(!with.is_empty() && !without.is_empty());
    assert!(with.iter().all(|p| crate::library::capture::is_record(p)));
    assert!(
        without
            .iter()
            .all(|p| !crate::library::capture::is_record(p))
    );
}

/// An extra file of a work that arrives after its record was written is linked on the next run,
/// so storage knows about it.
#[test]
fn an_extra_file_that_arrives_later_is_linked_from_its_record() {
    let f = fixture();
    let text_file = f.zotero.join("storage/GRPTXT01/reading list.txt");
    let words = fs::read(&text_file).unwrap();
    fs::remove_file(&text_file).unwrap();
    import(
        &read(&f.zotero, &options(&f)).unwrap(),
        &f.vault,
        &options(&f),
    )
    .unwrap();
    let sources = crate::library::capture::folder(&f.vault, crate::library::capture::SOURCES);
    let linked = || {
        fs::read_dir(&sources)
            .unwrap()
            .map(|e| fs::read_to_string(e.unwrap().path()).unwrap_or_default())
            .filter(|t| t.contains("- [reading list.txt](<../files/"))
            .count()
    };
    assert_eq!(linked(), 0);
    fs::write(&text_file, words).unwrap();
    let report = import(
        &read(&f.zotero, &options(&f)).unwrap(),
        &f.vault,
        &options(&f),
    )
    .unwrap();
    assert!(report.complete(), "{report:?}");
    assert_eq!(linked(), 1);
    // And only once, however often it runs.
    import(
        &read(&f.zotero, &options(&f)).unwrap(),
        &f.vault,
        &options(&f),
    )
    .unwrap();
    assert_eq!(linked(), 1);
    assert!(
        crate::storage::entries(&f.vault)
            .unwrap()
            .iter()
            .any(|e| e.extra && e.name.ends_with(".txt"))
    );
}
