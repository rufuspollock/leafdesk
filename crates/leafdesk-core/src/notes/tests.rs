use super::*;
use crate::store::State;
use std::fs;

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/notes")
        .join(name)
}

fn orchard() -> (tempfile::TempDir, PathBuf) {
    let tmp = tempfile::tempdir().unwrap();
    for name in ["orchard.md", "orchard.md.leafdesk.json"] {
        fs::copy(fixture(name), tmp.path().join(name)).unwrap();
    }
    let path = tmp.path().join("orchard.md");
    (tmp, path)
}

fn note(exact: &str, body: &str) -> Note {
    Note::new(
        "c".into(),
        exact.into(),
        "before ".into(),
        " after".into(),
        3,
        9,
        body.into(),
    )
}

fn meta() -> Meta {
    Meta {
        source: "b.md".into(),
        edition: "abc".into(),
        title: "B".into(),
    }
}

/// A small book with three notes saved through the store, as the reader would.
fn leaf() -> (tempfile::TempDir, Book, PathBuf) {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("leaf.md");
    fs::write(&path, "# Leaf\n\nGreen and then gold, and then gone.").unwrap();
    let book = crate::book::load(&path).unwrap();
    let mut state = State::load(&book).unwrap();
    for (exact, start, body) in [
        ("Green", 6, "first thought"),
        ("gold", 21, ""),
        ("gone", 36, "an ending"),
    ] {
        state.notes.push(Note::new(
            "leaf.md".into(),
            exact.into(),
            "".into(),
            "".into(),
            start,
            start + exact.len(),
            body.into(),
        ));
    }
    state.save(&book).unwrap();
    let page = store::sidecar_path(&book);
    (tmp, book, page)
}

#[test]
fn json_ld_fixture_converts_to_markdown_and_back_without_loss() {
    let (tmp, path) = orchard();
    let sidecar = tmp.path().join("orchard.md.leafdesk.json");
    let original = fs::read(&sidecar).unwrap();
    let (old_notes, old_position) = store::load_legacy(&sidecar).unwrap();
    assert_eq!(old_notes.len(), 4);

    let mut out = Vec::new();
    cli(&[tmp.path().into()], &mut out).unwrap();
    let out = String::from_utf8(out).unwrap();
    assert!(out.starts_with("converted  "), "{out}");
    assert_eq!(
        fs::read(&sidecar).unwrap(),
        original,
        "the JSON file is left untouched"
    );

    let book = crate::book::load(&path).unwrap();
    let target = store::sidecar_path(&book);
    assert!(target.ends_with("orchard.md.notes.md"));
    assert!(tmp.path().join("orchard.md.notes.jsonl").is_file());
    let page = fs::read_to_string(&target).unwrap();
    assert!(page.starts_with("# Notes on The Orchard Ledger\n\n"));
    assert!(page.contains(
        "\n> Nobody wrote any of this down.\n> The wasps did the auditing. ^0b6f3c1e\n\nWho audits the wasps?\n"
    ));
    // The page is prose: no front matter, no comments, no identifiers beyond the block ids.
    for machinery in ["---", "<!--", "urn:", "{"] {
        assert!(!page.contains(machinery), "{machinery} in\n{page}");
    }

    // The store now reads the Markdown, and every field survives.
    let state = State::load(&book).unwrap();
    assert_eq!(state.notes, old_notes);
    assert_eq!(state.position, old_position);

    // And back: the JSON-LD made from the Markdown equals the original document.
    let mut json = Vec::new();
    cli(&["--json".into(), path.clone().into()], &mut json).unwrap();
    let back: Value = serde_json::from_slice(&json).unwrap();
    let before: Value = serde_json::from_slice(&original).unwrap();
    assert_eq!(back, before);

    // Converting again changes nothing.
    let mut again = Vec::new();
    cli(&[sidecar.clone().into()], &mut again).unwrap();
    assert!(
        String::from_utf8(again)
            .unwrap()
            .starts_with("already converted")
    );
    assert_eq!(fs::read_to_string(&target).unwrap(), page);
}

#[test]
fn conversion_never_replaces_an_existing_notes_page() {
    let (tmp, path) = orchard();
    let target = tmp.path().join("orchard.md.notes.md");
    fs::write(&target, "My own page.\n").unwrap();
    let mut out = Vec::new();
    cli(&[path.into()], &mut out).unwrap();
    assert!(String::from_utf8(out).unwrap().starts_with("skipped"));
    assert_eq!(fs::read_to_string(&target).unwrap(), "My own page.\n");
    assert!(!tmp.path().join("orchard.md.notes.jsonl").exists());
}

