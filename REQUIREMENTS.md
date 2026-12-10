# Leafdesk product requirements

These are Rufus’s product requirements and open design questions, captured on 10 December 2026. Start here when resuming the project. The [product guide](PRODUCT.md) describes the reader experience, the [roadmap](ROADMAP.md) proposes sequencing, and Beads tracks implementation work. Update this document when the intended product changes.

The original [annotated library planning note](https://github.com/rufuspollock/planning/blob/main/ideas/epub-pdf-to-markdown-annotated-library.md) traces this project to the earlier digital library and unified reader ideas. Retain PDF page numbers in exported excerpts, support cross-page selection where possible and keep private sharing of selected texts with commentary as a later idea.

## Who and what comes first

Build for someone who reads closely, collects papers and wants to find a passage again. The desktop reader comes first. A lightweight alternative to the everyday parts of Zotero grows around that reader. Reading pleasure, speed and ownership of the library take priority over adding formats or integrations.

## Reading and annotation

- Open a DRM-free EPUB from disk, Finder, drag-and-drop or the CLI. Preserve chapter order, emphasis, links and illustrations. Start reading without converting the book.
- Read PDFs as papers. Preserve their original page layout where the renderer supports it. Keep exact passage annotations on text-backed pages and make the limits of scans explicit.
- Read and annotate standalone Markdown and books made of Markdown chapters. Recognize an existing chapter manifest such as mdBook’s `SUMMARY.md`. A predictable filename order suffices for loose chapter folders.
- Give readers a visible font-size control and selectable visual themes. DataDeck draws on the actual DataDeck design and type system. Serif offers a more bookish page. Switching should preserve the current passage, including an in-progress note.
- Highlight arbitrary passages and add, revisit and edit notes in context. Restore reading position after restart. Keep quotations, surrounding context and positions in readable files using standard selectors where possible.
- Keep the fast CLI launch and measure time to readable text and library search on real books. Record fixture, machine and cache conditions with any numbers.

## Library Home, capture and retrieval

- The Leafdesk wordmark is a Home link. Home is a place to browse books, papers and collections, resume reading, paste a link or drop a work.
- Distinguish opening an existing work in place from importing a managed copy. Adding a collection folder should index its contents without moving the collection.
- Paste and go. From Home, a single paste should recognize a copied book, file path, document link, bibliographic identifier, clearly structured Markdown text or ordinary web page and add the appropriate item. Never require a capture form or manual metadata entry. Plain search terms should remain searchable.
- Show a book’s own cover when available. Prefer its embedded cover, then a reliable edition match from a catalog such as Open Library. Keep the book readable immediately if the cover is unavailable or the device is offline.
- Capture ordinary web URLs as durable source records. Capture supported document links with their attachment when possible. A failed transfer should leave enough information to retry.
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

Use Rust and GPUI on desktop. The release approach should follow DataDeck with separate macOS, Windows and Linux builds, package checks and honest per-platform support notes. The website should use Flowershow, make DataDeck’s design lineage apparent, and offer both themes. Keep the product guide and roadmap discoverable from the homepage.

## Decisions still open

The automatic attachment backend, sync conflict handling for edits to the same note, depth of citation management and eventual shape of spaced repetition need experience with the desktop reader. A Git checkout plus a folder of attachments is the baseline recovery scenario. Public release and website publication require a separate go-ahead.

## Open-source reference points

Foliate is a reference for adjustable EPUB typography, plain JSON annotations and in-book navigation. Leafdesk takes its visual direction from DataDeck. [Foliate](https://johnfactotum.github.io/foliate/)

Zotero is the reference for recognizing a source, collecting papers and citing them later. The first Leafdesk workflow is deliberately small enough to try in one sitting: paste a paper, read it, mark a passage and find it again. [Zotero](https://www.zotero.org/)

KOReader offers a reference for reading the same EPUB and PDF formats across devices, particularly on E Ink. Leafdesk’s next-device brief is a phone that can reopen the same passage and notes. [KOReader](https://koreader.rocks/)
