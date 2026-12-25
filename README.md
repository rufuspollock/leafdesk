# Leafdesk

A free, open-source desktop reader for EPUBs, Markdown books and PDF papers. Open a file from Finder, drag it into the window, or start with a path in the terminal. Launching without a path opens Library Home.

[Vision](VISION.md) · [Story](STORY.md) · [Product requirements](REQUIREMENTS.md) · [Product guide](PRODUCT.md) · [Feature roadmap](ROADMAP.md) · [Reader market study](research/2026-12-10-market.md) · [App database](research/readers.json) · [Flowershow website source](site/index.md)

![LeafDesk with two highlighted passages and their margin notes](site/assets/home/walden.jpg)

The [reader project brief](https://github.com/rufuspollock/planning/blob/main/projects/2612-leafdesk.md) and [market-study brief](https://github.com/rufuspollock/planning/blob/main/projects/2612-leafdesk-market.md) record the decision questions and completion criteria.

## Download

Mac (Apple silicon) and Linux builds are on the [releases page](https://github.com/rufuspollock/leafdesk/releases/latest). The Mac build is not yet notarised: the first time, macOS will stop it. Go to System Settings, then Privacy & Security, and choose Open Anyway.

## Run from source

Install stable Rust and the desktop prerequisites for your system.

| Platform | Requirements |
| --- | --- |
| macOS 15+ on Apple silicon | Xcode command line tools for source builds. The reader uses the system WebKit and PDFKit frameworks. |
| Windows x86-64 | Microsoft Edge WebView2 Runtime. Source builds also need the Visual Studio C++ build tools and Windows SDK. |
| Linux x86-64 | An X11 or XWayland session, Vulkan graphics support and WebKitGTK 4.1. On Ubuntu 24.04, install the source-build packages listed below. |

```sh
# Ubuntu 24.04 source build
sudo apt install build-essential pkg-config libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libx11-xcb-dev libfontconfig-dev libfreetype-dev libvulkan-dev libasound2-dev libzstd-dev libwebkit2gtk-4.1-dev libgtk-3-dev poppler-utils
```

Open a book directly from the checkout.

```sh
cargo run --release -- path/to/book.epub
```

Build the Mac application with `./scripts/package-macos.sh`, then open `dist/Leafdesk.app`. Signing and notarizing releases: [docs/macos-signing.md](docs/macos-signing.md). To put the CLI on your path, install with `cargo install --locked --path .`.

## Read and annotate

Use the **DataDeck / Serif** switch in the title bar to change the reading face and window appearance. The theme and reading size persist on this device. Click Leafdesk to browse your library and use Resume reading to return to the book.

Select words on the page, then choose **Highlight** or **Add note**. Save a written note with **⌘Return**. Open **Marginalia** to jump back to a passage or edit its note. Use **Contents**, the chapter arrows, and the visible **A− / A+** controls to navigate and adjust the reading size. **⌘O** opens a file. **⌘L** opens the library and focuses its search field.

Open an EPUB directly for rich text, chapters, images and internal links. Use Markdown files as they are. For a Markdown book, Leafdesk follows linked chapters in a root or mdBook-style `src/SUMMARY.md`. **File → Read Markdown Folder as Book** also reads a folder of chapters in filename order. macOS displays PDF pages in their original layout. Linux and Windows use Poppler’s `pdftoppm` and `pdftotext` commands on your PATH for original page layout, including scans. Without those commands, the built-in decoder reflows selectable text. Text selection and search require a text layer.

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

See [the library and sync guide](docs/library-and-sync.md) for managed capture, Obsidian, Git metadata and manual transfer of attachments with Google Drive or R2.

A book named `book.epub` stores its notes beside it in two files. `book.epub.notes.md` is a Markdown page you can open and rewrite in Obsidian or any editor: each highlight is a blockquote ending in a short block id, with your comment under it, and the rest of the page is yours. `book.epub.notes.jsonl` holds one line per highlight saying where it is in the book (W3C Web Annotation text quote and position selector fields) and your reading position. A Markdown folder book uses `leafdesk-notes.md` and `leafdesk-notes.jsonl` in the folder. If the book's folder cannot be written to, the notes go to `Notes/` in your library folder. The format is described in [docs/notes-format.md](docs/notes-format.md). Older `book.epub.leafdesk.json` files are still read; `leafdesk notes-convert PATH` writes the new files for a book or a whole folder and leaves the JSON untouched. A small adjacent dot-lock file coordinates simultaneous writes and can be ignored in Git. [Web Annotation Data Model](https://www.w3.org/TR/annotation-model/)

To move a library, copy or commit the books, their linked assets and the JSON sidecars together. Open the copied folder to rebuild the local search index. Exports are suitable for an Obsidian vault. Managed books keep their annotation sidecars under Sources. Automatic sync and the iPhone app are planned.

## Development

Rust and GPUI provide the window, library and commands. The reader uses a native web view on each platform. macOS uses WebKit and PDFKit. Search uses SQLite FTS5. Run `cargo test --locked` and `./scripts/test-reader-surface.sh`. The latter runs a native WebKit interaction test on macOS.

The Flowershow homepage is [site/index.md](site/index.md). Preview the site with `python3 scripts/preview-site.py` and open `http://127.0.0.1:8764`. See [the prototype brief](docs/plans/2026-12-10-reader.md) and Beads epic `leaf-mpn`.

The product guide and roadmap are the website’s source documents. Run `scripts/build-site-docs.sh` with Pandoc installed after editing them.

Licensed under Apache 2.0. Bundled fonts have separate SIL Open Font Licenses.
