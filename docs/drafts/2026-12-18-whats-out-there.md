---
title: "What's out there for reading and keeping books and papers (2026)"
description: "A first-person tour of the apps for keeping and reading books and papers, from Zotero to Apple Books to Readest: what each does well, what it costs, and where your highlights end up."
date: 2026-12-18
draft: true
---

## The copyright notice

I read a lot in Apple Books. It is simple and it is beautiful, and for years it has been my default. But here is a small thing that happens every time. I find a sentence I like, I copy it, and I paste it into my notes. What arrives is the sentence, a citation, and a line saying "This material may be protected by copyright."

![TODO: Apple Books paste showing the copyright notice](apple-books-copy-notice.png)

I am not alone in minding this. People on TidBITS have complained about the same pasted notice, and some resort to taking a screenshot and running text recognition on it ([TidBITS](https://talk.tidbits.com/t/copying-from-apple-books/32111)).

The second pain is bigger. There has never been an easy way to get all my highlights out of Apple Books in one go. Users report that bulk export by email stopped working after iOS 16, in threads we could only see in search results. And there are at least five Obsidian plugins whose whole job is importing Apple Books highlights ([ibook](https://community.obsidian.md/plugins/ibook), [Notes Sync](https://community.obsidian.md/plugins/apple-books-notes-sync)). When that many people build the same workaround, the gap is real.

I also have smaller gripes of my own, and I found no one else complaining about them, so take them as mine. On my phone the books often seem to download again, though an EPUB is small and could easily stay put. And when I try to highlight a phrase inside a passage I have already highlighted, it doesn't really work.

The fixes cost money. Readwise will pull your highlights out of Apple Books and show them back to you for review. It costs $9.99 a month billed yearly, so about $120 a year ([Readwise pricing](https://readwise.io/pricing)). I tried it, and the daily review never stuck for me. For papers I use Zotero, which is free, but I pay it $120 a year just for file storage. Beyond the free 300 MB, storage is $20, $60 or $120 a year ([Zotero storage](https://www.zotero.org/storage)).

And something has changed. Readwise does its Apple Books import with a special Mac tool ([Readwise docs](https://docs.readwise.io/readwise/docs/importing-highlights/apple-books)), but the highlights sit in SQLite files on your Mac whose locations are public, and a small open-source tool called notate already turns them into Markdown ([notate](https://github.com/ebinjosey/notate)). One limit: books held only in iCloud aren't visible to tools like that. Still, with AI, that importer is now something you could probably just build yourself.

So what is actually out there? I did this survey with an AI research assistant over a few days, reading documentation, changelogs and forums; the only app we tried hands-on was Readest: the assistant drove it on my Mac while I watched.

## The map: two camps meeting in the middle

The apps fall into two camps that have been growing towards each other.

On one side are the reference managers, built to keep a library of papers with good metadata: Zotero, Paperpile, Mendeley. Over the years they have grown readers. Zotero now annotates EPUB as well as PDF and can reflow a PDF to read it like a book ([Zotero 7.0 changelog](https://www.zotero.org/support/7.0_changelog), [changelog](https://www.zotero.org/support/changelog)).

On the other side are the readers, built to show you a book nicely: Readest, Apple Books, KOReader. They have grown libraries. Readest now watches folders, imports new books and syncs across devices ([Readest library docs](https://readest.com/docs/library#import)). And calibre sits in the reader corner as the old heavyweight catalogue for ebooks.

There is a second question that matters as much: where do your files and your highlights live? There are three answers. Plain files in folders you control. A database or folder the app manages for you. Or a vendor's cloud.

Put those two questions together and you get a simple map. I've added a third column for annotation and note tools, which sit around the two camps.

![A three by three map of reading and library tools. Columns: library or reference manager first, reader first, annotation or notes first. Rows: plain files you control, managed database or folder, vendor cloud.](two-camps-map.svg)

The thing that struck me most is in that middle row. Almost every capable tool keeps your highlights in a store of its own and hands you copies. Zotero keeps annotations in its SQLite database, not in the PDF ([Zotero KB](https://www.zotero.org/support/kb/annotations_in_database)). Apple Books keeps them in SQLite files inside its app container ([notate](https://github.com/ebinjosey/notate)). Readest keeps them in its library entries, which sync through a Readest account ([Readest sync docs](https://readest.com/docs/sync#how-it-works)). The tools in the top row, which do keep plain files, tend to be limited in other ways: Papis is command-line only, KOReader is built for e-ink devices, and Foliate runs only on Linux ([Papis](https://github.com/papis/papis), [KOReader](https://github.com/koreader/koreader), [Foliate](https://johnfactotum.github.io/foliate/)).

## The reference-manager end: Zotero and friends

![The Hound of the Baskervilles open in Zotero 7's EPUB reader.](../../research/screenshots/zotero.webp)

*Zotero 7's EPUB reader, from the [Zotero blog](https://www.zotero.org/blog/zotero-7/).*

Zotero is the one I know best, and it is in good health. It is free, open source and run by a nonprofit, Digital Scholar ([zotero.org](https://www.zotero.org/)). It ships a release every one to four weeks. Version 10.0 came out on 17 August 2026 and had reached 10.0.10 by 4 December, with redesigned search, batch editing, undo and reflowable PDF reading ([changelog](https://www.zotero.org/support/changelog)). It is the only reference manager we could confirm reads and annotates EPUB, though we found no evidence either way for the others.

What people love about it is the browser connector, saving a paper by its identifier, the plugins for word processors, and that it is free and open ([forum](https://forums.zotero.org/discussion/112637/why-im-not-renewing)). Those are real strengths, and the connector in particular is hard to replace.

Its weak points come from a design where three things live in three places. Your metadata syncs free and without limit. Your files do not: you get 300 MB, then pay for storage. One user with about 7 GB said they had to buy the $120 plan, because nothing sits between 6 GB and unlimited ([forum](https://forums.zotero.org/discussion/124075)). Stored files sit in opaque folders. And your annotations sit in the database. Zotero says this keeps sync fast and free of conflicts, and it removed an option to store annotations inside the file after people lost data ([Zotero KB](https://www.zotero.org/support/kb/annotations_in_database)). One supported way out is to export a PDF with the annotations embedded. Zotero also warns that putting its data folder in a cloud-synced folder is "extremely likely to corrupt" the database ([sync docs](https://www.zotero.org/support/sync)).

It can also feel heavy. I find it so on my own Mac. The public evidence is anecdote: one forum thread reports about 2 GB with 20 PDFs open, and staff say Zotero 9 uses 20% less memory at startup ([forum](https://forums.zotero.org/discussion/comment/470070), [forum](https://forums.zotero.org/discussion/comment/511567)).

Plugins get you a long way towards "my folders, my Markdown". ZotMoov moves attachments into a folder you choose ([ZotMoov](https://github.com/wileyyugioh/zotmoov)), Better BibTeX gives stable citation keys ([BBT docs](https://retorque.re/zotero-better-bibtex/citing/)), and Better Notes syncs notes to Markdown files ([Better Notes](https://github.com/windingwind/zotero-better-notes)). What no plugin changes is that the annotations stay in the database. Even so, it is the strongest reference manager here.

The rest of the field, briefly:

- **Paperpile** is a web product with unlimited PDF storage in its cloud ([Paperpile](https://paperpile.com/pricing/)).
- **Mendeley**, Elsevier's tool, has stopped selling paid plans and retired its social features ([Elsevier FAQ](https://www.elsevier.support/mendeley/news/what-is-happening-to-mendeley-premium-and-how-do-the-changes-affect-me)).
- **EndNote** costs $275 once ([Clarivate](https://endnote.com/buy-a)).
- **JabRef** keeps your library as a single `.bib` text file with linked documents, which suits version control ([JabRef docs](https://docs.jabref.org/)).
- **Papis** keeps a readable YAML record per paper, from the command line ([Papis](https://github.com/papis/papis)).

## The reader end: calibre, Apple Books, Readest

**calibre** is the heavyweight. It is free, open source and still busy, with a release on 4 December 2026 ([repo](https://github.com/kovidgoyal/calibre)). Its bargain is that it owns the folder. It copies each book into its own author and title folders, keeps metadata in its own database, tells you not to add files by hand, and warns against running a sync tool alongside it ([calibre FAQ](https://manual.calibre-ebook.com/faq.html)). It does not sync between devices. Users on Hacker News call it powerful but clunky, dislike that they can't keep their own folder structure, and say it struggles past twenty thousand books ([HN](https://news.ycombinator.com/item?id=38989604), [HN](https://news.ycombinator.com/item?id=38995282), [HN](https://news.ycombinator.com/item?id=38988512)). To its credit, its viewer exports highlights to Markdown ([viewer manual](https://manual.calibre-ebook.com/viewer.html)).

**Apple Books** is the simple, beautiful default, and it is sealed. It syncs free through iCloud across Apple's devices, and it does that well. The pains in the first section all live here: the copy notice, no easy export, and highlights kept in its own files. It doesn't even create real PDF-standard highlights ([Readwise help](https://help.readwise.io/article/119-what-do-i-do-if-my-apple-books-highlights-arent-syncing-on-desktop)). But I want to be fair to it. Its restraint is the thing I admire most in this whole space. It shows you a book and very little else.

**Readest** is the surprise. It already does much of what I wanted. It is open source (AGPL), runs on Mac, Windows, Linux, iOS, Android and the web, and reads EPUB, PDF, MOBI, FB2, CBZ, TXT, HTML and Markdown ([README](https://github.com/readest/readest)). The project only started in October 2024 and it ships constantly: version 0.12.26 came out on 26 November 2026, and it has 27.3k stars on GitHub ([GitHub](https://github.com/readest/readest/releases)). App Store reviewers give it 4.5 stars and praise its typography controls ([App Store](https://apps.apple.com/us/app/readest-ebook-reader/id6738622779)).

![Readest's library with six sample books.](../../research/trials/readest-2026-12-12/library.jpg)

*Readest's library: a cover grid with search, import and view controls in one top bar.*

This is the one app we tried hands-on, first in its web app and then in the desktop app on my Mac. Here is what we saw:

- **It reads a folder in place.** Import from a folder has a "Read books in place" option. With it ticked, the book stayed where it was, and Readest kept only a small settings file of its own for it. The folder showed up as a group in the library. One catch: the import dialog skips files under 20 KB by default, without saying so.
- **A highlight inside a highlight works.** A second selection inside an existing highlight got the normal menu and was saved as its own note. This is exactly the thing I miss in Apple Books.
- **Copy is clean.** Copying a sentence put exactly that sentence on the clipboard, with no citation and no notice.
- **Export is good.** One menu item gives a Markdown page with the title, author, chapter headings, each highlight as a quote and the note beneath it. You can switch fields off, filter by colour, or supply your own template. Each highlight links back to the passage, but the link points at Readest.

![Readest's reader with a green highlight inside a yellow one and the notes list beside it.](../../research/trials/readest-2026-12-12/reader-nested-highlights.jpg)

*A green highlight inside a yellow one, with both listed in the notes sidebar.*

![The export dialog with Markdown source preview.](../../research/trials/readest-2026-12-12/export-markdown.jpg)

*Readest's export dialog: Markdown, plain text or JSON, with fields to switch off and a custom template.*

And here is what its documentation says it does, which we did not try:

- It reads Markdown books ([README](https://github.com/readest/readest)).
- It can keep a note for each book in an Obsidian vault, with the highlights inside, on desktop and Android but not iOS or the web ([sync docs](https://readest.com/docs/sync#obsidian)).
- It has phone apps for iOS and Android.
- It can sync to storage you own, such as WebDAV, Google Drive, iCloud Drive or S3, on a paid tier: $4.99 or $9.99 a month, or $19.99 once ([sync docs](https://readest.com/docs/sync#webdav), [pricing](https://readest.com/pricing)).

The docs also state two caveats worth knowing. Reading in place is not in the Mac App Store build. And deleting an in-place book from Readest also deletes the original file ([library docs](https://readest.com/docs/library#import)).

So why am I not simply using it? It comes down to taste. Watching it on my Mac, I found it overwhelming: the all-dancing, all-singing app. Every option is on show: the menu that appears when you select text has copy, highlight, note, search, dictionary, translate and read aloud, with three highlight styles and five colours, and the book menu mixes parallel reading, proofreading and pairing an audiobook with import and export. None of that is wrong, and plenty of people will love it. I don't mind a tool doing all those things. I just want far fewer choices on the screen.

## Side by side

Here is a cut-down comparison of the tools above. Prices are in US dollars as read on 12 December 2026.

| Tool | Platforms | Price | Sync | Where highlights live | Getting them out |
| --- | --- | --- | --- | --- | --- |
| [Zotero](https://www.zotero.org/) | Mac, Windows, Linux, iOS; Android in beta | Free; storage $20, $60 or $120 a year | Metadata free; files via Zotero storage or your own WebDAV | Its SQLite database | PDF with annotations embedded; Markdown notes via a plugin |
| [Paperpile](https://paperpile.com/pricing/) | Web, browser extension, iOS, Android | Monthly, billed yearly; half price for academics | Vendor cloud, unlimited PDFs | Vendor cloud | Not checked |
| [Mendeley](https://www.mendeley.com/reference-management/reference-manager) | Windows, Mac, Linux | Free; paid plans no longer sold | Vendor cloud, 2 GB free | Vendor cloud | Not checked |
| [calibre](https://github.com/kovidgoyal/calibre) | Mac, Windows, Linux | Free | None across devices | Its managed folder and database | Viewer exports Markdown |
| [Apple Books](https://support.apple.com/guide/books) | iPhone, iPad, Mac | Free | iCloud, Apple devices only | SQLite files in its app container | No bulk export; third-party tools read its files |
| [Readest](https://github.com/readest/readest) | Mac, Windows, Linux, iOS, Android, web | Free; $4.99 or $9.99 a month; $19.99 once | Readest account; your own storage on paid tiers | Its own library entries | Markdown, text or JSON, custom templates; Obsidian note per book |
| [Koodo Reader](https://koodoreader.com/) | Mac, Windows, Linux, iOS, Android, web | Free; Pro price not found | Backup to OneDrive, Google Drive, Dropbox, WebDAV and more | Its own library | Not checked |
| [KOReader](https://github.com/koreader/koreader) | E-ink devices, Android, Linux, Mac | Free | Reading position only | A sidecar file per book | The sidecar file |
| [BookFusion](https://www.bookfusion.com/pricing) | Web, Windows, iOS, Android | Free for 10 books; $18.99 to $95.99 a year | Vendor cloud | Vendor cloud | Exports highlights, per its help pages |
| [Readwise Reader](https://readwise.io/pricing) | Web, Mac, Windows, iOS, Android | $9.99 a month billed yearly | Vendor cloud | Vendor cloud | An official MCP server lets AI tools search and export them |
| Obsidian with [PDF++](https://ryotaushio.github.io/obsidian-pdf-plus/backlink-highlighting-basics.html) | Not checked | Not checked | Whatever syncs your vault | Links in your own Markdown notes | Already plain files |

## The outer rings, briefly

Around the two camps sit tools that do one part of the job.

PDF annotation apps differ mainly on where your note lives. Highlights writes standard PDF annotations into the file itself, so any PDF reader can see them ([Highlights](https://highlightsapp.net)). Skim keeps notes in macOS file attributes, which can be lost when you email or archive the file ([Skim manual](https://skim-app.sourceforge.io/manual/SkimHelp_37.html)). PDF Expert runs up to EUR 84.99 a year ([PDF Expert](https://pdfexpert.com/pricing)).

Read-later services such as Readwise Reader and Instapaper ($59.99 a year) keep everything in their cloud ([Instapaper](https://www.instapaper.com/premium)).

Note tools are where plain files win. Obsidian with the PDF++ plugin stores each highlight as a link in a Markdown note. It has 924,030 downloads, but no release since August 2025, and it relies on private Obsidian interfaces ([stats](https://raw.githubusercontent.com/obsidianmd/obsidian-releases/master/community-plugin-stats.json), [releases](https://github.com/RyotaUshio/obsidian-pdf-plus/releases), [PDF++ docs](https://ryotaushio.github.io/obsidian-pdf-plus/backlink-highlighting-basics.html)).

AI research tools like NotebookLM hold a working set of sources in Google's cloud and answer questions about them ([Google support](https://support.google.com/notebooklm/answer/16213268?hl=en)). Most of these sit on top of a library kept somewhere else; there are already several community tools that let an AI agent read a Zotero library ([zotero-mcp](https://github.com/54yyyu/zotero-mcp)). They surround the two camps rather than replace them.

## Apps that came and went

I guessed there had been many apps over the years. There have, and how they ended is instructive.

- **Papers** was bought by ReadCube in 2016; its Mac app ended in 2018, and it was folded into ReadCube on 31 July 2026 ([Wikipedia](https://en.wikipedia.org/wiki/Papers_(software))).
- **Connotea**, a publisher's cloud service, closed in March 2013 ([Wikipedia](https://en.wikipedia.org/wiki/Connotea)).
- **CiteULike** ceased in March 2019 ([Wikipedia](https://en.wikipedia.org/wiki/CiteULike)).
- **Stanza**, an iPhone reader, was left without updates after Amazon bought its maker ([Liliputing](https://liliputing.com/stanza-returns-from-the-dead-best-ebook-app-for-ios-5/)).
- **Marvin** was reported broken on iOS 16 and unavailable in Europe by 2023, with no official word ([MetaFilter](https://ask.metafilter.com/375791/I-need-a-good-epub-app-for-iOS)).
- **Omnivore** closed in November 2024 with about two weeks' notice when its team joined ElevenLabs ([Seth Larson](https://buttondown.com/sethmlarson/archive/omnivore-is-shutting-down-soon-migrate-data-and)).
- **Pocket** became unavailable from 8 July 2025, with data queued for deletion that November ([Mozilla](https://support.mozilla.org/en-US/kb/future-of-pocket)).
- **Mendeley** still ships, but it has been retreating slowly: mobile apps ended in 2021, social features in 2025 and paid plans in 2026 ([Wikipedia](https://en.wikipedia.org/wiki/Mendeley)).

Hosted services end when the owner changes its mind, and they take your data with them unless you export in time. Open-source tools rarely end, but they go quiet when a maintainer stops: Foliate's last release was April 2025, and PDF++'s was August 2025 ([Foliate](https://github.com/johnfactotum/foliate/releases)).

The lesson: prefer tools whose data you can read without them. If the app goes, the books and the notes should still be there, in a form you can open.

## What I'm doing about it

Looking across all of this, the features I want exist. They are just spread across different tools. Readest comes closest as a reader: in-place folders, nested highlights, clean copy, Markdown out. Zotero is still the strongest library for papers. Apple Books has the restraint.

What I want is the combination with the restraint kept. Simple but powerful, an Apple approach: a better iBooks. Few options, and none of them up front; if you need to do something unusual you can, but it stays out of the way. My notes as plain Markdown beside the books, as the record itself rather than an export. And a way to bring my Zotero library across, so I can stop paying for storage. When I borrow a feature from a fuller app, I want to borrow what it achieves and leave the extra choices behind.

So I have started building one for myself. Leafdesk is my own prototype: a Mac reader that opens books and papers where they already sit and keeps every note as Markdown beside the book, with a Zotero import. It is built for my use first, it is rough, and I am not promising anything about where it goes. If you are curious, it is [here](../../site/index.md) (TODO: final link).
