# How Leafdesk saves notes

Status: chosen by Rufus on 10 December 2026 ("go with your recommendations; we can revisit this"). It replaces the single-file format shipped a few hours earlier the same day. Tasks: Beads `leaf-5zx.2` and `leaf-5zx.7`.

A book's highlights and comments are saved as two files beside it:

- **A notes page**, `garden.epub.notes.md`. Plain Markdown in the style of a hand-written notebook page: a quotation, your comment under it, and anything else you care to write. It holds the words.
- **A locator file**, `garden.epub.notes.jsonl`. One line of JSON per highlight saying where in the book it is, plus your reading position. It holds what the app needs and nobody wants to read.

A short tag at the end of each quotation (`^6f1c2a9e`) joins the two. It is an Obsidian block id, so in Obsidian you can link straight to one highlight: `[[garden.epub.notes#^6f1c2a9e]]`.

## The notes page

```markdown
# Notes on The Garden

> a garden is a slow argument with the weather ^6f1c2a9e

Compare with the opening of chapter 5.

> pale birches ^a09e44d1
```

The page is yours. You can add headings and sections, write paragraphs between notes, put the notes in a different order, reword a comment, or trim a quotation for reading. Leafdesk reads your comment from the page, and when it saves it changes only the lines of a note that changed in the app:

- a new highlight is added at the end of the page;
- a highlight removed in the app has its quotation and comment cut out;
- a comment edited in the app is rewritten in place;
- everything else is left exactly as you wrote it.

Rules that follow from this:

- **A comment** is the text under a tagged quotation, up to the next tagged quotation, the next heading, a horizontal rule (`---`) or the end of the page. A quotation of your own without a Leafdesk tag is just part of the text, and a heading or rule inside a code block does not end the comment. A tagged quotation always starts a note, so a code block left open in one comment cannot swallow the notes after it.
- **What the page says wins.** If you reword a comment on the page, that is the comment, whatever the app had stored.
- **The tag** may end any line of the quotation, so an attribution line can follow it, or stand on its own line just below.
- **Deleting a tagged quotation**, or its tag, removes the highlight from the book. The words you leave behind stay on the page as ordinary prose. Its line in the locator file is kept, so putting the tag back on a quotation restores the highlight. A highlight removed in the app is removed from both files.
- **Editing the quotation on the page** changes what you read there and nothing else. The highlighted passage itself is recorded in the locator file.
- Turning pages in the book does not touch the notes page.

## Pictures

Highlight a figure in an EPUB or a Markdown book, or a passage with a figure in it, and Leafdesk keeps a copy of the picture (since 26 December 2026). The copy goes in a folder beside the page, named after it, and the page shows it with an ordinary Markdown image link, captioned with the figure's caption or the book's description of it:

```markdown
> ![Figure 1. Rainfall by month](garden.epub.notes/rainfall-a0f4c428.png) ^91e52838

Steady climb. Check the source.
```

- The file is the book's own picture, unchanged. The code in its name is made from the picture itself, so the same picture is kept once, and two devices that save it agree on the name.
- Pictures smaller than 40 pixels either way (ornaments, letters drawn as pictures) are left out.
- Removing the highlight in the app deletes the file too, unless the page or another highlight still names it. Deleting the quotation on the page leaves the file.
- The locator line lists them under `pictures`: `[{"src":"OEBPS/img/rainfall.png","alt":"Figure 1. Rainfall by month","file":"garden.epub.notes/rainfall-a0f4c428.png"}]`. A figure highlighted alone has an empty `exact`, and `start` and `end` are both the place in the text where it stands. A Leafdesk from before this keeps the line and the page as they are, but does not mark the figure.
- In a PDF each page is drawn as one picture, so there is no figure to click: drag a box round it, from any clear space on the page. Hold Option to start a box on top of text. What is inside the box is saved as a JPEG, captioned with the "Figure 1. …" line in or beside the box when there is one, else with the page's name. The picture's `src` is the page (`page-3`), and the locator line also has `area`: the box's left, top, width and height, in ten-thousandths of the page.
- Copies with source, share links and quote cards carry words only; a figure alone is given as "Picture:" and its caption.

## The locator file

```json
{"leafdesk":"locators/1","source":"garden.epub","edition":"4be1…"}
{"position":{"chapter":2,"offset":0.51,"at":1766091600000}}
{"tag":"6f1c2a9e","id":"urn:uuid:6f1c2a9e-…","chapter":"ch02.xhtml","start":1520,"end":1561,"exact":"a garden is a slow argument with the weather","prefix":"She said that ","suffix":" and left.","created":"2026-12-10T09:30:00Z"}
```

Each note line carries the fields of the W3C Web Annotation `TextQuoteSelector` (`exact`, `prefix`, `suffix`) and `TextPositionSelector` (`start`, `end`), with their W3C names, plus the chapter and `created`, when the highlight was made (UTC; missing on highlights made in Leafdesk before 21 December 2026). Keys Leafdesk does not know are kept, so other tools can add their own (a colour, a page number). One object per line, so that Git can merge it line by line.

A comment that Markdown cannot carry exactly (one that ends with a blank line, say, or contains a line that looks like a heading, which is shown escaped as `\# …`) is also stored on its note's line as `body`. The app uses that copy only while the page still shows the same comment; once you edit the comment on the page, the page wins and the stored copy is dropped. It exists so that nothing is lost in conversion.

