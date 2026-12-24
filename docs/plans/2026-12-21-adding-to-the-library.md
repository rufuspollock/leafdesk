# Adding a book to the library

Status: question signed off by Rufus, 22 December 2026; first next actions filed the same day. Beads epic: `leaf-06t`. No design yet.

**Rufus's steer (22 December 2026): adding comes first, filing later.** The main thing is getting things into the library quickly. New things land in a real inbox, Unfiled. Filing into collections is secondary and can wait.

Done when (guess, for Rufus to correct):

- Rufus can say in one sentence how to add a book and where it goes.
- A book, paper or link added in one move shows up at once with its real title and author, and nothing to fill in.
- Newly added things wait in Unfiled until he deals with them, and nothing asks him to file anything on the way in.
- Adding something already in the library does not make a second copy of it.

Planning: brief (signed off 2026-12-22) > first branch answered: guessing collections, measured 2026-12-22 > Rufus's answers 2026-12-22: adding first, filing later > next actions filed 2026-12-22 > Unfiled built 2026-12-22 (leaf-06t.1) > every drop lands in Unfiled and arrivals show on Home, 2026-12-22 (leaf-06t.2) > batch filing built 2026-12-23 (leaf-06t.4) > what arrives in a normal week, measured 2026-12-23 (leaf-06t.3) > Downloads offered, never added, built 2026-12-23 (leaf-06t.5) > title, author and year lookup built 2026-12-24 (leaf-5zx.5; 19 of 23 recent downloads found, AI pass left out)

## SCQ

### Situation

**A book can get into LeafDesk by drag, paste, menu, import or terminal. Either LeafDesk keeps a copy in its library folder, or the file stays where it is and is only listed; which one depends on how you did it.**

Checked on 21 December 2026 by reading the code and trying the ways marked ✓ in a throwaway library.

| What you do | What happens | Where the file ends up |
| --- | --- | --- |
| Drop a file on Home or the library | Copy kept | Copied into the library folder; the original stays |
| Drag a link from a browser onto the window, even while reading | Same as pasting the link (from the code, not tried) | Library folder |
| Copy a file in Finder and press ⌘V | Copy kept | Copied into the library folder |
| Paste a link, DOI or ISBN, then Return ✓ | A record is kept, with the file only if the link itself is a PDF, EPUB or Markdown file; a link to a web page never brings one | Library folder |
| Paste text that starts with a `# ` heading | Kept as a Markdown text | Library folder |
| `leafdesk capture` with a file, link, DOI or ISBN ✓ | Same as drop or paste | Library folder |
| Open a file: **File ▸ Open File…** or Finder (a drop while a book is open now adds it to Unfiled and opens it, since 22 December 2026) | Opened to read, and listed only | Stays where it is; its notes sit beside it |
| **Read Markdown Folder as Book…** | The folder is opened as one book, and listed only | Stays where it is |
| **Add a Folder…**, or drop a folder | Every EPUB and PDF in it is listed only | Stays where it is |
| **Bring Zotero Across…**, **Bring Apple Books Highlights Across** | Many records at once, with authors | Library folder |

- The library folder is `~/.leafdesk/library` unless changed: a Markdown record per work in `sources/`, book files in `files/`, and a Markdown page per collection in `collections/`.
- The sidebar shows everything in that folder as **Inbox**. On Rufus's Mac it holds 1,595 works, nearly all from the Zotero import, and none added by drop, paste or link so far.
- Rufus has 402 collections, all from Zotero. 1,372 of the 1,595 works are in at least one, so there are plenty of past choices to learn from.

### Complication

**You can't tell where a new book went or what to do with it next, because the Inbox is really the whole library and nothing can be put in a collection.** **A new arrival also often lacks its proper title or author, though the app promises to look them up, so it is hard to recognise and harder to file.**

Where it goes:

- **The Inbox is not an inbox.** It is the name given to everything LeafDesk keeps, so a new book joins 1,595 others. **Added lately** also shows 1,595, because it counts when this Mac first listed a work.
- **There is no way to put a book in a collection.** The app reads collections but only the Zotero import writes them. The only way today is to edit the collection's Markdown page by hand. (Fixed 23 December 2026: the book's margin files it, and ⌥↵ files the chosen book or search result in the collection you are working in.)
- **On Home, a new book does not appear.** A line at the foot says "Added … to the Inbox" for five seconds; after that only the library's count has changed. ✓
- **Two moves that look alike do different things.** Dropping a file on Home copies it in; dropping the same file while a book is open only opens it where it is. A link dragged in is kept either way. A book opened in place gets no record in the library folder, so it does not travel to another device.
- **A book added by mistake can't be removed**, in the app or from the terminal. A listed folder can be; a single book can't.

