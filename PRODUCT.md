# A reader for a working library

Leafdesk is a free desktop app for people who read with a pencil in hand. Open a book, select a sentence and write a thought beside it. Months later, search for a few words you remember and return to the paragraph where you found them. Your books and notes live together in folders you control.

## The reading desk

Imagine reading an essay that turns on the word *perhaps*. You can mark the word alone, select the whole argument across two paragraphs, or write a question beside it. A highlight is a yellow wash behind the words, and a note sits small in the margin, level with the line it is about. Change the type size or the window and the note follows its line; in a narrow window it folds in under the paragraph. Click a figure to highlight it or write beside it, and a copy of the picture is saved with your notes. In a PDF, drag a box round the figure instead. Open **Notes** to see every note in the book. Quit for the day and the reader remembers your place.

Under **Aa** choose the type size and a theme. Light or dark follows your Mac; **View ▸ Switch Light or Dark** (⇧⌘D) changes it for Leafdesk alone. **Margin** is a printed page with your notes small in the margin. **Tufte** follows Edward Tufte's books. **Warm** is a pale cream page with more air between the lines. **Mono** is white, black and square, after iA Writer. A theme is a small text file: double-click one, or drop it on the window, to install it. Find more, or make your own with an AI, in the [themes gallery](https://leafdesk.app/themes).

The desktop app opens from Finder, a file drop or the terminal. DRM-free EPUBs get a reflowable reading column with chapter navigation, images and internal links. PDFs keep the printed page layout, including figures and columns. A scanned page can be displayed, while selection and text search require a text layer. Markdown files open directly. For a folder of chapters, Leafdesk follows a Markdown book’s `SUMMARY.md` or reads the files in name order.

## From a passage to a paper collection

The library lists your folders down the left with their paths and counts, the books in the middle as a list or a wall of covers, and the selected book in a margin on the right with its file, kind and latest notes. A folder on disk can hold papers, books or both. Add it once and its EPUBs and PDFs appear as they are read; nothing is moved or renamed. Markdown in a folder is left alone, because a working folder is full of Markdown that is not a book: open a Markdown file, or choose **File ▸ Read Markdown Folder as Book…**, and that one joins the library.

### Add a book

Drop a file on the window or paste a copied file, link, DOI or ISBN to add it. It waits in **Unfiled** until you mark it done or file it. New books in Downloads are never added by themselves: a quiet line on Home says how many arrived, and opens a list to tick, or **Add all**, with an offer to move the Downloads copies to the Trash afterwards; everything LeafDesk keeps is in the LeafDesk library, an ordinary folder.

### File it, with its details filled in

Filing is quick when you want it: pick a collection, or make one, from the book's margin, and ⌥↵ adds the chosen book or search result to the collection you are working in.

A new book's title, authors and year are filled in for you: from the file and its name, then by looking up the ISBN or DOI printed in it at Open Library or Crossref. Only that number is sent, and an answer that does not match the book is ignored. Books use their embedded cover when available, with an Open Library cover lookup for an identified edition, and a book without one gets its title set on paper.

### Find it again

The box on Home, or **⌘K** anywhere, finds works by title and author: type a few words, in any order and from either, and press Return. Unfinished words, missing accents and small typing slips still find the work. While reading, press **⌘F** to find words anywhere in the open book.

### Bring Zotero across

**File ▸ Bring Zotero Across…** counts what is in Zotero, asks once, and ends with a receipt of what came across.

### From the terminal

The terminal looks inside the text as well: `leafdesk find collective action` can surface a paper whose title you have forgotten. Today, `leafdesk cite paper.pdf` prints a short citation from the available metadata.

In prototype measurements on one Mac, a sample EPUB opened to readable text in 0.51 seconds. Warm searches across a 168-work library took 8–61 ms.

## What you own

Each book stays in its original format. For a work opened in place, a Markdown page beside it (`book.epub.notes.md`) holds each quotation and your comment, and a small file next to that (`book.epub.notes.jsonl`) records where each passage is, using W3C Web Annotation selector fields, and your reading position. Copy the book and those files together, or commit both to Git, and you can reopen the annotated edition on another Mac. The search index is disposable and can be rebuilt from the collection.

Captured books have a Markdown source record under Sources and a relative link to their copy under Files. You can open the vault with Obsidian, commit its records to Git and transfer the attachments separately with rclone.

Export excerpts as Markdown for an Obsidian vault, or export an EPUB as a Markdown reading copy. If you write a question as a margin note, the Anki export puts that question on the front and the quoted passage and source on the back. You choose which ideas deserve another reading.

## Where the product is going

The ambition is a reader that can also do four everyday reference tasks. Find the work, open the file, recover the passage and cite it. Desktop reading comes first. The next platform is iPhone, with books and notes synced through storage you control. That app is in prototype: it lists the library, searches it and shows your highlights, but cannot open a book yet, and there is nothing to download. Better paper metadata and citation export can develop alongside that work.

Leafdesk is written in Rust with GPUI and a native web view. The code is licensed under Apache 2.0. The preview build workflow targets Apple silicon Macs and x86-64 Windows and Linux desktops.