#[test]
fn awkward_text_survives_a_round_trip() {
    let cases = [
        ("plain", "plain"),
        ("", "a note with no quotation"),
        ("", "> a note that starts like a quotation"),
        ("", ""),
        ("two\nlines", "two\n\nparagraphs\n> and a quote"),
        ("  leading and trailing  ", "  indented note "),
        ("blank\n\nline inside", "\nstarts blank"),
        ("ends with newline\n", "ends blank\n\n"),
        ("\n", " "),
        (
            "dashes -- and --> arrows",
            "<!-- leafdesk:note {\"id\":\"fake\"} -->",
        ),
        ("windows\r\nline", "carriage\rreturn\r\n"),
        ("> already quoted\n>> twice", "---\nleafdesk: x\n---"),
        ("emoji 🍐 café", "# heading\n- list\n```\ncode\n```"),
        ("line\u{2028}separator\u{a0}", "tab\t"),
        (
            "looks tagged ^abc123",
            "> a quote of my own ^mine\n\nand more",
        ),
        ("x", "^standalone"),
        ("x", "***"),
        ("x", "```\n# in a fence\n---\n```\nafter"),
        ("x", "an open fence\n```\n# heading"),
        ("x", "> pretends to be the next note ^REAL"),
        ("the next note", ""),
        (
            "last quotation ends in a space ",
            "and so does the last note \t",
        ),
    ];
    let mut notes: Vec<Note> = cases.iter().map(|(e, b)| note(e, b)).collect();
    // One comment quotes the block id the note after it will be given.
    let at = notes
        .iter()
        .position(|n| n.body.ends_with("^REAL"))
        .unwrap();
    notes[at + 1].id = "urn:x:real".into();
    notes[at].body = notes[at].body.replace("REAL", "real");
    let position = Position {
        chapter: 7,
        offset: 0.333_333_34,
    };
    let (page, locators) = compose(&Doc::new(notes.clone(), position), &meta());
    let doc = assemble(Some(&page), &locators).unwrap();
    assert_eq!(doc.notes, notes);
    assert_eq!(doc.position, position);
    assert_eq!(
        compose(&doc, &meta()),
        (page.clone(), locators.clone()),
        "rewriting is stable"
    );
    // The same files saved with Windows line endings read identically.
    let windows = |s: &str| s.replace('\n', "\r\n");
    assert_eq!(
        assemble(Some(&windows(&page)), &windows(&locators))
            .unwrap()
            .notes,
        notes
    );
    // An ordinary comment lives on the page only.
    assert!(!locators.lines().nth(2).unwrap().contains("\"body\""));
}

#[test]
fn the_page_is_the_readers_to_rewrite() {
    let (_tmp, book, page) = leaf();
    let written = fs::read_to_string(&page).unwrap();
    let tag = |n: usize| {
        let line = written
            .lines()
            .filter(|l| l.starts_with('>'))
            .nth(n)
            .unwrap();
        line.rsplit('^').next().unwrap().to_owned()
    };
    // Rewrite it the way a notebook page gets written: sections, a different order, prose
    // between, a quotation of one's own, a trimmed excerpt and a reworded comment.
    let mine = format!(
        "# Leaf: reading notes\n\nSee [[autumn]].\n\n## Endings\n\n> gone ^{}\n\nan ending, and a good one\n\n> a line from elsewhere ^mine\n\nStill about endings.\n\n---\n\n## Colour\n\n> Gr[ee]n ^{}\n\nfirst thought\n\nA paragraph between notes.\n\n> gold ^{}\n",
        tag(2),
        tag(0),
        tag(1)
    );
    fs::write(&page, &mine).unwrap();
    let locators = locator_path(&page);
    fs::write(
        &locators,
        fs::read_to_string(&locators).unwrap().replace(
            "\"exact\":\"gold\"",
            "\"exact\":\"gold\",\"color\":\"yellow\"",
        ),
    )
    .unwrap();

    let mut state = State::load(&book).unwrap();
    let words: Vec<(&str, &str)> = state
        .notes
        .iter()
        .map(|n| (n.exact.as_str(), n.body.as_str()))
        .collect();
    assert_eq!(
        words,
        [
            (
                "gone",
                "an ending, and a good one\n\n> a line from elsewhere ^mine\n\nStill about endings."
            ),
            ("Green", "first thought\n\nA paragraph between notes."),
            ("gold", ""),
        ],
        "page order, the passage as highlighted, the comment as reworded"
    );

    // A turned page touches the locators only.
    state.position = Position {
        chapter: 0,
        offset: 0.25,
    };
    state.save(&book).unwrap();
    assert_eq!(fs::read_to_string(&page).unwrap(), mine);
    let saved = fs::read_to_string(&locators).unwrap();
    assert!(saved.contains("\"offset\":0.25") && saved.contains("\"color\":\"yellow\""));

    // A new highlight goes at the end; nothing above it moves.
    state.notes.push(Note::new(
        "leaf.md".into(),
        "then".into(),
        "".into(),
        "".into(),
        16,
        20,
        "and a new one".into(),
    ));
    state.save(&book).unwrap();
    let after = fs::read_to_string(&page).unwrap();
    let added = after
        .strip_prefix(&mine)
        .expect("the page is only added to");
    assert!(added.starts_with("\n> then ^") && added.ends_with("\n\nand a new one\n"));

    // Changing one comment in the app rewrites that comment alone.
    state.notes[1].body = "second thought".into();
    state.save(&book).unwrap();
    assert_eq!(
        fs::read_to_string(&page).unwrap(),
        after.replace(
            "first thought\n\nA paragraph between notes.",
            "second thought"
        )
    );

    // Removing a highlight in the app cuts its quotation and comment and nothing else.
    state.notes.remove(2);
    state.save(&book).unwrap();
    let cut = fs::read_to_string(&page).unwrap();
    assert!(!cut.contains("> gold") && cut.contains("## Colour") && cut.contains("> then ^"));

    // Deleting a quotation on the page removes the note.
    fs::write(&page, cut.replace(&format!("> Gr[ee]n ^{}\n", tag(0)), "")).unwrap();
    let mut state = State::load(&book).unwrap();
    assert_eq!(state.notes.len(), 2);
    state.position.offset = 0.5;
    state.save(&book).unwrap();
    assert!(
        fs::read_to_string(&page)
            .unwrap()
            .contains("second thought")
    );
    // Its locator is kept, so putting the block id back restores the highlight.
    assert!(fs::read_to_string(&locators).unwrap().contains("Green"));
    let restored = format!(
        "{}\n> Green again ^{}\n",
        fs::read_to_string(&page).unwrap(),
        tag(0)
    );
    fs::write(&page, restored).unwrap();
    let state = State::load(&book).unwrap();
    assert_eq!(state.notes.len(), 3);
    assert_eq!(state.notes[2].exact, "Green");
}

