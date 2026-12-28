---
title: Changelog
description: "What is new in LeafDesk, newest first."
layout: plain
showToc: false
---

<article class="leaf-guide ld-changelog">
<h1>Changelog</h1>
<p>What is new in LeafDesk, newest first. The newest changes may reach the <a href="https://github.com/rufuspollock/leafdesk/releases/latest">download</a> a little later.</p>
<section class="ld-day"><time datetime="2026-12-28">28 December 2026</time><div>
<h2 id="2026-12-28-covers-on-quote-cards">Quote cards show the book's cover</h2>
<p>When a book has a good cover of its own, its quote cards now show it beside the quote, like the book lying on the page. Copy card works as before; the ⋯ menu has a Book cover switch to leave it off.</p>
<p><img loading="lazy" src="/assets/changelog/2026-12-28-covers-on-quote-cards.jpg" alt="A quote card from Moby-Dick with its cover" /></p>
</div></section>
<section class="ld-day"><time datetime="2026-12-26">26 December 2026</time><div>
<h2 id="2026-12-26-leafdesk-0-4">LeafDesk 0.4: highlight figures, share a note as a link, and quote cards</h2>
<p>LeafDesk 0.4 is for Macs with Apple silicon, with a Linux build too.</p>
<ul>
<li><strong>Highlight a figure.</strong> Click a figure in an EPUB or Markdown book to highlight it or write beside it. The picture is saved next to your notes and linked from the Markdown page. PDFs are not covered yet.</li>
<li><strong>Share a note as a link.</strong> One click turns a note, or a book's notes, into an unlisted web page and copies the link. Unshare takes it down. It needs a Flowershow account and <a href="https://flowershow.app/docs/cli">Flowershow's <code>fl</code> program</a>.</li>
<li><strong>Quote cards.</strong> Card in a note's menu copies or saves the quote as a picture, with the book and author underneath.</li>
<li><strong>Notes follow the book.</strong> Open another copy of a book in your library and your highlights are there too, found by their words. The same file saved twice in the library shows once.</li>
<li><strong>A cleaner Margin theme.</strong> The default look is now set in New York, on white in light mode and Apple's grey in dark.</li>
<li><strong>Safer with Calibre and Apple Books.</strong> Notes on books in a Calibre library are kept in LeafDesk's own folder, so Calibre cannot lose them, and Apple Books comments are kept on passages you had already noted.</li>
</ul>
<p>The Mac app is not yet signed with an Apple certificate, so macOS will warn you the first time you open it.</p>
<p><a href="https://github.com/rufuspollock/leafdesk/releases/latest">Download LeafDesk</a></p>
<h2 id="2026-12-26-highlight-figures">Highlight a figure and keep the picture with your notes</h2>
<p>Click a figure in an EPUB or Markdown book to highlight it or write a note beside it. LeafDesk saves a copy of the picture next to your notes and links it from the Markdown page, so it shows up in Obsidian or any Markdown editor. Highlight a passage with a figure in it and the picture comes along too. It is in <a href="https://github.com/rufuspollock/leafdesk/releases/tag/v0.4.0">LeafDesk 0.4</a>.</p>
<h2 id="2026-12-26-figures-in-pdfs">Highlight a figure in a PDF</h2>
<p>Drag a box round a figure or table in a PDF to highlight it or write a note beside it. LeafDesk cuts out that part of the page, saves the picture next to your notes and links it from the Markdown page, with the figure's caption when it finds one. Start the box in clear space, or hold Option to start on top of text. It is in <a href="https://github.com/rufuspollock/leafdesk/releases/tag/v0.4.1">LeafDesk 0.4.1</a>.</p>
</div></section>
<section class="ld-day"><time datetime="2026-12-25">25 December 2026</time><div>
<h2 id="2026-12-25-share-your-notes">Share a note with its source, as a paste or a link</h2>
<p>Notes made while reading are worth passing on, but a quote without its book is hard to trust or follow up. LeafDesk can now share a note, a passage or all of a book's notes with the source attached.</p>
<ul>
<li><strong>Copy with source.</strong> In a note's menu, the selection menu and the Notes panel. It copies the quote and your comment, then a line naming the book, its authors, year and place, with a "Get the book" link. Rich editors such as email, Substack and Google Docs get it formatted; plain fields get clean Markdown.</li>
<li><strong>Share link.</strong> One click turns a note, or a book's notes, into a simple web page and copies the link, about 12 seconds later. Pages are unlisted: search engines are asked to stay away, and no page links to the others. Unshare takes the page down. LeafDesk asks you to sign in to Flowershow the first time.</li>
</ul>
<p>The thinking is in <a href="https://github.com/rufuspollock/leafdesk/blob/main/docs/plans/2026-12-24-sharing-notes.md">the sharing plan</a>.</p>
<h2 id="2026-12-25-quote-cards">Turn a note into a quote card</h2>
<p>A note's menu now has <strong>Card</strong>: copy or save the quote, with your comment, as a clean 1200×630 picture on LeafDesk's paper, in the type you read in, with the book and author underneath. A small LeafDesk mark sits in the corner; one click in the same menu turns it off.</p>
<p><img loading="lazy" src="/assets/changelog/2026-12-25-quote-cards.jpg" alt="A quote card from Walden" /></p>
<h2 id="2026-12-25-one-copy-of-each-book">One book, one entry: LeafDesk now spots copies of books you already have</h2>
<p>Libraries collect copies. A book comes in from Zotero, then turns up again in Apple Books, in a folder of books on your Mac, in Downloads. Before, you could end up seeing the same book twice in search, with your highlights on one copy and your reading position on the other. We measured Rufus's own library first (219 groups of duplicates among about 3,800 records) and worked out where they come from before changing anything.</p>
<p>LeafDesk now treats the very same file as one book, wherever it sits:</p>
<ul>
<li><strong>Adding a book you already have adds nothing.</strong> Drop or paste it, even one that came in from Zotero or Apple Books, and LeafDesk says "You already have it" instead of making a second copy. The Downloads offer stops suggesting books you hold.</li>
<li><strong>Folders of books fold into your library.</strong> A folder you've added is still read in place, but a book in it that is the same file as one in your library shows once in search and on your shelves, as your library's book.</li>
<li><strong>Books saved twice show once.</strong> Zotero often holds the same PDF two or three times. LeafDesk now shows one entry and lists the others in its side panel. Your records are left as they are, and one with notes is never hidden.</li>
<li><strong>Likely copies fold in too, and you can see them.</strong> Another download of the same book, with the same title and author but different bytes, shows as one book. Its side panel lists the other files under "Also on this Mac", each a click from Finder or from reading. Your notes go to one file, the library's, and they follow the book: open the other copy and your highlights are there too, found by their words even where the two files are laid out differently.</li>
<li><strong>Open any copy and your notes are there.</strong> Double-click the same file anywhere on your Mac and it opens as your library's book, with your highlights and your place.</li>
<li><strong>Adding something that looks familiar says so.</strong> "It looks like The Narrow Corridor, which you already have."</li>
</ul>
<p>In Rufus's own library, 31 of the 41 books in his reading folder now fold into the library instead of showing twice. Next: making a likely copy you add another file of the book you have. The thinking is in <a href="https://github.com/rufuspollock/leafdesk/blob/main/docs/plans/2026-12-25-duplicates.md">the duplicates plan</a>.</p>
<h2 id="2026-12-25-new-website-layout">A new layout for leafdesk.app</h2>
<p><a href="/">leafdesk.app</a> now opens on the app itself, with short sections on your notes, syncing Apple Books highlights, bringing a Zotero library, and where your books and notes are kept. There is a <a href="/blog">blog</a> page for the essays, a <a href="/themes">themes gallery</a> that shows each theme in light and dark, and the whole site now fits a phone.</p>
<h2 id="2026-12-25-leafdesk-0-3">LeafDesk 0.3: themes, sharing a quote, and one entry for each book</h2>
<p>LeafDesk 0.3 is for Macs with Apple silicon, with a Linux build too.</p>
<ul>
<li><strong>Themes.</strong> Margin, Warm, Tufte and Mono are built in, under Aa. A theme is one small text file you can make, install with a double-click and pass around. See the <a href="/themes">gallery</a>.</li>
<li><strong>Copy with source.</strong> Copy a highlight, a note or any selection as a quote with the book's title and author attached.</li>
<li><strong>One entry for each book.</strong> Adding a book you already have opens the one you have, and copies in other folders show once in search, with your notes.</li>
<li><strong>Easier adding.</strong> New books wait in Unfiled until you file them. LeafDesk offers the books in your Downloads folder, fills in the real title, authors and year, and lets you file one book after another into a collection.</li>
<li><strong>Better notes.</strong> Paste, cut, copy and undo work in notes, copied highlights keep their paragraphs, and long notes stay level with their text.</li>
<li><strong>Fixed:</strong> sometimes nothing you typed appeared when LeafDesk opened. If you have 0.2.0, this is the reason to update.</li>
</ul>
<p>The Mac app is not yet signed with an Apple certificate, so macOS will warn you the first time you open it.</p>
<p><a href="https://github.com/rufuspollock/leafdesk/releases/latest">Download LeafDesk</a></p>
</div></section>
<section class="ld-day"><time datetime="2026-12-24">24 December 2026</time><div>
<h2 id="2026-12-24-themes-you-can-make-and-share">Themes you can make, install and share</h2>
<p>LeafDesk themes are now yours to make and pass around. A theme is one small text file: double-click it, or drop it on the window, and LeafDesk switches to it. A theme can also carry a little CSS to change how the book is set, such as line spacing or indented paragraphs. Three themes come built in: Margin, a new Warm theme with a cream page and looser lines, and Mono. They show as small tiles under Aa. To make your own, give any AI assistant <a href="https://github.com/rufuspollock/leafdesk/blob/main/docs/themes.md">the theme format page</a> and say what you want. Browse and share themes in the <a href="/themes">gallery</a>.</p>
<p><img loading="lazy" src="/assets/themes/aa-panel.jpg" alt="The Aa panel with four themes as tiles beside a page in the Warm theme" /></p>
<h2 id="2026-12-24-sharing-notes-post">Can you share your notes on a book?</h2>
<p>A new post on what reading apps let you share of your highlights and notes, and what is still missing: <a href="https://leafdesk.app/blog/sharing-notes">https://leafdesk.app/blog/sharing-notes</a></p>
<h2 id="2026-12-24-details-filled-in">New books get their real title, authors and year</h2>
<p>Add a PDF called "Morris - The Origins of the Civil Rights Movement (1984, 1986 reprint)" and LeafDesk now lists it as "The origins of the civil rights movement: Black communities organizing for change" by Aldon D. Morris. It reads what the file and its name say, then looks up the ISBN or DOI printed inside at Open Library or Crossref.</p>
<p>Only that number is sent, never the file's name or text, and an answer that doesn't match the book is ignored. Scanned PDFs with no text keep what their file name says. <code>leafdesk lookup off</code> turns the lookup off.</p>
</div></section>
<section class="ld-day"><time datetime="2026-12-23">23 December 2026</time><div>
<h2 id="2026-12-23-downloads-offer">LeafDesk offers the new books in your Downloads folder</h2>
<p>LeafDesk now notices EPUBs and PDFs that arrived in Downloads in the last month and says so quietly on Home ("4 new in Downloads"). Nothing is added by itself: open the list, tick what you want or add them all, and they wait in Unfiled. Afterwards LeafDesk offers to move the Downloads copies to the Trash. Short PDFs such as receipts are left out, and anything you leave unticked is not offered again.</p>
<p><img loading="lazy" src="/assets/changelog/downloads-offer.jpg" alt="The list of new books in Downloads" /></p>
<h2 id="2026-12-23-batch-filing">File books into a collection, one after another</h2>
<p>You can now put a book in a collection from LeafDesk itself: pick one, or make a new one, from the book's margin. LeafDesk remembers the collection you are working in, so the next book is one click away, or press ⌥↵ on a book in the list or in search. A filed book leaves Unfiled, and the × beside a collection's name takes it out again.</p>
</div></section>
<section class="ld-day"><time datetime="2026-12-22">22 December 2026</time><div>
<h2 id="2026-12-22-unfiled">Unfiled, a real inbox for new books</h2>
<p>Anything you drop, paste or capture into LeafDesk now waits in <strong>Unfiled</strong>, at the top of the sidebar, until you press <strong>Done</strong> beside it. The whole library, which used to be called Inbox, is now the LeafDesk library.</p>
<p>A book dropped on the window while you are reading is now kept the same way and opens at once, and Home shows the newest things waiting in Unfiled.</p>
</div></section>
<section class="ld-day"><time datetime="2026-12-21">21 December 2026</time><div>
<h2 id="2026-12-21-one-column-is-enough">One column is enough</h2>
<p>Apple Books does something really nice on a big screen: it lays the book open in two columns, like a book on a table. I wanted that in Leafdesk too. We built it this evening, and this evening we took it out again.</p>
<p>Nothing was broken. This is a note about why it went. Also <a href="/blog/one-column-is-enough">on the LeafDesk site</a>.</p>
<h2 id="2026-12-21-notes-with-dates">Your notes list shows when you made each highlight</h2>
<p>The Notes list now looks much like the one in Apple Books: each passage in the highlighter's yellow, your note under it, and the day you made it, grouped by chapter. Highlights imported from Apple Books keep their original dates, including those you had already brought across.</p>
<h2 id="2026-12-21-find-in-the-book">Find words in the book you are reading</h2>
<p>Press ⌘F while reading, type a word or phrase and press Return: Leafdesk searches the whole book, shows how many matches there are and takes you to the next one. Return or ⌘G goes on, ⇧Return or ⇧⌘G goes back, and one click returns you to where you were reading.</p>
<ul>
<li>It works in EPUB, Markdown and PDFs that contain text, and says so when a PDF is only scanned pictures.</li>
<li>Capitals, accents, curly quotes and words split across lines do not get in the way.</li>
<li>Looking at matches never changes your highlights, notes or saved place.</li>
</ul>
<h2 id="2026-12-21-find-a-work-by-title-or-author">Search on Home finds works by title and author</h2>
<p>The search box on Home now looks only at the titles and authors in your library. Type a few words, press Return, and every match is listed, best first.</p>
<ul>
<li>Words can come in any order and from both title and author: "wilber ecology" finds <em>Sex, Ecology, Spirituality</em>.</li>
<li>Unfinished words, missing accents, initials such as "jrr" and small typing slips still find the work.</li>
<li>To find words inside a book, open it and press ⌘F.</li>
<li>The iPhone app searches the same way.</li>
</ul>
<h2 id="2026-12-21-continuous-scrolling">Scroll straight through a whole book</h2>
<p>EPUBs now scroll straight through from one chapter to the next, with no button to press in between. Leafdesk opens a book again at the line you left. We also tried pages in two columns, and took them out: <a href="https://github.com/rufuspollock/leafdesk/blob/main/changelog/2026-12-21-one-column-is-enough.md">One column is enough</a>.</p>
<h2 id="2026-12-21-contents-as-the-book-has-them">Contents and chapter names as the book has them</h2>
<p>Contents now shows the book's own table of contents, with parts and chapters nested as the author set them, in place of a numbered list of the EPUB's internal files. The list of highlights and notes is set like the one in Apple Books, with your note in bold and its date beneath.</p>
</div></section>
<section class="ld-day"><time datetime="2026-12-18">18 December 2026</time><div>
<h2 id="2026-12-18-whats-out-there">What's out there for reading and keeping books and papers</h2>
<p>A first-person tour of the apps for keeping and reading books and papers in 2026, from Zotero to Apple Books to Readest: what each does well, what it costs, where your highlights end up, and why I want a simpler, better iBooks. <a href="/blog/whats-out-there">Read it</a>.</p>
<h2 id="2026-12-18-library-syncs-itself">Your notes now travel between Macs on their own</h2>
<p>Leafdesk now keeps the library's Git repository in step by itself: it sends the notes you write and fetches those made on your other Mac when it starts, when you come back to it and shortly after each note, with no Git commands to run. It never forces anything; when two devices clash it stops, says so, and loses nothing. Highlights removed on one device also stay removed after a merge, and your reading position follows the device you read on last. How it works: <a href="https://github.com/rufuspollock/leafdesk/blob/main/docs/library-and-sync.md#leafdesk-keeps-the-repository-in-step-on-its-own">the library on disk</a>.</p>
<h2 id="2026-12-18-apple-books-highlights">Your Apple Books highlights, in Leafdesk</h2>
<p>File ▸ Bring Apple Books Highlights Across copies every highlight and note you made in Apple Books into Leafdesk, each in its place in the book, as editable margin notes. A book Leafdesk does not have yet comes across too, from Apple's own copy. Apple Books is only read, never changed, and running it again brings in only what is new.</p>
</div></section>
<section class="ld-day"><time datetime="2026-12-13">13 December 2026</time><div>
<h2 id="2026-12-13-footnotes-in-place">Footnotes open where you read them</h2>
<p>Point at a footnote number, or click it, and the note opens beside it on the page, even when the book keeps its notes at the back. Your place stays put; press Escape or click elsewhere to close it.</p>
<p>Around it:</p>
<ul>
<li>A chapter epigraph is set as a quotation, with its source beneath.</li>
<li>The chapter title shows once: when the book repeats it in its own heading, the repeat is hidden.</li>
<li>The chapter's place in the book sits as a small line above its title.</li>
<li>Double-clicking the window's title bar zooms the window, as in other Mac apps, and the Window menu has Minimize and Zoom.</li>
</ul>
</div></section>
<section class="ld-day"><time datetime="2026-12-12">12 December 2026</time><div>
<h2 id="2026-12-12-reading-first-home">Leafdesk opens on what you are reading</h2>
<p>Leafdesk now opens on a home screen with three things: a search box that already has the keyboard, the books you opened last with how far you are through each, and your collections. Type to find a book, an author, a phrase or a collection; press Return with nothing typed to carry on with the last book. Pin the collections you are working on to keep them at hand. The whole library is one link away.</p>
<p><img loading="lazy" src="/assets/changelog/home.jpg" alt="The home screen: a search box, three books to keep reading and two pinned collections" /></p>
<p>Before, it opened on the whole library:</p>
<p><img loading="lazy" src="/assets/changelog/before-library.jpg" alt="The earlier opening screen: a sidebar of shelves and a long list of every book" /></p>
<p>Around it:</p>
<ul>
<li>Collections brought from Zotero show their full names, such as “investing / Buffet”, and turn up in search.</li>
<li>Opening a book shows its page at once, with progress while its file is fetched from your storage.</li>
<li>Files that came across with only a file name sit in an Unsorted shelf, out of the main list.</li>
<li>File paths are out of the way: search results and the reader say what kind of book it is, and the path is a click away where it helps.</li>
</ul>
<p><img loading="lazy" src="/assets/changelog/search.jpg" alt="Typing in the search box finds a collection first, then books by title and by the words inside them" /></p>
<p>The screenshots use a sample library of public-domain titles.</p>
</div></section>
<section class="ld-day"><time datetime="2026-12-11">11 December 2026</time><div>
<h2 id="2026-12-11-your-own-bucket">Keep a library's files in your own Google Drive or bucket</h2>
<p>A library's books and papers can now live in storage you own, such as Google Drive or a Cloudflare R2 bucket, with your Mac holding only the ones you are reading: opening a work fetches its file, and <code>leafdesk files evict</code> frees the disk once a file is safely stored. The Zotero import can also fetch the files Zotero keeps online and send them straight to the bucket. See <a href="https://github.com/rufuspollock/leafdesk/blob/main/docs/library-and-sync.md">how it works</a>.</p>
<h2 id="2026-12-11-new-website">A new Leafdesk website</h2>
<p>The Leafdesk website is live at <a href="https://leafdesk.app">https://leafdesk.app</a>, in the same design as the app: a printed page with your notes in blue in the margin. The home page shows the reading page, how your folders stay where they are, notes kept as Markdown beside each book, and bringing Zotero across; the vision, story, roadmap and prototype guide are set as reading pages.</p>
<p><img loading="lazy" src="/reader.jpg" alt="The Leafdesk home page&#39;s drawing of the reading page, with a highlighted sentence and a note in the margin" /></p>
<h2 id="2026-12-11-new-interface">Leafdesk has its new look</h2>
<p>The desktop app is rebuilt to the new design. The book's text is black and everything you add is in blue ink: highlights are a wash behind the words and your notes sit in the margin, level with the line they are about, for EPUB, PDF and Markdown books alike. The library shows your folders with their paths and counts, a list or a wall of covers, and a find bar on ⌘K that searches every book and your own notes. There are two themes, Margin and Mono, each in light and dark, and a theme is a small text file you can copy and edit. Bringing a Zotero library across is now one sheet in the app that ends with a receipt of what came over.</p>
<p><img loading="lazy" src="/assets/changelog/library.jpg" alt="The Leafdesk library with a book selected and its notes in the margin" /></p>
<p><img loading="lazy" src="/assets/changelog/reader.jpg" alt="A page of a book with a highlight and a note written beside it in blue" /></p>
<p>It is the first public release, <a href="https://github.com/rufuspollock/leafdesk/releases/tag/v0.1.0">Leafdesk 0.1.0</a>, with downloads for Mac (Apple silicon) and Linux. See <a href="https://github.com/rufuspollock/leafdesk/blob/main/docs/design/built/README.md">the screenshots beside the design mockups</a>.</p>
</div></section>
<section class="ld-day"><time datetime="2026-12-10">10 December 2026</time><div>
<h2 id="2026-12-10-zotero-import">Import a whole Zotero library</h2>
<p><code>leafdesk zotero-import</code> brings a Zotero library across in one go: items, files, collections, tags, notes and highlights. Highlights become margin notes you can edit, files already on disk are linked instead of copied, and Zotero itself is never changed. See <a href="https://github.com/rufuspollock/leafdesk/blob/main/docs/zotero-import.md">how it works</a>.</p>
<h2 id="2026-12-10-redesign">A new look for Leafdesk, designed</h2>
<p>Leafdesk has its own design: a page and a margin, with the book printed in black and everything you add in blue ink. Mockups of the library, the reading page, adding and Zotero import, and the site home are in <code>docs/design/</code>, with the design system the app will now be rebuilt to.</p>
<h2 id="2026-12-10-notes-as-markdown">Your highlights and notes are now Markdown pages</h2>
<p>Leafdesk now saves a book's highlights and margin notes as a Markdown page beside the book (<code>book.epub.notes.md</code>): quotations with your comments under them, which you can rearrange and add to in Obsidian or any editor. Where each passage sits in the book is kept in a small file next to it. Notes made on two devices merge in Git, and older JSON note files still open and can be converted with <code>leafdesk notes-convert</code>. <a href="https://github.com/rufuspollock/leafdesk/blob/main/docs/notes-format.md">The format</a></p>
<h2 id="2026-12-10-desktop-reader">Read and annotate books from your own library</h2>
<p>Leafdesk opens EPUBs, Markdown books and PDF papers on the Mac. Select a passage to write in the margin, search a folder of books from the desktop or terminal, and take your notes with you as plain JSON or Markdown.</p>
<p>Paste a book, DOI or link directly into Library Home. EPUB covers appear on the shelf, and the DataDeck and Serif themes remember your preferred type size. A managed library can be opened as an Obsidian vault.</p>
<p>Preview packages now open the same EPUB on Apple silicon Macs and x86-64 Windows and Linux desktops. <a href="https://github.com/rufuspollock/leafdesk/actions/runs/48548260612">Preview downloads</a></p>
</div></section>
</article>
