---
title: Guide
layout: plain
showToc: false
---

<article class="leaf-guide">
<h1>A reader for a working library</h1>
<p>LeafDesk is a free desktop app for people who read with a pencil in hand. Open a book, select a sentence and write a thought beside it. Months later, search for a few words you remember and return to the paragraph where you found them. Your books and notes live together in folders you control.</p>
<h2>The reading desk</h2>
<p>Imagine reading an essay that turns on the word <em>perhaps</em>. You can mark the word alone, select the whole argument across two paragraphs, or write a question beside it. A highlight is a yellow wash behind the words, and a note sits small in the margin, level with the line it is about. Change the type size or the window and the note follows its line; in a narrow window it folds in under the paragraph. Click a figure to highlight it or write beside it, and a copy of the picture is saved with your notes. In a PDF, drag a box round the figure instead. Open <strong>Notes</strong> to see every note in the book. Quit for the day and the reader remembers your place.</p>
<p>Under <strong>Aa</strong> choose the type size and a theme. Light or dark follows your Mac; <strong>View ▸ Switch Light or Dark</strong> (⇧⌘D) changes it for LeafDesk alone. <strong>Margin</strong> is a printed page with your notes small in the margin. <strong>Tufte</strong> follows Edward Tufte's books. <strong>Warm</strong> is a pale cream page with more air between the lines. <strong>Mono</strong> is white, black and square, after iA Writer. A theme is a small text file: double-click one, or drop it on the window, to install it. Find more, or make your own with an AI, in the <a href="https://leafdesk.app/themes">themes gallery</a>.</p>
<p>The desktop app opens from Finder, a file drop or the terminal. DRM-free EPUBs get a reflowable reading column with chapter navigation, images and internal links. PDFs keep the printed page layout, including figures and columns. A scanned page can be displayed, while selection and text search require a text layer. Markdown files open directly. For a folder of chapters, LeafDesk follows a Markdown book’s <code>SUMMARY.md</code> or reads the files in name order.</p>
<h2>From a passage to a paper collection</h2>
<p>The library lists your folders down the left with their paths and counts, the books in the middle as a list or a wall of covers, and the selected book in a margin on the right with its file, kind and latest notes. A folder on disk can hold papers, books or both. Add it once and its EPUBs and PDFs appear as they are read; nothing is moved or renamed. Markdown in a folder is left alone, because a working folder is full of Markdown that is not a book: open a Markdown file, or choose <strong>File ▸ Read Markdown Folder as Book…</strong>, and that one joins the library.</p>
<h3>Add a book</h3>
<p>Drop a file on the window or paste a copied file, link, DOI or ISBN to add it. It waits in <strong>Unfiled</strong> until you mark it done or file it. New books in Downloads are never added by themselves: a quiet line on Home says how many arrived, and opens a list to tick, or <strong>Add all</strong>, with an offer to move the Downloads copies to the Trash afterwards; everything LeafDesk keeps is in the LeafDesk library, an ordinary folder.</p>
<h3>File it, with its details filled in</h3>
<p>Filing is quick when you want it: pick a collection, or make one, from the book's margin, and ⌥↵ adds the chosen book or search result to the collection you are working in.</p>
<p>A new book's title, authors and year are filled in for you: from the file and its name, then by looking up the ISBN or DOI printed in it at Open Library or Crossref. Only that number is sent, and an answer that does not match the book is ignored. Books use their embedded cover when available, with an Open Library cover lookup for an identified edition, and a book without one gets its title set on paper.</p>
<h3>Find it again</h3>
<p>The box on Home, or <strong>⌘K</strong> anywhere, finds works by title and author: type a few words, in any order and from either, and press Return. Unfinished words, missing accents and small typing slips still find the work. While reading, press <strong>⌘F</strong> to find words anywhere in the open book.</p>
<h3>Bring Zotero across</h3>
<p><strong>File ▸ Bring Zotero Across…</strong> counts what is in Zotero, asks once, and ends with a receipt of what came across.</p>
<h3>From the terminal</h3>
<p>The terminal looks inside the text as well: <code>leafdesk find collective action</code> can surface a paper whose title you have forgotten. Today, <code>leafdesk cite paper.pdf</code> prints a short citation from the available metadata.</p>
<p>In prototype measurements on one Mac, a sample EPUB opened to readable text in 0.51 seconds. Warm searches across a 168-work library took 8–61 ms.</p>
<h2>What you own</h2>
<p>Each book stays in its original format. For a work opened in place, a Markdown page beside it (<code>book.epub.notes.md</code>) holds each quotation and your comment, and a small file next to that (<code>book.epub.notes.jsonl</code>) records where each passage is, using W3C Web Annotation selector fields, and your reading position. Copy the book and those files together, or commit both to Git, and you can reopen the annotated edition on another Mac. The search index is disposable and can be rebuilt from the collection.</p>
<p>Captured books have a Markdown source record under Sources and a relative link to their copy under Files. You can open the vault with Obsidian, commit its records to Git and transfer the attachments separately with rclone.</p>
<p>Export excerpts as Markdown for an Obsidian vault, or export an EPUB as a Markdown reading copy. If you write a question as a margin note, the Anki export puts that question on the front and the quoted passage and source on the back. You choose which ideas deserve another reading.</p>
<h2>Where the product is going</h2>
<p>The ambition is a reader that can also do four everyday reference tasks. Find the work, open the file, recover the passage and cite it. Desktop reading comes first. The next platform is iPhone, with books and notes synced through storage you control. That app is in prototype: it lists the library, searches it and shows your highlights, but cannot open a book yet, and there is nothing to download. Better paper metadata and citation export can develop alongside that work.</p>
<p>LeafDesk is written in Rust with GPUI and a native web view. The code is licensed under Apache 2.0. The preview build workflow targets Apple silicon Macs and x86-64 Windows and Linux desktops.</p>
</article>
