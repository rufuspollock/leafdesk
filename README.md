# Leafdesk

A free, open-source Mac reader for EPUBs, Markdown books and PDF papers. Open a file from Finder, drag it into the window, or start with a path in the terminal. The first launch opens a short sample you can annotate.

[Product requirements](REQUIREMENTS.md) · [Product guide](PRODUCT.md) · [Feature roadmap](ROADMAP.md) · [Flowershow website source](site/index.md)

![Leafdesk with a saved passage and its margin note](site/reader.jpg)

## Run

Install Rust and Xcode command line tools on macOS, then run:

```sh
cargo run --release -- path/to/book.epub
```

Build the Mac application with `./scripts/package-macos.sh`, then open `dist/Leafdesk.app`. To put the CLI on your path, install with `cargo install --locked --path .`.

## Read and annotate

Use the **DataDeck / Serif** switch in the title bar to change the reading face and window appearance. The choice persists on this device.

Select words on the page, then choose **Highlight** or **Add note**. Save a written note with **⌘Return**. Open **Marginalia** to jump back to a passage or edit its note. Use **Contents**, the chapter arrows, and **A− / A+** in the footer to navigate and adjust the reading size. **⌘O** opens a file. **⌘L** opens the library and focuses its search field.

Open an EPUB directly for rich text, chapters, images and internal links. Use Markdown files as they are. For a Markdown book, Leafdesk follows linked chapters in a root or mdBook-style `src/SUMMARY.md`. **File → Read Markdown Folder as Book** also reads a folder of chapters in filename order. PDF pages keep their original layout. Text selection and full-text search depend on the document having a text layer.

## Library and terminal

Add a folder as a collection to index its supported works in the background. Opening an individual work also adds it to the library. **Refresh** picks up changed files. You can use the same local index from the command line.

```sh
leafdesk book ./chapters
leafdesk library ~/Documents/Papers
leafdesk index ~/Documents/Papers
leafdesk find collective action
leafdesk cite ./paper.pdf
leafdesk notes ./book.epub > excerpts.md
leafdesk markdown ./book.epub > reading-copy.md
leafdesk anki ./book.epub > cards.tsv
```

Markdown output is a convenience reading copy. To make an Anki card, write a question as the passage note, then import the exported TSV as a two-field deck. The question is the front. The passage and source are the back. Highlights without a written note are skipped.

## Your files

A book named `book.epub` stores notes and reading position beside it in `book.epub.leafdesk.json`. A Markdown folder book uses `.leafdesk.json` in the folder. These JSON-LD files use W3C Web Annotation text quote and position selectors, plus Leafdesk chapter and reading-position fields. They include the quoted text and note as ordinary strings. A small adjacent dot-lock file coordinates simultaneous writes and can be ignored in Git. [Web Annotation Data Model](https://www.w3.org/TR/annotation-model/)

To move a library, copy or commit the books, their linked assets and the JSON sidecars together. Open the copied folder to rebuild the local search index. Exports are suitable for an Obsidian vault. Remote pushes, hosted storage and iPhone sync are outside this prototype.

## Development

Rust and GPUI provide the window, library and commands. An embedded WebKit surface handles text layout and selection, and PDFKit renders PDF pages. Search uses SQLite FTS5. Run `cargo test --locked` and `./scripts/test-reader-surface.sh`. The latter runs a native WebKit interaction test on macOS.

The Flowershow homepage is [site/index.md](site/index.md). Preview the site with `python3 scripts/preview-site.py` and open `http://127.0.0.1:8764`. See [the prototype brief](docs/plans/2026-12-10-reader.md) and Beads epic `leaf-mpn`.

The product guide and roadmap are the website’s source documents. Run `scripts/build-site-docs.sh` with Pandoc installed after editing them.

Licensed under Apache 2.0. Bundled fonts have separate SIL Open Font Licenses.
