# Duplicates in the library

Status: measured 25 December 2026, read-only; nothing in the library was changed. Proposal for Rufus. Beads: epic `leaf-yzo` (bug leaf-yzo.1 first), alongside leaf-5zx.14.

Rufus, 25 December 2026: "why do i often show duplicates ... and how would we sort out duplicates ... also we want to distinguish two different actual editions vs two different epubs say (and also can get hash the epubs to check byte identical ...)".

## Rufus's decisions, 25 December 2026

- **Plan agreed**: stop new duplicates first, then merge the existing ones after reading a dry-run plan.
- **Folders: keep them and fold their copies into the library.** Rufus first said no folders from the Mac unless he really wants them, then asked whether indexing plus deduplication was better, and agreed to "keep and fold" (see "Folders on the Mac").
- **The same EPUB is one entry, wherever it sits.** Opening a byte-identical copy from anywhere on disk (double-clicking it in Finder, say) opens the library's record, with its notes, instead of a second book with notes of its own.

- **Likely copies are one item too, with their files shown** (Rufus, on The Narrow Corridor): "one item in search but show the two different files ... and default to annotating only one". So a copy elsewhere that is likely the same book (same main title, an author in common) folds under the library's book like an identical one; the book's margin lists it under "Also on this Mac" with "Read this copy"; reading and notes go to the library's file by default.

Built the same day: adding a file the library already holds says "You already have X" and adds nothing (leaf-yzo.1); Downloads no longer offers a book held by an imported record; and a byte-identical copy opened from elsewhere opens as the library's book (leaf-yzo.2). Also built: a folder book that is the same file as a library record shows once in search and on the shelves, as the library's book (leaf-yzo.2; on the real library, 23 folder copies fold, Superintelligence among them). The Narrow Corridor still shows twice: its two EPUBs differ in their bytes, which is leaf-5zx.14. Then likely copies: on the real catalog, 31 of the folder's 41 books now fold into the library (23 identical, 8 by title and author, The Narrow Corridor among them), the margin lists each book's other files, and adding a likely copy says "It looks like X, which you already have". Then one notes file per book (Rufus: "yes, let's have the one notes file"): a likely copy with no notes of its own reads and writes the library book's notes, and each highlight is placed in the copy by its words, ignoring spacing, since the two EPUBs name their chapters differently. On The Narrow Corridor all 82 notes land in the folder copy (checked in a scratch copy of the library). The reading position is shared too, so it is approximate between copies. Then the library's own identical records (leaf-yzo.9): 90 files were each held by two or more records, mostly from Zotero. They now show as one item, with the others listed in its side panel, and nothing in the library is changed or merged. The same file is not enough: a few records have the wrong file attached, so the titles must agree too. That makes the merges below optional tidying. Still to come: making a dropped likely copy another file of the existing record, which needs records with several files (leaf-5zx.14).

## What was measured

`python3 scripts/find-duplicates.py` reads every record in `sources/`, the notes beside them, and the app's search catalog (for the other folders LeafDesk indexes). It never writes to the library; `--json FILE` saves every group. Records are grouped when they share a file hash, an ISBN or DOI (only when the titles also agree, because Zotero has some wrong ISBNs), or the same main title, first author's surname and volume number. A random sample of 20 groups had 19 real duplicates and one wrong match (two Saxon Math packets).

- The library has **3,844 records**. Only the **1,595 with a file** show in search; the rest are Zotero entries with no PDF. Search also shows **41 books from a second folder**, `~/src/life-itself/library/books`. 1,595 + 41 + the examples = the 1,640 search counts.
- **219 groups** of likely duplicates, **232 extra records** in the library (6%).
- **152 groups show twice or more in search.** The other 67 have at most one copy with a file, and search never shows a record without one.
- `files/` holds only 48 files on this Mac (the rest are in the bucket); none are byte-identical under two names. For the rest, "same bytes" rests on the SHA-256 each record stores in its front matter, written at import; bytes must be checked again before any merge.

## Why you see duplicates

One main cause per group:

