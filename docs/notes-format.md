# Notes as Markdown: format proposal

Status: Option A adopted provisionally on 10 December 2026 and implemented (Beads `leaf-5zx.2`). Rufus asked sessions to keep shipping without waiting for sign-off, so this is recorded for him to change later; the format carries a version (`notes/1`) so a later change can be converted.

Leafdesk saves highlights and margin notes today as a JSON-LD file beside the book (`book.epub.leafdesk.json`) using W3C Web Annotation selectors. The vision asks for Markdown that Obsidian can open, in a format that is "transparent, open, transactional". This page gives two ways to do that and recommends one.

What each note has to carry: the quoted passage, the note you wrote, and a locator so the app can find the passage again (chapter, character offsets, and a little text before and after the quote). The file also carries the reading position.

## Option A (recommended): one notes file per book

`garden.epub` gets `garden.epub.notes.md` beside it. Each highlight is a blockquote, your note is the paragraph under it, and the locator is one hidden comment line above the quote.

```markdown
---
leafdesk: notes/1
source: garden.epub
edition: sha256-4be1…
position: {chapter: 2, offset: 0.51}
---

# Notes on The Garden

<!-- leafdesk:note {"id":"urn:uuid:6f1c…","chapter":"ch02.xhtml","start":1520,"end":1561,"prefix":"She said that ","suffix":" and left."} -->
> a garden is a slow argument with the weather

Compare with the opening of chapter 5.

<!-- leafdesk:note {"id":"urn:uuid:a09e…","chapter":"ch03.xhtml","start":88,"end":101,"prefix":"under the ","suffix":", where"} -->
> pale birches
```

- **In Obsidian** the file reads as a page of quotes with your comments. The comment lines are standard HTML comments, which Markdown renderers do not display; they are visible as plain text when editing (not yet checked in a real vault). You can edit a note's text in Obsidian and Leafdesk picks the change up (except for the rare note whose text is also held in the comment, as below). Anything you write above the first note (a summary, links) is kept.
- **Locator.** The comment holds the same fields as the W3C `TextQuoteSelector` and `TextPositionSelector` (`exact` is the blockquote itself; `prefix`, `suffix`, `start`, `end` keep their W3C names) plus the chapter. If a quote or note cannot be written faithfully as Markdown (odd whitespace, say), the exact string is also stored in the comment and wins over the visible text, so nothing is ever lost. Keys in the comment that Leafdesk does not know are kept.
- **Two devices.** Each note is a self-contained block, so Git merges edits to different notes cleanly. Two devices adding notes at the end of the same file would normally conflict; a new managed library gets `*.notes.md merge=union` in its `.gitattributes`, which tells Git to keep both sides (add that line by hand to any other repository that holds notes). If the same note was edited on both devices, both versions of the text are kept in that note for you to tidy. Nothing is dropped silently. If two reading positions arrive, the later line wins.
- **Cost.** One hidden line per note in the file. A merge of the same note on two devices needs a human tidy-up.

## Option B: one file per note

`garden.epub` gets a folder `garden.epub.notes/` with one small file per highlight, named by date and first words. The locator is a W3C selector in the front matter and the body is just the quote and your note.

```markdown
---
leafdesk: note/1
id: urn:uuid:6f1c…
source: garden.epub
chapter: ch02.xhtml
selector:
  - {type: TextQuoteSelector, prefix: "She said that ", suffix: " and left."}
  - {type: TextPositionSelector, start: 1520, end: 1561}
---

> a garden is a slow argument with the weather

Compare with the opening of chapter 5.
```

- **In Obsidian** each note is its own page with the locator shown as properties. You can link to and tag a single highlight. To read a book's notes together you need a query or an index page.
- **Two devices.** New notes are new files, so Git never conflicts on additions. Only editing the same note on two devices conflicts.
- **Cost.** A heavily annotated book makes hundreds of tiny files and a folder beside every book. Reading position needs its own file. A plain editor or an AI has to open many files to see one book's notes.

## Recommendation: A

One file per book is what you would write by hand, opens as a readable page anywhere, and is one file for an AI or a script to read. Its weak point (two devices appending) is handled by the union merge rule. B's better merging and per-highlight linking are real, but they cost the plain readability that is the point. If per-highlight links matter later, A can add Obsidian block ids (`^6f1c`) under each quote without changing the format.

## The same either way

- **Where the file lives.** Beside the book by default (`book.epub.notes.md`; for a folder of Markdown chapters, `leafdesk-notes.md` inside the folder, since Obsidian hides dot-files). For a work in the managed library, beside its record as now (`Sources/<name>.notes.md`). If the book's folder cannot be written to, the file goes in the library folder under `Notes/` with a short edition code in its name, and the `source` and `edition` lines say which book it belongs to. Notes files are skipped when indexing and are never treated as chapters.
- **Transactional.** Every save is all-or-nothing: the file is written to a temporary copy and swapped in under a lock, as now. A change to one note changes only that note's lines, so Git history shows exactly what happened.
- **Open.** Plain Markdown plus YAML front matter; locator fields follow the W3C Web Annotation model. `leafdesk notes-convert --json PATH` prints a book's notes in the JSON-LD form at any time.
- **Existing JSON-LD files.** `leafdesk notes-convert PATH` converts a book's sidecar, or every sidecar under a folder, and checks the result reads back identically. It never deletes or overwrites the JSON file, and never overwrites an existing notes file; once the Markdown file exists Leafdesk reads only that, and you can delete the JSON when you are happy. The reader also reads an old JSON sidecar if no Markdown file exists and writes Markdown on the next change.
- **The store's programming interface does not change**, so the reader and the Zotero import keep working unmodified.

## Prior art

- **Hypothesis** stores each annotation as JSON on its server with three selectors for the same passage: a quote with surrounding text (`TextQuoteSelector`), character offsets (`TextPositionSelector`) and a DOM range. The first two are what Leafdesk already uses, and they are why a highlight can be re-found after the text shifts. Hypothesis has no Markdown form of its own; Obsidian plugins render highlights through templates.
- **Zotero to Obsidian** (the Zotero Integration plugin, by community templates) writes one note per item, each annotation as a blockquote with a `zotero://open-pdf/…?page=…&annotation=…` link back. The locator stays in Zotero's database, so the Markdown is an export and not the source of truth, and re-import needs special "persist" blocks to avoid overwriting your edits.
- **Readest** keeps notes in a per-book JSON config (EPUB CFI locator, highlighted text, note, colour, created/updated/deleted times). A third-party Obsidian plugin writes one note per book from it. Again Markdown is a copy.

What Leafdesk takes: one page per book as blockquotes (the shape all the Obsidian exports converge on), the W3C quote-plus-position locator from Hypothesis, and, unlike all three, the Markdown file is the source of truth with the locator inside it. Not all of this was checked against primary sources: Readest's own export and Zotero's built-in note export were not found.
