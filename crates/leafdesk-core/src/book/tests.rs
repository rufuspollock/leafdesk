use super::*;
#[test]
fn epub_spine_metadata_formatting_and_links() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/garden.epub");
    let book = load(&path).unwrap();
    assert_eq!(book.title, "A Small Garden");
    assert_eq!(book.author, "Rowan Vale");
    assert_eq!(book.chapters.len(), 2);
    assert_eq!(book.chapters[0].id, "Book/First light.xhtml");
    assert!(book.chapters[0].html.contains("<em>garden</em>"));
    assert!(
        book.chapters[0]
            .html
            .contains("data-chapter=\"Book/2.xhtml\"")
    );
    let body = scraper::Html::parse_fragment(&book.chapters[0].html);
    let joined = body.root_element().text().collect::<String>();
    assert!(joined.contains("leaves.\nI opened the gate"));
    assert!(book.chapters[0].text.contains("café"));
}
#[test]
fn a_file_the_contents_leaves_out_continues_the_chapter_before_it() {
    use std::io::Write;
    let tmp = tempfile::tempdir().unwrap();
    let write = |name: &str, listed: &[(usize, &str)]| {
        let path = tmp.path().join(name);
        let mut zip = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
        let mut put = |name: &str, text: &str| {
            zip.start_file(name, zip::write::SimpleFileOptions::default())
                .unwrap();
            zip.write_all(text.as_bytes()).unwrap();
        };
        put("META-INF/container.xml", r#"<container><rootfiles><rootfile full-path="book.opf"/></rootfiles></container>"#);
        let (mut manifest, mut spine) = (String::new(), String::new());
        for i in 0..5 {
            manifest += &format!(r#"<item id="p{i}" href="index_split_00{i}.html" media-type="application/xhtml+xml"/>"#);
            spine += &format!(r#"<itemref idref="p{i}"/>"#);
            let heading = if i == 4 { "<h2>Index</h2>" } else { "" };
            put(&format!("index_split_00{i}.html"), &format!("<html><body>{heading}<p>Part {i}.</p></body></html>"));
        }
        put("book.opf", &format!(r#"<package><metadata><title>Curses</title></metadata><manifest>{manifest}<item id="ncx" href="toc.ncx" media-type="application/x-dtbncx+xml"/></manifest><spine>{spine}</spine></package>"#));
        let points: String = listed
            .iter()
            .map(|(i, name)| format!(r#"<navPoint><navLabel><text>{name}</text></navLabel><content src="index_split_00{i}.html"/></navPoint>"#))
            .collect();
        put("toc.ncx", &format!("<ncx><navMap>{points}</navMap></ncx>"));
        zip.finish().unwrap();
        let book = load(&path).unwrap();
        book.chapters.into_iter().map(|c| c.title).collect::<Vec<_>>()
    };
    assert_eq!(
        write("cut.epub", &[(1, "Notes")]),
        ["Curses", "Notes", "Notes (continued)", "Notes (continued)", "Index"]
    );
    // With no contents to go by, the file's own name is all there is.
    assert_eq!(write("bare.epub", &[])[0], "index split 000");
}
#[test]
fn markdown_folder_respects_summary_order_and_inline_formatting() {
    let tmp = tempfile::tempdir().unwrap();
    for (name, md) in [
        ("SUMMARY.md", "# Summary\n- [B](b.md)\n- [A](a.md)"),
        ("a.md", "# A"),
        ("b.md", "# B\n\nA **quiet** book."),
    ] {
        std::fs::write(tmp.path().join(name), md).unwrap();
    }
    let book = load(tmp.path()).unwrap();
    assert_eq!(
        book.chapters
            .iter()
            .map(|c| c.id.as_str())
            .collect::<Vec<_>>(),
        ["b.md", "a.md"]
    );
    assert!(book.chapters[0].html.contains("<strong>quiet</strong>"));
}
#[test]
fn rendered_book_markup_cannot_introduce_active_content() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("test.md");
    std::fs::write(&path,"# Test\n\n<script>alert(1)</script>\n\n<img onerror=\"bad()\" src=\"https://example.com/image.jpg\">").unwrap();
    let html = &load(&path).unwrap().chapters[0].html;
    assert!(!html.contains("<script"));
    assert!(!html.contains("onerror"));
    assert!(!html.contains("https://"));
}

#[test]
#[cfg(target_os = "macos")]
fn native_pdf_draws_one_selectable_page_without_loading_all_page_text() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/selection.pdf");
    let reader = load_for_reader(&path).unwrap();
    let indexed = load_for_search(&path).unwrap();
    assert_eq!(reader.id, indexed.id);
    assert_eq!(reader.chapters.len(), 1);
    assert!(reader.chapters[0].text.is_empty());
    assert!(indexed.chapters[0].text.contains("reader"));
    let html = pdf_page_html(&reader, 0).unwrap();
    assert!(html.contains("data:image/jpeg;base64,"));
    assert!(html.contains(">reader</span>"));
    assert!(html.contains("aspect-ratio:492/672"));
}

#[test]
fn archive_links_keep_the_same_member_id_on_every_os() {
    let source = "OPS/chapters/first.xhtml";
    assert_eq!(
        markup::target(source, "../figures/./snow%20drop.jpg#green%20stem"),
        Some(("OPS/figures/snow drop.jpg".into(), "green stem".into()))
    );
    assert_eq!(
        markup::target(source, "#top"),
        Some((source.into(), "top".into()))
    );
    assert!(markup::target(source, "../../../outside").is_none());
    assert!(markup::target(source, "bad%5Cpath").is_none());
}
#[test]
fn book_classes_and_note_semantics_kept_as_data() {
    let source = r#"<html><body><p class="Chr">A quote</p><p>Text<a epub:type="noteref" role="doc-noteref" href="notes.xhtml#n1" id="r1">1</a></p></body></html>"#;
    let ch = markup::clean("Book/ch.xhtml", "Ch", source, &Default::default(), &mut |_| None);
    assert!(ch.html.contains(r#"<p data-class="Chr">"#), "{}", ch.html);
    assert!(ch.html.contains(r#"data-type="noteref doc-noteref""#), "{}", ch.html);
    assert!(!ch.html.contains(" class="));
}
#[test]
fn indented_classes_come_from_the_book_stylesheet() {
    let css = "/* x */ p {margin-left:0}\n.Block1 {font-size:100%; margin-left:2.5em;}\n.Noindent {margin-left:0em}\n.Center {margin-left:3em; text-align:center}\np.calibre9, .ext { margin: 0 0 1em 30px }\n.tiny{margin-left:0.5em}";
    let found = epub::inset_classes(css);
    assert!(found.contains("Block1"));
    assert!(found.contains("calibre9") && found.contains("ext"));
    assert!(!found.contains("Noindent") && !found.contains("Center") && !found.contains("tiny"));
    let mut inset = std::collections::HashSet::new();
    inset.insert("Block1".to_owned());
    let ch = markup::clean("a.xhtml", "A", r#"<body><p class="Block1">Quoted</p><p>Not</p></body>"#, &inset, &mut |_| None);
    assert!(ch.html.contains(r#"<p data-class="Block1" data-inset="">Quoted"#), "{}", ch.html);
    assert!(ch.html.contains("<p>Not"));
}