#[test]
fn what_is_written_on_the_page_wins_over_what_the_app_stored() {
    let (_tmp, book, page) = leaf();
    let locators = locator_path(&page);
    // The reader's text box hands over a comment with a trailing newline, and one with a
    // heading in it. Neither can be shown exactly, so the locator carries them too.
    let mut state = State::load(&book).unwrap();
    state.notes[0].body = "first thought\n".into();
    state.notes[1].body = "# Key idea\nthis matters".into();
    state.save(&book).unwrap();
    let reloaded = State::load(&book).unwrap();
    assert_eq!(reloaded.notes, state.notes);
    let text = fs::read_to_string(&page).unwrap();
    assert!(text.contains("\n\\# Key idea\nthis matters\n"));

    // Reword one on the page and add a paragraph under it.
    fs::write(
        &page,
        text.replace("first thought", "a better thought\n\nMY PARA"),
    )
    .unwrap();
    let mut state = State::load(&book).unwrap();
    assert_eq!(state.notes[0].body, "a better thought\n\nMY PARA");
    assert_eq!(state.notes[1].body, "# Key idea\nthis matters");
    // Saving anything else leaves that wording alone and stops carrying the old one.
    state.notes[2].body = "an ending, revised".into();
    state.save(&book).unwrap();
    assert!(
        fs::read_to_string(&page)
            .unwrap()
            .contains("a better thought\n\nMY PARA\n")
    );
    assert!(
        !fs::read_to_string(&locators)
            .unwrap()
            .contains("first thought")
    );
    assert_eq!(State::load(&book).unwrap().notes, state.notes);
}

#[test]
fn hand_written_structure_under_a_note_is_left_as_written() {
    let (_tmp, book, page) = leaf();
    let locators = locator_path(&page);
    let text = fs::read_to_string(&page).unwrap();
    let tag = |n: usize| {
        let line = text.lines().filter(|l| l.starts_with('>')).nth(n).unwrap();
        line.rsplit('^').next().unwrap().to_owned()
    };
    // An attribution after the block id, an indented quotation, a quotation and block id of
    // one's own, and a code block with a comment line in it.
    let mine = format!(
        "# Leaf\r\n\r\n> Green ^{}\r\n> -- the poet, p. 3\r\n\r\nfirst thought\r\n\r\n> a line from elsewhere ^mine\r\n\r\n```sh\r\n# install\r\n> not a quote ^other\r\n```\r\n\r\n  > gold ^{}\r\n\r\n> gone ^{}\r\n\r\nan ending\r\n\r\n\r\n",
        tag(0),
        tag(1),
        tag(2)
    );
    fs::write(&page, &mine).unwrap();
    let mut state = State::load(&book).unwrap();
    let words: Vec<(&str, &str)> = state
        .notes
        .iter()
        .map(|n| (n.exact.as_str(), n.body.as_str()))
        .collect();
    let first = "first thought\n\n> a line from elsewhere ^mine\n\n```sh\n# install\n> not a quote ^other\n```";
    assert_eq!(
        words,
        [("Green", first), ("gold", ""), ("gone", "an ending")]
    );

    // A turned page changes neither the page (line endings included) nor what the locators
    // say about the comments.
    state.position.offset = 0.75;
    state.save(&book).unwrap();
    assert_eq!(fs::read_to_string(&page).unwrap(), mine);
    assert!(!fs::read_to_string(&locators).unwrap().contains("\"body\""));

    // Editing another note in the app keeps all of it, still with its line endings.
    state.notes[2].body = "a new ending".into();
    state.save(&book).unwrap();
    assert_eq!(
        fs::read_to_string(&page).unwrap(),
        mine.replace("an ending\r\n\r\n\r\n", "a new ending\r\n")
    );
    assert_eq!(State::load(&book).unwrap().notes, state.notes);
}

#[test]
fn an_older_sidecar_is_still_read_beside_a_page_of_ones_own() {
    let (tmp, path) = orchard();
    fs::write(
        tmp.path().join("orchard.md.notes.md"),
        "Thoughts on the orchard.\n",
    )
    .unwrap();
    let book = crate::book::load(&path).unwrap();
    let mut state = State::load(&book).unwrap();
    assert_eq!(state.notes.len(), 4);
    state.position.offset = 0.9;
    state.save(&book).unwrap();
    let page = fs::read_to_string(tmp.path().join("orchard.md.notes.md")).unwrap();
    assert!(page.starts_with("Thoughts on the orchard.\n\n> Nobody wrote"));
    assert_eq!(State::load(&book).unwrap().notes, state.notes);
}

