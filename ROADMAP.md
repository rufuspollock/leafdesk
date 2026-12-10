# Leafdesk roadmap

The desktop prototype opens the same sample EPUB on macOS, Windows and Linux. The sequence below is proposed, with a reader-visible milestone for each phase.

## Available now · Desktop reading and Mac annotation checks

Native previews target Apple silicon Macs and x86-64 Windows and Linux. The Mac app has also been tested for selection, notes and recovery after restarting. Open or drop an EPUB, PDF or Markdown book. Choose a DataDeck or Serif reading theme, highlight text, write in the margin, and reopen the passage after a restart. Browse a folder as a collection, search across works and jump to a match. The Leafdesk name returns to Library Home. Managed sources have Markdown records in an Obsidian-readable vault, with separate attachments. Notes travel with the library. The CLI exports Markdown and Anki TSV and prints a short citation.

## Next · A desktop reader for daily use

Exercise the Windows and Linux packages with real collections, including PDF page rendering. Extend the appearance controls with adjustable line spacing and column width. Add find-within-book with next and previous matches. Make the Mac build available as a signed, notarized download.

**Milestone:** Install on a clean Mac, set a comfortable page, find a repeated phrase in a long EPUB, annotate the second occurrence and return to it the next morning.

## Next platform · iPhone and sync

Carry the same library, reading position and margin notes onto iPhone. Prototype Cloudflare R2 as the first automatic sync backend. Git already supports a manual desktop workflow. Evaluate GitHub-backed automatic sync after the R2 round trip works.

**Milestone:** Annotate a book offline on the phone and add a different note on the Mac. Reconnect and recover both notes at their passages on both devices.

## Alongside mobile · A lightweight reference library

Start with papers. Let readers correct a work’s title, authors, year and DOI, bring in an existing BibTeX collection, and copy a citation key or export a bibliography. Keep those records alongside the files so other tools can read them.

**Milestone:** Bring in a small paper collection, correct one reference, find a paper from a remembered phrase and cite it in a Markdown draft.

## Possible later additions

Deeper Obsidian links, card review inside the reader and private sharing of selected annotations are candidates. Markdown and Anki export already give readers a way to try those workflows before we expand the app.
