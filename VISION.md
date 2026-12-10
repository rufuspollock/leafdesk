# Your library, where it already lives

Leafdesk is a light, beautiful library and reader for the books and papers you own. You read and annotate them where they already sit on disk, and everything the app knows about them is kept as Markdown you can open without it. It is built to replace Zotero for one person first: its author.

It is also a first, personal step towards something larger, which Rufus calls unified text: a world where the texts you have, and in time the world's open and public-domain texts, are at your fingertips and connected to each other.

## Who it is for

Someone with a large collection of EPUBs and PDFs spread across folders, who writes in Obsidian, keeps work in Git, and does research alongside an AI. Someone who has used Zotero for years, respects it, and wants something lighter. Today that is Rufus. If it works for him it may suit people like him, but it is not being shaped for a market.

## The problem

A reference manager wants to be the place your reading lives. You add a paper and it goes into the manager's database and storage. Your notes go in there too. To use any of it elsewhere, you export.

That made sense when the hard part was the bibliography: typing in authors, years and journals. Now a machine can read a PDF and fill those in, and plain Markdown in folders is what editors like Obsidian and AI tools work with directly. What is left is the cost of the container:

- Your files are moved into a system, away from the folders where you work.
- Your highlights and notes sit in a database that other tools cannot read directly.
- You pay to store your own books (about $120 a year for a large library).
- The app is heavy: over a gigabyte of memory just to stay open.
- It is clunky, and you cannot easily change it.

Rufus has not found a reader that fixes this. The fast, open ones he has tried are ugly, and none of them lets him point at the folders he already has and treat them as his reference library.

## What it is

**Library.** Point it at a folder and it soaks up what is there: it finds the EPUBs, PDFs and Markdown books, works out what they are, and leaves every file where it was. You can have one library or many, such as a small one built for a single piece of research. Later it can scout the whole machine and spot duplicates.

**Reader.** Books, papers and Markdown open fast on a page that is a pleasure to read, with the finish you expect from a good iPhone app.

**Notes.** Highlight a passage and write beside it. The note is saved as Markdown, in a transparent, open format that is safe to write to as you go. It can sit next to the book or in the library's own folder; either way Obsidian or any editor can open it and Git can version it.

**Markdown books.** A book can be a Markdown file or a folder of them, and that is a first-class format here, not a fallback. Markdown is far easier than EPUB for AI and other tools to work with, so the app can convert an EPUB to Markdown and read either.

**Adding.** Quick. Drop a file or paste a link. Title, authors, year and identifiers are filled in automatically, by lookup and by AI. There is no form.

**Zotero import.** Bring a whole Zotero library across in one go: items, files, collections and annotations.

**Storage.** Text can live in Git. Large files go to storage you control, such as Cloudflare R2 or Git LFS. There is no Leafdesk account and nothing to rent.

**Connected texts.** Once books exist as Markdown they can link to each other. Over time, a footnote that cites another book in your library becomes a link that opens it. This is the first step towards unified text: one connected body of writing instead of a shelf of sealed files.

## Where things live

One rule, so that nothing is hidden:

- **A book stays where you put it.** The app never moves or renames it.
- **Notes are Markdown files**, next to the book by default, or in the library's folder where writing beside the book is unwelcome.
- **A library is an ordinary folder that follows a simple pattern**: Markdown records and extracted text in a Git repository, large files in a bucket. Any folder can be a library, and you can have several, such as a shared one and a private one.
- **Things with no home go to a default library.** A file dropped on the app, a pasted link or a Zotero import has to be put somewhere, so it goes into one plain, obvious folder you can open in Finder and sync between machines if you want.
- **Any database is a cache.** It can be deleted and rebuilt from the files.

## What it is not

- Not a container. A book already on disk never has to be copied in to be read or annotated.
- Not a notes app. Obsidian does that; Leafdesk writes files Obsidian can open.
- Not a citation engine for word processors.
- Not a read-later queue, a feed reader or a bookshop, and it does not open DRM-locked books.
- Not a hosted service, and not a product chasing users. It has to work really well for one person.

## Principles

1. **Files stay where they are.** Index in place. Never reorganise someone's folders.
2. **Everything it knows is plain text.** Records, notes and extracted text are Markdown you can read without the app.
3. **Add, don't catalogue.** No forms. Metadata is the machine's job, and you can correct it.
4. **Light and fast.** Targets: a book readable in under half a second, a search across thousands of works in under a tenth of a second, and a small fraction of Zotero's memory.
5. **Beautiful.** The page and the library should be a pleasure. Ugly is a bug.
6. **Yours to change.** Free and open source, and built so that its owner can reshape how it looks and behaves.
7. **Storage you choose.** Git for text, your own bucket for big files, no account.
8. **Texts connect.** Prefer features that link passages, notes and books to each other.

## Where it stands

A working desktop prototype already opens EPUB, PDF and Markdown in place, saves highlights and margin notes beside the book, searches a library by a remembered phrase, and adds works by paste. It is not yet beautiful, cannot import from Zotero, does not scout or deduplicate, and stores notes as JSON where the vision asks for Markdown. The [roadmap](ROADMAP.md) sets out the order. The [story](STORY.md) says why this exists.
