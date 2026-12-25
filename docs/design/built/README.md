# The design as built

Screenshots of the packaged macOS app on 11 December 2026, beside the mockups they were built from. The books are a scratch folder (`~/library`) holding an EPUB, a PDF and two Markdown folder books; nothing in it was moved or renamed, and the notes shown were saved as Markdown beside each book. The same build was checked again after the notes format changed on 11 December: a highlight and a margin note in the EPUB, the PDF and a Markdown folder book each round-trip to the notes page beside the book. The two Zotero shots come from the development build run against the test library in `tests/fixtures/zotero`.

| Screen | Mockup | Built |
| --- | --- | --- |
| Library, list and book margin | [library.html](../mockups/library.html) | [library.png](library.png) |
| Library, cover wall | [library.html](../mockups/library.html) | [library-covers.png](library-covers.png) |
| Find bar (⌘K) | [library.html](../mockups/library.html) | [find.png](find.png) |
| Find in the book (⌘F) | not drawn | [reader-find.png](reader-find.png) |
| Reading page with a margin note | [reader.html](../mockups/reader.html) | [reader.png](reader.png) |
| Reading page, dark | [reader.html](../mockups/reader.html) | [reader-dark.png](reader-dark.png) |
| A PDF with a note beside the page | [reader.html](../mockups/reader.html) | [reader-pdf.png](reader-pdf.png) |
| Notes list, Aa panel, Contents (not drawn in the mockups) | [reader.html](../mockups/reader.html) | [reader-notes.png](reader-notes.png), [reader-aa.png](reader-aa.png), [reader-contents.png](reader-contents.png) |
| Mono theme, reading | [themes.html](../mockups/themes.html) | [reader-mono.png](reader-mono.png), [reader-mono-dark.png](reader-mono-dark.png) |
| Mono theme, library | [themes.html](../mockups/themes.html) | [library-mono.png](library-mono.png) |
| Bringing Zotero across: the sheet and the receipt | [adding.html](../mockups/adding.html) | [adding-zotero-sheet.png](adding-zotero-sheet.png), [adding-zotero-receipt.png](adding-zotero-receipt.png) |

## Themes over time

Whenever a theme changes, add a dated folder here with the same page of the same book in every theme, and keep the old ones, so each version can be compared with the last. An old theme file stays in `assets/themes/previous/`, so it can be loaded again as a custom theme to reshoot it.

- [25 December 2026](themes-2026-12-25/README.md): Tufte added, Mono reworked; Margin, Warm and the 11 December Mono as they were.
- 11 December 2026: the first build, in the table above.

![The library](library.png)

![The reading page](reader.png)

![Mono](reader-mono.png)
