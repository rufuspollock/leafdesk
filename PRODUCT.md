# A reader for a working library

Leafdesk is a free desktop app for people who read with a pencil in hand. Open a book, select a sentence and write a thought beside it. Months later, search for a few words you remember and return to the paragraph where you found them. Your books and notes live together in folders you control.

## The reading desk

Imagine reading an essay that turns on the word *perhaps*. You can mark the word alone, select the whole argument across two paragraphs, or add a question in the margin. Open **Marginalia** to revisit the passage and its neighbours. Change the type size and the highlight follows the words. Quit for the day and the reader remembers your place.

Choose **DataDeck** for Iosevka type and white paper, or **Serif** for Source Serif and a warmer page. Use A− and A+ to adjust the type size. The reader remembers both settings across books and restarts.

The desktop prototype opens from Finder, a file drop or the terminal. DRM-free EPUBs get a reflowable reading column with chapter navigation, images and internal links. PDFs keep the printed page layout, including figures and columns. A scanned page can be displayed, while selection and text search require a text layer. Markdown files open directly. For a folder of chapters, Leafdesk follows a Markdown book’s `SUMMARY.md` or reads the files in name order.

## From a passage to a paper collection

Click the Leafdesk name to browse Library Home, or use Resume reading to return to your book. Paste a copied file, web link, DOI or ISBN directly on Home to add it. Books use their embedded cover when available, with an Open Library cover lookup for an identified edition. A folder on disk can be a collection of papers, books or both. Add it once and Leafdesk indexes the text in the background. Press **⌘L**, enter a phrase and open a match at its passage. The terminal uses the same index. For example, `leafdesk find collective action` can surface a paper whose title you have forgotten. Today, `leafdesk cite paper.pdf` prints a short citation from the available metadata. In prototype measurements on one Mac, a sample EPUB opened to readable text in 0.51 seconds. Warm searches across a 168-work library took 8–61 ms.

## What you own

Each book stays in its original format. For a work opened in place, a Markdown page beside it (`book.epub.notes.md`) holds each quotation and your comment, and a small file next to that (`book.epub.notes.jsonl`) records where each passage is, using W3C Web Annotation selector fields, and your reading position. Copy the book and those files together, or commit both to Git, and you can reopen the annotated edition on another Mac. The search index is disposable and can be rebuilt from the collection.

Captured books have a Markdown source record under Sources and a relative link to their copy under Files. You can open the vault with Obsidian, commit its records to Git and transfer the attachments separately with rclone.

Export excerpts as Markdown for an Obsidian vault, or export an EPUB as a Markdown reading copy. If you write a question as a margin note, the Anki export puts that question on the front and the quoted passage and source on the back. You choose which ideas deserve another reading.

## Where the product is going

The ambition is a reader that can also do four everyday reference tasks. Find the work, open the file, recover the passage and cite it. Desktop reading comes first. The next platform is iPhone, with books and notes synced through storage you control. Better paper metadata and citation export can develop alongside that work.

Leafdesk is written in Rust with GPUI and a native web view. The code is licensed under Apache 2.0. The preview build workflow targets Apple silicon Macs and x86-64 Windows and Linux desktops.
