---
title: "Leafdesk — Your library, where it already lives"
description: "A light, beautiful library and reader for the books and papers you own. Read and annotate them where they sit on disk, with every note kept as Markdown beside the book."
layout: plain
showToc: false
image: /reader.jpg
---

<div class="ld-home">
<div class="ld-wrap">
<section class="ld-hero">
<h1>Your library, where it already lives.</h1>
<p>Leafdesk is a light library and reader for the books and papers you own. It reads them where they sit on disk, and keeps every note you make as Markdown beside the book.</p>
<div class="ld-cta"><a class="ld-btn" href="#build">Build it for Mac</a><a href="/vision">Read the vision</a></div>
<p class="ld-state">A working prototype, built by one reader to replace Zotero. Free and open source.</p>
</section>
<div class="ld-win" role="img" aria-label="The Leafdesk reading page: a chapter of Walden with one sentence highlighted and a note in the margin beside it.">
<div class="ld-lights"><i></i><i></i><i></i></div>
<div class="ld-rtop"><span>‹ Library</span><b>Walden · Reading</b><span><span>Contents</span><span>Aa</span><span>Notes 7</span></span></div>
<div class="ld-pagegrid">
<div class="ld-col">
<h3>Reading</h3>
<div class="ld-chap">Chapter 3 of 18</div>
<p>To read well, that is, to read true books in a true spirit, is a noble exercise, and one that will task the reader more than any exercise which the customs of the day esteem. It requires a training such as the athletes underwent, the steady intention almost of the whole life to this object. <mark>Books must be read as deliberately and reservedly as they were written.</mark></p>
<p>It is not enough even to be able to speak the language of that nation by which they are written, for there is a memorable interval between the spoken and the written language, the language heard and the language read.</p>
</div>
<div class="ld-margin"><div class="ld-hand">Deliberately: the same word he gives for why he went to the woods.</div></div>
</div>
</div>
<section class="ld-sec">
<div>
<h2>Point it at a folder. Nothing moves.</h2>
<p>Leafdesk finds the EPUBs, PDFs and Markdown books in the folders you name, works out what they are, and leaves every file where it was. No import, no copy, no new place to keep things.</p>
<p class="ld-aside">A book you drop on the window with no home goes to one plain folder that you can open in Finder.</p>
</div>
<div class="ld-card"><pre class="ld-tree">~/library/                          <span>214 books</span>
  ostrom-governing-the-commons.epub
  scott-seeing-like-a-state.epub
  thoreau-walden/                   <span>a Markdown book</span>
    01-economy.md
    03-reading.md
    <b>leafdesk-notes.md</b>               <span>your notes</span>
~/Documents/papers/                 <span>83 papers</span>
~/Zotero/storage/                   <span>975 items</span></pre></div>
</section>
<section class="ld-sec">
<div>
<h2>Your notes are a text file beside the book.</h2>
<p>Highlight a passage and write in the margin. The note is saved as Markdown, next to the book it belongs to. Open it in Obsidian, search it with any tool, keep it in Git.</p>
<p class="ld-aside">If Leafdesk disappeared tomorrow, you would lose nothing.</p>
</div>
<div class="ld-card"><div class="ld-pair">
<div><h3>In Leafdesk</h3><div class="ld-bookp"><mark>Books must be read as deliberately and reservedly as they were written.</mark><div class="ld-hand">Deliberately: the same word he gives for why he went to the woods.</div></div></div>
<div><h3>thoreau-walden/leafdesk-notes.md</h3><pre class="ld-md"><i># Notes on Walden

&lt;!-- leafdesk:note {"chapter":"03-reading.md", …} --&gt;</i>
&gt; Books must be read as deliberately and reservedly as they were written.

Deliberately: the same word he gives for why he went to the woods.</pre></div>
</div></div>
</section>
<section class="ld-sec">
<div>
<h2>Bring Zotero with you.</h2>
<p>One step brings across your items, files, collections and annotations, and ends with a count you can check against Zotero's own. Zotero itself is left untouched until you decide to close it.</p>
<p class="ld-aside">Works from the command line today. The screen for it is being built. The numbers here are an example.</p>
</div>
<div class="ld-card"><div class="ld-rec">
<b>987</b><span>of 987 items</span>
<b>1,142</b><span>of 1,142 files</span>
<b>38</b><span>of 38 collections</span>
<b>2,310</b><span>of 2,310 highlights and notes, now Markdown</span>
</div></div>
</section>
<section class="ld-stand">
<h2>Where it stands</h2>
<div><h3>Works today, on a Mac</h3><ul><li>Opens EPUB, PDF and Markdown books in place</li><li>Highlights and margin notes saved as Markdown beside the book</li><li>Finds a book by a remembered phrase</li><li>Adds a paper from a file or a DOI</li></ul></div>
<div><h3>Not yet</h3><ul><li>Zotero import inside the app (it runs from the command line)</li><li>Finding every book on the machine and spotting duplicates</li><li>The look on this page: the app is being rebuilt to it</li></ul></div>
</section>
<section class="ld-build" id="build">
<div>
<h2>Build it for Mac</h2>
<p>There is no download yet. To try the prototype, install Rust and the Xcode command line tools, then run these four lines.</p>
<div class="ld-links"><a href="https://github.com/rufuspollock/leafdesk">Source on GitHub</a><a href="/roadmap">Roadmap</a><a href="/product">Prototype guide</a></div>
</div>
<pre><code>git clone git@github.com:rufuspollock/leafdesk.git
cd leafdesk
./scripts/package-macos.sh
open dist/Leafdesk.app</code></pre>
</section>
</div>
</div>