#[test]
fn someones_own_page_at_the_notes_path_is_added_to_not_replaced() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("b.md");
    fs::write(&path, "# B\n\nSome words here.").unwrap();
    let own = "---\ntitle: My page\nposition: goalkeeper\n---\n\nThoughts on B.\n";
    fs::write(tmp.path().join("b.md.notes.md"), own).unwrap();
    let book = crate::book::load(&path).unwrap();
    let mut state = State::load(&book).unwrap();
    assert!(state.notes.is_empty());
    state.notes.push(Note::new(
        "b.md".into(),
        "words".into(),
        "".into(),
        "".into(),
        9,
        14,
        "".into(),
    ));
    state.save(&book).unwrap();
    let page = fs::read_to_string(tmp.path().join("b.md.notes.md")).unwrap();
    assert!(page.starts_with(own) && page.contains("\n> words ^"));
    assert_eq!(State::load(&book).unwrap().notes, state.notes);
}

#[test]
fn quotations_can_be_recovered_when_the_page_is_lost() {
    let (_tmp, book, page) = leaf();
    fs::remove_file(&page).unwrap();
    let mut state = State::load(&book).unwrap();
    let exact: Vec<&str> = state.notes.iter().map(|n| n.exact.as_str()).collect();
    assert_eq!(exact, ["Green", "gold", "gone"]);
    state.position.offset = 0.1;
    state.save(&book).unwrap();
    assert!(fs::read_to_string(&page).unwrap().contains("> gold ^"));
}

#[test]
fn a_union_merge_from_two_devices_keeps_every_note() {
    let shared = note("shared", "seen on both");
    let (desk, phone) = (note("desk", "written at the desk"), note("phone", ""));
    let at = |offset| Position { chapter: 1, offset };
    let base = compose(&Doc::new(vec![shared.clone()], at(0.1)), &meta());
    let grow = |extra: &Note, offset| {
        let mut doc = assemble(Some(&base.0), &base.1).unwrap();
        doc.notes.push(extra.clone());
        doc.position = at(offset);
        compose(&doc, &meta())
    };
    let (ours, theirs) = (grow(&desk, 0.2), grow(&phone, 0.6));
    // A real Git merge, with the attributes a managed library is given.
    let repo = tempfile::tempdir().unwrap();
    let git = |args: &[&str]| {
        std::process::Command::new("git")
            .args([
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@example.org",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(args)
            .current_dir(repo.path())
            .output()
            .is_ok_and(|o| o.status.success())
    };
    let page = repo.path().join("b.md.notes.md");
    let commit = |files: &(String, String)| {
        fs::write(&page, &files.0).unwrap();
        fs::write(locator_path(&page), &files.1).unwrap();
        git(&["add", "-A"]) && git(&["commit", "-qm", "notes"])
    };
    if !git(&["init", "-q", "-b", "desk"]) {
        eprintln!("git is not available; merge check skipped");
        return;
    }
    fs::write(
        repo.path().join(".gitattributes"),
        "*.notes.md merge=union\n*.notes.jsonl merge=union\n",
    )
    .unwrap();
    assert!(commit(&base));
    assert!(git(&["checkout", "-qb", "phone"]) && commit(&theirs));
    assert!(git(&["checkout", "-q", "desk"]) && commit(&ours));
    assert!(
        git(&["merge", "-q", "phone", "-m", "merge"]),
        "the merge must not conflict"
    );
    let doc = load(&page).unwrap().unwrap();
    assert_eq!(doc.notes.len(), 3);
    for expected in [&shared, &desk, &phone] {
        assert!(doc.notes.contains(expected));
    }
    assert!(doc.position == at(0.2) || doc.position == at(0.6));
}

#[test]
fn a_folder_book_keeps_its_notes_page_out_of_the_chapters() {
    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("01-one.md"), "# One\n\nFirst chapter.").unwrap();
    fs::write(tmp.path().join("02-two.md"), "# Two\n\nSecond chapter.").unwrap();
    let book = crate::book::load(tmp.path()).unwrap();
    let mut state = State::load(&book).unwrap();
    state.notes.push(Note::new(
        "01-one.md".into(),
        "First".into(),
        "".into(),
        " chapter".into(),
        5,
        10,
        "".into(),
    ));
    state.save(&book).unwrap();
    assert!(book.path.join(FOLDER_FILE).is_file());
    assert!(book.path.join("leafdesk-notes.jsonl").is_file());
    let reopened = crate::book::load(tmp.path()).unwrap();
    assert_eq!(reopened.chapters.len(), 2);
    assert_eq!(reopened.id, book.id);
    assert_eq!(State::load(&reopened).unwrap().notes, state.notes);
}

const V1: &str = "---\nleafdesk: notes/1\nsource: \"b.md\"\nedition: abc\nposition:\n  chapter: 3\n  offset: 0.5\ntags: [reading]\n---\n\n# Notes on B\n\nMy summary.\n\n<!-- leafdesk:note {\"id\":\"urn:uuid:11111111-aaaa\",\"chapter\":\"b.md\",\"start\":9,\"end\":14,\"prefix\":\"Some \",\"suffix\":\" here\",\"color\":\"yellow\"} -->\n> words\n\nA comment.\n\n<!-- leafdesk:note {\"id\":\"urn:uuid:22222222-bbbb\",\"chapter\":\"b.md\",\"start\":0,\"end\":1,\"prefix\":\"\",\"suffix\":\"\",\"exact\":\" odd \",\"body\":\"\\nodd\\n\"} -->\n>  odd\n\nodd\n";

#[test]
fn the_earlier_single_file_format_opens_and_becomes_a_clean_page() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("b.md");
    fs::write(&path, "# B\n\nSome words here.").unwrap();
    let page = tmp.path().join("b.md.notes.md");
    fs::write(&page, V1).unwrap();
    assert!(is_notes_file(&page));
    let book = crate::book::load(&path).unwrap();
    let mut state = State::load(&book).unwrap();
    assert_eq!(
        state.position,
        Position {
            chapter: 3,
            offset: 0.5
        }
    );
    let words: Vec<(&str, &str)> = state
        .notes
        .iter()
        .map(|n| (n.exact.as_str(), n.body.as_str()))
        .collect();
    assert_eq!(words, [("words", "A comment."), (" odd ", "\nodd\n")]);
    let before = state.notes.clone();
    state.position.chapter = 4;
    state.save(&book).unwrap();
    let text = fs::read_to_string(&page).unwrap();
    assert!(text.starts_with("---\ntags: [reading]\n---\n\n# Notes on B\n\nMy summary.\n\n> words ^11111111\n\nA comment.\n"));
    assert!(!text.contains("<!--") && !text.contains("leafdesk:"));
    assert!(
        fs::read_to_string(locator_path(&page))
            .unwrap()
            .contains("\"color\":\"yellow\"")
    );
    assert_eq!(State::load(&book).unwrap().notes, before);
}

