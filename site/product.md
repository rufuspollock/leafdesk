---
title: Prototype guide
layout: plain
showToc: false
---

<article class="leaf-guide">
<h1>A reader for a working library</h1>
<p>Leafdesk is a free desktop app for people who read with a pencil in hand. Open a book, select a sentence and write a thought beside it. Months later, search for a few words you remember and return to the paragraph where you found them. Your books and notes live together in folders you control.</p>
<h2>The reading desk</h2>
<p>Imagine reading an essay that turns on the word <em>perhaps</em>. You can mark the word alone, select the whole argument across two paragraphs, or add a question in the margin. Open <strong>Marginalia</strong> to revisit the passage and its neighbours. Change the type size and the highlight follows the words. Quit for the day and the reader remembers your place.</p>
<p>Choose <strong>DataDeck</strong> for Iosevka type and white paper, or <strong>Serif</strong> for Source Serif and a warmer page. Use A− and A+ to adjust the type size. The reader remembers both settings across books and restarts.</p>
<p>The desktop prototype opens from Finder, a file drop or the terminal. DRM-free EPUBs get a reflowable reading column with chapter navigation, images and internal links. PDFs keep the printed page layout, including figures and columns. A scanned page can be displayed, while selection and text search require a text layer. Markdown files open directly. For a folder of chapters, Leafdesk follows a Markdown book’s <code>SUMMARY.md</code> or reads the files in name order.</p>
<h2>From a passage to a paper collection</h2>
<p>Click the Leafdesk name to browse Library Home, or use Resume reading to return to your book. Paste a copied file, web link, DOI or ISBN directly on Home to add it. Books use their embedded cover when available, with an Open Library cover lookup for an identified edition. A folder on disk can be a collection of papers, books or both. Add it once and Leafdesk indexes the text in the background. Press <strong>⌘L</strong>, enter a phrase and open a match at its passage. The terminal uses the same index. For example, <code>leafdesk find collective action</code> can surface a paper whose title you have forgotten. Today, <code>leafdesk cite paper.pdf</code> prints a short citation from the available metadata. In prototype measurements on one Mac, a sample EPUB opened to readable text in 0.51 seconds. Warm searches across a 168-work library took 8–61 ms.</p>
<h2>What you own</h2>
<p>Each book stays in its original format. For a work opened in place, a small Markdown file beside it (<code>book.epub.notes.md</code>) holds the notes and reading position. Each note shows the actual quotation and your comment, and records neighbouring text and its location using W3C Web Annotation selector fields. Copy the book and that file together, or commit both to Git, and you can reopen the annotated edition on another Mac. The search index is disposable and can be rebuilt from the collection.</p>
<p>Captured books have a Markdown source record under Sources and a relative link to their copy under Files. You can open the vault with Obsidian, commit its records to Git and transfer the attachments separately with rclone.</p>
<p>Export excerpts as Markdown for an Obsidian vault, or export an EPUB as a Markdown reading copy. If you write a question as a margin note, the Anki export puts that question on the front and the quoted passage and source on the back. You choose which ideas deserve another reading.</p>
<h2>Where the product is going</h2>
<p>The ambition is a reader that can also do four everyday reference tasks. Find the work, open the file, recover the passage and cite it. Desktop reading comes first. The next platform is iPhone, with books and notes synced through storage you control. Better paper metadata and citation export can develop alongside that work.</p>
<p>Leafdesk is written in Rust with GPUI and a native web view. The code is licensed under Apache 2.0. The preview build workflow targets Apple silicon Macs and x86-64 Windows and Linux desktops.</p>
</article>
