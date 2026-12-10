---
title: Vision
layout: plain
showToc: false
---

<article class="leaf-guide">
<h1>Your library, where it already lives</h1>
<p>Leafdesk is a light, beautiful library and reader for the books and papers you own. You read and annotate them where they already sit on disk, and everything the app knows about them is kept as Markdown you can open without it. It is built to replace Zotero for one person first: its author.</p>
<p>It is also a first, personal step towards something larger, which Rufus calls unified text: a world where the texts you have, and in time the world's open and public-domain texts, are at your fingertips and connected to each other.</p>
<h2>Who it is for</h2>
<p>Someone with a large collection of EPUBs and PDFs spread across folders, who writes in Obsidian, keeps work in Git, and does research alongside an AI. Someone who has used Zotero for years, respects it, and wants something lighter. Today that is Rufus. If it works for him it may suit people like him, but it is not being shaped for a market.</p>
<h2>The problem</h2>
<p>A reference manager wants to be the place your reading lives. You add a paper and it goes into the manager's database and storage. Your notes go in there too. To use any of it elsewhere, you export.</p>
<p>That made sense when the hard part was the bibliography: typing in authors, years and journals. Now a machine can read a PDF and fill those in, and plain Markdown in folders is what editors like Obsidian and AI tools work with directly. What is left is the cost of the container:</p>
<ul>
<li>Your files are moved into a system, away from the folders where you work.</li>
<li>Your highlights and notes sit in a database that other tools cannot read directly.</li>
<li>You pay to store your own books (about $120 a year for a large library).</li>
<li>The app is heavy: over a gigabyte of memory just to stay open.</li>
<li>It is clunky, and you cannot easily change it.</li>
</ul>
<p>Rufus has not found a reader that fixes this. The fast, open ones he has tried are ugly, and none of them lets him point at the folders he already has and treat them as his reference library.</p>
<h2>What it is</h2>
<p><strong>Library.</strong> Point it at a folder and it soaks up what is there: it finds the EPUBs, PDFs and Markdown books, works out what they are, and leaves every file where it was. You can have one library or many, such as a small one built for a single piece of research. Later it can scout the whole machine and spot duplicates.</p>
<p><strong>Reader.</strong> Books, papers and Markdown open fast on a page that is a pleasure to read, with the finish you expect from a good iPhone app.</p>
<p><strong>Notes.</strong> Highlight a passage and write beside it. The note is saved as Markdown, in a transparent, open format that is safe to write to as you go. It can sit next to the book or in the library's own folder; either way Obsidian or any editor can open it and Git can version it.</p>
<p><strong>Markdown books.</strong> A book can be a Markdown file or a folder of them, and that is a first-class format here, not a fallback. Markdown is far easier than EPUB for AI and other tools to work with, so the app can convert an EPUB to Markdown and read either.</p>
<p><strong>Adding.</strong> Quick. Drop a file or paste a link. Title, authors, year and identifiers are filled in automatically, by lookup and by AI. There is no form.</p>
<p><strong>Zotero import.</strong> Bring a whole Zotero library across in one go: items, files, collections and annotations.</p>
<p><strong>Storage.</strong> Text can live in Git. Large files go to storage you control, such as Cloudflare R2 or Git LFS. There is no Leafdesk account and nothing to rent.</p>
<p><strong>Connected texts.</strong> Once books exist as Markdown they can link to each other. Over time, a footnote that cites another book in your library becomes a link that opens it. This is the first step towards unified text: one connected body of writing instead of a shelf of sealed files.</p>
<h2>Where things live</h2>
<p>One rule, so that nothing is hidden:</p>
<ul>
<li><strong>A book stays where you put it.</strong> The app never moves or renames it.</li>
<li><strong>Notes are Markdown files</strong>, next to the book by default, or in the library's folder where writing beside the book is unwelcome.</li>
<li><strong>A library is an ordinary folder that follows a simple pattern</strong>: Markdown records and extracted text in a Git repository, large files in a bucket. Any folder can be a library, and you can have several, such as a shared one and a private one.</li>
<li><strong>Things with no home go to a default library.</strong> A file dropped on the app, a pasted link or a Zotero import has to be put somewhere, so it goes into one plain, obvious folder you can open in Finder and sync between machines if you want.</li>
<li><strong>Any database is a cache.</strong> It can be deleted and rebuilt from the files.</li>
</ul>
<h2>What it is not</h2>
<ul>
<li>Not a container. A book already on disk never has to be copied in to be read or annotated.</li>
<li>Not a notes app. Obsidian does that; Leafdesk writes files Obsidian can open.</li>
<li>Not a citation engine for word processors.</li>
<li>Not a read-later queue, a feed reader or a bookshop, and it does not open DRM-locked books.</li>
<li>Not a hosted service, and not a product chasing users. It has to work really well for one person.</li>
</ul>
<h2>Principles</h2>
<ol type="1">
<li><strong>Files stay where they are.</strong> Index in place. Never reorganise someone's folders.</li>
<li><strong>Everything it knows is plain text.</strong> Records, notes and extracted text are Markdown you can read without the app.</li>
<li><strong>Add, don't catalogue.</strong> No forms. Metadata is the machine's job, and you can correct it.</li>
<li><strong>Light and fast.</strong> Targets: a book readable in under half a second, a search across thousands of works in under a tenth of a second, and a small fraction of Zotero's memory.</li>
<li><strong>Beautiful.</strong> The page and the library should be a pleasure. Ugly is a bug.</li>
<li><strong>Yours to change.</strong> Free and open source, and built so that its owner can reshape how it looks and behaves.</li>
<li><strong>Storage you choose.</strong> Git for text, your own bucket for big files, no account.</li>
<li><strong>Texts connect.</strong> Prefer features that link passages, notes and books to each other.</li>
</ol>
<h2>Where it stands</h2>
<p>A working desktop prototype already opens EPUB, PDF and Markdown in place, saves highlights and margin notes beside the book, searches a library by a remembered phrase, and adds works by paste. It is not yet beautiful, cannot import from Zotero, does not scout or deduplicate, and stores notes as JSON where the vision asks for Markdown. The <a href="/roadmap">roadmap</a> sets out the order. The <a href="/story">story</a> says why this exists.</p>
</article>
