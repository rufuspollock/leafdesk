# Adding a book to the library

Status: draft, 21 December 2026. Beads epic: `leaf-06t`. No design yet: the question comes first.

Done when (guess, for Rufus to correct):

- Rufus can say in one sentence how to add a book and where it goes.
- A book, paper or link added in one move shows up at once with its real title and author, and nothing to fill in.
- Newly added things are easy to find again until they are filed, and filing one takes a moment or no effort at all.
- Adding something already in the library does not make a second copy of it.

Planning: brief (draft 2026-12-21, waiting for Rufus)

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
| Open a file: **File ▸ Open File…**, Finder, or a drop on the window while a book is open | Opened to read, and listed only | Stays where it is; its notes sit beside it |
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
- **There is no way to put a book in a collection.** The app reads collections but only the Zotero import writes them. The only way today is to edit the collection's Markdown page by hand.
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
  - What does Rufus add in a normal week: downloaded EPUBs, papers from the browser, links, books he only wants to remember? — open
  - Should opening a file also add it, or should adding always be a separate act? — open
- Where does a new thing land?
  - Is there a real inbox, holding only what has not been filed? — open
  - Should "Inbox" stop being the name of the whole library folder? — open
- How does it get to the right collection?
  - Do collections still matter to Rufus, or is search enough for most books? — open
  - If LeafDesk guesses, does it file the book and say so, or suggest and wait? — open
  - How often would a guess be right? Can be measured on the 1,372 works already filed. — open
- How does it get a proper title, author and cover? — open; partly planned as `leaf-5zx.5`
- What if it is already here? — decided: one record per work, with several files (Rufus, 19 December 2026); planned as `leaf-5zx.14`, which does not yet cover books in listed folders

## Ideas offered (parked)

From Rufus, 21 December 2026:

- LeafDesk guesses which collection or collections a new book belongs in.
- New things go to an inbox collection, to be filed later.
