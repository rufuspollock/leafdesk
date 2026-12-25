---
title: "Does LeafDesk fill a gap?"
description: "The market study behind LeafDesk: which readers and libraries exist, and what is missing between them."
date: 2026-12-10
layout: plain
showToc: false
---

<article class="leaf-guide leaf-market">
<h1 id="does-leafdesk-fill-a-gap">Does LeafDesk fill a gap?</h1>
<time class="ld-date" datetime="2026-12-10">10 December 2026</time>
<p><strong>A general-purpose EPUB reader is a crowded proposition.</strong> Readest already offers EPUB, PDF and Markdown, library-wide text search, iPhone, configurable typography, Obsidian notes and personal storage options. Zotero already puts EPUB and PDF annotations alongside serious citation management. Someone who primarily wants either of those products should try them today. <a href="https://github.com/readest/readest">Readest</a> · <a href="https://readest.com/docs/sync">Readest storage and Obsidian</a> · <a href="https://www.zotero.org/blog/zotero-7/">Zotero</a></p>
<p><strong>The narrower experiment is a research library you can use as a folder.</strong> Paste a source without deciding which sort of record to create. Read it, mark a passage, close the app and recover the quotation, its source and its attachment from disk. This matters most to people who already write in Markdown, organize papers on disk or use Git. The evidence supports testing that workflow. It does not establish demand, willingness to switch or a market size.</p>
<h2 id="two-markets-meet-on-the-reading-page">Two markets meet on the reading page</h2>
<p>The horizontal axis asks whether keeping a durable collection is a central product workflow. Treat this as a judgment about product emphasis. Thorium’s filterable library and KOReader’s collections sit near the boundary. The vertical axis asks whether the product offers ongoing reading or reference work across devices using its own sync service. Optional sync qualifies. This is a map of documented workflows, not a ranking. LeafDesk is placed by today's capabilities.</p>
<table>
<thead>
<tr>
<th>Across-device service</th>
<th>Primarily the reading surface</th>
<th>Collection management is central</th>
</tr>
</thead>
<tbody>
<tr>
<td>Built-in service</td>
<td>KOReader (position sync, with book delivery separate)</td>
<td>Apple Books, Readest, BookFusion, Readwise Reader, Zotero, Paperpile</td>
</tr>
<tr>
<td>Local or user-operated transfer</td>
<td>Foliate, Thorium Reader</td>
<td>calibre, LeafDesk alpha</td>
</tr>
</tbody>
</table>
<p>The crowded top-right quadrant contains several different buyers. Apple Books and BookFusion address a personal bookshelf, Readwise addresses a reading queue and review habit, and Paperpile and Zotero address cited research. The bottom-right is already occupied by calibre. LeafDesk’s place on the map is a design constraint, not proof of an opportunity. <a href="https://github.com/koreader/koreader/wiki/Progress-sync">KOReader</a> · <a href="https://calibre-ebook.com/about">calibre</a> · <a href="https://www.bookfusion.com/features">BookFusion</a> · <a href="https://paperpile.com/pricing/">Paperpile</a></p>
<h2 id="which-alternative-would-someone-actually-use">Which alternative would someone actually use?</h2>
<table>
<thead>
<tr>
<th>When the reader wants to…</th>
<th>Try first</th>
<th>What LeafDesk has to establish</th>
</tr>
</thead>
<tbody>
<tr>
<td>Read from a phone tomorrow and keep EPUB, PDF and Markdown highlights in Obsidian</td>
<td>Readest. Automatic vault writes are available on desktop and Android. iOS supports Markdown export. BookFusion is a commercial alternative for EPUB and PDF.</td>
<td>That the ordinary-file capture and restore workflow saves enough effort to outweigh mature mobile sync. <a href="https://readest.com/docs/sync">Readest sync</a> · <a href="https://www.bookfusion.com/reading/obsidian">BookFusion and Obsidian</a></td>
</tr>
<tr>
<td>Write a cited paper</td>
<td>Zotero with an Obsidian integration, or Paperpile Expert for a Google Docs workflow</td>
<td>Passage retrieval and lightweight citations may suffice for some writers. Full bibliography management would compete with a mature free incumbent. <a href="https://www.zotero.org/">Zotero</a> · <a href="https://github.com/mgmeyers/obsidian-zotero-integration">Obsidian integration</a> · <a href="https://paperpile.com/pricing/">Paperpile</a></td>
</tr>
<tr>
<td>Turn an inbox of articles and highlights into a reading habit</td>
<td>Readwise Reader</td>
<td>A saved link in LeafDesk is only a source record unless it resolves to a supported document. Readwise combines article reading, feeds, export and review. <a href="https://readwise.io/read">Reader</a> · <a href="https://docs.readwise.io/reader/docs/faqs/exporting">Reader exports</a></td>
</tr>
<tr>
<td>Manage a large e-book collection or read accessible, protected or E Ink editions</td>
<td>calibre for cataloging and conversion, Thorium for accessible EPUB and LCP, KOReader for dedicated devices</td>
<td>These jobs already have specialist tools. They offer little reason to broaden the initial experiment. <a href="https://calibre-ebook.com/about">calibre</a> · <a href="https://www.edrlab.org/software/thorium-reader/">Thorium</a> · <a href="https://koreader.rocks/">KOReader</a></td>
</tr>
</tbody>
</table>
<h2 id="what-happened-with-the-same-book">What happened with the same book</h2>
<p><strong>Readest web, signed out.</strong> We dropped <em>A Small Garden</em> into a fresh browser profile. Readest identified the title and author, found “hinge” in <em>First light</em>, and reopened the selected quotation and its written note after restarting the browser. The first attempt exposed a missing package media type in our test EPUB. We corrected the fixture and repeated the test with the same text and chapter IDs. Export Annotations produced Markdown containing the title, author, quotation, note and a link with an EPUB CFI passage locator. Accessible Markdown export is already a tested capability in Readest. <a href="https://github.com/rufuspollock/leafdesk/blob/main/research/trials/readest-notes.md">Exported note</a> External-vault recovery and iPhone sync were outside this test. <a href="https://github.com/rufuspollock/leafdesk/blob/main/research/trials/readest-note.jpg">Reopened Readest note</a></p>
<p><strong>calibre CLI.</strong> The installed calibre 5.32 imported the corrected fixture into an empty library and reported Rowan Vale and <em>A Small Garden</em>. It wrote the EPUB and a metadata.opf file under the author and title, plus the library database. Command-line capture, readable metadata and a folder of book files already work in an older free incumbent. We did not test calibre annotations here.</p>
<h2 id="price-puts-a-limit-on-the-argument">Price puts a limit on the argument</h2>
<p>Free is already the entry price for Zotero, calibre, Readest and several dedicated readers. BookFusion’s ten-book free tier leads to a listed US$18.99/year Casual plan. Readwise packages Reader with its review service at US$9.99/month billed annually. Paperpile charges eligible academic users US$5.75/month billed annually for Expert, which includes PDF annotation and library-wide PDF text search. These prices buy different things. They provide no estimate of what anyone would pay for LeafDesk. <a href="https://readest.com/pricing">Readest</a> · <a href="https://www.zotero.org/storage/">Zotero storage</a> · <a href="https://www.bookfusion.com/pricing">BookFusion</a> · <a href="https://readwise.io/upgrade?period=annual&amp;plan=full">Readwise</a> · <a href="https://paperpile.com/pricing/">Paperpile</a></p>
<h2 id="put-the-experiment-against-an-incumbent">Put the experiment against an incumbent</h2>
<p>The LeafDesk alpha has demonstrated direct paste of a DOI, a copied EPUB and multiline Markdown on Mac. A managed book gets a Markdown source record, a relative attachment link and JSON-LD annotations. A fresh local data directory can index the copied records after attachments are restored. Desktop transfers are manual. Mobile continuity, automatic merge of concurrent device edits and a full reference workflow are future work.</p>
<p><strong>Proposed next trial.</strong> Recruit five people who already use Readest or Zotero with Obsidian. Use their configured tools and their own EPUB, DOI and Markdown note. Test DOI capture separately from reading, then annotate the same accessible EPUB in both apps. Include Readest’s in-place folder workflow and Obsidian sync when configuring the baseline. <a href="https://readest.com/docs/library">Readest library</a> · <a href="https://readest.com/docs/sync">Readest sync</a> Alternate which app each person uses first. Ask them to import the source, annotate a precise passage, use it in a real note the next day, and recover the passage after relocating a copy of the library. Record success, incorrect or orphaned notes, elapsed time, manual steps and the tool they choose the following week.</p>
<p><strong>Decision rule proposed for this experiment.</strong> Continue investing in the folder workflow if at least three of five choose LeafDesk again and can restore all their test annotations. If their existing tools are equally convenient and retain their preference, pursue a smaller importer or exporter for those tools. Five readers can expose workflow failures and preferences. A broader demand claim needs evidence beyond this trial.</p>
<h2 id="evidence-and-limits">Evidence and limits</h2>
<p>Desk research checked on 10 December 2026, covering ten alternatives selected for overlap with Rufus’s jobs. Prices are vendor-listed, before any applicable tax. Historical dates identify named releases or repository creation, not necessarily a first commercial launch. An undocumented feature is unverified. The hands-on checks covered LeafDesk on Mac, Readest in the browser and the installed calibre CLI. The remaining comparisons rely on documentation. The <a href="https://github.com/rufuspollock/leafdesk/blob/main/research/readers.json">catalog</a> and <a href="https://github.com/rufuspollock/leafdesk/blob/main/research/GALLERY.md">screenshot gallery</a> preserve the evidence for each entry.</p>

