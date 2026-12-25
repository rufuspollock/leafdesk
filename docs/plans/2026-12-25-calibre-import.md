# Importing from Calibre

**Not being built for now** (Rufus, 25 December 2026). Measured the same day, read-only; nothing in Calibre or the library was changed. The design is kept here in case it is wanted later; there are no open tasks for it.

Rufus, 25 December 2026: "look at calibre importing ... (especially of annotations)".

## Why not now

Rufus has **four highlights in Calibre**, in three books, all already in his library. An import would do almost nothing for him, and no Calibre user has asked for one yet.

**Pick it up again if** a Calibre user asks for it, or Rufus starts using Calibre in earnest.

**If it is built, it brings everything over.** Rufus: "I would really import the whole stuff over. It wouldn't be like pointing to the books inside of Calibre." So the books are copied into the library with their details and highlights, as from Zotero, and Calibre is not needed afterwards. The first proposal here, highlights only with the books left in Calibre's folder, is dropped.

Two bugs found on the way were fixed the same day: notes on a book inside a Calibre library could be lost when Calibre renamed it (`leaf-9rc`), and the Apple Books import dropped a comment when the passage already had a note (`leaf-yj1.7`). Rufus had lost nothing to either.

## What he has

| | Count |
| --- | --- |
| Books in the Calibre library | 11: 3 EPUB, 1 MOBI, 7 loose Markdown files |
| Same bytes as a library record | 0 |
| Likely copies of a library record (title and author) | 2, such as Integral Psychology |
| Not in the library | 1 EPUB, and the MOBI, which LeafDesk cannot read |
| Highlights | 4 in 3 books, 2 with notes, all yellow; one is a five-letter slip inside a longer word |
| Bookmarks | 0 |
| Reading positions | 57, one per book opened in Calibre's viewer |
| Tags, series, ratings | 6 tags and 1 rating, on one book; no series |

This covers Calibre on this Mac only.

## Do the highlights land?

A Calibre highlight names the chapter file, the quoted text and its position in the page. All four were tried with the Apple Books import's own code, on the library's copies of the books:

- All four chapters were found by name.
- Three were placed correctly by their words.
- The five-letter slip landed in the wrong paragraph, because the same letters come earlier in the chapter. Calibre's position points to the right one, so using it to choose would place all four. That was worked out by hand on the real file; it is not yet code.

Four is a small sample.

## What Add Folder does with a Calibre library today

This is not the import, but nothing stops a reader doing it. On a scratch copy of the Calibre library it found the three EPUBs with the right titles and authors, folded two into the books the library already has, and ignored everything else. Titles come from the EPUB, not from corrections made in Calibre.

Notes made on such a book are kept in LeafDesk's own library, under `Notes/`, named by the Calibre library's id and the book's number there. Calibre moves a book when its title or author is corrected: version 5.32 deletes the old folder with everything in it, and current versions rename the book. (Read in Calibre's source, not reproduced.)

## If the import is built

`leafdesk calibre-import`, with `--dry-run` to list each book, the record it would go to and how many highlights would land. A menu item comes only once someone wants it. The books come over as well as the highlights; how to choose between several formats of one book, and whether loose files such as Markdown come too, is still to be designed.

| In Calibre | In LeafDesk |
| --- | --- |
| Highlight, with its note | Margin note with the comment. If it cannot be placed, it is quoted in the book's record. |
| Date | The note's date. Calibre keeps only the date of the last change. |
| Deleted before the import | Left out |
| Changed or deleted in Calibre afterwards | LeafDesk's note stays as it is |
| Title, authors, ISBN, tags, series, rating | The book's record. Titles and authors as corrected in Calibre. |
| Colours and styles, bookmarks, reading position | Left out |

The rules:

- **Which book.** By ISBN, then title and author, as for Apple Books. Copies of a book that share a highlight are treated as one book first, so a highlight never arrives twice.
- **No new duplicates.** A matching record always takes the highlights. If it has no EPUB, they are quoted in it; no second record is made. (Apple Books adds one today, which predates the decision to keep one record per work.) A book the library lacks is added with a copy of its file, whether or not it has highlights.
- **Never guess a place.** If the words come up more than once, Calibre's position decides. If the position does not fit this copy of the book, the highlight is quoted instead.
- **Never drop a comment.** If the library already has a note on the same passage, Calibre's comment is kept too. The Apple Books import now does this.
- **Safe to repeat.** `calibre-import.json` remembers each highlight's id, so a later run adds only new ones, leaves edited notes alone and never brings back a deleted one. The import must also follow merged records, like the other two (`leaf-yzo.6`).
- **Nothing silent.** Highlights whose book cannot be named, or is in a format LeafDesk cannot read and has no matching record, are counted and reported. It reads only Calibre's current library, and says so.

## Details for whoever builds it

Calibre keeps highlights in three places, often the same one in all three under the same id:

1. `metadata.db`, table `annotations`: books inside the Calibre library. It held 2 of the 4. Deleted highlights stay as entries marked `removed`; the newest entry wins.
2. The viewer's folder, `~/Library/Preferences/calibre/viewer/annots/`: one JSON file per book opened, wherever the book sits. It held all 4. Each file is named by the SHA-256 of the book's path; `viewer-webengine.json` lists the last 25 books opened with path, title and author, which names them.
3. Inside the EPUB, `META-INF/calibre_bookmarks.txt`, written by default. It also held all 4. Leave this source out: an EPUB from someone else can carry their marks.

The position is an EPUB CFI relative to the chapter named by `spine_name`. In the case checked, Calibre 5.32's character offset skipped the text of an `<em>` before it, so take the nearest match, not an exact one.
