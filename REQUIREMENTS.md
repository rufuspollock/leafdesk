# Leafdesk product requirements

These are Rufus’s product requirements and open decisions. The [vision](VISION.md) is the short statement of what the product is and is not; this document holds the detail behind it. It was first captured on 10 December 2026 and revised the same day after the vision work, from [Rufus’s own notes](docs/notes/2026-12-10-rufus-what-i-want.md). Rufus approved the vision, story and roadmap on 10 December 2026. Where an older requirement below conflicts with the vision, the vision wins. The [roadmap](ROADMAP.md) orders the work, [docs/brand.md](docs/brand.md) covers name and voice, the [prototype guide](PRODUCT.md) describes what the current app does, and Beads tracks tasks. Update this document when the intended product changes.

The original [annotated library planning note](https://github.com/rufuspollock/planning/blob/main/ideas/epub-pdf-to-markdown-annotated-library.md) traces this project to the earlier digital library and unified reader ideas. Retain PDF page numbers in exported excerpts, support cross-page selection where possible and keep private sharing of selected texts with commentary as a later idea.

## Who and what comes first

Build for Rufus first: someone with thousands of EPUBs and PDFs across folders who writes in Obsidian, keeps work in Git and researches with AI. The goal is to replace his Zotero with something light, beautiful and his to change. It is not being shaped for a market. The library, indexed in place, is the centre; reading and annotating are how it is used. Beauty, speed and ownership of files take priority over adding formats or integrations.

Being different from existing tools is not a goal (Rufus, 12 December 2026): "I'm not trying to create something different from Readest. I don't mind being exactly the same as Readest right now." He has used Readest and finds it not very beautiful or elegant. The [landscape research](docs/research/landscape.md) is a survey of what is out there, not a search for separate ground.

Simple before complete (Rufus, 13 December 2026, after watching Readest): Readest is "the all-dancing, all-singing app" and felt overwhelming, with too many choices. Leafdesk should be the opposite: "simple but powerful", an Apple approach, "a better iBooks". Do not show every option, certainly not up front; less common things may be possible but stay out of the way. When a feature is borrowed from a fuller app, borrow the outcome and leave the extra choices behind.

## Replacing Zotero

- Bulk import a Zotero library: items, attached files, collections and annotations. After import nothing should require Zotero to be installed. Built as `leafdesk zotero-import` ([how it works](docs/zotero-import.md)). Rufus does not want to click through Zotero to make it download files, so the import fetches the ones Zotero keeps online straight from Zotero's servers.
- Work on files where they are. Opening or annotating a book must never require copying it into the app. Rufus should be able to open the shared Life Itself library folder and work there.
- Scout the machine for every EPUB and PDF, index them and detect duplicates, without moving, renaming or restructuring anything. Eagle and DataDeck’s file scouting are the reference.
- Offer a default home for works that have no other place, following a documented library-folder pattern: Markdown records and notes in a Git repository, large files pushed to storage the reader owns (Cloudflare R2 first, Git LFS as an option). No paid storage and no app account.
- Fill in bibliographic details automatically when a work is added, by lookup and by AI. Never ask for them in a form. Corrections are possible but optional.
- Stay light. Zotero idles above a gigabyte of memory; that is the thing to beat.
- Keep a Markdown extraction of each book where useful. A few thousand books as Markdown fit comfortably in one Git repository.
- Unified text, the long aim: citations and footnotes that refer to another work in the library open that work. Prefer features that link texts, notes and books to each other.
- The app complements Obsidian and AI tools. Notes and records are Markdown those tools can open directly; nothing is locked inside the app.
- Rufus must be able to customise the look and behaviour himself.
- Publishing a library as a website is wanted later and is a separate matter.
- This is a personal first step towards unified text: the texts Rufus has, and in time the world's open and public-domain texts, at his fingertips and interconnected.
- Libraries can be many and small. A significant piece of research gets its own library, which must be quick to build and work with the surrounding tooling.
- Markdown books are first-class, and Rufus would like a standard for books as Markdown files, moving away from EPUB. Converting EPUB to Markdown is routine because Markdown is far more usable by AI and other tools.
- Files dropped on the app go somewhere plain and transparent (Rufus's example: a `.leafdesk/` folder), and may need syncing between machines.

## Reading and annotation

- Open a DRM-free EPUB from disk, Finder, drag-and-drop or the CLI. Preserve chapter order, emphasis, links and illustrations. Start reading without converting the book.
- Read PDFs as papers. Preserve their original page layout where the renderer supports it. Keep exact passage annotations on text-backed pages and make the limits of scans explicit.
- Read and annotate standalone Markdown and books made of Markdown chapters. Recognize an existing chapter manifest such as mdBook’s `SUMMARY.md`. A predictable filename order suffices for loose chapter folders.
- Give readers a visible font-size control and selectable visual themes. DataDeck draws on the actual DataDeck design and type system. Serif offers a more bookish page. Switching should preserve the current passage, including an in-progress note.
- Highlight arbitrary passages and add, revisit and edit notes in context. Restore reading position after restart. Keep quotations, surrounding context and positions in readable files beside the work. Annotations are Markdown that Obsidian can open, in a transparent, open, transactional format (taken here to mean each change is written safely and can be followed and merged; to be confirmed with Rufus): a clean notes page per work with a small locator file beside it, described in [docs/notes-format.md](docs/notes-format.md). The earlier JSON-LD files with W3C selectors are still read and convert without loss.
- Keep the fast CLI launch and measure time to readable text and library search on real books. Record fixture, machine and cache conditions with any numbers.

## Library Home, capture and retrieval

- Leafdesk is a reading app with a library behind it, not a library manager (Rufus, 2026-12-12: “no one really wants to manage a library”). It opens on Home, which holds three things only: a search box with the keyboard, the few books last opened, and the collections pinned for current work. Return with nothing typed carries on with the last book. The full list is one link away and never the first thing seen. Library housekeeping should be automatic.
- Collections brought from Zotero keep their structure and are found by name from the search box. Pinning is how a collection becomes a working shelf for a project.
- Opening a book is instant or says what it is doing: the book’s page appears at once, with how far a fetch from storage has got.
- Plumbing (file paths, records, hashes) stays discreet: shown small and only where it helps, such as revealing a book’s file. Files that arrived with no details, known only by a file name, stay out of the main list in an Unsorted shelf and in their collection.
- Later: suggest a few books to read next from reading history.
- Distinguish opening an existing work in place from importing a managed copy. Adding a collection folder should index its contents without moving the collection.
- Paste and go. From Home, a single paste should recognize a copied book, file path, document link, bibliographic identifier, clearly structured Markdown text or ordinary web page and add the appropriate item. Never require a capture form or manual metadata entry. Plain search terms should remain searchable.
- Show a book’s own cover when available. Prefer its embedded cover, then a reliable edition match from a catalog such as Open Library. Keep the book readable immediately if the cover is unavailable or the device is offline.
- (Superseded by the vision: saving ordinary web pages is parked.) Capture ordinary web URLs as durable source records. Capture supported document links with their attachment when possible. A failed transfer should leave enough information to retry.
- Search across titles, authors and document text. Open a search match at the relevant passage. Support quick capture and retrieval from the terminal as well as the window.
- Use the existing private Life Itself library as the real-world corpus. For redistributable examples, use openly available books and a small original fixture. Keep private book text outside the application repository.

## Files, ownership and device sync

- The working library must be legible as a folder and usable as an Obsidian vault. Keep one Markdown source record per work, with bibliographic metadata, its origin and a relative attachment link. Notes must survive copying the library to a different path.
- Git is a good default for small metadata records and annotation files. A private GitHub remote is an optional destination. SQLite serves as a local, rebuildable search cache. A fresh device should be able to recover the library from its files.
- Keep EPUB and PDF binaries separate from metadata so large files can travel independently. Google Drive, Cloudflare R2 and Git LFS were all raised. Prefer a simple ordinary-files option on desktop. Evaluate R2 for application-managed sync and make LFS optional.
- iPhone is the next platform after desktop. Resume the same reading position and annotate offline. Independent notes made on two devices should both survive reconciliation.
- Leafdesk should be fully free and open source. Local reading and ownership of files should work independently of a hosted Leafdesk account.

## Reference and study features

- A lightweight reference workflow means find the item, open its EPUB or PDF, recover a passage, and cite the work. Bibliography import and export, editable author/year/DOI metadata and citation keys are proposed extensions.
- EPUB-to-Markdown is a convenience export. Where useful, interoperate with the existing Life Itself library’s checked reading editions. Conversion is optional for reading and search.
- Obsidian integration starts with ordinary Markdown. A dedicated plugin or deeper links are lower priority.
- Anki or spaced repetition is a bonus. The current TSV export uses a question written as a margin note. Automatic card generation and review inside the app are separate ideas.

## Product design and distribution

The app should have the finish of a good iPhone app and its own identity; the phase 2 redesign owns this, starting from [docs/brand.md](docs/brand.md). The DataDeck look was a starting point and is not carried forward by default. Rust and GPUI on desktop; the interface is being improved in place rather than rewritten (see Decisions still open). The website uses Flowershow, with the vision, story and roadmap discoverable from the homepage.

## Decisions still open

- **Name.** Leafdesk is the working name. Rufus finds it lame and does not much care. No clean alternative was found; candidates and checks are in [docs/brand.md](docs/brand.md). Not renamed unless he chooses.
- **Annotation format.** Chosen by Rufus on 10 December 2026, to be revisited. Two files beside the book: a clean Markdown notes page in the style of his notebook (each highlight a blockquote ending in an Obsidian block id, his comment under it, everything else on the page his own), and a JSON Lines locator file holding where each passage is (W3C quote and position selector fields) and the reading position. He noted that the store need not be Markdown and several formats could coexist; the JSON-LD form remains readable and exportable. Two devices merge through Git's union merge. Existing JSON-LD files convert without loss with `leafdesk notes-convert` and are never deleted. Options considered are in [docs/notes-format.md](docs/notes-format.md). Still to check: how the page behaves in his own Obsidian vault, and the Obsidian annotation plugins he mentioned as prior art.
- **Improve or rebuild.** Decided on 11 December 2026 for the interface layer: improve, not rewrite. The app stays in Rust with GPUI. Three reasons. First, the reading page is already a web view inside the GPUI window, and the web view can report where any range of text sits on screen, which is exactly what the design's hardest part needs (a margin note level with its line, through reflow and beside a PDF page). GPUI's own text layout would have had to be extended to do it. Second, the engine (index, capture, notes, Zotero import) is already separate from the screens and well tested, so nothing forces a restart. Third, the old screens are small (about 1,700 lines), so replacing their drawing code in place costs less than a new shell. What changed: the theme became a token file, the library, find bar and adding screens were redrawn in GPUI to the mockups, and the reading page's HTML, CSS and script were rewritten to the design while keeping its tested selection and note-saving code. The cost of keeping the web view: GPUI cannot draw over it, so the find bar hides the page while it is open, and the reader's Contents, Aa and Notes panels live inside the page. Revisit only if GPUI gains a text layout that can place margin notes, or if the web view's memory becomes the obstacle to the "quarter of Zotero" target.
- **What a folder gives up.** Decided by Rufus on 11 December 2026: adding a folder brings in its EPUBs and PDFs only. Markdown is never swept up from a folder, because there is often far too much of it; a Markdown file or Markdown book joins the library only when it is added by name (opened, dropped, pasted, or chosen as a folder book). The records Leafdesk itself writes under a library's sources still count, except (Rufus, 12 December 2026: Markdown only when he very specifically adds it) references an import brought in with no book file: those stay as records in the folder, with their notes and collections, but are not listed or indexed as works.
- **How AI fill-in runs.** Which model, local or hosted, whose key, and what is sent. Private book text should not leave the machine without a clear choice.
- **Editions and formats of one work.** Decided by Rufus on 19 December 2026: one record per work holding several files (the Zotero approach), so a PDF and an EPUB, or two editions, share one record and one set of notes. Adding a file that looks like a book already held (same ISBN, or same title and author) should say so and offer to add it as another copy. A byte-identical file adds nothing new. Still open: how to carry notes placed in one file across to another, and how to move the existing `edition_of` links from the Apple Books import onto this model. Tracked in Beads as leaf-5zx.14.
- **Scouting scope.** Which folders are scanned by default, how duplicates are decided (file hash, identifier, title and author) and what the reader sees when two copies differ.
- **Zotero import depth.** Decided by default on 10 December 2026 so the import could be built; Rufus has not yet confirmed it and can change any point. Highlights and comments arrive as editable margin notes wherever the passage can be found in the file; those that cannot be placed (scans, sticky notes, a file not on the machine) are quoted in the work's Markdown record. Zotero's own notes become Markdown in the record. Hand-added tags carry over and automatic ones are left behind unless asked for (`--auto-tags`). "Related" links carry over as links between records. All libraries, personal and group, are imported unless some are named. Saved web-page snapshots and the trash are skipped. Still open: whether highlight colours matter, and what to do with the duplicate records Zotero keeps when an item sits in two libraries.
- **Metadata in Git or not.** Rufus is unsure. Git gives version control but may be heavy; an SQL index is wanted either way. Decide whether Markdown records in Git are the source of truth with SQLite as a cache (the current proposal) or something lighter.
- **Where notes live.** Rufus does not mind whether a highlight is saved next to the book or in the app's own folder. Implemented on 10 December 2026: beside the book, and in the library folder's `Notes/` when the book's folder cannot be written to. Open: a setting to always use the library folder.
- **A Markdown book standard.** What a book as Markdown files looks like (one file or a folder, chapter order, metadata, images) and whether to adopt an existing convention such as mdBook's.
- **Where records live.** The vision proposes: notes beside the book, records and extracted text in the library repository that contains the book, and a default library for works with no home. Open: what happens for a book indexed in a folder that is not a library, such as Downloads.
- **Storage.** Decided with Rufus on 11 December 2026: a bucket he owns (Cloudflare R2 first) is the master copy of every file in a library, and `files/` on each machine is a cache that fetches a file when it is opened and can be emptied. The records say what is stored. Books read in place are not uploaded. Built as `leafdesk storage` and `leafdesk files` ([how it works](docs/library-and-sync.md)). The same day Rufus asked for Google Drive through rclone as well, since he and many others already have it; that is built and was run against his real Drive with a test file. The R2 path has not been run against a real bucket. Still open: storing on add without being asked, pinning works to keep offline, removing little-used files automatically, and conflict handling for edits to the same note on two devices. A Git checkout plus the bucket is the recovery scenario.
- **iPhone app.** Recommended on 18 December 2026, not yet agreed: a native shell around the desktop's own reading page and Rust engine, records and notes through the library's Git repository, books from Google Drive ([docs/research/iphone-app.md](docs/research/iphone-app.md)). Open for Rufus: Drive (with a possible weekly Google sign-in) or moving the files' master copy to R2; the desktop's reading page or a more native one (Readium); when to start. Decided by Rufus on 18 December 2026: the Mac commits and pushes the library on its own (built; `leafdesk sync off` to stop it).
- **Windows and Linux.** Parked while the goal is one Mac. Revisit after Zotero is replaced.
- **Citations.** Rufus, 11 December 2026: "I don't cite from Zotero much though I would like to if super easy to integrate but not super important." So citation keys and BibTeX export stay in Next. Still open: how far beyond them to go. Word-processor plugins are out of scope.
- Public release and website publication require a separate go-ahead from Rufus.

## Open-source reference points

Foliate is a reference for adjustable EPUB typography, plain JSON annotations and in-book navigation. Leafdesk takes its visual direction from DataDeck. [Foliate](https://johnfactotum.github.io/foliate/)

Zotero is the reference for recognizing a source, collecting papers and citing them later. The first Leafdesk workflow is deliberately small enough to try in one sitting: paste a paper, read it, mark a passage and find it again. [Zotero](https://www.zotero.org/)

KOReader offers a reference for reading the same EPUB and PDF formats across devices, particularly on E Ink. Leafdesk’s next-device brief is a phone that can reopen the same passage and notes. [KOReader](https://koreader.rocks/)