## Where the files live

- Beside the book by default: `book.epub.notes.md` and `book.epub.notes.jsonl`.
- For a folder of Markdown chapters: `leafdesk-notes.md` and `leafdesk-notes.jsonl` inside the folder (Obsidian hides dot-files, so the name is not hidden).
- For a work in the managed library: beside its record, `sources/<name>.notes.md`.
- For a book inside a Calibre library: in the library folder under `Notes/`, named `calibre-<library id>-<book number>.<format>.notes.md`, because Calibre moves and renames its folders. Notes already beside such a book stay there.
- If the book's folder cannot be written to: in the library folder under `Notes/`, with a short edition code in the name.

Copy or move the two files together, with the folder of pictures (`book.epub.notes`) if there is one. If the page is lost, the quotations and their places in the book can still be recovered from the locator file; the comments cannot. Notes pages are skipped when a folder is indexed and are never treated as chapters.

## Transparent, open, transactional

- **Transparent.** Two text files beside the book. No database.
- **Open.** Markdown, JSON Lines, W3C selector fields. `leafdesk notes-convert --json BOOK` prints a book's notes as a standard W3C Web Annotation page (JSON-LD) at any time.
- **Transactional.** Each file is written to a temporary copy and swapped in whole, under a lock. A file that would not change is not rewritten, and a page keeps the line endings its editor gave it. A change to one note changes only that note's lines, so Git history shows what happened. The two files are swapped one after the other, locators first; if the machine dies between the two, the newest highlight has its locator saved but is missing from the page until its tag is added.

## Two devices

Both files merge line by line. Left to itself Git would stop with a conflict when two devices have each added notes to the same book, so Leafdesk tells it to keep both sides: the first time it saves notes inside a Git repository it adds a few lines to that repository's `.gitattributes` (`*.notes.md merge=union` and the like). You do not have to do anything, the change shows up in `git status` like any other, and a rule you have already written for notes files is left alone. Notes added on two devices then both survive. If the same comment was edited on both, both wordings are kept under the quotation for you to tidy. Union has a catch: where the two devices changed nearby lines it keeps both sides, which could bring back a highlight one device had removed, or leave an old reading position as the later line. Since 18 December 2026 Leafdesk reads the merged files with that in mind:

- **A removed highlight stays removed.** Removing a highlight in the app leaves a small line in the locator file, `{"removed":{"id":"urn:uuid:…","tag":"6f1c2a9e","at":1766091600000}}`. If a merge brings the highlight's old line back, this line wins, and the next save cuts the quotation and comment Git put back on the page. Adding the same note again in the app clears it. A highlight you delete by editing the page works as before and leaves no such line.
- **The newest reading position wins.** The position line carries `at`, the time it was set in milliseconds since 1970, and the time changes only when the position does, so a device that did not read on never outranks one that did. Of two positions without a time (files written earlier), the later line wins. Fields of the position line Leafdesk does not know are kept.

Both are plain lines a Leafdesk from before them keeps without complaint.

## Earlier formats

- **JSON-LD sidecars** (`book.epub.leafdesk.json`, the prototype's format) are still read when a book has no notes page. `leafdesk notes-convert PATH` writes the page and locator file for a book, or for every sidecar under a folder, and checks the result reads back identically. It never deletes or changes the JSON file and never replaces an existing notes page.
- **The single-file Markdown** shipped earlier on 10 December (`leafdesk: notes/1`, with a hidden comment line above each quotation) is still read, and becomes a clean page with a locator file the next time its notes change.

## What was considered

1. **One Markdown file with the locator hidden in a comment line above each quotation.** Shipped first. One file, but every quotation carried a long line of machinery, which made the page worse to edit by hand and to publish.
2. **JSON as the only source, with a Markdown page printed on demand.** Simple, but the page is then a copy: edit it by hand or with an AI and the app never sees the change. This is how the Zotero and Readest exports to Obsidian work.
3. **A clean page plus a locator file.** Chosen. The page matches how Rufus already writes reading notes (quote, then comment, under his own headings), and the machinery stays out of the prose. The cost is two files per book.

Also considered and set aside: one file per note with the locator in front matter (merges trivially, but hundreds of tiny files per book and no single readable page).

## Prior art

- **Hypothesis** stores each annotation as JSON with a quote-plus-context selector and a character-offset selector for the same passage. These are the two Leafdesk uses, and they are why a highlight can be found again after the text shifts.
- **Zotero to Obsidian** (the Zotero Integration plugin, by community templates) writes one note per item, each annotation a blockquote with a `zotero://` link back. The locator stays in Zotero's database, so the Markdown is an export.
- **Readest** keeps notes in a per-book JSON config (EPUB CFI locator, text, note, colour, timestamps); a third-party Obsidian plugin writes one page per book from it.

Not yet looked at: the Obsidian annotation plugins Rufus mentioned, which keep annotations inside Markdown. Not all of the above was checked against primary sources.

## Open

- How the page looks and behaves in Rufus's own Obsidian vault has not been checked.
- New highlights go to the end of the page; placing them in book order is possible later.
- A setting to always keep notes in the library folder instead of beside the book.
