# Reference managers and paper-library tools (landscape, checked 2026-12-12)

Prices below were checked on 2026-12-12 unless a row says otherwise. Many vendor pages could not be fetched directly; aggregator figures are marked unverified. I did not reach Reddit or Hacker News threads directly (search returned mainly Zotero forum threads), so no Reddit quotes are given.

## Zotero: what it is, versions, storage, sync

### Takeaway
Zotero is a free, open-source (AGPL per Wikipedia) desktop library by the nonprofit Digital Scholar, very actively developed (10.0.10 on 2026-12-04), with a built-in PDF/EPUB/snapshot reader. Its weak points are the 300 MB free file quota, a SQLite-centred data model (annotations live in the database) and RAM use.

### Cited Findings
- Zotero describes itself as a free tool to collect, organize, annotate, cite and share research, a project of the nonprofit Digital Scholar; desktop for Mac, Windows, Linux, plus iOS and Android apps, and Word, LibreOffice and Google Docs integration; no user count stated on the homepage — [zotero.org](https://www.zotero.org/)
- Official screenshot: `https://www.zotero.org/static/images/home/screenshot-7.0.png` (caption "Screenshot of the Zotero desktop application", on the homepage; image is labelled 7.0, so it is dated) — [zotero.org](https://www.zotero.org/)
- Licence: AGPL per Wikipedia's comparison table; the homepage says only "open source" and the GitHub page links a COPYING file without naming it; repo has about 16.2k stars — [Wikipedia comparison](https://en.wikipedia.org/wiki/Comparison_of_reference_management_software); [GitHub](https://github.com/zotero/zotero)
- Latest release: 10.0.10 on 2026-12-04; 10.0 shipped 2026-08-17 with redesigned advanced search, multi-collection selection, batch field editing, undo/redo, smarter Read Aloud and a Reading Mode that shows PDFs as reflowable text; releases come roughly every 1 to 4 weeks — [Zotero changelog](https://www.zotero.org/support/changelog)
- Zotero 9.0 (2026-04-10): Read Aloud for PDFs/EPUBs/snapshots, "Recently Read" collection, annotations inserted into word processors, group activity, per-group file renaming, lower startup memory, browser-based login — [9.0 changelog](https://www.zotero.org/support/9.0_changelog)
- Zotero 8.0 (2026-01-22): unified citation dialog, notes in tabs, attachment filenames kept in sync with parent metadata, Linux ARM64, annotations listed as separate entries under documents; target cadence 6 to 10 weeks per feature release — [8.0 summary via search](https://www.zotero.org/support/8.0_changelog); [blog](https://www.zotero.org/blog/zotero-8/)
- Zotero 7.0 (2024-08-09): new reader opening and annotating EPUBs and webpage snapshots, new plugin system (plugins load without restart; all older plugins had to be updated), redesign with dark mode, faster performance — [7.0 changelog](https://www.zotero.org/support/7.0_changelog)
- Storage pricing (USD, checked 2026-12-12): 300 MB free; 2 GB $20/yr; 6 GB $60/yr; unlimited $120/yr; groups can use the group owner's storage — [Zotero storage](https://www.zotero.org/storage)
- Sync: data sync (items, notes, links, tags) is free and unlimited but excludes attachment files; WebDAV works for personal libraries only, not groups; Zotero does not support third-party WebDAV servers; putting the data directory in a cloud-synced folder is "extremely likely to corrupt" the database — [Zotero sync docs](https://www.zotero.org/support/sync)
- Annotations are stored in Zotero's SQLite database, not the PDF, for conflict-free sync and tagging; they can be exported as an embedded-annotation PDF, to BibTeX/RIS with annotations, copied to notes, read from SQLite or the web API — [Zotero KB](https://www.zotero.org/support/kb/annotations_in_database)
- EPUB annotations are also stored in the database; a Zotero developer said they use a standard internal format but no other EPUB reader can import it; Calibre uses its own JSON-in-meta-tag format — [forum thread](https://forums.zotero.org/discussion/comment/451678); [search summary of thread cluster](https://forums.zotero.org/discussion/comment/474501)
- Zotero reads and annotates EPUB on iOS and Android too (EPUB/snapshot annotation arrived on iOS; Android beta thread exists) — [Zotero blog](https://www.zotero.org/blog/?p=2663); [Android beta thread](https://forums.zotero.org/discussion/132371/)
- Memory: users report Zotero 7 using about 2 GB with 20 PDFs open against about 400 MB for Zotero 6; staff say Windows 7 keeps more PDF tabs in memory (5 vs 3) deliberately and blame malfunctioning plugins otherwise; staff said Zotero 9 uses 20% less memory at startup — [forum thread](https://forums.zotero.org/discussion/comment/470070); [feature request](https://forums.zotero.org/discussion/comment/511567)
- Files kept in your own folders: ZotFile (old) is replaced for Zotero 7+ by ZotMoov and Attanger, which move or copy attachments to a chosen folder as linked files and can convert between linked and stored; Zotero's Linked Attachment Base Directory only tells Zotero where to look; linked files do not work with group libraries — [forum on Attanger](https://forums.zotero.org/discussion/comment/482028/); [ZotMoov GitHub](https://github.com/wileyyugioh/zotmoov); [forum on base directory](https://forums.zotero.org/discussion/comment/473307)
- Known ZotMoov rough edge: one Ubuntu user found a linked file copied back into storage when opened; no confirmed fix in the thread — [forum](https://forums.zotero.org/discussion/comment/512934/)
- Better BibTeX: stable citation keys plus automatic export of collections or libraries to .bib on change, and a pull export from an embedded web server; works with Zotero 7 — [BBT docs](https://retorque.re/zotero-better-bibtex/citing/); [forum](https://forums.zotero.org/discussion/comment/470123/)
- Obsidian integrations exist as community plugins (for example ZotLit v2, and a beta "Obsidian Notepad for Zotero") — [ZotLit](https://forum.obsidian.md/t/zotlit-v2-zotero-integration-for-obsidian/116454); [Zotero forum](https://forums.zotero.org/discussion/132320/plugin-beta-obsidian-notepad-for-zotero-open-your-obsidian-lit-note-in-the-item-pane)
- Users: a 2018 paper cites about 620,000 Zotero users in 2011 and notes Zotero has no registration requirement so counts are unreliable — [PLOS ONE via PMC](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC6040870/)

### Inferences
- Zotero's default stored-file layout (opaque hashed folders under storage/) plus annotations in SQLite is the main lock-in; linked files via ZotMoov/Attanger give plain folders, but then no Zotero file sync and no group support.
- Zotero's cadence (10.0.1 to 10.0.10 in about 3.5 months) means a replacement that imports Zotero data must track format changes.

### Gaps
- Exact current Zotero user count: no credible post-2018 figure found.
- Zotero's SPDX licence string was not read from the repository itself; AGPL comes from Wikipedia.
- Zotero 7 to 10 desktop memory figures are from forum anecdotes of various builds, not benchmarks.

## What people complain about in Zotero

### Takeaway
Complaints cluster on storage pricing tiers, file handling and syncing confusion, memory and slowness, and annotations being locked to Zotero; real threads are on the Zotero forum. I found no Reddit threads through search.

### Cited Findings
- Storage tiers: a user said they used about 7 GB but had to buy the $120 unlimited plan; replies argued yearly-only billing avoids lapsed payments and data loss — [Zotero Storage Pricing Policies](https://forums.zotero.org/discussion/124075)
- "Why I'm not renewing" (March 2024 post): the poster cited saving PDFs/webpages becoming more cumbersome, failed saves needing retries, slow folders and search, laggy context menus, database upgrade errors, and no plan between 6 GB and unlimited; Zotero staff (dstillman) replied that performance issues might stem from plugins or the data directory location and offered to investigate — [thread](https://forums.zotero.org/discussion/112637/why-im-not-renewing)
- File handling: a long-time ZotFile user who moved to Zotero Storage found files sitting in an unsynced local storage folder with generic names; staff said the cause was a reached file-storage quota — [thread](https://forums.zotero.org/discussion/132302/)
- Linux: a user reported the PDF reader freezing when scrolling fast; staff replied the user was on an outdated 7.x release — [thread](https://forums.zotero.org/discussion/comment/512374/)
- Annotations only visible inside Zotero is a recurring theme (threads such as "Zotero 6: PDFs annotations are only visible within Zotero"); staff decline to store annotations in both database and PDF because of duplicate and conflict risk — [thread](https://forums.zotero.org/discussion/comment/401950/); [export thread](https://forums.zotero.org/discussion/101549/duplicated-annotation-when-reopening-exported-pdf)
- Hacker News (July 2026 post): author moved from Zotero, JabRef and Tellico to a single plain-text BibTeX file; a commenter pushed back that Zotero is more than a BibTeX front-end and preferred its UI — [mirror](https://zeli.app/story/48809916.md)

### Inferences
- The recurring pattern is not one defect but that files, metadata and annotations each have a different home (storage dir, SQLite, cloud), which is what a files-first replacement can simplify.

### Gaps
- Reddit r/Zotero, r/PhD, r/academia and r/ObsidianMD threads: not retrieved; search surfaced only forum and blog results.

## What people love and any replacement must match

### Takeaway
Evidence for "love" is thinner than evidence for complaints in my sources; the defensible must-haves are the browser connector, metadata lookup by identifier, word-processor citation plugins and being free and open.

### Cited Findings
- Zotero staff describe saving by identifier (DOI and similar) as the fast path and Manual Entry as one extra click — [thread](https://forums.zotero.org/discussion/112637/why-im-not-renewing)
- Word, LibreOffice and Google Docs integration is a headline feature — [zotero.org](https://www.zotero.org/)
- Obsidian-plugin authors say the Zotero connector and UI are hard to replace with plain text, and several plugins (BibLib, Stacks, ScholarWeft) either read Zotero exports or offer a connector mode — [forum/plugin summary](https://community.obsidian.md/plugins/biblib); [HN counterpoint](https://zeli.app/story/48809916.md)
- Safari connector improved in Zotero 10.0; connector save popup got tag autocomplete and notes in 8.0 — [changelog](https://www.zotero.org/support/changelog); [blog](https://www.zotero.org/blog/zotero-8/)

### Inferences
- Table stakes for Leafdesk: one-click web capture, DOI/ISBN/arXiv lookup, CSL citation export plus BibTeX with stable keys, and Zotero import.

### Gaps
- No quoted survey of what users value most; I did not find direct Reddit praise threads.

## Other tools: facts, data location, licence, pricing

### Takeaway
Only JabRef (a .bib text file), Papis (YAML plus files in folders) and Bookends/Citavi-style local libraries come near "files you control"; Paperpile, Mendeley, Sciwheel, RefWorks and ReadCube lean on cloud.

### Cited Findings
- Mendeley (Elsevier): proprietary, Windows/macOS/Linux, mobile apps phased out 2021; latest listed release 2.135.0 (2025-06-05); free storage 2 GB; Elsevier retired social features (newsfeed, public groups, group search) in May 2025; planned retirement of Mendeley Desktop was reversed in July 2025 per Wikipedia; Premium plans (Plus, Pro, Max) no longer purchasable, FAQ updated 2026-11-06, AI features sold via a separate LeapSpace plan from 2026-11-02 — [Mendeley page](https://www.mendeley.com/reference-management/reference-manager); [Wikipedia comparison](https://en.wikipedia.org/wiki/Comparison_of_reference_management_software); [Elsevier notice](https://www.elsevier.support/mendeley/answer/mendeley-is-refocusing-on-whats-important-to-our-users-what-does-it-mean-for-you); [Elsevier premium FAQ](https://www.elsevier.support/mendeley/news/what-is-happening-to-mendeley-premium-and-how-do-the-changes-affect-me); [Wikipedia](https://en.wikipedia.org/wiki/Mendeley)
- Mendeley historical paid tiers (unverified third-party): Plus $55/yr (5 GB), Pro $110/yr (10 GB), Max $165/yr — [search summary of library guides](https://guides.lib.byu.edu/systematicreviews/mendeley)
- EndNote (Clarivate): proprietary; current product labelled EndNote 21 (Wikipedia lists a 2026 release dated 2026-01-30); one-time list prices $275 full licence, $125 upgrade; student price conflicts between sources ($275 on one page, $150 on a guide) so unverified — [Clarivate buy page](https://endnote.com/buy-a); [Wikipedia](https://en.wikipedia.org/wiki/EndNote); [CASRAI](https://www.casrai.org/guides/endnote-pricing)
- Paperpile: proprietary, web/Chrome based; page shows Regular $4.15/mo and Expert $5.75/mo (shown beside $8.30 and $11.50, unclear which is list); 50% academic discount; annual billing only; 30-day trial; unlimited PDF storage, supplementary files Expert only; USD not stated explicitly — [Paperpile pricing](https://paperpile.com/pricing/)
- JabRef: open source (MIT per Wikipedia), BibTeX/biblatex text-file library good for version control, can auto-rename and move linked files; latest stable 5.15 (2024-07-11) with 6.0-beta.2 on 24 Nov (year not shown on page; likely 2026, unverified) — [JabRef docs](https://docs.jabref.org/); [GitHub releases](https://github.com/JabRef/jabref/releases); [Wikipedia comparison](https://en.wikipedia.org/wiki/Comparison_of_reference_management_software)
- Bookends: Mac-only (plus iOS) proprietary; $74.99 new per TidBITS 15.x listing (older), $49.99 upgrade; Wikipedia lists 14.2 as 2023-05-06 (stale), TidBITS shows 15.x, so current version unverified; EPUB support not found — [TidBITS](https://tidbits.com/watchlist/bookends-15-0-1/); [Sonny Software order page](https://sonnysoftware.com/orders/order.html)
- Papers / ReadCube Papers: proprietary; Papers consolidated into ReadCube on 2026-07-31 per Wikipedia; aggregators show starting price $7/mo rising to $10/mo on 2026-09-04 (third-party, unverified); vendor page is about.readcube.com/pricing — [Wikipedia Papers](https://en.wikipedia.org/wiki/Papers_(software)); [frontdeskreview](https://frontdeskreview.com/software/citation-manager/readcube-papers/); [vendor](https://about.readcube.com/pricing/)
- Citavi (Lumivero): Windows-only proprietary; version 7.3.1.30 (2026-06-03); price not published consistently (aggregators range from about $519/yr to $7/mo, unverified); 2026 promo gave students 20% and others 10% (ended 2026-09-15) — [Wikipedia comparison](https://en.wikipedia.org/wiki/Comparison_of_reference_management_software); [Lumivero](https://lumivero.com/products/citavi/)
- Sciwheel (F1000/Taylor and Francis): aggregators list $9.95/mo Premium (dated 2021) and $6.99/mo Personal, no annual figure; unverified — [G2](https://www.g2.com/products/sciwheel/pricing); [frontdeskreview](https://frontdeskreview.com/software/citation-manager/sciwheel/)
- RefWorks (ProQuest/Clarivate): proprietary web app; individual subscriptions reportedly no longer sold, institutional pricing on request; latest 4.6 (2024-07-09) per Wikipedia — [UGA guide via search](https://www.libs.uga.edu/node/4104); [Wikipedia comparison](https://en.wikipedia.org/wiki/Comparison_of_reference_management_software)
- Paperlib: open source (GPL-3.0), macOS/Linux/Windows, about 2.3k stars; storage location and latest release not shown on the page I read — [GitHub](https://github.com/Future-Scholars/paperlib)
- Papis: open source (GPL-3.0), command-line, about 1.8k stars, each entry's metadata in a human-readable YAML file; latest release and folder layout not confirmed from the page — [GitHub](https://github.com/papis/papis)
- Newer entrants (all early or companion tools, launch dates mostly unverified): liber (local-first, open source, CLI plus web), Nodus (local knowledge graph, read-only Zotero integration), Graphite, Filiation and Ibis (read Zotero library; Ibis AGPL), Lattice (macOS, proprietary freemium), Obsidian plugins BibLib, Stacks, Refwright, ScholarWeft (references as Markdown notes with CSL-JSON frontmatter), note.md (macOS Markdown workspace) — [LinuxLinks liber](https://www.linuxlinks.com/liber-local-first-reference-manager-academic-research/); [Graphite](https://forums.zotero.org/discussion/134878/); [Ibis](https://forums.zotero.org/discussion/134377/ibis-a-free-open-source-cite-from-anywhere-picker-that-reads-zotero-through-the-local-api); [Lattice](https://alternativeto.net/software/lattice-reference-manager/about/); [BibLib](https://community.obsidian.md/plugins/biblib); [Obsidian plugin search](https://community.obsidian.md/plugins/stacks)

### Pricing table (USD, checked 2026-12-12 unless stated)

| Tool | Price | Storage / notes | Source |
|---|---|---|---|
| Zotero | Free app; 2 GB $20/yr, 6 GB $60/yr, unlimited $120/yr | 300 MB free; WebDAV free for personal libraries | [zotero.org/storage](https://www.zotero.org/storage) |
| Mendeley | Free; paid Premium no longer sold (2026-11-06 FAQ) | 2 GB free | [Mendeley](https://www.mendeley.com/reference-management/reference-manager) |
| EndNote 21 | $275 one-time; $125 upgrade | local library; cloud quota not checked | [Clarivate](https://endnote.com/buy-a) |
| Paperpile | $4.15 or $8.30/mo Regular; $5.75 or $11.50/mo Expert (annual billing; unclear which is list) | Unlimited PDFs | [Paperpile](https://paperpile.com/pricing/) |
| JabRef | Free | Local .bib file | [JabRef docs](https://docs.jabref.org/) |
| Bookends | $74.99 new (older listing, unverified) | Local, Mac | [TidBITS](https://tidbits.com/watchlist/bookends-15-0-1/) |
| Papers / ReadCube | About $7 to $10/mo (unverified aggregator) | Cloud | [frontdeskreview](https://frontdeskreview.com/software/citation-manager/readcube-papers/) |
| Citavi | Unverified (aggregator range) | Windows local project | [Lumivero](https://lumivero.com/products/citavi/) |
| Sciwheel | $6.99 to $9.95/mo (unverified) | Cloud | [G2](https://www.g2.com/products/sciwheel/pricing) |
| RefWorks | Institutional only | Cloud | [UGA](https://www.libs.uga.edu/node/4104) |
| Paperlib, Papis | Free (GPL-3.0) | Paperlib unstated; Papis YAML on disk | [Paperlib](https://github.com/Future-Scholars/paperlib); [Papis](https://github.com/papis/papis) |

### Inferences
- Files-first (user-controlled folders): Papis, JabRef (linked files plus plain .bib), Obsidian-based plugins, Zotero only when using linked files. Database or cloud locked: Mendeley, Paperpile, ReadCube Papers, Sciwheel, RefWorks; Zotero stored files and annotations sit in its own storage directory and SQLite.
- No official screenshots were retrieved for non-Zotero tools; all non-Zotero screenshot URLs are unverified.

### Gaps
- Mendeley and EndNote file locations, Citavi/Sciwheel/Paperpile official data-export details, and active-development evidence for Paperlib and Papis (release dates) not verified.
- EPUB support in non-Zotero managers: I found no evidence either way for Mendeley, EndNote, Paperpile, JabRef, Bookends, Papers, Citavi; Wikipedia's comparison page says nothing on EPUB. Treat as unverified. Zotero is the only manager confirmed to read and annotate EPUB.

## History: dead and faded tools

### Takeaway
Cloud or single-vendor tools disappear when funders or owners change; open-source tools survive abandonment but go stale.

### Cited Findings
- Papers 1 (2007, Alexander Griekspoor and Tom Groothuis); Papers 2 (2011 Mac, 2012 Windows); Papers 3 for Mac (2013) drew complaints about bugs and data loss; ReadCube bought Papers from Springer Nature on 2016-03-16; Papers 3 Mac stopped sale and development 2018-11-01; Papers folded into ReadCube 2026-07-31 — [Wikipedia](https://en.wikipedia.org/wiki/Papers_(software))
- Connotea (Nature) closed 2013-03-12 — [Wikipedia](https://en.wikipedia.org/wiki/Connotea); [Nature blog](https://blogs.nature.com/blog/connotea-to-discontinue-service/)
- CiteULike announced February 2019 it would cease operations 2019-03-30 — [Wikipedia](https://en.wikipedia.org/wiki/CiteULike)
- Docear: development and support stopped August 2017 per AlternativeTo, online services down — [AlternativeTo](https://alternativeto.net/software/docear/); [Docear blog](https://isg.beel.org/blog/2017/02/05/docears-online-services-are-down-recommendation-user-registration-backup/)
- Sente (Third Street Software): discontinued, site and app no longer available; reason and date not found — [AlternativeTo](https://alternativeto.net/software/sente)
- Qiqqa: not dead; made free and open source in 2019, cloud Web Library discontinued 2021 — [Wikipedia](https://en.wikipedia.org/wiki/Qiqqa)
- Mendeley Desktop: retirement planned in 2024, reversed July 2025 per Wikipedia — [Wikipedia](https://en.wikipedia.org/wiki/Mendeley)

### Inferences
- Causes visible in sources: owner consolidation (Papers, Mendeley), cloud service shutdown (Connotea, CiteULike, Docear services, Qiqqa web), and small-developer exits (Sente, reason unknown).

### Gaps
- colwiz: no shutdown date found. Sente reason and date: not found. Papers 1 to 3 end dates other than Mac Papers 3 (2018) not sourced.