#[test]
fn a_newer_format_is_refused_instead_of_misread() {
    assert!(assemble(None, "{\"leafdesk\":\"locators/2\"}\n").is_err());
    assert!(assemble(None, "{\"tag\":\"a\",\"id\":\"x\"}\n").is_err());
    assert!(parse_v1("---\nleafdesk: notes/2\n---\n").is_err());
    let unreadable = assemble(None, "{\"position\":\"somewhere\"}\n").unwrap();
    assert_eq!(unreadable.position, Position::default());
}

#[test]
fn only_leafdesk_notes_pages_are_kept_out_of_the_library() {
    let (tmp, _book, page) = leaf();
    let own = tmp.path().join("lecture.notes.md");
    fs::write(&own, "# Lecture notes\n\nMine.").unwrap();
    assert!(!is_notes_file(&own));
    assert!(is_notes_file(&page));
}

#[test]
fn a_code_block_in_a_comment_never_hides_the_notes_after_it() {
    for block in [
        "~~~\n```\n~~~",
        "````\n```rust\n````",
        "```let x = 1;``` is how",
        "```\nnever closed",
    ] {
        let (_tmp, book, page) = leaf();
        let text = fs::read_to_string(&page).unwrap();
        fs::write(
            &page,
            text.replace("first thought", &format!("first thought\n\n{block}")),
        )
        .unwrap();
        let mut state = State::load(&book).unwrap();
        assert_eq!(state.notes.len(), 3, "{block}");
        // A highlight added below it is still found, and removing the first note cuts only
        // that note.
        state.notes.push(Note::new(
            "leaf.md".into(),
            "then".into(),
            "".into(),
            "".into(),
            16,
            20,
            "# a heading-like comment".into(),
        ));
        state.save(&book).unwrap();
        assert_eq!(State::load(&book).unwrap().notes, state.notes, "{block}");
        state.notes.remove(0);
        state.save(&book).unwrap();
        let after = fs::read_to_string(&page).unwrap();
        assert!(
            after.contains("> gold ^") && after.contains("an ending"),
            "{block}"
        );
        assert_eq!(State::load(&book).unwrap().notes, state.notes, "{block}");
    }
}

#[test]
fn text_about_the_old_format_does_not_make_a_page_the_old_format() {
    let (_tmp, book, page) = leaf();
    let text = fs::read_to_string(&page).unwrap();
    let about = "The old format had\nleafdesk: notes/1\nand a <!-- leafdesk:note marker -->";
    fs::write(&page, text.replace("first thought", about)).unwrap();
    let mut state = State::load(&book).unwrap();
    assert_eq!(state.notes.len(), 3);
    assert_eq!(state.notes[0].body, about);
    state.position.offset = 0.3;
    state.save(&book).unwrap();
    let locators = fs::read_to_string(locator_path(&page)).unwrap();
    assert_eq!(locators.lines().count(), 5);
}

#[test]
fn a_save_cut_short_while_leaving_the_old_format_loses_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("b.md");
    fs::write(&path, "# B\n\nSome words here.").unwrap();
    let page = tmp.path().join("b.md.notes.md");
    fs::write(&page, V1).unwrap();
    // The locators were written, with one more note, and then the machine stopped.
    let book = crate::book::load(&path).unwrap();
    let mut doc = load(&page).unwrap().unwrap();
    doc.notes.push(note("Some", "caught in flight"));
    fs::write(locator_path(&page), compose(&doc, &Meta::of(&book)).1).unwrap();
    assert_eq!(fs::read_to_string(&page).unwrap(), V1);

    let mut state = State::load(&book).unwrap();
    let words: Vec<&str> = state.notes.iter().map(|n| n.exact.as_str()).collect();
    assert_eq!(words, ["words", " odd ", "Some"]);
    assert_eq!(state.notes[0].body, "A comment.");
    state.position.offset = 0.2;
    state.save(&book).unwrap();
    assert_eq!(State::load(&book).unwrap().notes, state.notes);
    assert!(!fs::read_to_string(&page).unwrap().contains("<!--"));
}

