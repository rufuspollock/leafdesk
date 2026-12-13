# What is out there: libraries and readers around Leafdesk, December 2026

**The short answer.** Two camps have grown towards each other. Reference managers, led by Zotero, now read and annotate PDF and EPUB; Zotero ships a release every one to four weeks ([Zotero changelog](https://www.zotero.org/support/changelog)). Readers, led by Readest, have grown libraries: Readest reads folders in place, reads Markdown books, writes a note per book into an Obsidian vault, runs on the phone and syncs to storage you own ([Readest library docs](https://readest.com/docs/library#import), [Readest sync docs](https://readest.com/docs/sync#obsidian)). calibre remains the heavyweight catalogue and Apple Books the simple, sealed default. Around them sit annotation tools, read-later services, files-first note tools and AI research tools, most of which keep highlights in a store of their own and hand out copies. Leafdesk overlaps heavily with Readest, and that is fine: the aim is not to be different (see Rufus's reply below). Rufus's Apple Books complaints about the copy notice and highlight export are widely shared; in a hands-on check Readest allowed a highlight inside a highlight and exported both as Markdown.

This report was written on 12 December 2026 from six sets of research notes in [docs/research/notes](notes/), a same-day check of Readest's documentation, and the ten-product study of 10 December ([Does Leafdesk fill a gap?](../../research/2026-12-10-market.md)). It answers the questions Rufus set out in his [spoken notes of 12 December](../notes/2026-12-12-rufus-landscape-and-primitives.md). Where a claim could not be confirmed on a primary page it is marked unverified.

**Rufus's reply to the first version (12 December).** "I'm not trying to create something different from Readest. I don't mind being exactly the same as Readest right now. I'm not trying to create some narrower ground. I'm more just [asking] what's out there." He has used Readest and finds it "not very beautiful, elegant, but that's okay" ([his notes](../notes/2026-12-12-rufus-landscape-and-primitives.md)). So read this report as a survey. The sections on what differs, on neighbours and on positioning were written before that reply with differentiation in mind; they are kept as description of where tools overlap, not as a strategy to find separate ground.

## Two camps meet on the reading page, and nearly all keep your notes in their own store

Rufus described the space by features: library and reference managers that grew a reader, readers for EPUB and PDF, and annotation tools, with his own interest at the Zotero end and the Readest and calibre end ([Rufus, 12 December](../notes/2026-12-12-rufus-landscape-and-primitives.md)). A second dimension matters as much: where the data lives. It can be plain files in folders the user controls, a database or folder managed by the app, or a vendor's cloud.

| | Library or reference manager first | Reader first | Annotation or notes first |
| --- | --- | --- | --- |
| **Plain files you control** | JabRef, Papis, Leafdesk prototype | KOReader, Foliate | Highlights (inside the PDF), Obsidian with PDF++ |
| **Managed database or folder** | Zotero, calibre, EndNote | Readest (books can stay in place; notes in its own store), Koodo Reader, Thorium, Apple Books (with iCloud) | Skim (macOS extended attributes), Sioyek |
| **Vendor cloud** | Paperpile, Mendeley, ReadCube Papers | BookFusion, Kindle, Google Play Books | Readwise Reader, NotebookLM, Matter, Instapaper |

Two separate questions hide in the rows: where the book files sit, and where the highlights sit. On files, the picture is mixed. calibre copies each book into its own author and title folders and tells users not to add files by hand ([calibre FAQ](https://manual.calibre-ebook.com/faq.html)). Zotero's default is its own storage folder, with linked files as an option. Readest copies by default but offers "Read books in place", which "registers a folder as an external library and reads each book from its original location instead of copying it into Readest", and can auto-import new books from watched folders ([Readest library docs](https://readest.com/docs/library#import)). So reading in place is not new.

On highlights, the pattern is firmer. **Every tool that is strong on features keeps annotations in a store it controls, and hands out copies.** Zotero keeps them in its SQLite database, not in the PDF ([Zotero KB](https://www.zotero.org/support/kb/annotations_in_database)). Apple Books keeps them in SQLite files inside an app container ([notate](https://github.com/ebinjosey/notate)). Readest keeps highlights and notes in the library entry, which syncs through a Readest account; its docs do not say what form that takes on disk ([Readest sync docs](https://readest.com/docs/sync#how-it-works)), and a community plugin reads it as local JSON ([plugin README](https://raw.githubusercontent.com/polybjorn/obsidian-readest-highlights/master/README.md)). The tools that do use plain files as the record are limited elsewhere: Papis is command-line only ([Papis](https://github.com/papis/papis)), JabRef's library is a `.bib` text file with linked documents ([JabRef docs](https://docs.jabref.org/)), KOReader is built for e-ink devices ([KOReader](https://github.com/koreader/koreader)), and Foliate runs only on Linux ([Foliate](https://johnfactotum.github.io/foliate/)).

Each camp has moved towards the other: Zotero added EPUB annotation (2024), Read Aloud and reflowable PDF reading ([7.0 changelog](https://www.zotero.org/support/7.0_changelog), [changelog](https://www.zotero.org/support/changelog)), while Readest added a library and Readwise Reader added EPUB and PDF ([Readwise](https://readwise.io/pricing/reader)). The earlier study placed the Leafdesk prototype beside calibre as "local, collection-centred" ([10 December study](../../research/2026-12-10-market.md)); this report keeps that and adds the files row. A nineteen-tool comparison with prices and sync is in the [appendix](#appendix-nineteen-tools-side-by-side).

## Zotero keeps improving, yet your files, metadata and notes still have three homes

![The Hound of the Baskervilles open in Zotero 7's EPUB reader.](../../research/screenshots/zotero.webp)

*Zotero 7's EPUB reader, from the [Zotero blog](https://www.zotero.org/blog/zotero-7/).*

Zotero is the incumbent Leafdesk has to beat first, and it is in good health. It is free, open source and run by the nonprofit Digital Scholar ([zotero.org](https://www.zotero.org/)). **Version 10.0 shipped on 17 August 2026 and reached 10.0.10 by 4 December**, with redesigned search, batch editing, undo and redo, and reflowable PDF reading ([changelog](https://www.zotero.org/support/changelog)). Version 8 keeps attachment filenames in step with metadata; version 9 cut startup memory ([8.0 blog](https://www.zotero.org/blog/zotero-8/), [9.0 changelog](https://www.zotero.org/support/9.0_changelog)). EPUB annotation has reached iOS; for Android the evidence is a beta thread ([Zotero blog](https://www.zotero.org/blog/?p=2663), [Android thread](https://forums.zotero.org/discussion/132371/)). Zotero is the only reference manager the notes could confirm reads and annotates EPUB; for the others there was no evidence either way.

The complaints come from a design in which three things live in three places. Metadata syncs free and without limit, but attachment files do not: **file storage is 300 MB free, then $20 a year for 2 GB, $60 for 6 GB and $120 for unlimited** ([Zotero storage](https://www.zotero.org/storage)). A user with about 7 GB said they had to buy the $120 plan because nothing sits between 6 GB and unlimited ([forum](https://forums.zotero.org/discussion/124075)), and in August 2026 another called the $60 tier "prohibitively expensive" for students ([forum](https://forums.zotero.org/discussion/133462/revise-zotero-s-storage-upgrade-pricing-or-introduce-student-discount-plans)). Stored files sit in opaque folders; annotations sit in SQLite. Zotero says this keeps sync fast and free of file conflicts, and it removed an option to store annotations in the file after data loss ([Zotero KB](https://www.zotero.org/support/kb/annotations_in_database)). Users keep asking why their annotations are visible only inside Zotero ([forum](https://forums.zotero.org/discussion/comment/401950/)); one supported route out is to export a PDF with the annotations embedded. EPUB annotations are also in the database, in a format no other EPUB reader imports ([forum](https://forums.zotero.org/discussion/comment/451678)). And Zotero warns that a data directory in a cloud-synced folder is "extremely likely to corrupt" the database ([sync docs](https://www.zotero.org/support/sync)).

Zotero has escape hatches. Replies in the pricing thread say there is "no obligation at all" to use Zotero storage and point to WebDAV ([forum](https://forums.zotero.org/discussion/133462/revise-zotero-s-storage-upgrade-pricing-or-introduce-student-discount-plans)). ZotMoov and Attanger move attachments into a folder of your choosing as linked files ([ZotMoov](https://github.com/wileyyugioh/zotmoov)). Better BibTeX gives stable citation keys and automatic `.bib` export ([BBT docs](https://retorque.re/zotero-better-bibtex/citing/)). Better Notes syncs Zotero notes to Markdown files ([Better Notes](https://api.github.com/repos/windingwind/zotero-better-notes)). So "Zotero with your own folders and Markdown notes" exists as a kit of plugins. What the kit cannot change is that annotations stay in the database.

What people love is less well evidenced than what they dislike. The defensible list is the browser connector, saving by identifier, the word-processor plugins, and being free and open ([forum](https://forums.zotero.org/discussion/112637/why-im-not-renewing), [zotero.org](https://www.zotero.org/)); authors of Obsidian reference plugins say the connector is hard to replace with plain text ([BibLib](https://community.obsidian.md/plugins/biblib)).

![The PDF reader's annotation sidebar alongside a research paper in Paperpile.](../../research/screenshots/paperpile.webp)

*Paperpile's PDF annotation sidebar, from [Paperpile's help pages](https://paperpile.com/h/add-notes-annotate-pdfs/).*

The rest of the field is consolidating or cloud-bound. Mendeley has stopped selling paid plans and retired its social features ([Elsevier FAQ](https://www.elsevier.support/mendeley/news/what-is-happening-to-mendeley-premium-and-how-do-the-changes-affect-me)). Papers was folded into ReadCube on 31 July 2026 ([Wikipedia](https://en.wikipedia.org/wiki/Papers_(software))). Paperpile is a web product with unlimited PDF storage ([Paperpile](https://paperpile.com/pricing/)). EndNote lists at $275 one-time ([Clarivate](https://endnote.com/buy-a)). Newer small tools such as Graphite and Ibis read a Zotero library and do not replace it ([Graphite](https://forums.zotero.org/discussion/134878/)).

## calibre is rigid, Apple Books is sealed, and Readest already does most of the reader's job

![The ebook viewer's highlight editor in calibre 5.](../../research/screenshots/calibre.webp)

*calibre's highlight editor, from [calibre's release notes](https://calibre-ebook.com/new-in/fourteen).*

**calibre** is the long-standing library manager: free, GPL, released on 4 December 2026, 26.7k stars ([repo](https://github.com/kovidgoyal/calibre)). Its bargain is that it owns the folder. It keeps metadata in `metadata.db`, warns against network drives and running a sync tool alongside it, and says Google Drive will cause data loss ([calibre FAQ](https://manual.calibre-ebook.com/faq.html)). A January 2024 Hacker News thread says the same from the user's side: "Calibre is a very powerful and capable app, hindered by its unintuitive and clunky UI" ([HN](https://news.ycombinator.com/item?id=38989604)); "i can't store my files in my own organizational structure" ([HN](https://news.ycombinator.com/item?id=38995282)); it "absolutely craters after 20,000+ ebooks" ([HN](https://news.ycombinator.com/item?id=38988512)). Its viewer exports highlights to Markdown ([viewer manual](https://manual.calibre-ebook.com/viewer.html)). Servers such as Calibre-Web, Kavita, Komga and Grimmory sit on calibre libraries or scanned folders ([Kavita](https://www.kavitareader.com/), [Grimmory](https://raw.githubusercontent.com/grimmory-tools/grimmory/main/README.md)); they are Docker servers, not Mac apps.

![Apple's iPad App Store preview showing a sepia reading page and its appearance controls.](../../research/screenshots/apple-books.webp)

*Apple Books on iPad, from the [App Store](https://apps.apple.com/us/app/apple-books/id364709193).*

**Apple Books** syncs free through iCloud inside Apple's devices and is the model of simplicity Rufus cites. Its failures are about getting things out; the pains section checks them.

![Readest's annotated reading view.](../../research/screenshots/readest.webp)

*Readest's annotation view, from the [project README](https://github.com/readest/readest#screenshots).*

**Readest** is the tool closest to Leafdesk, and closer than the first draft of this report said. It is AGPL, runs on Mac, Windows, Linux, iOS, Android and the web, and reads EPUB, PDF, MOBI, FB2, CBZ, TXT, HTML and Markdown ([README](https://raw.githubusercontent.com/readest/readest/main/README.md)). Its repository was created in October 2024 ([readers.json](../../research/readers.json)) and it had **27.3k stars and release v0.12.26 by 26 November 2026** ([GitHub API](https://api.github.com/repos/readest/readest)). Checked against its documentation on 12 December 2026:

- **It reads folders in place.** Import "From Directory" has a "Read books in place" option with "Auto-import new books from this folder" and a list of watched folders. The default is still a copy. Two caveats are stated: "deleting an in-place book from Readest also removes the original file", and the option is in the desktop and mobile apps "except the Mac App Store build" ([library docs](https://readest.com/docs/library#import)).
- **It writes Obsidian notes itself.** Readest "can keep a note for each book in your Obsidian vault, with its highlights inside", on desktop and Android but not iOS or the web. A book syncs when opened and a few seconds after its notes change. The layout is fixed: one Markdown note per book ([sync docs](https://readest.com/docs/sync#obsidian)).
- **Manual export is flexible.** Annotations export as Markdown, plain text or JSON, with an optional custom "Jinja2-style template"; Notion sync has its own note template ([reading docs](https://readest.com/docs/reading#export), [sync docs](https://readest.com/docs/sync#notion)).
- **Sync runs through an account, or your own storage if you pay.** "Entries sync to every device you're signed in on" ([sync docs](https://readest.com/docs/sync#how-it-works)). Sync to WebDAV, Google Drive, OneDrive, iCloud Drive or S3-compatible storage needs Plus ($4.99 a month), Pro ($9.99 a month) or the **one-time $19.99 Full Customization unlock**; a storage pack alone does not include it ([sync docs](https://readest.com/docs/sync#webdav), [pricing](https://readest.com/pricing)).

App Store reviewers praise its typography control and not offloading books to the cloud, at 4.5 stars from 226 ratings ([App Store](https://apps.apple.com/us/app/readest-ebook-reader/id6738622779)); one reviewer found sync slow ([Make Tech Easier](https://maketecheasier.com/readest-ebook-reader/)).

What Readest is not, on its documentation: the vault note is a copy pushed out of Readest's own store, in a fixed layout, and the record stays in the library entry. Its documented library features (full-text search, directory import, web clipping, OPDS) do not include identifier lookup, citation keys or a Zotero import ([readers.json](../../research/readers.json)). And Rufus's stated objection is different again: "I like [Readest], but it's ugly", and he wants to customise his reader himself ([Rufus, 10 December](../notes/2026-12-10-rufus-what-i-want.md)). That is taste and control, not a missing feature.

![A page of Alice's Adventures in Wonderland with the KOReader guide's callouts for progress, notes and page numbers.](../../research/screenshots/koreader.webp)

*KOReader's reading page, from the [KOReader user guide](https://koreader.rocks/user_guide/).*

The other readers are narrower. Koodo Reader (29.1k stars) syncs through many storage backends ([Koodo](https://koodoreader.com/)). KOReader (31.8k stars) syncs position only and keeps highlights in a sidecar per book ([KOReader wiki](https://github.com/koreader/koreader/wiki/Progress-sync)). Thorium is praised for accessibility ([Thorium](https://thorium.edrlab.org/en/)). Eagle, Rufus's reference for scouting files, is a one-time-purchase asset manager whose page does not say whether it references or copies files ([Eagle](https://en.eagle.cool/)).

## Readest by hand: what it looks like and how highlights come out

Tried on 12 December 2026, first in Readest's web app (web.readest.com, signed out, with its bundled sample books), then in the desktop app on Rufus's Mac, upgraded from 0.10.6 to the current 0.12.26, with a scratch copy of the 10 December test book.

![Readest's library with six sample books.](../../research/trials/readest-2026-12-12/library.jpg)

*The library: a plain cover grid with search, import and view controls in one top bar.*

![Readest's reader with a green highlight inside a yellow one and the notes list beside it.](../../research/trials/readest-2026-12-12/reader-nested-highlights.jpg)

*The reader: two-column page, contents or notes in a sidebar. The green highlight sits inside the yellow one.*

![The popup that appears on selecting text.](../../research/trials/readest-2026-12-12/selection-popup.jpg)

*Selecting text: copy, highlight, note, search, dictionary, translate, read aloud, with three highlight styles and five colours.*

![The export dialog with Markdown source preview.](../../research/trials/readest-2026-12-12/export-markdown.jpg)

*Export Annotations: Markdown, plain text or Readest JSON, tick-box fields, a colour filter and a custom template under Advanced.*

What the trial showed:

- **A highlight inside a highlight works.** A second selection within an existing highlight got the normal popup and was saved as its own annotation; the notes list showed two entries. This is the behaviour Rufus misses in Apple Books.
- **Notes are quick.** Select, press the note button, type, save: the passage is highlighted and the note appears in the sidebar under its chapter heading with page and time.
- **Export is good.** One menu item gives a Markdown page: title, author, export date, chapter headings, each highlight as a blockquote, the note beneath, and a link per highlight that carries an EPUB CFI locator. Fields can be switched off, colours filtered, and the template replaced.
- **The links point at Readest.** Each highlight links to a web.readest.com address (or an app link); the Markdown is a copy for reading elsewhere, and the way back to the passage runs through Readest.
- **Adding books.** The import menu offers a local file, pasted text, a feed address and online catalogues (Project Gutenberg and Standard Ebooks are listed).
- **On disk (desktop 0.10.6).** Books are copied into the app's own folder under `~/Library/Application Support/com.bilingify.readest/Readest/Books/`, one folder per book named by a hash, holding the EPUB, a cover image and a `config.json` with the reading position (an EPUB CFI), progress, view settings and a `booknotes` list; a `library.json` lists the books. So the store is plain JSON, readable by other tools, though not Markdown and not beside the original file.
- **Looks.** Clean and neutral: grey chrome, system-style controls, a serif page. Nothing is wrong with it and little is distinctive; menus are long lists (the book menu mixes Parallel Read, Proofread, Pair Audiobook, export and import). That fits Rufus's "not very beautiful, elegant, but that's okay".
- **Not tested in the web app.** PDF and Markdown books, sync and the phone app; the desktop checks follow.

**On the desktop (0.12.26):**

![Readest's Import Books dialog with Read books in place ticked.](../../research/trials/readest-2026-12-12/desktop-import-in-place.jpg)

*Import from Directory: formats, a minimum file size (20 KB by default, which silently skips small files), "Read books in place", auto-import of new books, and groups from subfolders.*

![Readest's desktop reader on the test book.](../../research/trials/readest-2026-12-12/desktop-reader.jpg)

*The desktop reader on the test book, opened in place.*

- **In-place reading works.** With "Read books in place" ticked, the book stayed where it was; Readest's `library.json` recorded its original path (`filePath`) and its per-book folder held only a small `config.json` (reading position as an EPUB CFI, progress, a `booknotes` list) and a `nav.json`. The folder became a library group named after it.
- **Copy is clean.** Copy from the selection popup put exactly the selected sentence on the clipboard, with no citation or notice appended: the Apple Books complaint does not apply.
- **Integrations are settings, not plugins.** The settings file has sections for Obsidian (on or off, plus a vault folder), Notion, Readwise, WebDAV (with separate switches for progress, notes and book files), KOReader progress sync, and LocalSend. The Obsidian vault note itself was not switched on in this trial.
- **The book opens in its own full-screen window,** separate from the library window.
- **Rufus's reaction after watching (13 December):** overwhelming, "the all-dancing, all-singing app", with too many choices up front. Leafdesk should be the opposite: simple but powerful, an Apple approach, "a better iBooks" ([his notes](../notes/2026-12-12-rufus-landscape-and-primitives.md)). Read the feature counts above with that in mind: matching Readest's outcomes is welcome, matching its number of options is not.
- **Not tested on desktop:** the vault note, PDF and Markdown books, sync, deleting an in-place book (the docs say it removes the original file).


## The outer rings: annotation, note tools and AI

![The desktop Reader inbox from Readwise's product preview.](../../research/screenshots/readwise-reader.webp)

*Readwise Reader's inbox, from [Readwise](https://readwise.io/read).*

**Annotation and read-later.** PDF tools differ on where the note lives. Highlights writes "standard PDF annotations embedded in the file" ([Highlights](https://highlightsapp.net)). Skim stores notes in macOS extended attributes, which can be lost on emailing or archiving ([Skim manual](https://skim-app.sourceforge.io/manual/SkimHelp_37.html)). Apple Books does not create real PDF-spec highlights at all ([Readwise help](https://help.readwise.io/article/119-what-do-i-do-if-my-apple-books-highlights-arent-syncing-on-desktop)). Readwise is the paid benchmark at **$9.99 a month billed yearly** for Reader plus highlight review ([Readwise pricing](https://readwise.io/pricing)), with an official MCP server through which AI tools can search and export a user's highlights ([Readwise MCP](https://docs.readwise.io/tools/mcp)).

**Files-first note tools.** Obsidian's reading stack is a pile of plugins, most of which read Zotero's database; ZotLit is maintained and needs Zotero running ([ZotLit](https://api.github.com/repos/aidenlx/zotlit)). PDF++ is the important precedent: it stores a highlight as a link in a Markdown note ([PDF++ docs](https://ryotaushio.github.io/obsidian-pdf-plus/backlink-highlighting-basics.html)). **It has 924,030 downloads and no release since August 2025**, and depends on private Obsidian APIs ([stats](https://raw.githubusercontent.com/obsidianmd/obsidian-releases/master/community-plugin-stats.json), [releases](https://api.github.com/repos/RyotaUshio/obsidian-pdf-plus/releases/latest)). People want notes as Markdown beside the file, and a plugin is a fragile place to build that. **note.md** is closest in positioning: a Mac app sold as "Replace Zotero and Obsidian with one Mac app", closed, with citations as `notemd://` links that resolve only inside the app; price and history unverified ([note.md](https://www.notemd.org/)). On formats, a W3C working draft for EPUB annotations appeared in 2026 and Readium defines a JSON locator, but there is no shared sidecar convention ([W3C draft](https://www.w3.org/TR/2026/WD-epub-anno-10-20260521/), [Readium](https://readium.org/architecture/models/locators)).

**AI research tools.** Most are search or question-answering surfaces over a library kept elsewhere. NotebookLM holds a working set of 50 to 600 sources per notebook in Google's cloud ([Google support](https://support.google.com/notebooklm/answer/16213268?hl=en)). Aggregator prices for Elicit, Consensus, Scite and similar cluster around $10 to $20 a month but are almost all unverified ([costbench](https://costbench.com/compare/consensus-vs-scite/)). The telling activity is around Zotero: several community MCP servers ([54yyyu/zotero-mcp](https://github.com/54yyyu/zotero-mcp), [cookjohn/zotero-mcp](https://raw.githubusercontent.com/cookjohn/zotero-mcp/main/README.md)) and a plugin, Zocrates, that turns a Zotero library into Markdown bundles for a coding agent ([forum](https://forums.zotero.org/discussion/134727/plugin-zocrates-open-source-agentic-research-assistant)). The weak point is conversion: plain-text extraction strips structure and garbles equations ([paulgp on Substack](https://paulgp.substack.com/p/llm-friendly-academic-papers-a-proposal)).

## Acquisitions, shutdowns and quiet maintainers: how the apps that came and went ended

Rufus guessed there had been "so many apps over the years". The notes found these.

| App | What happened | Why it ended or faded | Source |
| --- | --- | --- | --- |
| Papers (2007 onwards) | Bought by ReadCube in 2016; Papers 3 for Mac ended 2018; folded into ReadCube on 31 July 2026 | Owner consolidation | [Wikipedia](https://en.wikipedia.org/wiki/Papers_(software)) |
| Connotea | Closed 12 March 2013 | Publisher shut a cloud service | [Wikipedia](https://en.wikipedia.org/wiki/Connotea) |
| CiteULike | Ceased 30 March 2019 | Cloud service shut | [Wikipedia](https://en.wikipedia.org/wiki/CiteULike) |
| Mendeley | Still ships, but mobile apps ended 2021, social features 2025 and paid plans 2026 | Owner refocusing | [Wikipedia](https://en.wikipedia.org/wiki/Mendeley), [Elsevier](https://www.elsevier.support/mendeley/answer/mendeley-is-refocusing-on-whats-important-to-our-users-what-does-it-mean-for-you) |
| Stanza | Maker acquired by Amazon; app left without updates; end date not found | Acquisition | [Liliputing](https://liliputing.com/stanza-returns-from-the-dead-best-ebook-app-for-ios-5/) |
| Marvin | Reported broken on iOS 16 and unavailable in Europe by 2023; no official statement found | Small developer, platform change | [MetaFilter](https://ask.metafilter.com/375791/I-need-a-good-epub-app-for-iOS) |
| Omnivore | Closed November 2024 with about two weeks' notice; sources give 11 and 15 November | Team joined ElevenLabs | [Seth Larson](https://buttondown.com/sethmlarson/archive/omnivore-is-shutting-down-soon-migrate-data-and), [heise](https://heise.de/-9998733) |
| Pocket | Unavailable from 8 July 2025; data queued for deletion 12 November 2025 | Owner shut it | [Mozilla](https://support.mozilla.org/en-US/kb/future-of-pocket) |

Others changed without ending. Qiqqa was open-sourced in 2019 and dropped its cloud library in 2021 ([Wikipedia](https://en.wikipedia.org/wiki/Qiqqa)). iBooks was renamed Apple Books in 2018 and reorganised around the shop ([TidBITS](https://tidbits.com/2018/09/21/inside-ios-12-there-is-no-i-in-books/)). BookLore still releases, but after a 2026 licensing controversy its community fork Grimmory has more than three times its stars ([Notebookcheck](https://www.notebookcheck.net/Booklore-The-Plex-of-self-hosted-e-book-libraries-sparks-licensing-controversy-and-community-backlash.1287933.0.html)).

Hosted services end when the owner changes its mind, and take the data with them unless users export in time. Open-source tools rarely end but go quiet when one maintainer stops: Foliate's last release was April 2025 and PDF++'s August 2025 ([Foliate](https://api.github.com/repos/johnfactotum/foliate)). Leafdesk is a one-person project, so the second risk applies to it. Its defence is that if the app stops, the Markdown and the books are still there.

## Rufus's pains, checked: two are widely shared, the rest are his alone so far

| Pain (from Rufus's notes) | Verdict | Evidence |
| --- | --- | --- |
| Apple Books adds a copyright notice to copied text | **Widely shared** | A TidBITS thread from October 2025 reports the pasted citation and "This material may be protected by copyright" line, with users resorting to screenshot OCR ([TidBITS](https://talk.tidbits.com/t/copying-from-apple-books/32111)); a MacRumors thread and an Apple Support thread (search summary) say the same ([MacRumors](https://forums.macrumors.com/threads/disable-apple-tagging-in-books.2292069), [Apple thread](https://discussions.apple.com/thread/254205334)). |
| No convenient export of all highlights from Apple Books | **Widely shared** | Seven threads found. Users report bulk email export stopped after iOS 16 ([Apple thread](https://discussions.apple.com/thread/254205334), search summary). At least five Obsidian plugins import Apple Books highlights ([ibook](https://community.obsidian.md/plugins/ibook), [Notes Sync](https://community.obsidian.md/plugins/apple-books-notes-sync)); one user reports a plugin doing nothing ([Obsidian forum](https://forum.obsidian.md/t/workflow-from-apple-books-to-obsidian-for-highlighted-passages/8557)). |
| Highlighting inside a highlight does not work | **Not confirmed** | No thread found. Rufus called it minor. |
| Books re-download on the phone | **Not confirmed** | No thread matched. The nearest are iCloud upload and PDF sync failures on the Mac, seen as search summaries ([Apple thread](https://discussions.apple.com/thread/255055281)). Readest reviewers praise it for not offloading books ([App Store](https://apps.apple.com/us/app/readest-ebook-reader/id6738622779)). |
| Readwise is expensive (about $100 a year), the review never stuck, and its Apple Books importer "is now something you could probably just build" | **Price confirmed; complaint and habit thinly evidenced; the build-it-yourself point holds** | The full plan is $9.99 a month billed yearly, about $120 a year ([Readwise pricing](https://readwise.io/pricing)). One App Store reviewer calls about $11 a month "a bit steep" (snippet only) ([App Store](https://apps.apple.com/app/id1476885528)); one says they force themselves through Daily Review ([App Store](https://apps.apple.com/dk/app/readwise/id1476885528)). No cancellation stories were found. On the importer: Readwise does it with a Mac tool ([Readwise docs](https://docs.readwise.io/readwise/docs/importing-highlights/apple-books)); the database locations are public, the small open-source tool notate exports them to Markdown, and people write their own scripts ([notate](https://github.com/ebinjosey/notate), [gist](https://gist.github.com/eristoddle/5a8e7dd0597d09d00aa5de066788c303)). The limit is that books held only in iCloud are not visible to such tools. Nothing in the notes shows AI being used to build one. |
| Zotero storage costs $120 a year | **Confirmed and shared** | The price is on Zotero's page ([storage](https://www.zotero.org/storage)); two forum threads object to the tiers ([forum](https://forums.zotero.org/discussion/124075), [forum](https://forums.zotero.org/discussion/133462/revise-zotero-s-storage-upgrade-pricing-or-introduce-student-discount-plans)). |
| Zotero is heavy: over a gigabyte of memory | **Partly supported, anecdote only** | One forum thread reports Zotero 7 at about 2 GB with 20 PDFs open; staff point to PDF tabs held in memory and to plugins, and say Zotero 9 uses 20% less at startup ([forum](https://forums.zotero.org/discussion/comment/470070), [forum](https://forums.zotero.org/discussion/comment/511567)). No benchmark exists. |
| Zotero is clunky | **Shared in spirit** | A "Why I'm not renewing" post lists slow folders, slow search and laggy menus; staff suggested plugins or the data directory location as causes ([forum](https://forums.zotero.org/discussion/112637/why-im-not-renewing)). |

His complaints about getting text and notes out are the common ones. His complaints about small behaviours inside Apple Books are personal so far, and belong on his own test list.

## Sync is expected everywhere, and bringing your own storage is normal

Per-tool prices and sync are in the [appendix](#appendix-nineteen-tools-side-by-side). By camp:

| Camp | How sync is done | What people pay | Sources |
| --- | --- | --- | --- |
| Reference managers | Zotero: metadata free, files through paid storage or personal WebDAV, never a cloud-synced data folder. Paperpile and Mendeley: vendor cloud. | Free, or $20 to $120 a year at Zotero; EndNote $275 once | [Zotero storage](https://www.zotero.org/storage), [sync docs](https://www.zotero.org/support/sync), [Clarivate](https://endnote.com/buy-a) |
| Ebook libraries and readers | calibre: none across devices. Apple Books: iCloud. Readest: its account, or your own storage on a paid tier. KOReader: position only. BookFusion: vendor cloud. | Free; Readest $4.99 to $9.99 a month or $19.99 once; BookFusion $18.99 to $95.99 a year | [calibre FAQ](https://manual.calibre-ebook.com/faq.html), [Readest pricing](https://readest.com/pricing), [KOReader wiki](https://github.com/koreader/koreader/wiki/Progress-sync), [BookFusion](https://www.bookfusion.com/pricing) |
| Read-later and highlights | Vendor cloud | Readwise $9.99 a month billed yearly; Instapaper $59.99 a year | [Readwise](https://readwise.io/pricing), [Instapaper](https://www.instapaper.com/premium) |
| PDF annotation | Highlights: notes travel inside the PDF. Skim: extended attributes, easily lost. | Free to EUR 84.99 a year (PDF Expert) | [Highlights](https://highlightsapp.net), [PDF Expert](https://pdfexpert.com/pricing) |
| Leafdesk prototype | Text records in Git; big files in a bucket you own or anything rclone reaches; manual today | Free; you pay your own storage | [ROADMAP](../../ROADMAP.md) |

Sync of position, notes and files is expected, and bringing your own storage is accepted: replies on Zotero's forum point people to WebDAV, and Readest sells it. People who pay for reading software pay roughly $60 to $120 a year. None of this estimates what anyone would pay for Leafdesk, which is not for sale.

## What it means: heavy overlap with Readest, some differences, four close neighbours

### Where Leafdesk differs today

Stated precisely and modestly, on a limited search:

1. **The Markdown is the record.** In Zotero, Apple Books and Readest the highlights live in the app's store and Markdown is an export or a pushed copy. In Leafdesk the notes page beside the book is the thing itself, and any database is a rebuildable cache. Others come close from different sides: Readest keeps a vault note per book up to date, Zotero exports PDFs with embedded annotations, and PDF++ keeps highlights as links in notes, for PDF only and inside Obsidian. The difference is real but it is a difference of architecture, which most readers will never notice.
2. **One Markdown record per work, kept in Git.** Papis keeps a readable YAML record per entry; no tool found pairs that with a reader and a Git repository as the library.
3. **A bulk Zotero import that brings annotations**, and adding papers by DOI or other identifier. These are what make it a Zotero replacement and not a reader. Readest's documentation shows neither.
4. **No account at all**, with storage you own at no charge from the app. Readest's own-storage sync needs a paid tier; Zotero's free route is WebDAV.
5. **A look and layout the owner can change.** This is Rufus's stated reason for not settling on Readest.

On being the durable layer under AI tools: Leafdesk's folder is the Markdown bundle that people build by hand from Zotero, which is an advantage. But the notes' own conclusion is that a Leafdesk MCP server would join a crowded field, and Readwise already has an official one. The advantage is the folder, not a server.

Clean copy and whole-book export answer the most widely shared Apple Books pains; whether leading with them would attract anyone is untested.

The earlier study's caution stands: the evidence supports testing the workflow for Rufus and does not establish demand ([10 December study](../../research/2026-12-10-market.md)).

### Table stakes

From a small sample, users rank open highlight export first, then sync of progress and files, annotations visible in standard PDFs, typography and theme control, a library that survives tens of thousands of books, and importers from incumbents. For anyone leaving Zotero, add capture from the browser, lookup by identifier and a faithful Zotero import. BibTeX export with stable keys is a table stake for Zotero users in general; for Rufus it is "not super important" and stays in Next ([REQUIREMENTS](../../REQUIREMENTS.md)). Reading on a phone is a table stake Leafdesk has put in Later; Readest, Zotero, Apple Books and Readwise have it today.

### Things to borrow

- **Readest:** watched folders that auto-import new books, and a custom export template for people who want a different note shape.
- **PDF++:** the highlight as an ordinary link in a Markdown note that any editor can follow.
- **Readium:** a locator that stores the quoted text with the words before and after it, so a highlight survives reflow and file edits.
- **Zotero:** saving by identifier as the fast path, and Better BibTeX's stable citation keys.
- **Apple Books:** restraint. Rufus names its simplicity as the design standard.

### Closest neighbours

**Readest.** For a general reader it already covers in-place folders, Markdown books, Obsidian notes, the phone and own-storage sync, and it ships constantly. Leafdesk will not out-ship it and should not try to be a better general reader. What Readest lacks for Rufus is a Zotero import, paper-style adding, Markdown as the record, and a look he likes and can change. If he decided the last of those mattered less, Readest plus a Zotero-to-Readest migration would be a cheaper route to most of his goal. That alternative should be looked at squarely before more is built.

**Zotero itself.** It is free, fixes things every few weeks, has cut startup memory and added reflowable reading. With ZotMoov, Better BibTeX and Better Notes it gets most of the way to "my folders, my Markdown". Its structural limit is that annotations stay in SQLite and staff have declined to change that.

**note.md.** Same person, same pitch, same platform, and a finished product. It is closed and its links work only inside the app, the opposite of Leafdesk's promise. It has not been tried by hand.

**Plugin combinations.** Obsidian with PDF++ has nearly a million downloads; Zotero with ZotLit is maintained; agents with a Zotero MCP server answer questions over a library today. These are fragile (private APIs, stalled maintainers, and a reported break around Zotero 8 known only from a search summary), but they are free and already installed.

## Primitives you rearrange with AI: a sound instinct with thin evidence and one hard trade-off

Rufus's idea is that tastes differ (library first, reader first, a small working library with the big one elsewhere), so the product should be core components that can be recombined, customised with AI, and wrapped in very good design. He asked what the core is ([Rufus, 12 December](../notes/2026-12-12-rufus-landscape-and-primitives.md)). Across the tools surveyed, the same nine or ten parts recur.

| Primitive | Who does it well | Leafdesk today (per the [roadmap](../../ROADMAP.md)) |
| --- | --- | --- |
| Index or catalogue of works | calibre (managed folder), Zotero, Readest (watched folders in place) | Indexes named folders in place; duplicate detection is new; scouting the machine not built |
| Metadata lookup | Zotero (by identifier and browser connector) | DOI paste exercised; links and ISBN less tested; AI fill-in new |
| Reader for each format | Readest (EPUB, PDF, Markdown and more), Zotero (PDF, EPUB, snapshots), Apple Books | EPUB, PDF and Markdown working on Mac |
| Highlight and note store | Zotero (database, searchable), KOReader and Foliate (sidecars), PDF++ (links in notes), Highlights (inside the PDF) | Markdown page per book plus a locator file, done in the engine |
| Search | Readest (library-wide full text), Zotero | Working: 8 to 61 ms across 168 works |
| Sync of files | Readest, Zotero storage or WebDAV, Koodo | Manual: `leafdesk storage` and `leafdesk files`; Google Drive tried, R2 against a stand-in only |
| Sync of position and notes | Readest, Apple Books, BookFusion; KOReader for position | Not built; iPhone is in Later |
| Export | Readest (Markdown, text, JSON, templates), calibre (Markdown), Zotero (PDF with embedded annotations) | Notes are already Markdown; a simple `cite` command and Anki export exist |
| Capture | Zotero connector, Readwise extensions | Drop and paste; saving ordinary web pages is parked |
| Import from incumbents | Readwise (Apple Books, Kindle), wallabag (Omnivore, Pocket) | `leafdesk zotero-import` built and tried into a scratch folder; the real import is waiting |

Every incumbent bundles these in one fixed arrangement. That is the opening Rufus sees.

**Precedents exist.** Ink and Switch's 2025 essay on malleable software argues that software should ship with the tools to change it, and that AI coding helps only inside an environment built for it ([essay](https://www.inkandswitch.com/essay/malleable-software/)). In 2026, products such as Moldable and Glaze let people prompt personal apps into existence on their own machine ([Moldable](https://www.producthunt.com/products/moldable), [Glaze](https://fastcompany.com/91546499/glaze-turns-ai-prompts-into-custom-mac-apps-in-minutes)). The two apps Rufus half-named, transcribed as "Get BB app" and "Herder", could not be identified. Obsidian is the largest working example: Dataview alone has 5.49 million downloads ([plugin stats](https://raw.githubusercontent.com/obsidianmd/obsidian-releases/master/community-plugin-stats.json)).

**The counter-evidence is about fragility.** Zotero 7's new plugin system required every older plugin to be updated ([7.0 changelog](https://www.zotero.org/support/7.0_changelog)), and PDF++ rests on private APIs and has stalled. The notes also found **no evidence at all** that readers want to choose between library-first and reader-first layouts, or want AI customisation of a reading app. Nobody was asked, so this is absence of evidence; the idea rests on Rufus's taste and on analogy.

**An honest view.** First, Leafdesk has the property that makes this safe: the library is plain Markdown and the database is a cache, so a view written by an AI cannot corrupt anything that matters. Second, the primitives worth committing to are the ones under the screen: the file formats and the engine commands behind the command line. If those are stable and documented, a person or an AI can build a different front on them; a plugin interface inside the app is a much larger promise, and such interfaces break. Third, "very good design" and "rearrange everything" pull against each other; Apple Books is simple because it is not configurable. The practical resolution is a few designed layouts kept as text files like the themes, with the source code as the escape hatch. The cheapest proof is whether Rufus, with an AI, can change a layout in an afternoon.

## Suggested changes to positioning and roadmap

### Wording on the site: seven optional changes

1. **Lead line.** Keep "a light, beautiful library and reader for the books and papers you own" and add: "Its library is plain files: every record and note is Markdown, and nothing is kept anywhere else." Reason: reading in place is no longer distinctive; Markdown as the record is.
2. **The "has not found a reader" sentence in the vision.** Replace "none of them lets him point at the folders he already has and treat them as his reference library" with "Readest comes closest: it reads folders in place and writes notes to Obsidian. But its notes are copies of what it keeps in its own store, its documentation shows no Zotero import, and it does not look the way Rufus wants." Reason: the current sentence is false as written ([Readest library docs](https://readest.com/docs/library#import)).
3. **Say "a Zotero replacement" first.** In the opening of the vision and site, put replacing Zotero before reading. Reason: against readers Leafdesk has little to add; against Zotero it has the import, plain files and no storage bill.
4. **The storage cost line.** Change "You pay to store your own books (about $120 a year for a large library)" to "Zotero's own file storage costs $20 to $120 a year, with nothing between 6 GB and unlimited; the free route is running a WebDAV server." Reason: exact, and it meets the standard reply ([storage](https://www.zotero.org/storage)).
5. **The memory line.** Change "over a gigabyte of memory just to stay open" to "over a gigabyte on Rufus's Mac" until there is a measured figure. Reason: public evidence is forum anecdote.
6. **Add to "What it is not":** "Not a general ebook reader for every device; Readest is a good one." And: "Not a chat-with-your-papers service. It is the folder those tools read." Reason: honest about the nearest rival, and places Leafdesk under the AI ring.
7. **Do not claim "nothing else does this".** Say which parts are Leafdesk's own (the list above) and that the search was limited. Reason: the first draft of this report made the stronger claim and Readest's documentation refuted it within a day.

### Roadmap: seventeen items in two ranked groups

Leafdesk is built for Rufus first and not shaped for a market ([REQUIREMENTS](../../REQUIREMENTS.md)), so the items are split. Each stands alone as a tracker task and says where it touches an existing [ROADMAP.md](../../ROADMAP.md) row or a decision in REQUIREMENTS.md. This report does not edit either file.

**For Rufus's own goal (ranked)**

1. **Try note.md and Readest's folder import by hand.** An hour in each with the 10 December test book. In Readest (direct download, not the Mac App Store build) turn on "Read books in place", check what deleting a book does to the original file, and look at the vault note it writes. For note.md record price, formats and where notes are stored. Then write down what Leafdesk gives Rufus that Readest does not. Why: Readest covers more than assumed, so this decides how much to build. Evidence: [Readest library docs](https://readest.com/docs/library#import), [sync docs](https://readest.com/docs/sync#obsidian), [note.md](https://www.notemd.org/). Touches: nothing; the dropped five-person trial is not revived.
2. **Measure memory against Zotero 10 and publish the method.** Record idle and reading memory for Leafdesk and current Zotero on Rufus's Mac and library, with versions. Why: the goal says "under a quarter of Zotero's memory" and public evidence is anecdote. Evidence: [9.0 changelog](https://www.zotero.org/support/9.0_changelog), [forum](https://forums.zotero.org/discussion/comment/470070). Touches: the Now done-when list.
3. **Pin the Zotero import to tested Zotero versions.** Say which versions the import was tested against, add a small fixture library to the tests, and fail clearly on an unknown schema. Why: Zotero ships every one to four weeks. Evidence: [changelog](https://www.zotero.org/support/changelog); a reported integration break around Zotero 8 ([forum](https://forum.obsidian.md/t/zotero-integration-and-citations/113012), search summary only). Touches: the Now row "Bulk import from Zotero".
4. **Import highlights from Apple Books.** A command that reads Apple Books' annotation and library SQLite files on the Mac and writes a Leafdesk notes page per book. Why: his main Apple Books pain and the most widely shared one found. Evidence: database paths in [notate](https://github.com/ebinjosey/notate), which also shows that books held only in iCloud are not visible. Touches: nothing existing; new.
5. **Guarantee clean copy from the reader.** Copying yields exactly the selected text, with a separate "copy with citation". Add a test. Why: his first-named Apple Books annoyance. Evidence: [TidBITS](https://talk.tidbits.com/t/copying-from-apple-books/32111). Touches: the Now reading row.
6. **Allow overlapping and nested highlights, and test it.** Confirm a highlight can sit inside or across another in EPUB, PDF and Markdown and that both survive in the notes page and locator file. Why: he named it; cheap now, awkward later. Evidence: his notes only. Touches: the annotation format decision in REQUIREMENTS.md.
7. **Keep recently read books on the device.** Settle the pinning question: a book opened in the last N days, or pinned, is never freed from the local `files/` cache automatically. Why: his complaint about Apple Books re-downloading. Evidence: his notes; unconfirmed elsewhere. Touches: the open Storage items "pinning works to keep offline" and "removing little-used files automatically" in REQUIREMENTS.md; not a new feature.
8. **Prove the library folder is safe in a synced folder.** Keep the SQLite cache outside the library folder by default, then test a library in Google Drive and in Git on two Macs. Why: both big incumbents warn that cloud-synced folders corrupt data. Evidence: [Zotero sync docs](https://www.zotero.org/support/sync), [calibre FAQ](https://manual.calibre-ebook.com/faq.html). Touches: the Next done-when (a second Mac rebuilds the library) and the Storage decision.
9. **Decide a phone stopgap before the iPhone app.** Try reading on the phone with Readest against the same files and see whether its highlights can be brought back. Write down whether iPhone can stay in Later. Why: every rival has a phone app. Evidence: [Readest pricing](https://readest.com/pricing), [Readest export](https://readest.com/docs/reading#export). Touches: the Later item "iPhone".
10. **Make PDF-to-Markdown quality a tracked piece of work.** Pick a few hard papers (equations, tables, two columns), score the conversion, and use arXiv source where it exists. Why: conversion, not the AI call, is the weak point. Evidence: [paulgp on Substack](https://paulgp.substack.com/p/llm-friendly-academic-papers-a-proposal), [fast.ai](https://www.fast.ai/posts/2026-01-21-reading-LLMs/). Touches: the Next row "A Markdown copy of every book".
11. **Ship two layouts as editable text files.** A library-first and a reader-first layout as files like the themes; Rufus changes one with an AI as the test. Why: the cheapest trial of his primitives idea. Evidence: his notes; [Ink and Switch](https://www.inkandswitch.com/essay/malleable-software/). Touches: extends the Next row "Themes and layouts you can edit yourself", where layouts are fixed today.
12. **Compare the locator file with Readium and the W3C draft.** The locator already uses W3C quote and position selector fields. List what is missing against the Readium Locator and W3C EPUB Annotations 1.0 (probably an EPUB CFI) and record it in the notes-format document. No build unless the gap matters. Why: it decides whether highlights could later move to and from Readest, KOReader and Zotero. Evidence: [Readium](https://readium.org/architecture/models/locators), [W3C draft](https://www.w3.org/TR/2026/WD-epub-anno-10-20260521/). Touches: the annotation format decision.
13. **Document the folder for agents before building "Ask your library".** One page describing the library layout for an AI agent. No MCP server yet. Why: Rufus researches with AI, external tools can already read the Markdown, and a server would join a crowded field. Evidence: [Zocrates](https://forums.zotero.org/discussion/134727/plugin-zocrates-open-source-agentic-research-assistant), [Readwise MCP](https://docs.readwise.io/tools/mcp). Touches: the Later proposal "Ask your library".
14. **Note during the trial whether a browser save is missed.** During the two weeks without Zotero, record each time Rufus wants the Zotero connector and whether paste was enough. Build nothing. Why: the connector is what plugin authors say plain text cannot replace. Evidence: [BibLib](https://community.obsidian.md/plugins/biblib). Touches: the Now row "Add by drop or paste" and the parked "Saving ordinary web pages".

**Only if other people use it (ranked)**

15. **Test index and search at 20,000 works.** Report index time, search time and memory. Why: the published figure is for 168 works and scale is where calibre users say it fails. Evidence: [HN](https://news.ycombinator.com/item?id=38988512). Touches: the Now search row; Rufus's own thousands are covered by scouting in Next.
16. **Read and write standard PDF annotations.** Bring in highlights already embedded in a PDF, export a copy with Leafdesk highlights embedded, and detect Skim notes in extended attributes. Why: embedded annotations are the one format every PDF tool reads. Evidence: [Zotero forum](https://forums.zotero.org/discussion/comment/401950/), [Highlights](https://highlightsapp.net), [Skim manual](https://skim-app.sourceforge.io/manual/SkimHelp_37.html). Touches: nothing existing; Rufus's Zotero annotations arrive through the import and he has not mentioned Skim.
17. **Read an existing calibre library in place.** Index a calibre library folder from its own metadata without modifying it. Why: calibre users are the largest group who dislike an imposed layout. Evidence: [HN](https://news.ycombinator.com/item?id=38995282), [calibread](https://awesome.ecosyste.ms/projects/github.com%2Fjoulev%2Fcalibread). Touches: nothing existing; Rufus has not said he keeps a calibre library.

## Keeping this going

Rufus suggested this could be an ongoing project: research, then the gaps, then what new products become possible ([Rufus, 12 December](../notes/2026-12-12-rufus-landscape-and-primitives.md)). This report shows why once is not enough: its first draft was wrong about Readest within hours, and Readest and Zotero both ship every few weeks. The notes folder is date-stamped so a later pass can re-check the fast-moving facts (Readest's features, Zotero's releases, prices) without redoing the rest. He also said the work overlaps with his separate open text project and that, for now, it belongs in Leafdesk. This research did not look at that project, so nothing here should be read as a finding about it; if the two are joined later, the parts of this report about book and annotation formats are the likeliest to carry over.

## Evidence and limits

**Checked on 12 December 2026.** GitHub stars, licences and release dates from the GitHub API; prices for Zotero, Readest, Readwise, BookFusion, Instapaper, PDF Expert, EndNote and Kavita from vendor pages; Zotero's features from its changelog, documentation and forum; Readest's library, sync, reading and pricing pages. The ten products in the earlier study were checked on 10 December, three by hand ([10 December study](../../research/2026-12-10-market.md)).

**Unverified.** Reddit was unreachable, and most Hacker News and Apple Support pages could not be fetched, so user opinion rests on the Zotero forum, one Hacker News thread about calibre, TidBITS, the Obsidian forum and search snippets. Claims marked "snippet" or "search summary" were not read on the page. Nearly all AI-tool prices are from aggregators. Prices for Koodo Pro, Eagle, Highlights Pro and note.md, EPUB support in reference managers other than Zotero, and the on-disk form of Readest's notes are unverified. Readest's in-place reading and vault notes are known from documentation, not from use.

**Thin.** Evidence of what people love is much weaker than evidence of what they dislike. Nothing was found on design taste, on library-first against reader-first, or on AI customisation of reading apps. The list of what is Leafdesk's own rests on a capped search (14 to 28 searches and fetches per topic), not a census.

**Screenshots.** Cached images exist for ten tools only, in the [gallery](../../research/GALLERY.md); all ten are embedded in this report.

**A follow-up should check** Reddit in a browser; note.md, Readest, Koodo Reader and Yomu by hand; vendor pricing for the AI tools; and the two apps Rufus mentioned by ear, which should be asked of him directly.

## Appendix: nineteen tools side by side

Prices are in US dollars as read on 12 December 2026 unless a cell says otherwise. "Not evidenced" means the notes found nothing either way.

| Tool | What it is | Platforms | Where data lives | Open or closed | Price | Sync | Actively developed | Loved for | Hated for |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| [Zotero](https://www.zotero.org/) | Reference manager with PDF, EPUB and snapshot reader | Mac, Windows, Linux, iOS; Android per a beta thread | Database: SQLite plus its own storage folder | Open (AGPL per [Wikipedia](https://en.wikipedia.org/wiki/Comparison_of_reference_management_software)) | Free; file storage $20, $60 or $120 a year ([storage](https://www.zotero.org/storage)) | Metadata free; files via Zotero storage or personal WebDAV ([sync docs](https://www.zotero.org/support/sync)) | Yes: 10.0.10 on 4 December 2026 ([changelog](https://www.zotero.org/support/changelog)) | Browser connector, lookup by identifier, word-processor plugins, being free (thin evidence) | Storage tiers, annotations locked in the database, memory ([forum](https://forums.zotero.org/discussion/124075), [forum](https://forums.zotero.org/discussion/comment/401950/)) |
| [Paperpile](https://paperpile.com/pricing/) | Web reference manager | Web, browser extension, iOS, Android | Cloud | Closed | $8.30 or $11.50 a month billed yearly, half for academics (per [readers.json](../../research/readers.json); today's fetch could not tell list from discount) | Vendor cloud, unlimited PDFs | Yes: plans changed March 2026 (readers.json) | Not evidenced | Not evidenced |
| [Mendeley](https://www.mendeley.com/reference-management/reference-manager) | Elsevier's reference manager | Windows, macOS, Linux | Cloud-leaning | Closed | Free; paid plans no longer sold ([Elsevier FAQ](https://www.elsevier.support/mendeley/news/what-is-happening-to-mendeley-premium-and-how-do-the-changes-affect-me)) | Vendor cloud, 2 GB free | Shrinking: social features retired May 2025 | Not evidenced | Not evidenced |
| [EndNote](https://endnote.com/buy-a) | Clarivate's reference manager | Not checked | Local library | Closed | $275 once; $125 upgrade | Not checked | Yes: 2026 release per [Wikipedia](https://en.wikipedia.org/wiki/EndNote) | Not evidenced | Not evidenced |
| [JabRef](https://docs.jabref.org/) | BibTeX library manager | Desktop | Files: a `.bib` text file plus linked files | Open (MIT per Wikipedia) | Free | No service found; the file suits version control | Yes: pushed 11 December 2026 ([GitHub API](https://api.github.com/repos/JabRef/jabref)) | Works with version control | Not evidenced |
| [Papis](https://github.com/papis/papis) | Command-line paper library | Command line | Files: readable YAML per entry | Open (GPL-3.0) | Free | No service found | Yes: v0.16.1 on 13 September 2026 ([release](https://api.github.com/repos/papis/papis/releases/latest)) | Not evidenced | Not evidenced |
| [calibre](https://github.com/kovidgoyal/calibre) | Ebook library, converter and viewer | Mac, Windows, Linux | Managed folder plus `metadata.db` | Open (GPL-3.0) | Free | None across devices; warns against sync tools ([FAQ](https://manual.calibre-ebook.com/faq.html)) | Yes: v9.20.0 on 4 December 2026 | Power ([HN](https://news.ycombinator.com/item?id=38989604)) | Clunky interface; one imposed folder layout ([HN](https://news.ycombinator.com/item?id=38991111)) |
| [Readest](https://github.com/readest/readest) | Cross-platform ebook reader with library and sync | Mac, Windows, Linux, iOS, Android, web | Books copied or read in place; notes in its own library entries | Open (AGPL-3.0) | Free (500 MB, 3 devices); $4.99 or $9.99 a month; $19.99 once ([pricing](https://readest.com/pricing)) | Readest account; own storage on paid tiers ([sync docs](https://readest.com/docs/sync#webdav)) | Very: v0.12.26 on 26 November 2026 | Typography control, KOReader sync, books kept on the device ([App Store](https://apps.apple.com/us/app/readest-ebook-reader/id6738622779)) | Slow sync and loading at times ([Make Tech Easier](https://maketecheasier.com/readest-ebook-reader/)) |
| [Apple Books](https://support.apple.com/guide/books) | Apple's bookshelf, shop and reader | iPhone, iPad, Mac | Apple library plus iCloud | Closed | Free app | iCloud, Apple devices only | Not checked | Simplicity (Rufus's own view) | Copyright notice on copied text; no bulk highlight export ([TidBITS](https://talk.tidbits.com/t/copying-from-apple-books/32111)) |
| [Koodo Reader](https://koodoreader.com/) | Cross-platform ebook reader | Mac, Windows, Linux, iOS, Android, web | Own library | Open (AGPL-3.0) | Free; Pro price not retrieved | Backup to OneDrive, Google Drive, Dropbox, WebDAV, SFTP, object storage | Yes: v2.4.9 on 28 November 2026 ([GitHub API](https://api.github.com/repos/koodo-reader/koodo-reader)) | Not evidenced | Not evidenced |
| [KOReader](https://github.com/koreader/koreader) | Reader for e-ink devices | E-ink devices, Android, Linux, Mac | Files: sidecar per book | Open (AGPL-3.0) | Free | Position only, by exact file match ([wiki](https://github.com/koreader/koreader/wiki/Progress-sync)) | Yes: v2026.07.1 on 1 August 2026 | Not evidenced | Not evidenced |
| [Thorium Reader](https://thorium.edrlab.org/en/) | Accessible EPUB reader | Mac, Windows, Linux | Own library (copy behaviour unverified) | Open (BSD-3-Clause) | Free | Not evidenced | Yes: v3.5.1 on 2 September 2026 ([repo](https://github.com/edrlab/thorium-reader)) | Accessibility | Not evidenced |
| [Foliate](https://johnfactotum.github.io/foliate/) | Linux ebook reader | Linux | Files: plain JSON | Open (GPL-3.0) | Free | Not evidenced | Slowing: last release 1 April 2025 ([GitHub API](https://api.github.com/repos/johnfactotum/foliate)) | Not evidenced | Not evidenced |
| [BookFusion](https://www.bookfusion.com/pricing) | Hosted ebook library and reader | Web, Windows, iOS, Android | Cloud | Closed | Free for 10 books; $18.99, $47.99 or $95.99 a year | Vendor cloud on every tier | Not checked | Suggested by Apple Books users for getting highlights out ([Apple thread](https://discussions.apple.com/thread/255154721), search summary) | Not evidenced |
| [Kavita](https://www.kavitareader.com/) | Self-hosted reading server | Docker and web | Server scanning a folder | Open (GPL-3.0) | Free; Kavita+ $4 a month | Self-hosted server | Yes: v0.9.1.4 on 2 September 2026 ([GitHub API](https://api.github.com/repos/Kareadita/Kavita)) | Not evidenced | Not evidenced |
| [Readwise Reader](https://readwise.io/pricing) | Read-later queue, reader and highlight review | Web, Mac, Windows, iOS, Android | Cloud | Closed | $9.99 a month billed yearly; $7.99 for Reader or Highlights alone | Vendor cloud | Yes: mobile apps rebuilt August 2026 ([Readwise](https://readwise.io/reader/update-aug2026)) | Getting highlights out of other apps ([MacPowerUsers](https://talk.macpowerusers.com/t/exporting-text-from-apple-books/15337)) | Price, in one App Store review seen as a snippet ([App Store](https://apps.apple.com/app/id1476885528)) |
| Obsidian with [PDF++](https://ryotaushio.github.io/obsidian-pdf-plus/backlink-highlighting-basics.html) | Note app plus a PDF annotation plugin | Not checked | Files: each highlight is a link in a Markdown note | PDF++ source is on GitHub | Not checked | Whatever syncs the vault | PDF++ stalled: no release since 30 August 2025 ([releases](https://api.github.com/repos/RyotaUshio/obsidian-pdf-plus/releases/latest)) | 924,030 downloads ([stats](https://raw.githubusercontent.com/obsidianmd/obsidian-releases/master/community-plugin-stats.json)) | Relies on private Obsidian APIs |
| [note.md](https://www.notemd.org/) | PDF reader, reference manager and Markdown editor in one | macOS | Markdown, with app-only `notemd://` links | Closed | Unverified | Unverified | Unverified | Not evidenced | Not evidenced |
| [NotebookLM](https://support.google.com/notebooklm/answer/16213268?hl=en) | Notebooks of sources with AI question answering | Not checked | Cloud | Closed | Free tier of 100 notebooks, 50 sources each; paid prices unverified | Google cloud | Not checked | Not evidenced | Source caps and weak export ([superlore](https://superlore.ai/blog/notebooklm-limits-workarounds)) |

Three more cached screenshots, for tools in this table that the essay mentions only briefly:

![Desktop reading window showing Moby-Dick in Foliate.](../../research/screenshots/foliate.webp)

*Foliate, from the [project site](https://johnfactotum.github.io/foliate/).*

![Thorium displayed on a laptop in EDRLab's product overview.](../../research/screenshots/thorium-reader.webp)

*Thorium Reader, from [EDRLab](https://www.edrlab.org/software/thorium-reader/).*

![Book-specific highlights showing notes and their location in the text in BookFusion.](../../research/screenshots/bookfusion.webp)

*BookFusion's highlights view, from [BookFusion support](https://support.bookfusion.com/hc/en-us/articles/4406953784973-Adding-Deleting-and-Exporting-Highlights).*
