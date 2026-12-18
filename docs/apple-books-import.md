# Bringing Apple Books highlights across

File ▸ **Bring Apple Books Highlights Across**, or from the command line:

```bash
leafdesk apple-books-import
```

It reads a copy of Apple Books' two databases and never writes to Apple's folders, so Apple Books can be open while it runs. Run it again whenever you like: it adds only highlights made since, and never brings back a note you deleted in Leafdesk. It knows what it has already brought in from `apple-books-import.json` in the library folder; keep that file. `--from FOLDER` reads another copy of Apple Books' data folder, and `--to FOLDER` writes to another library.

## Where Apple keeps them

In `~/Library/Containers/com.apple.iBooksX/Data/Documents/`:

- `AEAnnotation/AEAnnotation_*.sqlite`, table `ZAEANNOTATION`: one row per highlight (`ZANNOTATIONTYPE` 2; 3 is the reading position, 1 a bookmark), with the selected text, the sentence around it, the note, an EPUB CFI for the place, the colour (`ZANNOTATIONSTYLE`: 1 green, 2 blue, 3 yellow, 4 pink, 5 purple, 0 underline), dates (seconds since 2001) and a deleted flag.
- `BKLibrary/BKLibrary-*.sqlite`, table `ZBKLIBRARYASSET`: one row per book, with title, author, the EPUB's identifier, where the book is on disk and, for a store book, its store id.

Books added from files are kept unpacked, as folders, in iCloud Drive (`~/Library/Mobile Documents/iCloud~com~apple~iBooks/Documents/`).

## Which book each highlight goes to

1. A record with `apple_books: <Apple's id>` in its front matter, or the record an earlier run chose. Add the field by hand to tie a book to a record yourself.
2. Otherwise, a record with the same ISBN (from Apple's record or the EPUB itself).
3. Otherwise, a record with the same title, or the same main title before a colon, and an author's surname in common. When Apple has no author, only the whole title counts.

A guess by title that places none of several highlights is taken to be the wrong book. A book with no match is added from Apple's own copy, with its title, authors and ISBN. A work Leafdesk holds only as a PDF gets Apple's EPUB as a further record, marked `edition_of` the first, since the highlights belong to that file. A book whose file cannot be used (a store book protected by Apple, or one only in iCloud) gets a record with its highlights quoted, and takes its file on a later run if one becomes available.

## Where each highlight lands

The CFI names the chapter. The highlighted text is found in that chapter, within the sentence Apple saved around it, so a phrase that occurs twice lands on the right one. Each becomes a margin note beside the record (see [notes-format.md](notes-format.md)), with your Apple note as its comment. One whose text cannot be found is quoted under "Highlights from Apple Books" in the record, so nothing is lost.

Left out, for simplicity: colours and dates (Leafdesk has one highlight colour), bookmarks, reading positions, and highlights changed in Apple Books after they came across (the notes page is yours from then on).

## First run, 18 December 2026

1,069 highlights in 45 books: 15 matched works already in the library, 30 were added from Apple's copies, all 1,069 placed in their books. All the books were added from files, not bought in Apple's store, so none was protected. Three books held only empty highlights, and one highlight belonged to a book Apple no longer lists.