What arrives:

- **The details are mostly not looked up.** The paste box says "The details are looked up for you … Nothing to fill in." What came back: an ISBN gave the title "ISBN 9780262033848" (with the right cover); a link to a well-known arXiv PDF gave "1706.03762"; a DOI gave the web page's title with "| PLOS Medicine" on the end, and no file although the paper is free to read. None had an author saved. ✓ An author inside an EPUB or PDF is shown in the list, but not written to the record.
- **The same book can be listed twice.** Dropping one file twice is safe. But an EPUB in a folder LeafDesk already lists, then added by `capture`, showed up as two works. ✓ The same arXiv paper pasted as its page and as its PDF also made two records. ✓
- **The file does not reach storage on its own.** The record syncs through Git, but the book waits for `leafdesk files push`, so on another device a new book is listed and can't be opened. Nothing in the app says so.
- **Files over 64 MB are refused**, which will catch some scanned books.

### Question

**What should happen, from the moment Rufus has a book, paper or link in hand to when it is in the right place in his library under its proper name, so that he hardly has to think about it?**

Criteria:

- For whom: Rufus, on the Mac first; the phone later (guess).
- Simple and powerful: no forms and no choices up front. Zotero is the example of too complex.
- Files Rufus already keeps in folders stay where they are (decided earlier, in the [requirements](../../REQUIREMENTS.md)).
- Private book text does not leave the Mac without a clear choice (same).
- By when: not said.
- Off the table: not said.

Question tree:

- Where do new things come from, and which ways in deserve to exist?
  - What does Rufus add in a normal week: downloaded EPUBs, papers from the browser, links, books he only wants to remember? — answered: two or three downloaded files a week, in bursts, nearly all landing in Downloads (see Findings)
  - Should opening a file also add it, or should adding always be a separate act? — open
- Where does a new thing land?
  - Is there a real inbox, holding only what has not been filed? — decided: yes, Unfiled (Rufus, 22 December 2026)
  - Should "Inbox" stop being the name of the whole library folder? — decided: yes, the real inbox replaces it