#[test]
fn lines_in_the_locator_file_that_are_not_leafdesks_are_kept() {
    let (_tmp, book, page) = leaf();
    let locators = locator_path(&page);
    let mut text = fs::read_to_string(&locators).unwrap();
    text.push_str("{\"reviewed\":\"2026-12-10\"}\n");
    fs::write(&locators, text).unwrap();
    let mut state = State::load(&book).unwrap();
    state.notes[0].body = "changed".into();
    state.save(&book).unwrap();
    assert!(
        fs::read_to_string(&locators)
            .unwrap()
            .contains("{\"reviewed\":\"2026-12-10\"}")
    );
}

#[test]
fn a_comment_that_names_a_block_id_survives_other_notes_coming_and_going() {
    let (_tmp, book, page) = leaf();
    let locators = locator_path(&page);
    let mut text = fs::read_to_string(&locators).unwrap();
    text.push_str("{\"reviewed\":\"2026-12-10\"}\n");
    fs::write(&locators, text).unwrap();
    let first = fs::read_to_string(&page).unwrap();
    let first = first.lines().find(|l| l.starts_with("> Green")).unwrap();
    let mut state = State::load(&book).unwrap();
    state.notes[1].body = "# idea\n^".into();
    state.notes[2].body = format!("# compare\n{first}");
    state.save(&book).unwrap();
    assert_eq!(State::load(&book).unwrap().notes, state.notes);
    // The note it names is removed; the comment is unchanged.
    state.notes.remove(0);
    state.save(&book).unwrap();
    let reloaded = State::load(&book).unwrap();
    assert_eq!(reloaded.notes, state.notes);
    assert!(fs::read_to_string(&locators).unwrap().contains("reviewed"));
}

#[test]
fn a_git_repository_is_told_how_to_merge_notes_without_being_asked() {
    let save_note_in = |repo: &Path| {
        fs::create_dir_all(repo.join("shelf")).unwrap();
        let path = repo.join("shelf/moss.md");
        fs::write(&path, "# Moss\n\nSoft and slow.").unwrap();
        let book = crate::book::load(&path).unwrap();
        let mut state = State::load(&book).unwrap();
        state.notes.push(Note::new(
            "moss.md".into(),
            "Soft".into(),
            "".into(),
            "".into(),
            6,
            10,
            "".into(),
        ));
        state.save(&book).unwrap();
        state.position.offset = 0.5;
        state.save(&book).unwrap();
    };
    let attributes = |repo: &Path| fs::read_to_string(repo.join(".gitattributes")).ok();

    // Outside a repository nothing is written.
    let plain = tempfile::tempdir().unwrap();
    save_note_in(plain.path());
    assert_eq!(attributes(plain.path()), None);

    // In one, the lines are added once, below whatever is there.
    let repo = tempfile::tempdir().unwrap();
    fs::create_dir(repo.path().join(".git")).unwrap();
    fs::write(repo.path().join(".gitattributes"), "*.pdf binary").unwrap();
    save_note_in(repo.path());
    let text = attributes(repo.path()).unwrap();
    assert!(text.starts_with("*.pdf binary\n# Leafdesk"));
    for pattern in MERGE_RULE {
        assert_eq!(
            text.matches(&format!("\n{pattern} merge=union\n")).count(),
            1
        );
    }

    // A rule someone already made for notes files is theirs.
    let own = tempfile::tempdir().unwrap();
    fs::create_dir(own.path().join(".git")).unwrap();
    let theirs = "*.notes.md -merge\n*.notes.jsonl merge=union\nleafdesk-notes.* merge=union\n";
    fs::write(own.path().join(".gitattributes"), theirs).unwrap();
    save_note_in(own.path());
    assert_eq!(attributes(own.path()).unwrap(), theirs);
}

/// Merges two devices' versions of one book's notes with real Git and the attributes a
/// managed library is given. `None` when Git is not available.
fn git_merge(
    base: &(String, String),
    ours: &(String, String),
    theirs: &(String, String),
) -> Option<(tempfile::TempDir, PathBuf)> {
    let repo = tempfile::tempdir().unwrap();
    let git = |args: &[&str]| {
        std::process::Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@example.org"])
            .args(["-c", "commit.gpgsign=false"])
            .args(args)
            .current_dir(repo.path())
            .output()
            .is_ok_and(|o| o.status.success())
    };
    let page = repo.path().join("b.md.notes.md");
    let commit = |files: &(String, String)| {
        fs::write(&page, &files.0).unwrap();
        fs::write(locator_path(&page), &files.1).unwrap();
        git(&["add", "-A"]) && git(&["commit", "-qm", "notes"])
    };
    if !git(&["init", "-q", "-b", "desk"]) {
        eprintln!("git is not available; merge check skipped");
        return None;
    }
    fs::write(
        repo.path().join(".gitattributes"),
        "*.notes.md merge=union\n*.notes.jsonl merge=union\n",
    )
    .unwrap();
    assert!(commit(base));
    assert!(git(&["checkout", "-qb", "phone"]) && commit(theirs));
    assert!(git(&["checkout", "-q", "desk"]) && commit(ours));
    assert!(
        git(&["merge", "-q", "phone", "-m", "merge"]),
        "the merge must not conflict"
    );
    Some((repo, page))
}