<h2>Reader catalog</h2>
<details><summary>Apple Books</summary>
<p><strong>License</strong> · Proprietary</p>
<p><strong>Platforms</strong> · iPhone, iPad and Mac among Apple devices</p>
<p><strong>Price</strong> · US App Store app is free. Store books and audiobooks priced separately.</p>
<p><strong>History</strong> · Apple announced the redesigned Apple Books app in June 2018.</p>
<p><strong>Reading</strong> · EPUB and PDF library, type settings for reflowable books, bookmarks and notes.</p>
<p><strong>Library</strong> · Cover-based collections and a bookstore.</p>
<p><strong>Portability</strong> · iCloud coordinates supported devices. An ordinary-folder annotation restore workflow is unverified.</p>
<p><a href="https://is1-ssl.mzstatic.com/image/thumb/PurpleSource221/v4/b2/47/5a/b2475afd-e7dd-4abc-0a05-9beb0ab1cb79/Books-iPadPro12p9-RaveB-USEN-Wrapper3.png/1200x900bb.jpg">Screenshot</a> · <a href="https://apps.apple.com/us/app/apple-books/id364709193">Screenshot context</a> · <a href="https://apps.apple.com/us/app/apple-books/id364709193">apps.apple.com/us/app/apple-books/id364709193</a> · <a href="https://support.apple.com/guide/books/welcome/mac">support.apple.com/guide/books/welcome/mac</a> · <a href="https://www.apple.com/newsroom/2018/06/apple-books-all-new-for-iphone-and-ipad-celebrates-reading/">www.apple.com/newsroom/2018/06/apple-books-all-new-for-iphone-and-ipad-celebrates-reading</a></p></details>
<details><summary>BookFusion</summary>
<p><strong>License</strong> · Proprietary reader and hosted library service.</p>
<p><strong>Platforms</strong> · Web, Windows, iPhone, iPad and Android. Android e-ink devices and a KOReader integration extend device coverage.</p>
<p><strong>Price</strong> · Free for 10 books. Listed early-adopter rates in USD: Casual $1.99/month or $18.99/year for 5 GB, Advanced $4.99/month or $47.99/year for 20 GB, Power $9.99/month or $95.99/year for 100 GB.</p>
<p><strong>History</strong> · BookFusion announced its web reader in April 2015 with EPUB and PDF support, tagging and position sync. Its current product connects the reader to Calibre libraries, Obsidian vaults and e-ink devices.</p>
<p><strong>Reading</strong> · Resume a book on another device with position, notes and highlights intact. Select text or images in EPUBs, and capture a rectangular area from a PDF. Region highlights are a useful precedent for diagrams in papers.</p>
<p><strong>Library</strong> · Browse shelves by cover and progress, organize works with tags, or send selected books and metadata from Calibre. Paid Advanced and Power plans add smart bookshelves.</p>
<p><strong>Portability</strong> · Export highlights as Markdown, CSV, HTML or PDF. The Obsidian plugin can write individual highlights into a vault. Mobile apps allow local reading without an account. Cross-device sync uses a BookFusion account.</p>
<p><a href="https://support.bookfusion.com/hc/article_attachments/4406952902669/mceclip0.png">Screenshot</a> · <a href="https://support.bookfusion.com/hc/en-us/articles/4406953784973-Adding-Deleting-and-Exporting-Highlights">Screenshot context</a> · <a href="https://www.blog.bookfusion.com/introducing-bookfusion-web/">www.blog.bookfusion.com/introducing-bookfusion-web</a> · <a href="https://www.bookfusion.com/pricing">www.bookfusion.com/pricing</a> · <a href="https://www.bookfusion.com/terms">www.bookfusion.com/terms</a> · <a href="https://www.bookfusion.com/features">www.bookfusion.com/features</a> · <a href="https://www.bookfusion.com/download">www.bookfusion.com/download</a> · <a href="https://www.bookfusion.com/reading/highlights">www.bookfusion.com/reading/highlights</a> · <a href="https://www.bookfusion.com/reading/obsidian">www.bookfusion.com/reading/obsidian</a></p></details>
<details><summary>calibre</summary>
<p><strong>License</strong> · Open source, GPL-3.0</p>
<p><strong>Platforms</strong> · Windows, macOS, Linux, browser access through content server</p>
<p><strong>Price</strong> · Free app.</p>
<p><strong>History</strong> · Began as libprs500 in 2006 and took the calibre name in 2008.</p>
<p><strong>Reading</strong> · Desktop e-book viewer, highlighting and conversion across formats.</p>
<p><strong>Library</strong> · Rich local catalog, downloadable metadata and covers, device transfers and content server.</p>
<p><strong>Portability</strong> · Local managed library, backup and import/export, CLI tools. Metadata and layout follow calibre conventions.</p>
<p><a href="https://download.calibre-ebook.com/images/4/creating-a-highlight.png">Screenshot</a> · <a href="https://calibre-ebook.com/new-in/fourteen">Screenshot context</a> · <a href="https://calibre-ebook.com/about">calibre-ebook.com/about</a> · <a href="https://manual.calibre-ebook.com/viewer.html">manual.calibre-ebook.com/viewer.html</a> · <a href="https://manual.calibre-ebook.com/generated/en/cli-index.html">manual.calibre-ebook.com/generated/en/cli-index.html</a> · <a href="https://api.github.com/repos/kovidgoyal/calibre">api.github.com/repos/kovidgoyal/calibre</a></p></details>
<details><summary>Foliate</summary>
<p><strong>License</strong> · Open source, GPL-3.0</p>
<p><strong>Platforms</strong> · Linux</p>
<p><strong>Price</strong> · Free desktop app.</p>
<p><strong>History</strong> · Repository created May 2019.</p>
<p><strong>Reading</strong> · EPUB and PDF, pagination or scrolling, typography, notes and find in book.</p>
<p><strong>Library</strong> · Book browsing and reading progress. Research citation workflow unverified.</p>
<p><strong>Portability</strong> · Reading progress and annotations are plain JSON.</p>
<p><a href="https://johnfactotum.github.io/foliate/screenshot.webp">Screenshot</a> · <a href="https://johnfactotum.github.io/foliate/">Screenshot context</a> · <a href="https://johnfactotum.github.io/foliate/">johnfactotum.github.io/foliate</a> · <a href="https://api.github.com/repos/johnfactotum/foliate">api.github.com/repos/johnfactotum/foliate</a></p></details>
<details><summary>KOReader</summary>
<p><strong>License</strong> · Open source, AGPL-3.0</p>
<p><strong>Platforms</strong> · Kobo, Kindle, PocketBook, Android and Linux among others</p>
<p><strong>Price</strong> · Free app.</p>
<p><strong>History</strong> · Current project repository created March 2013.</p>
<p><strong>Reading</strong> · EPUB and PDF on dedicated e-readers, including fine layout controls.</p>
<p><strong>Library</strong> · File browsing and device-oriented reading.</p>
<p><strong>Portability</strong> · Document settings and annotations can accompany books in sidecar directories. Built-in highlight exporter.</p>
<p><a href="https://koreader.rocks/user_guide/pictures/main_ui.png">Screenshot</a> · <a href="https://koreader.rocks/user_guide/">Screenshot context</a> · <a href="https://koreader.rocks/">koreader.rocks</a> · <a href="https://koreader.rocks/user_guide/">koreader.rocks/user_guide</a> · <a href="https://api.github.com/repos/koreader/koreader">api.github.com/repos/koreader/koreader</a></p></details>
<details><summary>Paperpile</summary>
<p><strong>License</strong> · Proprietary</p>
<p><strong>Platforms</strong> · Web, browser extension, iOS and Android</p>
<p><strong>Price</strong> · USD billed annually. Regular $8.30/month, Expert $11.50/month. Eligible academics pay $4.15 and $5.75 respectively. 30-day trial.</p>
<p><strong>History</strong> · Regular and Expert replaced earlier Academic and Business plans in March 2026.</p>
<p><strong>Reading</strong> · Read PDFs on Regular. Expert adds PDF annotations and across-PDF full-text search. Native EPUB reading unverified.</p>
<p><strong>Library</strong> · Bibliographies and integration with Word and Google Docs.</p>
<p><strong>Portability</strong> · Citation export includes BibTeX. Ordinary-folder annotation recovery is unverified.</p>
<p><a href="https://cdn.paperpile.com/help/img/add-notes-annotations-sidebar-1424x730.png">Screenshot</a> · <a href="https://paperpile.com/h/add-notes-annotate-pdfs/">Screenshot context</a> · <a href="https://paperpile.com/pricing/">paperpile.com/pricing</a> · <a href="https://paperpile.com/h/choose-plan/">paperpile.com/h/choose-plan</a> · <a href="https://paperpile.com/">paperpile.com</a></p></details>
<details><summary>Readest</summary>
<p><strong>License</strong> · Open source, AGPL-3.0</p>
<p><strong>Platforms</strong> · macOS, Windows, Linux, Android, iOS, web</p>
<p><strong>Price</strong> · Free, 500 MB and three devices. Monthly display in USD: Plus $4.99, Pro $9.99. Optional one-time customizations and storage.</p>
<p><strong>History</strong> · Repository created October 2024. The project describes itself as a rewrite of Foliate using Tauri.</p>
<p><strong>Reading</strong> · EPUB, Markdown and PDF, annotations, configurable typography, split reading.</p>
<p><strong>Library</strong> · Shelf-wide full-text search, directory import, web clipping and OPDS.</p>
<p><strong>Portability</strong> · Per-book Markdown export, structured backup, Obsidian integration on desktop and Android, and personal storage options including WebDAV and S3-compatible services. Check feature-tier conditions for personal sync.</p>
<p><a href="https://raw.githubusercontent.com/readest/readest/main/data/screenshots/annotations.png">Screenshot</a> · <a href="https://github.com/readest/readest#screenshots">Screenshot context</a> · <a href="https://github.com/readest/readest">github.com/readest/readest</a> · <a href="https://api.github.com/repos/readest/readest">api.github.com/repos/readest/readest</a> · <a href="https://readest.com/pricing">readest.com/pricing</a> · <a href="https://readest.com/docs/library">readest.com/docs/library</a> · <a href="https://readest.com/docs/sync">readest.com/docs/sync</a></p></details>
<details><summary>Readwise Reader</summary>
<p><strong>License</strong> · Proprietary apps and hosted subscription service.</p>
<p><strong>Platforms</strong> · Web, macOS, Windows, iOS and Android. Browser extensions capture material into the library.</p>
<p><strong>Price</strong> · Full Readwise includes Reader and Highlights. USD $12.99 per month or $9.99 per month billed annually. The cheaper Highlights-only plan excludes Reader.</p>
<p><strong>History</strong> · Reader entered public beta on December 14, 2022 as a reading app integrated with Readwise Highlights. The current standard subscription rates for new accounts took effect on February 18, 2024.</p>
<p><strong>Reading</strong> · Read and highlight EPUBs, PDFs, web articles and newsletters. RSS and videos with transcripts share the reading queue. Highlights feed Readwise Daily Review.</p>
<p><strong>Library</strong> · Separate a curated library from incoming feed items. Tags, filtered views and reading status help readers choose what to read next. Its inbox and keyboard commands are useful models for LeafDesk capture.</p>
<p><strong>Portability</strong> · Export the document catalog to CSV and feed subscriptions to OPML. Download uploaded files and saved article content in a ZIP. Highlights can be sent to Obsidian or downloaded as Markdown. Sync runs through a Readwise account.</p>
<p><a href="https://d34adp677peecb.cloudfront.net/static/images/reader/Hero-Screen@1x.72ad6bf1deaa.webp">Screenshot</a> · <a href="https://readwise.io/read">Screenshot context</a> · <a href="https://readwise.io/changelog/reader-launch">readwise.io/changelog/reader-launch</a> · <a href="https://blog.readwise.io/update-jan2024/">blog.readwise.io/update-jan2024</a> · <a href="https://docs.readwise.io/reader/docs/faqs">docs.readwise.io/reader/docs/faqs</a> · <a href="https://readwise.io/upgrade?period=annual&amp;plan=full">readwise.io/upgrade</a> · <a href="https://readwise.io/terms-of-service">readwise.io/terms-of-service</a> · <a href="https://docs.readwise.io/reader/docs/organizing-content">docs.readwise.io/reader/docs/organizing-content</a> · <a href="https://docs.readwise.io/reader/docs/faqs/exporting">docs.readwise.io/reader/docs/faqs/exporting</a> · <a href="https://readwise.io/read">readwise.io/read</a></p></details>
<details><summary>Thorium Reader</summary>
<p><strong>License</strong> · Open source, BSD-3-Clause</p>
<p><strong>Platforms</strong> · Windows, macOS, Linux</p>
<p><strong>Price</strong> · Free desktop app.</p>
<p><strong>History</strong> · EDRLab repository created March 2017.</p>
<p><strong>Reading</strong> · Accessible EPUB 3, fixed layouts, PDF, DAISY and support for LCP-protected publications.</p>
<p><strong>Library</strong> · Local publication library and OPDS catalogs.</p>
<p><strong>Portability</strong> · Local reading and support for standards-based publication formats. Passage recovery after moving external files is unverified.</p>
<p><a href="https://www.edrlab.org/wp-content/uploads/2020/01/Macbook-Thorium-1024x717.png">Screenshot</a> · <a href="https://www.edrlab.org/software/thorium-reader/">Screenshot context</a> · <a href="https://www.edrlab.org/software/thorium-reader/">www.edrlab.org/software/thorium-reader</a> · <a href="https://github.com/edrlab/thorium-reader">github.com/edrlab/thorium-reader</a> · <a href="https://api.github.com/repos/edrlab/thorium-reader">api.github.com/repos/edrlab/thorium-reader</a></p></details>
<details><summary>Zotero</summary>
<p><strong>License</strong> · Free and open source, AGPL-3.0.</p>
<p><strong>Platforms</strong> · macOS, Windows, Linux, iOS, Android and a web library.</p>
<p><strong>Price</strong> · Free app and metadata sync. Hosted attachment storage in USD per year: 300 MB free, 2 GB $20, 6 GB $60, unlimited $120.</p>
<p><strong>History</strong> · Zotero 7 added EPUB and web snapshot annotation in 2024. Version 8 added a unified citation dialog in January 2026. Version 9 added Read Aloud in April. Version 10 added reflowable PDF reading and expanded search in August. The December 4, 2026 maintenance release is 10.0.10.</p>
<p><strong>Reading</strong> · Highlight and annotate PDFs, EPUBs and saved web pages. Switch a PDF between its original layout and reflowable text while keeping the same annotations and position.</p>
<p><strong>Library</strong> · Collect references and attachments, organize them in collections, search annotations and cite sources from a word processor. This is the closest reference-management comparison for LeafDesk.</p>
<p><strong>Portability</strong> · Zotero stores PDF annotations in its local database and can export a PDF with embedded annotations. Users can sync personal attachments through Zotero Storage or a WebDAV server. LeafDesk saves its annotation records beside the source files.</p>
<p><a href="https://www.zotero.org/static/images/blog/7.0/epub.png">Screenshot</a> · <a href="https://www.zotero.org/blog/zotero-7/">Screenshot context</a> · <a href="https://www.zotero.org/blog/zotero-7/">www.zotero.org/blog/zotero-7</a> · <a href="https://www.zotero.org/blog/zotero-8/">www.zotero.org/blog/zotero-8</a> · <a href="https://www.zotero.org/blog/zotero-9/">www.zotero.org/blog/zotero-9</a> · <a href="https://www.zotero.org/support/changelog">www.zotero.org/support/changelog</a> · <a href="https://www.zotero.org/support/licensing">www.zotero.org/support/licensing</a> · <a href="https://www.zotero.org/download/">www.zotero.org/download</a> · <a href="https://www.zotero.org/storage/">www.zotero.org/storage</a> · <a href="https://www.zotero.org/support/kb/annotations_in_database">www.zotero.org/support/kb/annotations_in_database</a> · <a href="https://www.zotero.org/support/sync">www.zotero.org/support/sync</a></p></details>
</article>
