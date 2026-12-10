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
    let markdown = fs::read_to_string(&target).unwrap();
    assert!(markdown.contains("\n# Notes on The Orchard Ledger\n"));
    assert!(markdown.contains("\n> Nobody wrote any of this down.\n> The wasps did the auditing.\n\nWho audits the wasps?\n"));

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
    assert_eq!(fs::read_to_string(&target).unwrap(), markdown);
}

#[test]
fn conversion_never_replaces_an_existing_notes_file() {
    let (tmp, path) = orchard();
    let target = tmp.path().join("orchard.md.notes.md");
    fs::write(&target, "My own page.\n").unwrap();
    let mut out = Vec::new();
    cli(&[path.into()], &mut out).unwrap();
    assert!(String::from_utf8(out).unwrap().starts_with("skipped"));
    assert_eq!(fs::read_to_string(&target).unwrap(), "My own page.\n");
}

#[test]
fn awkward_text_survives_a_round_trip() {
    let meta = Meta {
        source: "a \"b\".md".into(),
        edition: "abc".into(),
        title: "T".into(),
    };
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
            "last quotation ends in a space ",
            "and so does the last note \t",
        ),
    ];
    let notes: Vec<Note> = cases.iter().map(|(e, b)| note(e, b)).collect();
    let position = Position {
        chapter: 7,
        offset: 0.333_333_34,
    };
    let text = render(&Doc::new(notes.clone(), position), &meta);
    let doc = parse(&text).unwrap();
    assert_eq!(doc.notes, notes);
    assert_eq!(doc.position, position);
    assert_eq!(render(&doc, &meta), text, "rewriting is stable");
    // The same file saved with Windows line endings reads identically.
    assert_eq!(parse(&text.replace('\n', "\r\n")).unwrap().notes, notes);
    // Ordinary notes need nothing but the locator in the hidden line.
    let first = text.lines().find(|l| is_marker(l)).unwrap();
    assert!(!first.contains("\"exact\"") && !first.contains("\"body\""));
}

#[test]
fn hand_edits_and_unknown_fields_are_kept_when_the_app_saves() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("leaf.md");
    fs::write(&path, "# Leaf\n\nGreen and then gold.").unwrap();
    let book = crate::book::load(&path).unwrap();
    let mut state = State::load(&book).unwrap();
    state.notes.push(Note::new(
        "leaf.md".into(),
        "Green".into(),
        "".into(),
        " and then".into(),
        6,
        11,
        "first thought".into(),
    ));
    state.save(&book).unwrap();
    let file = store::sidecar_path(&book);
    // Edit it as one would in Obsidian: a summary, a property, a tag on the note, new wording.
    let edited = fs::read_to_string(&file)
        .unwrap()
        .replace("edition:", "tags: [reading]\nedition:")
        .replace(
            "# Notes on Leaf",
            "# Notes on Leaf\n\nMy summary, with a [[link]].",
        )
        .replace(
            "\"suffix\":\" and then\"",
            "\"suffix\":\" and then\",\"color\":\"yellow\"",
        )
        .replace("first thought", "second thought");
    fs::write(&file, edited).unwrap();

    let mut state = State::load(&book).unwrap();
    assert_eq!(state.notes[0].body, "second thought");
    state.position = Position {
        chapter: 0,
        offset: 0.25,
    };
    state.save(&book).unwrap();
    let saved = fs::read_to_string(&file).unwrap();
    for kept in [
        "tags: [reading]",
        "My summary, with a [[link]].",
        "\"color\":\"yellow\"",
        "second thought",
        "position: {chapter: 0, offset: 0.25}",
    ] {
        assert!(saved.contains(kept), "{kept} missing from\n{saved}");
    }
}