- How does it get to the right collection?
  - Do collections still matter to Rufus, or is search enough for most books? — answered: search finds most books; collections are made by hand for a purpose (read next, a paper's bibliography), and filing is done in batches into one collection at a time
  - If LeafDesk guesses, does it file the book and say so, or suggest and wait? — proposed: suggest only, never file on its own (see Findings)
  - How often would a guess be right? — answered: for a new book, about 1 time in 5 with plain word matching (see Findings)
- How does it get a proper title, author and cover? — answered: the file and its name, then its ISBN or DOI looked up (`leaf-5zx.5`)
- What if it is already here? — decided: one record per work, with several files (Rufus, 19 December 2026); planned as `leaf-5zx.14`, which does not yet cover books in listed folders

## Findings

### Can LeafDesk guess a new book's collection? (measured 22 December 2026)

**Not well enough to file books on its own. Plain word matching gets the exact collection right about 1 time in 5 for a new book, and 1 in 3 if it offers three. A rough area (the top of the collection's path) is among three suggestions about half the time.**

How it was measured: Rufus's 3,528 Zotero records that sit in at least one collection (378 collections across 6 Zotero libraries; most works are in only one). Each work's collections were guessed from the 15 most similar other works, compared by the words in title, authors, publisher, journal and abstract. Nothing left the Mac and no AI service was used. Copies of the same work in two libraries were left out of the comparison. The script is [scripts/measure-collection-guesses.py](../../scripts/measure-collection-guesses.py); it prints totals only.

| Test | Right collection is the first guess | Among the first three |
| --- | --- | --- |
| Any work, compared with all the others (hindsight) | 47% | 62% |
| The quarter of works with the closest match | 67% | 80% |
| Works added since April 2022 (705), compared only with works filed before them | 19% | 32% |
| The same, leaving out the 58 that went into a brand-new collection | 21% | 34% |
| The same, only the area (top of the path) | 29% | 54% |
| Always guessing the most used collection | 5% | 11% |

The hindsight figures flatter: books are often filed in batches, so a book's neighbours were filed alongside it. The fair test is the third row, guessing each recent book only from what came before it, as a new book would be.

What follows:

- **An inbox has to be the base.** A guess is wrong often enough that filing without asking would scatter books into wrong collections, where they are hard to find again.
- **A suggestion can still save work.** Offering a few likely collections when Rufus files from the inbox would be right about a third of the time, and right about the area half the time.
- **Better guessing is untested.** Reading the book's first pages, or an AI model, may do much better; whether book text can be sent to a hosted model is still an open decision in the [requirements](../../REQUIREMENTS.md).
- **Collections may matter less than they did.** Works added to Zotero per year: 1,319 in 2022, 160 in 2023, 73 in 2024, 53 in 2025, 12 in 2026.

### What arrives in a normal week (measured 23 December 2026)

**About two or three books or papers a week, in bursts, and nearly all of them land in Downloads as an EPUB or PDF. Links and "books to remember" leave no trace on disk, so they could not be measured.**

How it was measured: every EPUB, PDF, MOBI, AZW3 and DjVu file in the home folder created in the 26 weeks from 22 June to 22 December 2026 (leaving out Library, code folders and LeafDesk's own library), with its page count and the site macOS recorded it was downloaded from; plus items added to Zotero and to Apple Books. Run on the Mac; nothing left it, and only totals are kept here.

| What | Count, 26 weeks |
| --- | --- |
| Book and paper files that arrived | 64 (plus 8 short PDFs such as receipts and forms, left out) |
| … EPUBs | 33 |
| … PDFs of 100 pages or more (books) | 16 |
| … PDFs of 8 to 99 pages (papers, reports) | 14 |
| … where they landed | Downloads 51, Zotero's storage 13 |
| Weeks with at least one arrival | 17 of 26; the busiest had 15 |
| By month | July 4, August 3, September 4, October 14, November 37, December 10 |
| Zotero items added in 2026 | 26, of which 19 in October |
| Apple Books items added, August to December | 16 (after a one-off 181 in July) |

Where the files came from (macOS keeps the download address):

- One ebook download site: 16, the largest single source.
- No address recorded: 21 (copied in, unzipped, AirDropped or saved by an app).
- Zotero's own storage: 13.
- Google Drive, Docs and Gmail attachments: 6; a handful from Flowershow, Canva, publishers and cloud storage.

What follows:

- **A downloaded file is the main way in.** Drop and ⌘V already cover it, but only if Rufus remembers to do it; the file otherwise sits in Downloads, "just downloaded, never processed".
- **The quickest adding would need no move at all:** LeafDesk noticing a new EPUB or PDF in Downloads and offering it. Rufus decided (23 December 2026) that nothing is added automatically: a quiet count on Home opens a list to tick yes or no, or import all; imported files go to Unfiled, with an offer to move the Downloads copy to the Trash. Filed as `leaf-06t.5`; online title and author lookup stays `leaf-5zx.5`.
- **Papers from the browser are a minority** (about one in five arrivals), and links with no file could not be counted; paste stays the way in for those.
- **Volume is small.** A few a week means Unfiled stays short if it is looked at weekly; bursts of 10 to 15 are when batch filing pays.

## Rufus's answers (22 December 2026)

- **Adding is the point, not filing.** "The main thing is just to be able to add stuff quickly into my system."
- **New things go into an unfiled collection to start with.** The inbox also means "just downloaded, never processed".
- **Search finds most books; he rarely browses by collection.** Collections are made by hand for a purpose: books to read next, or the reading and bibliography for a piece of work.
- **Filing happens in batches.** When he files, he is working in one collection and adds to it again and again.
- So guessing collections is dropped for now. Batch filing into the collection he is working in is the filing feature worth having, later.

## Next actions

Filed in Beads under `leaf-06t`: `leaf-06t.1` Unfiled, a real inbox replacing today's Inbox; `leaf-06t.2` every way in lands in Unfiled and shows on arrival; `leaf-06t.3` find out what Rufus adds in a normal week; `leaf-06t.4` batch filing into the collection he is working in; `leaf-06t.5` notice new books in Downloads (from the measurement of 23 December 2026). Title and author lookup is already `leaf-5zx.5`, and duplicates `leaf-5zx.14`.

## Ideas offered (parked)

From Rufus, 21 December 2026:

- LeafDesk guesses which collection or collections a new book belongs in.
- New things go to an inbox collection, to be filed later.
