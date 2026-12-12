# Ebook library managers and EPUB/PDF readers, landscape as of 2026-12-12

Method note: GitHub stars and releases were read from the GitHub API on 2026-12-12. Prices were read from vendor pages on 2026-12-12 unless stated. Anything marked UNVERIFIED could not be confirmed from a fetched source. Reddit and Apple Support Community pages could not be fetched directly (Apple redirects to support.apple.com), so user-voice claims come from search-result summaries of those threads and are flagged as such. No direct quotes are used except short labelled ones.

## 1. Which tools keep files in place versus import a copy into a managed library?

### Takeaway
Calibre, Calibre-Web, Calibre-Web-Automated (CWA) and BookLore/Grimmory own a managed library layout and copy files in. Readest and Koodo sync or hold their own library copy. Kavita and Komga are server scanners that read an existing folder tree, but whether they leave files untouched is not stated on their sites. No tool found does true index-in-place on a Mac desktop with a polished reader.

### Cited Findings
- calibre copies each added book into a library folder in author/title subfolders, warns not to add files manually ("may be automatically deleted"), keeps metadata in `metadata.db` (SQLite) at the library root, and appends the database id to each title folder — [calibre FAQ](https://manual.calibre-ebook.com/faq.html)
- calibre says not to put a library on a networked drive, not to run a sync tool and calibre at the same time, and that Google Drive will cause data loss — [calibre FAQ](https://manual.calibre-ebook.com/faq.html)
- calibre latest release v9.20.0 on 2026-12-04; 26.7k stars; GPL-3.0 — [GitHub API](https://api.github.com/repos/kovidgoyal/calibre), [repo](https://github.com/kovidgoyal/calibre)
- Calibre-Web: 18.7k stars, GPL-3.0, latest 0.6.27 on 2026-08-08 (slower cadence than calibre) — [GitHub API](https://api.github.com/repos/janeczku/calibre-web)
- CWA is a Docker app on top of Calibre-Web: you bind a folder holding a calibre library (`metadata.db` plus files), one library per instance; adds auto-ingest of 27 formats with conversion, writes cover/metadata changes into the book files, duplicate detection, Magic Shelves, Kobo sync and KOReader sync (KOSync endpoint). Licence not stated in the README I read — [CWA README](https://raw.githubusercontent.com/crocodilestick/Calibre-Web-Automated/main/README.md)
- CWA ingest folder: files are deleted after processing (stated in a fork's README for the same Docker layout) — [fork README via search](https://github.com/jmarmstrong1207/Calibre-Web-Auto)
- Kavita: free, open source (GPL-3.0, 12.3k stars, latest v0.9.1.4 on 2026-09-02); EPUB, PDF, comics; folder watching imports new files; annotations/highlights shareable between users and exportable to Obsidian — [Kavita site](https://www.kavitareader.com/), [GitHub API](https://api.github.com/repos/Kareadita/Kavita)
- Komga: MIT, 6.9k stars, latest 1.30.3 on 2026-12-08; organises CBZ, CBR, PDF and EPUB; OPDS — [Komga site](https://komga.org/), [GitHub API](https://api.github.com/repos/gotson/komga)
- Audiobookshelf: GPL-3.0, 15.3k stars, v2.38.0 on 2026-11-17; the site names audiobooks and podcasts; ebook handling not confirmed from the site fetched — [site](https://www.audiobookshelf.org/), [GitHub API](https://api.github.com/repos/advplyr/audiobookshelf)
- Stump: MIT, 2.8k stars, v0.1.14 on 2026-11-18 (pre-1.0); site fetch gave no feature detail — [GitHub API](https://api.github.com/repos/stumpapp/stump), [site](https://www.stumpapp.dev/)
- BookLore: v2.4.0 on 2026-09-19, 1.4k stars, AGPL-3.0 on the repo today. Controversy reported by Notebookcheck (published 2026-05-02, updated 2026-10-05): claims of heavy vibe-coding, a rumoured AGPL-to-BSL switch, telemetry sent when disabled, a paywalled multi-download feature. Community fork Grimmory: 4.9k stars, AGPL-3.0, v3.6.0 on 2026-12-12, adds audiobooks, Kobo/OPDS/KOReader sync, watched "BookDrop" folder — [Notebookcheck](https://www.notebookcheck.net/Booklore-The-Plex-of-self-hosted-e-book-libraries-sparks-licensing-controversy-and-community-backlash.1287933.0.html), [Grimmory README](https://raw.githubusercontent.com/grimmory-tools/grimmory/main/README.md), [GitHub API](https://api.github.com/repos/grimmory-tools/grimmory)
- Sources disagree on BookLore's removal and return: search summaries say the maintainer took the repo down and later it reappeared; the exact sequence is unverified — [Proxmox scripts discussion](https://github.com/community-scripts/ProxmoxVE/discussions/13155)
- Mac-native alternatives surfaced: BookShelves (imports a calibre folder but copies books into its own library, per one MobileRead poster), calibread (MIT, reads an existing calibre library without modifying it, built March 2026), Citadel (free, open source, calibre-compatible), BiblioFuse (free, iPhone/iPad/Mac) — [MobileRead](https://www.mobileread.com/forums/showthread.php?p=4574478), [calibread](https://awesome.ecosyste.ms/projects/github.com%2Fjoulev%2Fcalibread), [AlternativeTo](https://alternativeto.net/software/calibre/?platform=mac), [App Store](https://apps.apple.com/app/id6758330093)
- Eagle (design asset manager, the file-scouting reference): one-time licence, 30-day trial, macOS and Windows; the page does not say whether files are referenced or copied and shows no dollar price; library can live in a cloud-synced folder — [Eagle](https://en.eagle.cool/)
- Readest: the README does not say whether import copies files. Plugin docs show the local store is JSON (`library.json`, per-book `config.json`, `cover.png`) — [Readest README](https://raw.githubusercontent.com/readest/readest/main/README.md), [Obsidian plugin README](https://raw.githubusercontent.com/polybjorn/obsidian-readest-highlights/master/README.md)
- Foliate keeps progress, bookmarks and annotations in plain JSON files — [Foliate site](https://johnfactotum.github.io/foliate/)

### Inferences
- Plain-file sidecars (Foliate JSON, Readest JSON) are the closest existing model to a files-first library; calibre's rigid layout is the thing users flee.
- A Mac app that indexes in place and writes nothing into the user's folders appears to be an open gap; calibread is the nearest but is a reader of a calibre library.

### Gaps
- Whether Kavita, Komga and Stump modify source files: not stated on fetched pages.
- Alfa and "Book Tracker" style apps: the search returned nothing for "Alfa"; UNVERIFIED.
- Eagle's price and storage model: pricing page returned 404.

## 2. Sync of reading position and highlights, cost, and bring-your-own storage

### Takeaway
Readest is the only cross-platform open-source reader found that syncs files, progress, notes and bookmarks and offers bring-your-own storage (WebDAV, Google Drive, OneDrive, iCloud Drive, S3) behind a one-time $19.99 unlock. Apple Books syncs via iCloud for free but only inside Apple's ecosystem. Koodo offers many backends. KOReader syncs progress only through its own protocol.

### Cited Findings
- Readest syncs book files, progress, notes and bookmarks across platforms, plus progress/notes with KOReader devices — [GitHub README](https://github.com/readest/readest)
- Readest bring-your-own storage (WebDAV, Google Drive, OneDrive, iCloud Drive, S3-compatible) is part of the $19.99 lifetime "Full Customization" unlock — [Readest pricing](https://readest.com/pricing)
- Readest sync caveats: sync can take minutes, no simple way to remove a book from the cloud, a reviewer wanted their own cloud instead of the 500 MB free tier; early Reddit replies said the backend is Supabase — [Make Tech Easier](https://maketecheasier.com/readest-ebook-reader/), [App Store](https://apps.apple.com/ca/app/id6738622779), [r/ereader mirror](https://reddit.zackpollard.pro/r/ereader/comments/1i1b56d/readest_a_modern_ebook_reader_application_with)
- Koodo Reader syncs library, progress, bookmarks, shelves, highlights and notes; backup to OneDrive, Google Drive, Dropbox, WebDAV, SFTP and object storage; AGPL-3.0, 29.1k stars, v2.4.9 on 2026-11-28; Free and Pro tiers, Pro price not on the fetched page — [Koodo](https://koodoreader.com/), [GitHub API](https://api.github.com/repos/koodo-reader/koodo-reader)
- KOReader progress sync: account created via the plugin, auto-sync on open/close, default exact-file match (binary), file names and content not sent, both devices need their own copy; AGPL-3.0, 31.8k stars, v2026.07.1 on 2026-08-01 — [KOReader wiki](https://github.com/koreader/koreader/wiki/Progress-sync), [GitHub API](https://api.github.com/repos/koreader/koreader)
- Yomu: free to download, iCloud Cloud Library (books and annotations) is a Pro feature, same Apple ID required; Mac needs macOS 14+; 4.8 stars from 1.7K ratings; v3.21.1 on "Nov 2" (year not shown) — [App Store](https://apps.apple.com/us/app/yomu-ebook-reader/id562211012)
- BookFusion: sync of progress, bookmarks and highlights on all tiers including free; web, iOS, Android — [BookFusion pricing](https://www.bookfusion.com/pricing)
- Google Play Books: upload EPUB/PDF from Android or email; bookmarks, highlights and notes work with PDFs uploaded after 2026-01-20 — [Google help](https://support.google.com/googleplay/answer/11012086?hl=en)
- Apple Books Mac: imported PDFs/EPUBs sometimes fail to upload to iCloud from the Mac (user thread); a macOS/iPadOS 26 PDF sync bug with community fixes (`killall bird`, re-sign-in); a 2024 report says Books re-enables sync when opened — [thread 1](https://discussions.apple.com/thread/255055281), [thread 2](https://discussions.apple.com/thread/256322290), search summary only
- Kindle: Send to Kindle apps for Windows and Mac added EPUB in December 2022; web uploader limit 200 MB per file — [the-ebook-reader](https://blog.the-ebook-reader.com/2022/12/20/send-to-kindle-apps-for-pc-and-mac-now-support-epub/)
- calibre viewer can sync highlights only with the Content server's in-browser viewer, via a username setting; cross-device sync otherwise not described — [calibre viewer manual](https://manual.calibre-ebook.com/viewer.html)

### Inferences
- Price of own-storage sync is a one-time $19.99 at Readest versus a $4.99-$9.99/month subscription for hosted storage; this is a strong pricing reference for a files-first app.

### Gaps
- Whether Apple Books specifically re-downloads iCloud books that the user already has locally on the Mac: I found no thread that matches the exact symptom; the nearest are sync-failure threads above. UNVERIFIED as a general behaviour.
- Koodo Pro price: not on the fetched page.

## 3. How highlights get out of each tool

### Takeaway
Apple Books has no good bulk export and appends an excerpt/copyright notice to copied text. Calibre exports to Markdown. Readest has a template-based export and community Obsidian plugins. Kindle caps exports for copyright reasons. Kobo and Apple Books rely on third-party tools reading local databases.

### Cited Findings
- Apple Books (user threads, 2022-2025): users report that up to iOS 16 you could select all highlights and email them, and since then export is one highlight at a time; on Mac there is no obvious export — [Apple thread 254205334](https://discussions.apple.com/thread/254205334), [thread 255117680](https://discussions.apple.com/thread/255117680), [thread 254333444](https://discussions.apple.com/thread/254333444)
- Copied text carries an "Excerpt From ... may be protected by copyright" notice plus a store link; stripping it needs Find and Replace; one MacRumors reply guesses it is a publisher licensing requirement; a separate thread reports only the first 199 words of a selection reach the clipboard — [Apple thread 254205334 p2](https://discussions.apple.com/thread/254205334?page=2), [MacRumors](https://forums.macrumors.com/threads/disable-apple-tagging-in-books.2292069), [Apple thread 254940415](https://discussions.apple.com/thread/254940415)
- Workarounds: drag highlights into Notes on Mac, Klib app (page numbers lost, notice still has to be stripped), BookFusion and Zotero (PDF) suggested by users — [Apple thread 255154721](https://discussions.apple.com/thread/255154721), search summary
- Apple Books annotation databases live at `~/Library/Containers/com.apple.iBooksX/Data/Documents/BKLibrary/*.sqlite` and `.../AEAnnotation/*.sqlite`; the open-source tool notate (MIT, 0 stars when fetched) exports them to Markdown/Obsidian but cannot see books only in iCloud — [notate](https://github.com/ebinjosey/notate)
- Obsidian plugins for Apple Books: ibook, Apple Books Highlights, Apple Books - Import Highlights; Readwise has a Mac tool and an email route from iOS, and says Apple Books creates no real highlights on PDFs — [Obsidian community](https://community.obsidian.md/plugins/apple-books-import-highlights), [Readwise docs](https://docs.readwise.io/readwise/docs/importing-highlights/apple-books)
- calibre: viewer highlights panel has an export; the Annotation Browser offers "Export all selected" to Markdown with location links; chapter-title bug reported; viewer docs do not say whether highlights are in `metadata.db`; a Zotero forum post claims a copy sits in `metadata.opf` as JSON (third-party, unverified) — [Launchpad bug](https://bugs.launchpad.net/calibre/+bug/2039336), [calibre viewer manual](https://manual.calibre-ebook.com/viewer.html), [Zotero forum](https://forums.zotero.org/discussion/comment/474501)
- Readest: community plugins Readest Highlights (about 5,500 downloads, reads local JSON, one note per book), Readest Template Sync (uses Readest's Nunjucks export template), Readest Web Highlights (unofficial cloud API). Highlights from other devices arrive only after opening the book locally. Readest's own pages claim integrations with Readwise, Notion, Calibre (OPDS) and Audiobookshelf — [Obsidian plugin page](https://community.obsidian.md/plugins/readest-highlights), [Readest site](https://readest.com/#pricing)
- Kavita: annotations exportable to Obsidian — [Kavita](https://www.kavitareader.com/)
- Yomu: export books with annotations as text, Markdown or JSON — [App Store](https://apps.apple.com/us/app/yomu-ebook-reader/id562211012)
- Thorium: lists export/import of annotations (format not named) — [Thorium](https://thorium.edrlab.org/en/)
- Kindle: Readwise says publishers force a copyright export limit, typically about 10-20% (third-party figures range from 1% to 20%); Notebook page can show fewer highlights than marked; Kindle Mac app exports HTML — [Readwise help](https://help.readwise.io/article/47-why-are-my-kindle-highlights-truncated-ellipses), [Readwise docs](https://docs.readwise.io/readwise/docs/importing-highlights/kindle), [flaviocopes](https://flaviocopes.com/apps/tutorials/export-kindle-highlights-mac/)
- Kobo: official PDF export of annotations; third-party Obsidian plugin reads the Kobo Desktop SQLite; October app sends sideloaded-book highlights to Readwise — [Kobo help](https://help.kobo.com/hc/en-us/articles/29991333812631-Export-annotations-from-your-books), [October](https://www.Github.com/marcus-crane/october)

### Inferences
- Every tool that stores highlights as local JSON/SQLite gets an Obsidian plugin within a year; a files-first app should keep annotations in an open sidecar format.

### Gaps
- Direct Apple Support text could not be fetched; the Apple claims rest on search summaries of the threads.
- Official Apple documentation of the excerpt notice: none found.

## 4. Which read Markdown as a book format?

### Takeaway
Only Readest lists Markdown among supported formats among the tools checked.

### Cited Findings
- Readest supports EPUB, PDF, MOBI, KF8/AZW3, FB2, CBZ, TXT, HTML and MD — [Readest README](https://raw.githubusercontent.com/readest/readest/main/README.md)
- Foliate and Thorium list no Markdown (Foliate: EPUB, Mobipocket, Kindle, FB2, CBZ, PDF) — [Foliate](https://johnfactotum.github.io/foliate/)

### Gaps
- Markdown support in Koodo, KOReader, calibre viewer: not verified.

## 5. Praise and complaints (beauty, clunk)

### Cited Findings
- calibre: 2014 HN commenter said the giant toolbar is nearly useless and preferences need work; Linux Magazine called the 1.0 interface a triumph of features over design; MobileRead users call it dated and busy; defenders say the consistency and effectiveness outweigh looks — [HN 8213997](https://news.ycombinator.com/item?id=8213997), [Linux Magazine](https://www.linux-magazine.com/Online/Blogs/Off-the-Beat-Bruce-Byfield-s-Blog/caliber-a-battleground-for-function-versus-form), search summary
- Readest: App Store 4.5 from 226 ratings; reviewers praise KOReader sync, Calibre/OPDS, typography control and not offloading books to cloud; a Make Tech Easier review notes occasional slow loading — [App Store](https://apps.apple.com/us/app/readest-ebook-reader/id6738622779), [Make Tech Easier](https://maketecheasier.com/readest-ebook-reader/)
- Apple Books: Bubbles calls it "a storefront that happens to read ebooks" (short quote from a summary of the post) — [Bubbles](https://bubbles.town/entry/44742591)
- Marvin 3 users cite Readest as a replacement — [MobileRead](https://www.mobileread.com/forums/showthread.php?p=4321991)
- Thorium: praised for accessibility (dyslexia, screen reader), not for polish — [Thorium](https://thorium.edrlab.org/en/)
- Foliate: Linux-only (GTK); last release 3.3.0 on 2025-04-01, last push 2026-04-08 — [GitHub API](https://api.github.com/repos/johnfactotum/foliate)

### Gaps
- Direct Reddit threads (r/ebooks, r/Calibre, r/selfhosted) could not be fetched; two r/ereader and r/macapps mirrors from early 2025 were only seen in search results.

## 6. Tool fact table

| Tool | Platforms | Data lives | Licence | Latest release / activity | Source |
|---|---|---|---|---|---|
| calibre | Mac, Win, Linux | Own managed folder + metadata.db | GPL-3.0 | v9.20.0, 2026-12-04, 26.7k stars | [repo](https://github.com/kovidgoyal/calibre) |
| Calibre-Web | Docker/web | An existing calibre library | GPL-3.0 | 0.6.27, 2026-08-08, 18.7k | [API](https://api.github.com/repos/janeczku/calibre-web) |
| CWA | Docker/web | Calibre library + ingest folder | not stated | not retrieved (repo API rate-limited) | [README](https://raw.githubusercontent.com/crocodilestick/Calibre-Web-Automated/main/README.md) |
| Kavita | Docker/web | Folder scan | GPL-3.0 | v0.9.1.4, 2026-09-02, 12.3k | [site](https://www.kavitareader.com/) |
| Komga | Docker/web | Folder scan | MIT | 1.30.3, 2026-12-08, 6.9k | [site](https://komga.org/) |
| BookLore | Docker/web | Server library | AGPL-3.0 | v2.4.0, 2026-09-19, 1.4k | [API](https://api.github.com/repos/booklore-app/booklore) |
| Grimmory | Docker/web | Server library | AGPL-3.0 | v3.6.0, 2026-12-12, 4.9k | [README](https://raw.githubusercontent.com/grimmory-tools/grimmory/main/README.md) |
| Audiobookshelf | Docker/web, Android, iOS beta | Folder library | GPL-3.0 | v2.38.0, 2026-11-17, 15.3k | [site](https://www.audiobookshelf.org/) |
| Stump | Docker/web | Folder scan | MIT | v0.1.14, 2026-11-18, 2.8k | [API](https://api.github.com/repos/stumpapp/stump) |
| Readest | Mac, Win, Linux, iOS, Android, web | Local JSON + optional cloud | AGPL-3.0 | v0.12.26, 2026-11-26, 27.3k | [repo](https://github.com/readest/readest) |
| Koodo Reader | Mac, Win, Linux, iOS, Android, web | Own library + cloud backup | AGPL-3.0 | v2.4.9, 2026-11-28, 29.1k | [repo](https://github.com/koodo-reader/koodo-reader) |
| KOReader | e-ink, Android, Linux, Mac | Sidecar files per book | AGPL-3.0 | v2026.07.1, 2026-08-01, 31.8k | [repo](https://github.com/koreader/koreader) |
| Thorium Reader | Mac, Win, Linux | Own library (copy behaviour UNVERIFIED) | BSD-3-Clause per repo | v3.5.1, 2026-09-02, 3.0k | [repo](https://github.com/edrlab/thorium-reader) |
| Foliate | Linux | JSON sidecars | GPL-3.0 | 3.3.0, 2025-04-01, 8.9k | [site](https://johnfactotum.github.io/foliate/) |
| Anx Reader | Android, iOS, Mac, Win, Linux | Own library | GPL-3.0 (disputed vs MIT) | not retrieved | [repo](https://github.com/Anxcye/anx-reader) |
| Apple Books | iOS, iPadOS, macOS | Apple library + iCloud | closed | n/a | [Apple guide](https://support.apple.com/guide/books) |
| Yomu | iOS, iPadOS, macOS 14+ | iCloud (Pro) | closed | v3.21.1, "Nov 2" | [App Store](https://apps.apple.com/us/app/yomu-ebook-reader/id562211012) |

Screenshots (official): Readest, `https://github.com/readest/readest/raw/main/data/screenshots/annotations.png` on the GitHub README; Foliate, `https://johnfactotum.github.io/foliate/screenshot.webp` on the Foliate home page; Eagle, `https://en.eagle.cool/page-assets/pages/home/media/home-feature-eagle.webp?v=a923fb290ff2d181` on the Eagle home page. Kavita, Komga, Thorium (illustrations only), Yomu, Apple Books: no usable screenshot URL found; UNVERIFIED.

## 7. Pricing table (USD, checked 2026-12-12)

| Tool | Price | Source |
|---|---|---|
| calibre, Calibre-Web, Kavita, Komga, Stump, Grimmory, Audiobookshelf, Foliate, KOReader, Thorium | Free, open source | repos above |
| Kavita+ | $4/month (first month $2 with code FIRSTTIME) | [Kavita](https://www.kavitareader.com/) |
| Readest Free | $0, 500 MB cloud, 3 devices | [pricing](https://readest.com/pricing) |
| Readest Plus / Pro | $4.99 / $9.99 per month, 5 GB / 20 GB | [pricing](https://readest.com/pricing) |
| Readest lifetime | Full Customization $19.99; storage packs $9.99 (1 GB) to $49.99 (10 GB); 1-year Pro gift card $99.99 | [pricing](https://readest.com/pricing), [App Store](https://apps.apple.com/us/app/readest-ebook-reader/id6738622779) |
| BookFusion | Free (10 books); Casual $1.99/mo ($18.99/yr); Advanced $4.99/mo ($47.99/yr); Power $9.99/mo ($95.99/yr); page shows higher "early-adopter" figures too, which is ambiguous | [BookFusion](https://www.bookfusion.com/pricing) |
| Yomu Pro | $7.99, or Karma $12.99 (other listings show different amounts) | [App Store](https://apps.apple.com/us/app/yomu-ebook-reader/id562211012) |
| Moon+ Reader Pro | about $5.99 (2026 third-party guide), regional | [guide](https://savedelete.com/article/best-mobile-ebook-manager/) |
| Librera PRO | $5.99 on Google Play (via search summary) | [Google Play](https://play.google.com/store/apps/developer?id=Librera) |
| ReadEra | Free, no ads, per one comparison | [androidayuda](https://androidayuda.com/aplicaciones/listas/librera-vs-moon-reader-vs-readera-la-comparativa-definitiva-para-leer-en-android/) |
| Eagle | One-time, 30-day trial; amount not retrieved | [Eagle](https://en.eagle.cool/) |
| Koodo Pro, Apple Books, Kindle apps, Kobo, Google Play Books, Lithium, Clearview, Sumatra, Alfa | UNVERIFIED (not retrieved) | none |

Growth signals: Readest has 27.3k stars after launching in early 2025 (earliest Reddit posts seen: January and February 2025) — [GitHub API](https://api.github.com/repos/readest/readest), [r/macapps mirror](https://reddit.birdcat.cafe/r/macapps/comments/1iyv958/introducing_readest_a_free_and_modern_ebook/mflpbo8/?context=3). Readest's App Store developer is Bilingify LLC; ranked #194 in free Books on the fetch date; repo AGPL and App Store listing versions both 0.12.26 — [App Store](https://apps.apple.com/us/app/readest-ebook-reader/id6738622779). Readest roadmap: AI summaries and reading stats in progress, handwriting annotation planned — [README](https://raw.githubusercontent.com/readest/readest/main/README.md).

## 8. Short history of dead or faded apps

### Cited Findings
- iBooks became Apple Books with iOS 12 in September 2018 (announced at WWDC June 2018); the library and purchase UI were reorganised and a Reading Now tab replaced most tabs — [Engadget](https://www.engadget.com/2018/06/04/apple-books-replaces-ibooks-ios-12/), [TidBITS](https://tidbits.com/2018/09/21/inside-ios-12-there-is-no-i-in-books/)
- Stanza: listed as discontinued, site and apps no longer available; a 2011 Liliputing post said its maker had been acquired by Amazon and the app had not been updated since February; exact shutdown date not found — [AlternativeTo](https://alternativeto.net/software/stanza-reader/), [Liliputing](https://liliputing.com/stanza-returns-from-the-dead-best-ebook-app-for-ios-5/)
- Marvin: reported broken on iOS 16 (MobileRead, May 2023) and no longer downloadable in Europe (MetaFilter, October 2023); no official end-of-life statement found; Marvin 3 launched 2016 — [MetaFilter](https://ask.metafilter.com/375791/I-need-a-good-epub-app-for-iOS), [TeleRead](https://teleread.org/2016/06/21/appstafarian-releases-marvin-3-a-worthy-successor-to-both-marvin-and-gerty-teleread-news-e-books-publishing-tech-and-beyond/)
- Adobe Digital Editions: Adobe's ebook platform (ADE, Content Server, Reader Mobile SDK) is now handled by Wipro Engineering Connected Services (formerly HARMAN Digital); ADEPT is the most common EPUB/PDF DRM incl. library loans — [Adobe](https://www.adobe.com/solutions/ebook.html), [Wikipedia](https://en.wikipedia.com/wiki/Adobe_Digital_Editions)
- Lucidor: marked discontinued on AlternativeTo and needs Pale Moon — [AlternativeTo](https://alternativeto.net/software/stanza-reader/)
- Aldiko and Bluefire: listed by Adobe as white-label partners (undated); no confirmation found that either is discontinued — [Adobe](https://www.adobe.com/solutions/ebook.html)
- Calibre-Web-fork lineage: BookLore collapse and Grimmory fork in 2026 (above)

### Gaps
- Bookari, FBReader and Lithium histories: no source found. UNVERIFIED.
- Dates of Stanza, Lucidor shutdowns: not found.

## 9. Summary pointers for Leafdesk

- Gap: no Mac-native, open-source, files-first library that reads EPUB, PDF and Markdown with sidecar annotations; Readest is the nearest reader but it is not an in-place library and Markdown handling is undocumented.
- Pain points to design against: calibre's imposed layout and UI age, Apple Books' excerpt notice, no bulk export and iCloud quirks, Kindle export caps, and pay-walled own-storage sync.
- Pricing anchor: Readest's $19.99 one-time own-storage unlock.
