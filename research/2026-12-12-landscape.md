# The landscape in December 2026

Leafdesk is a library and reader for books and papers that stay where you keep them, with every note saved as Markdown beside the book. Before building further, we looked at what already exists. This is the short version, checked on 12 December 2026.

## Two camps that have grown towards each other

**Reference managers that learned to read.** Zotero is the one that matters. It is free, open source, and releases an update every one to four weeks; version 10 added a reading mode that reflows PDFs as text ([changelog](https://www.zotero.org/support/changelog)). It reads and annotates PDF and EPUB. Highlights are kept in Zotero's database, not in your files ([Zotero](https://www.zotero.org/support/kb/annotations_in_database)). File storage is free up to 300 MB, then $20, $60 or $120 a year ([Zotero storage](https://www.zotero.org/storage)). When one user objected to the price on Zotero's forum, the replies pointed to running your own WebDAV server ([forum](https://forums.zotero.org/discussion/133462/revise-zotero-s-storage-upgrade-pricing-or-introduce-student-discount-plans)).

**Readers that grew a library.** calibre is powerful and free, but it copies each book into its own folder layout and tells you not to touch it ([calibre FAQ](https://manual.calibre-ebook.com/faq.html)). Apple Books is simple, but text copied from it arrives with a copyright notice attached, and people in one discussion use screenshot tools to get clean text ([TidBITS](https://talk.tidbits.com/t/copying-from-apple-books/32111)). At least five Obsidian plugins import highlights from it ([one of them](https://community.obsidian.md/plugins/apple-books-notes-sync)).

## Readest is the one to try

Readest is open source, runs on Mac, Windows, Linux, iPhone, Android and the web, and reads EPUB, PDF and Markdown. It has passed 27,000 stars on GitHub since its repository was created in late 2024 ([Readest](https://github.com/readest/readest)). It does much of what we first thought was missing:

- It can read a folder of books in place, without copying them, and watch that folder for new ones. Copying is still the default ([library docs](https://readest.com/docs/library#import)).
- On desktop and Android it keeps a note for each book in your Obsidian vault, with the highlights inside ([sync docs](https://readest.com/docs/sync#obsidian)).
- It syncs through a Readest account, or to storage you own on a paid tier or with a one-time $19.99 unlock ([pricing](https://readest.com/pricing)).

If you want a good ebook reader on every device today, use Readest.

## Around the edges

Readwise bundles a read-later app with highlight review for $9.99 a month, billed yearly ([Readwise](https://readwise.io/pricing)). In Obsidian, the PDF++ plugin stores each highlight as a link in a Markdown note. It has been downloaded more than 900,000 times and has had no release since August 2025 ([downloads](https://raw.githubusercontent.com/obsidianmd/obsidian-releases/master/community-plugin-stats.json), [releases](https://api.github.com/repos/RyotaUshio/obsidian-pdf-plus/releases/latest)). AI research tools mostly sit on top of a library kept somewhere else; one Zotero plugin exists to convert a library to Markdown so that an AI agent can read it ([Zocrates](https://forums.zotero.org/discussion/134727/plugin-zocrates-open-source-agentic-research-assistant)).

Hosted services also end: Pocket closed on 8 July 2025 and queued its users' data for deletion that November ([Mozilla](https://support.mozilla.org/en-US/kb/future-of-pocket)).

## Where Leafdesk fits

Leafdesk is not trying to be a better general reader. It is a way out of Zotero for someone who wants their library to be plain files. What appears to be its own is a short list:

- **The Markdown is the record.** In Zotero and Readest the highlights live in the app's own store, and Markdown is an export or a copy. In Leafdesk the notes page beside the book is the thing itself, and any database can be deleted and rebuilt.
- **One Markdown record per work, kept in Git**, with large files in storage you own.
- **A bulk import from Zotero** that brings items, files, collections and annotations.
- **No account**, and nothing to rent.
- **A look its owner can change.**

Our search was limited, so we do not claim nobody else does these. The incumbents are also far ahead on phone apps, sync, browser capture and citation plugins; Leafdesk has none of those yet. If the app stops, your books and your Markdown are still there.

It is being built first for one person who wants to leave Zotero, keep his folders, and read on a page that is a pleasure to look at. If that describes you, it may suit you too.

The full report, with comparison tables, prices, sources and the limits of the evidence, is here: [docs/research/landscape.md](https://github.com/rufuspollock/leafdesk/blob/main/docs/research/landscape.md)