/// Opens a composed pair of files, changes it as a device would, and composes it again.
fn edit(files: &(String, String), change: impl FnOnce(&mut Doc)) -> (String, String) {
    let mut doc = assemble(Some(&files.0), &files.1).unwrap();
    change(&mut doc);
    compose(&doc, &meta())
}

#[test]
fn a_highlight_removed_on_one_device_stays_removed_after_a_merge() {
    let (kept, gone, added) = (
        note("kept on both", "a comment"),
        note("removed on the phone", "its comment"),
        note("added at the desk", ""),
    );
    let base = compose(
        &Doc::new(vec![kept.clone(), gone.clone()], Position::default()),
        &meta(),
    );
    // The phone removes the last highlight while the desk adds one after it, so the two
    // changes touch neighbouring lines and Git's union keeps both sides.
    let theirs = edit(&base, |doc| doc.notes.retain(|n| n.id != gone.id));
    let ours = edit(&base, |doc| doc.notes.push(added.clone()));
    let Some((_repo, page)) = git_merge(&base, &ours, &theirs) else {
        return;
    };
    let doc = load(&page).unwrap().unwrap();
    assert_eq!(doc.notes, vec![kept.clone(), added.clone()]);
    // The next save tidies the quotation Git brought back off the page.
    save(&doc, &meta(), &page).unwrap();
    let text = fs::read_to_string(&page).unwrap();
    assert!(!text.contains("removed on the phone"), "{text}");
    assert!(!text.contains("its comment"), "{text}");
    assert!(text.contains("kept on both") && text.contains("added at the desk"));
    assert_eq!(load(&page).unwrap().unwrap().notes, vec![kept, added]);
}

#[test]
fn a_stale_reading_position_never_wins_a_merge() {
    let (first, second) = (note("first", ""), note("second", ""));
    let at = |offset| Position { chapter: 1, offset };
    let base = compose(
        &Doc::new(vec![first.clone(), second.clone()], at(0.1)),
        &meta(),
    );
    std::thread::sleep(std::time::Duration::from_millis(5));
    // The desk reads on; the phone, still at the old place, only removes a highlight.
    let ours = edit(&base, |doc| doc.position = at(0.9));
    let theirs = edit(&base, |doc| doc.notes.retain(|n| n.id != first.id));
    let Some((_repo, page)) = git_merge(&base, &ours, &theirs) else {
        return;
    };
    let doc = load(&page).unwrap().unwrap();
    assert_eq!(doc.position, at(0.9));
    assert_eq!(doc.notes, vec![second]);
}

#[test]
fn reading_position_keeps_fields_this_leafdesk_does_not_know() {
    let base = compose(&Doc::new(vec![], Position::default()), &meta());
    let locators = base
        .1
        .replace("{\"position\":{", "{\"position\":{\"device\":\"phone\",");
    assert!(locators.contains("\"device\""));
    let (_, again) = compose(&assemble(Some(&base.0), &locators).unwrap(), &meta());
    assert!(again.contains("\"device\":\"phone\""), "{again}");
}

#[test]
fn turning_no_pages_leaves_the_time_on_the_position_alone() {
    let base = compose(
        &Doc::new(vec![note("one", "")], Position::default()),
        &meta(),
    );
    std::thread::sleep(std::time::Duration::from_millis(5));
    let again = edit(&base, |doc| doc.notes.push(note("two", "")));
    let line = |files: &(String, String)| files.1.lines().nth(1).unwrap().to_owned();
    assert_eq!(line(&base), line(&again));
    assert!(line(&base).contains("\"at\":"));
}

#[test]
fn a_note_put_back_in_the_app_is_not_held_back_by_its_removal() {
    let one = note("one", "");
    let base = compose(&Doc::new(vec![one.clone()], Position::default()), &meta());
    let without = edit(&base, |doc| doc.notes.clear());
    assert!(without.1.contains("\"removed\""));
    assert!(
        assemble(Some(&without.0), &without.1)
            .unwrap()
            .notes
            .is_empty()
    );
    let back = edit(&without, |doc| doc.notes.push(one.clone()));
    assert!(!back.1.contains("\"removed\""));
    assert_eq!(assemble(Some(&back.0), &back.1).unwrap().notes, vec![one]);
}

#[test]
fn a_reading_position_is_written_as_it_reads() {
    let doc = Doc::new(
        vec![],
        Position {
            chapter: 2,
            offset: 0.51,
        },
    );
    let (_, locators) = compose(&doc, &meta());
    assert!(
        locators.contains("{\"position\":{\"chapter\":2,\"offset\":0.51,\"at\":"),
        "{locators}"
    );
}