#[test]
fn a_union_merge_from_two_devices_keeps_every_note() {
    let meta = Meta {
        source: "b.md".into(),
        edition: "abc".into(),
        title: "B".into(),
    };
    let shared = note("shared", "seen on both");
    let (desk, phone) = (note("desk", "written at the desk"), note("phone", ""));
    let at = |offset| Position { chapter: 1, offset };
    let base = render(&Doc::new(vec![shared.clone()], at(0.1)), &meta);
    let ours = render(
        &Doc::new(vec![shared.clone(), desk.clone()], at(0.2)),
        &meta,
    );
    let theirs = render(
        &Doc::new(vec![shared.clone(), phone.clone()], at(0.6)),
        &meta,
    );
    // A real Git merge, with the attribute a managed library is given.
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
    let file = repo.path().join("b.md.notes.md");
    let commit = |text: &str| {
        fs::write(&file, text).unwrap();
        git(&["add", "-A"]) && git(&["commit", "-qm", "notes"])
    };
    if !git(&["init", "-q", "-b", "desk"]) {
        eprintln!("git is not available; merge check skipped");
        return;
    }
    fs::write(
        repo.path().join(".gitattributes"),
        "*.notes.md merge=union\n",
    )
    .unwrap();
    assert!(commit(&base));
    assert!(git(&["checkout", "-qb", "phone"]) && commit(&theirs));
    assert!(git(&["checkout", "-q", "desk"]) && commit(&ours));
    assert!(
        git(&["merge", "-q", "phone", "-m", "merge"]),
        "the merge must not conflict"
    );
    let doc = parse(&fs::read_to_string(&file).unwrap()).unwrap();
    assert_eq!(doc.notes.len(), 3);
    for expected in [&shared, &desk, &phone] {
        assert!(doc.notes.contains(expected));
    }
    assert!(doc.position == at(0.2) || doc.position == at(0.6));
    // A block that arrives twice is one note; two different versions are both kept.
    let twice = format!("{ours}\n{}", &ours[ours.find(MARK).unwrap()..]);
    assert_eq!(parse(&twice).unwrap().notes.len(), 2);
    let changed = format!(
        "{ours}\n{}",
        ours[ours.find(MARK).unwrap()..].replace("\"start\":3", "\"start\":4")
    );
    let kept = parse(&changed).unwrap().notes;
    assert_eq!(kept.len(), 4);
    assert_eq!(kept[2].id, format!("{}-2", shared.id));
    assert_eq!(parse(&changed).unwrap().notes, kept);
}

#[test]
fn a_folder_book_keeps_its_notes_file_out_of_the_chapters() {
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
    let reopened = crate::book::load(tmp.path()).unwrap();
    assert_eq!(reopened.chapters.len(), 2);
    assert_eq!(reopened.id, book.id);
    assert_eq!(State::load(&reopened).unwrap().notes, state.notes);
}

#[test]
fn a_newer_format_is_refused_instead_of_misread() {
    assert!(parse("---\nleafdesk: notes/2\n---\n").is_err());
    assert!(parse("<!-- leafdesk:note {\"id\":\"x\"} -->\n> q\n").is_err());
    assert!(
        parse("Just a page someone wrote.\n")
            .unwrap()
            .notes
            .is_empty()
    );
}

#[test]
fn a_position_rewritten_by_an_editor_is_still_read() {
    let block = "\u{feff}---\nleafdesk: notes/1\nposition:\n  chapter: 3\n  offset: 0.5\ntags:\n  - a\n---\n";
    let doc = parse(block).unwrap();
    assert_eq!(
        doc.position,
        Position {
            chapter: 3,
            offset: 0.5
        }
    );
    assert_eq!(doc.front, ["tags:", "  - a"]);
    assert_eq!(
        parse("---\nposition: somewhere\n---\n").unwrap().position,
        Position::default()
    );
}

#[test]
fn only_leafdesk_notes_files_are_kept_out_of_the_library() {
    let tmp = tempfile::tempdir().unwrap();
    let (own, ours) = (
        tmp.path().join("lecture.notes.md"),
        tmp.path().join("b.md.notes.md"),
    );
    fs::write(&own, "# Lecture notes\n\nMine.").unwrap();
    fs::write(
        &ours,
        render(
            &Doc::default(),
            &Meta {
                source: "b.md".into(),
                edition: "e".into(),
                title: "B".into(),
            },
        ),
    )
    .unwrap();
    assert!(!is_notes_file(&own));
    assert!(is_notes_file(&ours));
}
