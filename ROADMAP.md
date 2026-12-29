# Leafdesk roadmap

Leafdesk is a light, beautiful library and reader for the books and papers you own, read and annotated where they already live on disk. The [vision](VISION.md) says what it is and is not. This page orders the work to get there. The first goal is narrow: Rufus closes Zotero and does not reopen it.

The work runs in three phases, in order. Phase 1 produced the vision and this roadmap, which Rufus approved on 10 December 2026. Phase 2 redesigns the app and site so they are beautiful. Phase 3 builds to that design, either by improving the prototype or by starting again. Anything with a screen waits for the phase 2 design. Engine features with no screen (Zotero import, Markdown notes, scouting, conversion, sync, metadata fill-in) are built in parallel with the redesign, in Rust, behind the command line.

## Now · Replace Zotero on one Mac

**Done when** all of these hold on Rufus's Mac:

- His Zotero library is imported and the count of items and attached files matches Zotero's.
- He points the app at his existing library folders and nothing in them is moved or renamed.
- He reads and annotates for two weeks without opening Zotero, and every note he made opens in Obsidian.
- The large files are backed up to his own R2 bucket and the Zotero storage subscription is cancelled.
- The app idles at under a quarter of Zotero's memory on the same library.

| Feature | Why (vision) | Prototype today |
| --- | --- | --- |
| A beautiful reading page and library | Beautiful | Built to the phase 2 design on 11 December 2026: margin notes, library with folders and covers, find bar, adding and the Zotero sheet. Screenshots beside the mockups in [docs/design/built](docs/design/built/). |
| Open and annotate EPUB, PDF and Markdown books in place, with Markdown books first-class | Files stay where they are | Working on Mac. |
| Notes saved as Markdown beside the book | Everything is plain text | Done in the engine: a clean Markdown page per book with a small locator file beside it; older JSON files still read and convertible. Format in [docs/notes-format.md](docs/notes-format.md); Rufus may revisit it. |
| Index the folders you name, in place, and notice when an imported file is already on disk | Files stay where they are | Indexes named folders. Duplicate detection is new. |
| Bulk import from Zotero: items, files, collections, annotations | A way out of Zotero | Built, in the app and as `leafdesk zotero-import`. Rufus's own library came across in December 2026: 3,776 items and 402 collections. It can also fetch the files Zotero keeps online. |
| Add by drop or paste, with details filled in by lookup and AI | Add, don't catalogue | Paste of a file, a DOI and Markdown has been exercised on Mac; links and ISBN are built but less tested. AI fill-in is new. |
| Find a work by title or author | Light and fast | Working: about 20 to 40 ms across 1,640 works on one Mac. |
| A library folder pattern: text records in Git, big files in your own R2 bucket | Storage you choose | Records and files are separate. `leafdesk storage` and `leafdesk files` store files in a bucket, fetch one when a work is opened and free the local copy. Works with Google Drive (or anything rclone reaches) and with an R2 bucket. Drive was tried for real with a test file; R2 against a stand-in only. |

## Next · One connected library

**Done when** the app has found every EPUB and PDF on the Mac and flagged the duplicates, a second Mac rebuilds the whole library from the Git repository and the bucket with one command, and a footnote in one book opens the cited book.

| Feature | Why (vision) | Prototype today |
| --- | --- | --- |
| Scout the whole machine for books and papers and deduplicate, moving nothing | Files stay where they are | New. |
| Automatic sync of big files to Cloudflare R2 or Git LFS | Storage you choose | Manual, through rclone. |
| A Markdown copy of every book, kept in the library's repository | Everything is plain text | Export of one EPUB at a time works. |
| Links between texts: citations and footnotes that open the cited work | Texts connect | New. |
| Citation keys and BibTeX export, enough to write with Obsidian and Pandoc (stays in Next: Rufus does not cite from Zotero much today; he would like it if it is very easy to integrate, and it is not important) | A way out of Zotero | A simple `cite` command exists. |
| Themes and layouts you can edit yourself | Yours to change | Themes are text files that can carry CSS for the reading page; four ship (Margin, Tufte, Warm, Mono). A double-click installs one, an AI can write one from [the format page](docs/themes.md), and the site has a [gallery](https://leafdesk.app/themes). Layouts are fixed; changing them waits for plugins. |

## Later

- iPhone (in prototype): read and annotate offline, with notes from both devices kept. The prototype lists the library, searches it and shows highlights; it cannot open a book yet. Plan and recommendation in [docs/research/iphone-app.md](docs/research/iphone-app.md) (Beads `leaf-42u`); its first step, a safer merge of notes from two devices, is done and helps two Macs too.
- Publish a library, or part of one, as a website.
- Ask your library: answers drawn from your own books and notes inside the app (a proposal; external AI tools can already read the Markdown).
- Share a note, or a book's notes, as a link, copy a quote with its source, and make quote cards: hosted on Flowershow first, leafdesk.app later. Plan in [docs/plans/2026-12-24-sharing-notes.md](docs/plans/2026-12-24-sharing-notes.md); the Flowershow version is out; leafdesk.app is `leaf-eef.6`.
- Read along: share your annotated copy of a book with friends and family (Beads `leaf-6n7`, to investigate).
- Spaced repetition from questions written in the margin (a basic Anki export exists).

## Parked or dropped from the prototype

| What | Decision | Reason |
| --- | --- | --- |
| Windows and Linux builds | Parked | The first goal is one Mac. Keep the code portable; stop verifying those platforms for now. |
| The five-person comparative trial against Readest and Zotero | Dropped | The test is whether Rufus leaves Zotero, not market demand. |
| Saving ordinary web pages as source records | Parked | This is a library of books and papers, not a read-later queue. |
| The DataDeck theme as the product's look | Dropped | The product gets its own identity in phase 2. |
| The managed vault as the main way in (import a copy) | Demoted | Opening in place is the default. A managed folder remains for things with no other home. |
| Anki export, the CLI | Kept as they are | Cheap, useful, not the focus. |

## Open decisions

These are recorded in [the requirements](REQUIREMENTS.md). The note format blocks the Markdown notes row. Zotero import depth has a working default. How AI fill-in runs blocks the adding row. The name and whether phase 3 rebuilds from scratch block nothing in phase 2.

## Starting a new session

Run `bd list --label=focus` and read the named issue with `bd show <id>`. Read [VISION.md](VISION.md) first, then [REQUIREMENTS.md](REQUIREMENTS.md). The brief for phase 1, with the survey of the prototype, is in [docs/plans/2026-12-10-vision.md](docs/plans/2026-12-10-vision.md), and Rufus's own words are in [docs/notes/2026-12-10-rufus-what-i-want.md](docs/notes/2026-12-10-rufus-what-i-want.md). A detailed status of each prototype feature as of 10 December 2026 is in [docs/prototype-status-2026-12-10.md](docs/prototype-status-2026-12-10.md).
