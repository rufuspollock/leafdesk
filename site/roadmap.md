---
title: Roadmap
layout: plain
showToc: false
---

<article class="leaf-guide">
<h1>LeafDesk roadmap</h1>
<p>LeafDesk is a light, beautiful library and reader for the books and papers you own, read and annotated where they already live on disk. The <a href="/vision">vision</a> says what it is and is not. This page orders the work to get there. The first goal is narrow: Rufus closes Zotero and does not reopen it.</p>
<p>The work runs in three phases, in order. Phase 1 produced the vision and this roadmap, which Rufus approved on 10 December 2026. Phase 2 redesigns the app and site so they are beautiful. Phase 3 builds to that design, either by improving the prototype or by starting again. Anything with a screen waits for the phase 2 design. Engine features with no screen (Zotero import, Markdown notes, scouting, conversion, sync, metadata fill-in) are built in parallel with the redesign, in Rust, behind the command line.</p>
<h2>Now · Replace Zotero on one Mac</h2>
<p><strong>Done when</strong> all of these hold on Rufus's Mac:</p>
<ul>
<li>His Zotero library is imported and the count of items and attached files matches Zotero's.</li>
<li>He points the app at his existing library folders and nothing in them is moved or renamed.</li>
<li>He reads and annotates for two weeks without opening Zotero, and every note he made opens in Obsidian.</li>
<li>The large files are backed up to his own R2 bucket and the Zotero storage subscription is cancelled.</li>
<li>The app idles at under a quarter of Zotero's memory on the same library.</li>
</ul>
<table>
<thead>
<tr>
<th>Feature</th>
<th>Why (vision)</th>
<th>Prototype today</th>
</tr>
</thead>
<tbody>
<tr>
<td>A beautiful reading page and library</td>
<td>Beautiful</td>
<td>Built to the phase 2 design on 11 December 2026: margin notes, library with folders and covers, find bar, adding and the Zotero sheet. Screenshots beside the mockups in <a href="docs/design/built/">docs/design/built</a>.</td>
</tr>
<tr>
<td>Open and annotate EPUB, PDF and Markdown books in place, with Markdown books first-class</td>
<td>Files stay where they are</td>
<td>Working on Mac.</td>
</tr>
<tr>
<td>Notes saved as Markdown beside the book</td>
<td>Everything is plain text</td>
<td>Done in the engine: a clean Markdown page per book with a small locator file beside it; older JSON files still read and convertible. Format in <a href="docs/notes-format.md">docs/notes-format.md</a>; Rufus may revisit it.</td>
</tr>
<tr>
<td>Index the folders you name, in place, and notice when an imported file is already on disk</td>
<td>Files stay where they are</td>
<td>Indexes named folders. Duplicate detection is new.</td>
</tr>
<tr>
<td>Bulk import from Zotero: items, files, collections, annotations</td>
<td>A way out of Zotero</td>
<td>Built as <code>leafdesk zotero-import</code>; tried on Rufus's library into a scratch folder. It can fetch the files Zotero keeps online and send them straight to the bucket. The real import waits for a Zotero API key and an R2 bucket.</td>
</tr>
<tr>
<td>Add by drop or paste, with details filled in by lookup and AI</td>
<td>Add, don't catalogue</td>
<td>Paste of a file, a DOI and Markdown has been exercised on Mac; links and ISBN are built but less tested. AI fill-in is new.</td>
</tr>
<tr>
<td>Find a work or passage by a remembered phrase</td>
<td>Light and fast</td>
<td>Working: 8 to 61 ms across 168 works on one Mac.</td>
</tr>
<tr>
<td>A library folder pattern: text records in Git, big files in your own R2 bucket</td>
<td>Storage you choose</td>
<td>Records and files are separate. <code>leafdesk storage</code> and <code>leafdesk files</code> store files in a bucket, fetch one when a work is opened and free the local copy. Works with Google Drive (or anything rclone reaches) and with an R2 bucket. Drive was tried for real with a test file; R2 against a stand-in only.</td>
</tr>
</tbody>
</table>
<h2>Next · One connected library</h2>
<p><strong>Done when</strong> the app has found every EPUB and PDF on the Mac and flagged the duplicates, a second Mac rebuilds the whole library from the Git repository and the bucket with one command, and a footnote in one book opens the cited book.</p>
<table>
<thead>
<tr>
<th>Feature</th>
<th>Why (vision)</th>
<th>Prototype today</th>
</tr>
</thead>
<tbody>
<tr>
<td>Scout the whole machine for books and papers and deduplicate, moving nothing</td>
<td>Files stay where they are</td>
<td>New.</td>
</tr>
<tr>
<td>Automatic sync of big files to Cloudflare R2 or Git LFS</td>
<td>Storage you choose</td>
<td>Manual, through rclone.</td>
</tr>
<tr>
<td>A Markdown copy of every book, kept in the library's repository</td>
<td>Everything is plain text</td>
<td>Export of one EPUB at a time works.</td>
</tr>
<tr>
<td>Links between texts: citations and footnotes that open the cited work</td>
<td>Texts connect</td>
<td>New.</td>
</tr>
<tr>
<td>Citation keys and BibTeX export, enough to write with Obsidian and Pandoc (stays in Next: Rufus does not cite from Zotero much today; he would like it if it is very easy to integrate, and it is not important)</td>
<td>A way out of Zotero</td>
<td>A simple <code>cite</code> command exists.</td>
</tr>
<tr>
<td>Themes and layouts you can edit yourself</td>
<td>Yours to change</td>
<td>Themes are text files you can copy and edit (Margin and Mono ship). Layouts are fixed.</td>
</tr>
</tbody>
</table>
<h2>Later</h2>
<ul>
<li>iPhone: read and annotate offline, with notes from both devices kept.</li>
<li>Publish a library, or part of one, as a website.</li>
<li>Ask your library: answers drawn from your own books and notes inside the app (a proposal; external AI tools can already read the Markdown).</li>
<li>Share a passage with your note attached.</li>
<li>Spaced repetition from questions written in the margin (a basic Anki export exists).</li>
</ul>
<h2>Parked or dropped from the prototype</h2>
<table>
<thead>
<tr>
<th>What</th>
<th>Decision</th>
<th>Reason</th>
</tr>
</thead>
<tbody>
<tr>
<td>Windows and Linux builds</td>
<td>Parked</td>
<td>The first goal is one Mac. Keep the code portable; stop verifying those platforms for now.</td>
</tr>
<tr>
<td>The five-person comparative trial against Readest and Zotero</td>
<td>Dropped</td>
<td>The test is whether Rufus leaves Zotero, not market demand.</td>
</tr>
<tr>
<td>Saving ordinary web pages as source records</td>
<td>Parked</td>
<td>This is a library of books and papers, not a read-later queue.</td>
</tr>
<tr>
<td>The DataDeck theme as the product's look</td>
<td>Dropped</td>
<td>The product gets its own identity in phase 2.</td>
</tr>
<tr>
<td>The managed vault as the main way in (import a copy)</td>
<td>Demoted</td>
<td>Opening in place is the default. A managed folder remains for things with no other home.</td>
</tr>
<tr>
<td>Anki export, the CLI</td>
<td>Kept as they are</td>
<td>Cheap, useful, not the focus.</td>
</tr>
</tbody>
</table>
</article>