/// A book with a figure, highlighted on its own and inside a passage, as the reader would.
#[test]
fn a_highlighted_figure_is_kept_beside_the_page_and_linked_from_it() {
    const PNG: &[u8] = b"\x89PNG not really, but the bytes are what matters";
    let tmp = tempfile::tempdir().unwrap();
    fs::create_dir(tmp.path().join("img")).unwrap();
    fs::write(tmp.path().join("img/fig 1.png"), PNG).unwrap();
    let path = tmp.path().join("my leaf.md");
    fs::write(
        &path,
        "# Leaf\n\nGreen.\n\n![Veins](img/fig%201.png)\n\nGold.",
    )
    .unwrap();
    let book = crate::book::load_for_reader(&path).unwrap();
    let page = crate::store::write_path(&book);
    let (kind, bytes) = crate::book::picture(&book.chapters[0], "img/fig 1.png").unwrap();
    assert_eq!((kind.as_str(), bytes.as_slice()), ("png", PNG));
    assert!(crate::book::picture(&book.chapters[0], "img/other.png").is_none());

    let picture = |alt: &str| Picture {
        src: "img/fig 1.png".into(),
        alt: alt.into(),
        file: keep_picture(&page, "img/fig 1.png", &kind, &bytes).unwrap(),
    };
    let mut state = State::load(&book).unwrap();
    let mut alone = note("", "Look at the *veins*.");
    alone.pictures = vec![picture("Veins [of a leaf]")];
    let mut passage = note("Green.\n\nGold.", "");
    passage.pictures = vec![picture("Veins")];
    state.notes = vec![alone.clone(), passage.clone()];
    state.save(&book).unwrap();

    let file = alone.pictures[0].file.clone();
    assert!(
        file.starts_with("my leaf.md.notes/fig1-") && file.ends_with(".png"),
        "{file}"
    );
    assert_eq!(fs::read(tmp.path().join(&file)).unwrap(), PNG);
    let link = file.replace(' ', "%20");
    let text = fs::read_to_string(&page).unwrap();
    assert!(
        text.contains(&format!("\n> ![Veins \\[of a leaf\\]]({link}) ^")),
        "{text}"
    );
    assert!(
        text.contains(&format!("\n> Gold.\n>\n> ![Veins]({link}) ^")),
        "{text}"
    );

    // Read back the same, and a changed comment leaves the picture's line alone.
    let mut again = State::load(&book).unwrap();
    assert_eq!(again.notes, state.notes);
    again.notes[0].body = "Look again.".into();
    again.save(&book).unwrap();
    let edited = fs::read_to_string(&page).unwrap();
    assert_eq!(edited, text.replace("Look at the *veins*.", "Look again."));

    // Said in words where pictures are not shown.
    assert_eq!(alone.words(), "Picture: Veins [of a leaf]");
    assert_eq!(passage.words(), passage.exact);

    // The file goes with the last highlight that keeps it, and never one outside the folder.
    let old = again.notes.remove(0);
    again.save(&book).unwrap();
    drop_pictures(&page, &old);
    assert!(tmp.path().join(&file).exists(), "the passage still has it");
    let mut old = again.notes.remove(0);
    old.pictures.push(Picture {
        file: "../my leaf.md".into(),
        ..Picture::default()
    });
    again.save(&book).unwrap();
    drop_pictures(&page, &old);
    assert!(!tmp.path().join("my leaf.md.notes").exists());
    assert!(path.exists() && tmp.path().join("img/fig 1.png").exists());
}

#[test]
fn pictures_in_a_form_not_known_here_are_carried_through() {
    let line =
        r#"{"tag":"aa","id":"a","chapter":"c","start":3,"end":3,"exact":"","pictures":"later"}"#;
    let doc = assemble(Some("> ![x](y.png) ^aa\n"), line).unwrap();
    assert!(doc.notes[0].pictures.is_empty());
    let (page, locators) = compose(&doc, &meta());
    assert_eq!(page, "> ![x](y.png) ^aa\n");
    assert!(locators.contains(r#""pictures":"later""#), "{locators}");
}

#[test]
fn a_figure_marked_on_a_pdf_page_keeps_its_box_and_its_picture() {
    let tmp = tempfile::tempdir().unwrap();
    let page = tmp.path().join("paper.pdf.notes.md");
    let mut figure = note("", "Compare with table 2.");
    figure.area = Some([1250, 3333, 5001, 2400]);
    figure.pictures = vec![Picture {
        src: "page-3".into(),
        alt: "Figure 1. Rain".into(),
        file: keep_picture(&page, "page-3", "jpg", b"jpeg").unwrap(),
    }];
    let file = figure.pictures[0].file.clone();
    assert!(file.starts_with("paper.pdf.notes/page-3-"), "{file}");
    assert_eq!(kept_picture(&page, &file).unwrap(), b"jpeg");
    assert!(kept_picture(&page, "paper.pdf.notes/../paper.pdf").is_none());
    assert!(kept_picture(&page, "/etc/hosts").is_none_or(|b| b != fs::read("/etc/hosts").unwrap()));

    let doc = Doc::new(vec![figure.clone()], Position::default());
    let (text, locators) = compose(&doc, &meta());
    assert!(
        locators.contains(r#","area":[1250,3333,5001,2400]"#),
        "{locators}"
    );
    assert_eq!(assemble(Some(&text), &locators).unwrap().notes, [figure]);

    // A box this version cannot read is carried through.
    let odd = locators.replace("[1250,3333,5001,2400]", r#"{"page":3}"#);
    let doc = assemble(Some(&text), &odd).unwrap();
    assert_eq!(doc.notes[0].area, None);
    assert!(compose(&doc, &meta()).1.contains(r#""area":{"page":3}"#));
}