| Cause | Groups | Examples |
| --- | --- | --- |
| Two Zotero items for one work in the same Zotero library, often one without its PDF | 91 | Alone Together; A Nation Transformed by Information |
| The same item in two Zotero libraries (life-itself and diginomics, mostly) | 71 | Who Controls the Internet?; Democratizing Innovation |
| A second file of one work, kept as its own record and linked by `edition_of` (the Zotero and Apple Books imports do this by design) | 29 | Mastering the Core Teachings of the Buddha (EPUB and PDF); Religion and Nothingness |
| The same book in the second indexed folder, `~/src/life-itself/library/books` | 28 | Superintelligence; The Narrow Corridor; Ultrasociety; If Anyone Builds It, Everyone Dies |
| Apple Books and Zotero both bringing it in | 0 | Apple's import matched first |
| The same file dropped or pasted twice | 0 so far | but the guard against it is broken: see the bug below |

So the duplicates came in with the Zotero import (Zotero already had them), plus the second folder. The second folder is what Rufus meets most, because it holds the books he is reading now: 28 of its 41 books are also in the library, 23 of them byte for byte.

## What the copies are to each other

This answers "two actual editions or two EPUBs". One answer per group:

| What the copies are | Groups | Example |
| --- | --- | --- |
| The same bytes (identical SHA-256); 18 of these are a library book and its folder copy | 104 | Ultrasociety, library and folder copy |
| An extra record with no file beside one with a file | 31 | A History of the Ordnance Survey |
| No file on any copy (Zotero entries only) | 36 | |
| Different bytes, same format, edition not known (another download, or a copy whose metadata a tool rewrote) | 21 | The Narrow Corridor: Apple's EPUB and the folder's EPUB |
| Different bytes, same format, same edition (shared ISBN or year) | 5 | |
| EPUB and PDF, edition not known | 15 | Religion and Nothingness |
| Different editions (ISBN, year or stated edition differ) | 7 | Handbook of Attachment, 2008 and 2016; Tao Te Ching in three translations |

A file hash settles only the first row. Most of the rest cannot yet say "same edition" or "different edition": the records lack the ISBN or year to tell. Two EPUBs of one edition rarely have the same bytes, so telling "same edition" from "different edition" needs the book's own identifiers (the ISBN and publisher in the EPUB's metadata), and, failing those, its text: fingerprint each chapter's text with markup and spacing taken out; if most chapters match, it is the same edition.

## Notes: almost nothing to untangle

Of the 52 records with notes, only two books have something on more than one copy:

- **If Anyone Builds It, Everyone Dies**: 15 highlights on the library copy, a reading position on the folder copy.
- **Superintelligence**: no notes on the library copy; the reading position is on the folder copy.

Every other annotated book (The Narrow Corridor, 82 notes; Ultrasociety, 46) has its notes on one copy. Merging now costs little; it gets harder with every week of reading.

## A bug: adding a file the library already has makes a second record

Found while measuring, and reproduced in a scratch library: a copy of the Zotero record for Superintelligence, then `leafdesk capture` of its own EPUB (same SHA-256). A second record `…-8eadfbc9f6218a7262e4.md` and a second copy of the file appeared.

Cause: adding (`find_record` in `crates/leafdesk-core/src/library/capture.rs`) and the Downloads offer (`held` in `downloads.rs`) recognise a file only when a record's name ends in the file's hash, which is true only of records made by dropping. Records from Zotero and Apple Books are named by another id and keep the hash in `attachment_sha256`. **All 1,595 records with a file are invisible to the check.** So dropping any imported book adds it again, and the Downloads offer can offer a book you already have. The fix is to look the hash up in `attachment_sha256` across all records. Filed as a bug.

## What counts as the same work

Rufus decided on 19 December: one record per work, holding several files. This proposal keeps that and adds how close two copies are:

1. **Same bytes**: one file. Never stored twice, never asked about.
2. **Same edition, different file** (another download, or EPUB and PDF): one work, another file on it.
3. **Different edition** (a new edition, another translation): still one work by default, with the file labelled by its edition ("3rd edition, 2016"; "annotated translation, 2006"). Rufus can say "keep separate" where the text is really different, such as the short illustrated Reinventing Organizations.

Notes stay with the file they were made in. Each notes file already names the file it belongs to by hash, so nothing moves silently. The reader shows that the other file has notes. Carrying highlights across by finding the same passage, as the Apple Books import already does, can come later.

## Stopping new duplicates when adding

