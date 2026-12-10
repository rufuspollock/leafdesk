---
title: "Leafdesk — Your library, where it already lives"
description: "A light, beautiful library and reader for the books and papers you own. Read and annotate them where they sit on disk, with every note kept as plain text."
layout: plain
showToc: false
image: /reader.jpg
scripts:
  - /js/reader-demo.js
---

<div class="ld-home" id="ld-home">
<div class="ld-page">
<div class="ld-stage-wrap">
<div class="ld-stage" data-view="margin" aria-label="Interactive example from A Commonplace Book">
<div class="ld-controls" role="group" aria-label="Choose a reading scene"><button type="button" data-view="read" aria-pressed="false">Read</button><button type="button" data-view="margin" aria-pressed="true">Annotate</button><button type="button" data-view="find" aria-pressed="false">Find</button></div>
<div class="ld-workspace">
<div class="ld-sheet">
<div class="ld-imprint"><span>A Commonplace Book</span><span>Leafdesk</span></div>
<div class="ld-prose"><h3>The pencilled margin</h3><p>A reader pauses halfway down a page. There is a sentence here worth keeping, though she could not yet say why. She draws a small line beside it and reads on.</p><blockquote><mark>A margin gives a thought somewhere to wait.</mark></blockquote><p>A commonplace book begins when those marks start to speak to one another.</p></div>
</div>
<aside class="ld-note"><div>Margin note</div><p>Come back to this when the idea has had time to grow.</p></aside>
<div class="ld-search-panel" hidden><label for="ld-query">Find in sample library</label><input id="ld-query" type="search" value="margin" autocomplete="off" spellcheck="false"><div id="ld-results"></div></div>
</div>
<p class="ld-caption" aria-live="polite">A note stays beside the words that prompted it.</p>
</div>
</div>
<div class="ld-words">
<section class="ld-hero" data-scene="margin">
<p class="ld-kicker">Your library, where it already lives.</p>
<h1><span>Read a passage.</span><span>Mark the margin.</span><span>Find it again.</span></h1>
<p class="ld-intro">A light library and reader for the books and papers you own. It reads and annotates them where they already sit on disk, and keeps everything it knows as plain text beside them. Built to replace Zotero for one reader first.</p>
<div class="ld-actions"><a class="ld-button" href="#install">Get Leafdesk <span aria-hidden="true">↓</span></a><span class="ld-detail">EPUB · PDF · Markdown</span></div>
</section>
<section class="ld-job" data-scene="read"><div class="ld-section-head"><span>Read</span><span>From disk or terminal</span></div><h2>Give the page your attention.</h2><p>Drop a DRM-free EPUB into the window and start reading. Follow a PDF in its original layout, or open a folder of Markdown chapters as a single book. Adjust the type and return to your place tomorrow.</p><pre><code>leafdesk book ./chapters</code></pre></section>
<section class="ld-job" data-scene="margin"><div class="ld-section-head"><span>Annotate</span><span>In context</span></div><h2>Leave a thought where it belongs.</h2><p>Select a few words, open the margin and type. Each note remembers the quotation and the words around it. A small JSON file beside the book keeps both, ready to copy or commit to Git.</p><figure class="ld-shot"><a href="/reader.jpg"><img src="/reader.jpg" width="1080" height="760" alt="Leafdesk on Mac with a highlighted passage and the reader’s margin note." loading="lazy"></a><figcaption>The Mac reader with its margin open.</figcaption></figure></section>
<section class="ld-job" data-scene="find"><div class="ld-section-head"><span>Find</span><span>Across your library</span></div><h2>Find the paper by a phrase.</h2><p>Paste a book, paper link, DOI or ISBN on Library Home. Add a folder to search an entire collection. Open a match at the passage. Export quotations for Obsidian, or use a question you wrote in the margin as the front of an Anki card.</p><pre><code>leafdesk find collective action</code></pre><a href="/vision">Read the vision →</a></section>
<section class="ld-job" id="install"><div class="ld-section-head"><span>Install</span><span>Desktop · Rust / GPUI</span></div><h2>Get the desktop preview.</h2><p>The preview workflow builds for Apple silicon Macs, Windows and Linux. Sign in with repository access to see build results and download available packages. To build on Mac, install Rust and the Xcode command line tools, then run the commands below.</p><pre><code>git clone git@github.com:rufuspollock/leafdesk.git
cd leafdesk
./scripts/package-macos.sh
open dist/Leafdesk.app</code></pre><div class="ld-actions"><a href="https://github.com/rufuspollock/leafdesk">Source repository ↗</a><a href="https://github.com/rufuspollock/leafdesk/actions/workflows/release.yml">Desktop builds ↗</a><a href="/roadmap">Feature roadmap →</a></div></section>
</div>
</div>
</div>
