# Leafdesk roadmap

Leafdesk is a desktop reader for people who keep their books, papers and notes in ordinary folders. The next milestone is comfortable daily reading on the desktop.

```text
Working     Open a book -> mark a passage -> reopen it or export the note
            Paste a source -> browse its record -> find it again by its text

Next        Find a repeated phrase -> step to the second match -> annotate it
Parallel    Verify note editing and recovery on Windows and Linux
Trial       Compare the same workflow with Readest and Zotero + Obsidian

Later       Reconcile offline notes across devices -> bring the reader to iPhone
            Extend paper metadata -> import and export bibliographies
```

## Starting a new session

Run `bd list --label=focus` in the Leafdesk checkout and read the named issue with `bd show <id>`. The current starting point is find-within-book. Use a long EPUB with a repeated phrase. The reader should be able to move between occurrences, annotate the second one, change type size and reopen that exact passage. Library-wide search already works. Windows and Linux annotation checks can proceed independently.

[Requirements](REQUIREMENTS.md) preserve Rufus’s product intent. The [project brief](https://github.com/rufuspollock/planning/blob/main/projects/2612-leafdesk.md) gives the SCQ and done-check. The [market study](research/2026-12-10-market.md) explains why Readest and Zotero with Obsidian are the comparison points. Beads holds implementation tasks and dependencies.

## Feature status · 10 December 2026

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

## Next · A desktop reader for daily use

Exercise the Windows and Linux packages with real collections, including PDF page rendering. Extend the appearance controls with adjustable line spacing and column width. Add find-within-book with next and previous matches. Make the Mac build available as a signed, notarized download.

**Done when** — Install on a clean Mac, set a comfortable page, find a repeated phrase in a long EPUB, annotate the second occurrence and return to it the next morning.

## Next platform · iPhone and sync

Carry the same library, reading position and margin notes onto iPhone. Prototype Cloudflare R2 as the first automatic sync backend. Git already supports a manual desktop workflow. Evaluate GitHub-backed automatic sync after the R2 round trip works.

**Done when** — Annotate a book offline on the phone and add a different note on the Mac. Reconnect and recover both notes at their passages on both devices.

## Alongside mobile · A lightweight reference library

Start with papers. Let readers correct a work’s title, authors, year and DOI, bring in an existing BibTeX collection, and copy a citation key or export a bibliography. Keep those records alongside the files so other tools can read them.

**Done when** — Bring in a small paper collection, correct one reference, find a paper from a remembered phrase and cite it in a Markdown draft.

## Possible later additions

Deeper Obsidian links, card review inside the reader and private sharing of selected annotations are candidates. Markdown and Anki export already give readers a way to try those workflows before we expand the app.