This fits the Unfiled inbox: adding is never blocked and never asks first.

- **Same bytes as anything in the library**: no new record. Open the book you have and say "You already have this, opened it". Downloads never offers it.
- **Same ISBN or DOI, or same title and author**: add it to Unfiled as now, and say on the arrival "Looks like *Superintelligence* (EPUB, 2014), which you have. Add as another file of it · Keep separate". Leaving it alone keeps it separate. This is leaf-5zx.14.
- **A copy elsewhere on disk**: opening it opens the library's book, where the notes are (built 25 December). Search should also show it once.

## Folders on the Mac

The trouble is not indexing folders; it is showing one book twice with notes split between them. Recommendation:

- **Never scan silently; offer.** Folders come in only when asked: dropping a folder, Add Folder, or saying yes to an offer. On first run, and from a "Find my books" command, LeafDesk looks where books usually are (Zotero, Apple Books, Downloads, folders full of EPUBs and PDFs) and offers each with a count: "Zotero: 1,595 books · ~/src/life-itself/library/books: 41, 28 already in your library". Nothing is added until Rufus says yes, like the Downloads offer.
- **A folder is read in place, never copied.** Its books are searchable and readable where they are.
- **Deduplicate on the way in.** A folder book with the same bytes as a library book is that book: one entry, the notes in one place, "also at ~/…". A likely match by ISBN or title is shown as the library's book with a small "another copy on disk" note, not as a second book.
- **The library stays the one place that syncs.** A folder book that the library lacks shows as "on this Mac", with "Add to library" to give it a record, the bucket and the phone. Zotero's import already links files in place with `--also-in`, so Zotero and folders work together.

So for Rufus today: keep `~/src/life-itself/library/books` indexed and let it fold into the library (23 of its 28 overlaps are byte-identical, so they fold at once).

## Merging the existing ones safely

- Before merging: on the other Mac, sync so its notes are pushed; then pull here; update the app on both Macs so they understand merged records; then back up to `~/.leafdesk/library-backup-<date>-before-dedupe` and check each file's bytes against its stored hash. Each merge is its own Git commit, so any one can be undone. No file is deleted from `files/` or the bucket; spare copies are left for a later clean-up.
- A script, dry run by default, writes the plan (which record stays, what moves to it) for Rufus to read before anything runs.
- Which record stays: the one with notes, then the one with a file, then the fuller details.
- What moves to it: collections (and the links in `collections/` pages), tags, every Zotero key, the Apple Books id, ISBNs and DOIs, and the other files.
- The Zotero and Apple Books imports must learn about merged records first. Today the Zotero import finds a record by its file name, so a later run could append notes into a stub or add the item again. Teaching both imports to follow `merged_into` and to read several keys, with a test, comes before the first merge.
- Only matches by hash, ISBN or DOI go into the plan by themselves. A match by title alone is shown for Rufus to approve one by one: about one in 20 such guesses is wrong, and translations share titles.
- The record that goes becomes a short stub, `merged_into: [[kept]]`, not deleted. A Mac that syncs later with notes on it then lands somewhere visible, and old links still work.
- Notes and positions: the notes merge (leaf-42u.1, fixed 18 December) keeps deletions through removal lines and picks the newest reading position by its time. Joining two notes files must go through that merge, not by pasting one onto the other, or deleted highlights come back.

Order, easiest first:

1. **Extra records with no file beside one with a file** (31 groups): fold their details and collections into the record with the file. No notes involved. The 36 groups with no file on any copy fold into whichever record is fullest.
2. **Same bytes** (86 groups between library records): keep one; nothing about files changes. The other 18 are folder copies, which are not records: showing them once in search deals with them.
3. **Different files of one work** (EPUB and PDF, other downloads, editions; 48 groups): needs records with several files first (leaf-5zx.14), then moves the existing `edition_of` records onto it.

## The smallest first step

Two small changes, shipped together: adding a file the library already has finds the existing record by its hash (the bug), and search shows a folder book once when the library holds the same bytes. The first stops the commonest way new copies would come in and stops Downloads offering books already held; the second removes the duplicates Rufus actually sees, such as Superintelligence. New copies can still arrive as different bytes; that is leaf-5zx.14. Then the merges, in the order above, each after Rufus has read its dry-run plan.
