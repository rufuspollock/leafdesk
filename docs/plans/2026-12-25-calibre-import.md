# Importing from Calibre

Status: measured 25 December 2026, read-only; nothing in Calibre or the library was changed. Proposal for Rufus, not yet agreed. Beads: epic `leaf-yj1`, bug `leaf-9rc`.

Rufus, 25 December 2026: "look at calibre importing ... (especially of annotations)".

## The short answer

Rufus has **four highlights in Calibre**, in three books, all already in his library. An import would do almost nothing for him, and no Calibre user has asked for one yet.

**Recommended:** park the import, with the design below ready, until a Calibre user asks. Fix one thing now: notes made in LeafDesk on a book inside a Calibre library can be lost when Calibre renames the book.

**The other choice:** build the small version now, as a command that brings highlights only. It reuses the Apple Books import, brings his four across, and gives Calibre users a way in.

Calibre's books need no import either way: Add Folder already reads a Calibre library in place.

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

## The books: read them in place

Add Folder was tried on a scratch copy of the Calibre library. It found the three EPUBs with the right titles and authors, folded two into the books the library already has, and ignored everything else. Two things to know:

- An EPUB and a PDF of one book show as two books unless the library already has that book. Several files per work is `leaf-5zx.14`. This comes from the code; it was not tried.
- Titles come from the EPUB, not from corrections made in Calibre.

**The problem to fix (`leaf-9rc`).** LeafDesk saves notes beside a book it reads in place. For a book the library does not have, that means inside Calibre's folder. When a title or author is corrected, Calibre moves the book: version 5.32 deletes the old folder with everything in it, notes included, and current versions rename the book so LeafDesk no longer finds its notes. This was read in Calibre's source, not reproduced. Rufus has no notes there, so nothing of his is at risk today.

The fix is to keep those notes in LeafDesk's library, filed under Calibre's own id for the book. The file's name and bytes will not do: Calibre changes the name when it renames, and the bytes when its viewer saves a highlight into the EPUB.

## If the import is built

`leafdesk calibre-import`, with `--dry-run` to list each book, the record it would go to and how many highlights would land. A menu item, File ▸ Bring Calibre Highlights Across, comes only once someone wants it.

| In Calibre | In LeafDesk |
| --- | --- |
| Highlight, with its note | Margin note with the comment. If it cannot be placed, it is quoted in the book's record. |
| Date | The note's date. Calibre keeps only the date of the last change. |
| Deleted before the import | Left out |
| Changed or deleted in Calibre afterwards | LeafDesk's note stays as it is |
| Colours and styles, bookmarks, reading position, tags, series, ratings | Left out. Tags are the likeliest to be missed. |

The rules:

- **Which book.** By ISBN, then title and author, as for Apple Books. Copies of a book that share a highlight are treated as one book first, so a highlight never arrives twice.
- **No new duplicates.** A matching record always takes the highlights. If it has no EPUB, they are quoted in it; no second record is made. (Apple Books adds one today, which predates the decision to keep one record per work.) A highlighted EPUB the library lacks is added from Calibre's copy, so its notes sync. Books without highlights are never added.
- **Never guess a place.** If the words come up more than once, Calibre's position decides. If the position does not fit this copy of the book, the highlight is quoted instead.
- **Never drop a comment.** If the library already has a note on the same passage, Calibre's comment is kept too. The Apple Books import skips it today (`leaf-yj1.7`).
- **Safe to repeat.** `calibre-import.json` remembers each highlight's id, so a later run adds only new ones, leaves edited notes alone and never brings back a deleted one. The import must also follow merged records, like the other two (`leaf-yzo.6`).
- **Nothing silent.** Highlights whose book cannot be named, or is in a format LeafDesk cannot read and has no matching record, are counted and reported. It reads only Calibre's current library, and says so.

## Details for whoever builds it

Calibre keeps highlights in three places, often the same one in all three under the same id:

1. `metadata.db`, table `annotations`: books inside the Calibre library. It held 2 of the 4. Deleted highlights stay as entries marked `removed`; the newest entry wins.
2. The viewer's folder, `~/Library/Preferences/calibre/viewer/annots/`: one JSON file per book opened, wherever the book sits. It held all 4. Each file is named by the SHA-256 of the book's path; `viewer-webengine.json` lists the last 25 books opened with path, title and author, which names them.
3. Inside the EPUB, `META-INF/calibre_bookmarks.txt`, written by default. It also held all 4. Leave this source out: an EPUB from someone else can carry their marks.

The position is an EPUB CFI relative to the chapter named by `spine_name`. In the case checked, Calibre 5.32's character offset skipped the text of an `<em>` before it, so take the nearest match, not an exact one.
