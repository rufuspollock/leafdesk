# Prototype feature status · 10 December 2026

Snapshot of what the desktop prototype did before the vision work, moved here from the old roadmap. The current plan is in [ROADMAP.md](../ROADMAP.md).


**EPUB, Markdown and PDF — working desktop prototype.** EPUBs retain chapter order, emphasis, links and illustrations. Standalone Markdown and chapter folders open directly, including mdBook manifests. macOS uses PDFKit for original PDF pages. Windows and Linux use Poppler for original layout and a text fallback when Poppler is absent. Scanned pages need a text layer for passage selection.

**Annotations and reading position — verified on Mac.** Select text, highlight it, edit a margin note, quit and recover it. JSON-LD stores quotation, context and location. Windows and Linux annotation round trips across a representative corpus are still open.

**Appearance and navigation — working.** DataDeck and Serif themes, a persistent font-size control, chapter navigation, clickable Leafdesk Home and Resume reading. Line spacing, column width and repeated-match navigation within a book are next.

**Library and capture — working.** Browse folder collections, search titles, authors and full text, and jump to a passage. Paste a file, file path, URL, ISBN, DOI or heading-led Markdown on Home. Direct document URLs can become attachments; ordinary web pages become source records. Finder-file, DOI and Markdown pastes were exercised on Mac. Covers come from embedded EPUB artwork or an exact ISBN lookup.

**Storage and sync — local storage verified, automatic sync planned.** Managed records and annotations live under Sources, attachments under Files; SQLite can be rebuilt. A two-vault test recovered searchable text after copying records and transferring attachments with rclone. Actual Drive and R2 accounts, automatic sync and offline device conflict resolution remain unverified.

**CLI, Obsidian and study — working baseline.** Launch, capture, index and search from the terminal. Export notes or a Markdown reading copy and generate Anki TSV from written questions. Obsidian can open the vault as ordinary Markdown. A dedicated plugin, automatic card generation and in-app review remain ideas.

**Papers and citations — partial.** Folder collections, paper search, DOI capture and simple citations exist. Editable bibliography metadata, BibTeX import, citation keys and bibliography export are planned.

**Distribution — desktop previews.** All three native preview packages passed 18 tests per platform and opened the sample chapter. Linux and Windows also passed desktop screenshot checks. [Verified build and artifacts](https://github.com/rufuspollock/leafdesk/actions/runs/48548260612) Mac has the strongest interaction coverage. Clean-install coverage, broader Windows/Linux interactions and a publicly distributed notarized Mac release remain open.

**Market study — desk research complete, comparative user trial proposed.** Ten products cataloged with prices, history and screenshots. Readest and calibre were exercised with the same sample EPUB. Whether people prefer Leafdesk for ordinary-folder capture and recovery remains open.

**iPhone — later phase.** The intended milestone is offline reading and annotation, followed by recovery of independent phone and desktop notes on both devices.

